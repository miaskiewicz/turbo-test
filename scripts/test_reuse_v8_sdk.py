import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('reuse', Path(__file__).with_name('reuse-v8-sdk.py'))
reuse = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reuse)


def fixture(root):
    manifest = json.loads(reuse.MANIFEST.read_text())
    directory = root / 'sdk'
    directory.mkdir()
    receipt = {'toolSha256': {manifest['receiptPolicy']['buildLocalDigestKey']: 'a' * 64},
               'clangVersion': 'same clang', 'abiCeilingProven': False}
    for name in manifest['files']:
        data = json.dumps(receipt).encode() if name.endswith('.json') else name.encode()
        (directory / name).write_bytes(data)
        manifest['files'][name].update(size=len(data), sha256=hashlib.sha256(data).hexdigest())
        manifest['files'][name].pop('allowedSha256', None)
    normalized = copy.deepcopy(receipt)
    normalized['toolSha256'][manifest['receiptPolicy']['buildLocalDigestKey']] = '<build-local-executable-digest>'
    manifest['receiptPolicy']['semanticSha256'] = reuse.fingerprint(normalized)
    lock = root / 'Cargo.lock'
    crate = manifest['crate']
    lock.write_text('[[package]]\n' + '\n'.join(f'{k} = "{v}"' for k, v in crate.items()) + '\n')
    reuse.seal(directory, manifest, 'test')
    return directory, manifest, lock


class ReuseSdk(unittest.TestCase):
    def test_exact_cache_needs_no_download_and_emits_only_verified_paths(self):
        with tempfile.TemporaryDirectory() as temp:
            directory, manifest, lock = fixture(Path(temp))
            reuse.check_inputs(manifest, lock)
            with patch.object(reuse, 'bootstrap', side_effect=AssertionError('unexpected network')):
                self.assertTrue(reuse.restore(directory, manifest))
            env = dict(line.split('=', 1) for line in reuse.environment(directory, manifest).splitlines())
            self.assertEqual(len(env), 4)
            self.assertEqual(env['RUSTY_V8_ARCHIVE_SHA256'], manifest['files']['librusty_v8.a']['sha256'])
            self.assertTrue(Path(env['RUSTY_V8_ARCHIVE']).is_file())

    def test_corruption_and_input_changes_never_fall_back_to_download(self):
        with tempfile.TemporaryDirectory() as temp:
            directory, manifest, lock = fixture(Path(temp))
            with patch.object(reuse, 'bootstrap', side_effect=AssertionError('must fail closed')):
                (directory / 'librusty_v8.a').write_bytes(b'wrong SDK')
                with self.assertRaisesRegex(ValueError, 'SDK file|checksum'):
                    reuse.restore(directory, manifest)
                changed = copy.deepcopy(manifest)
                changed['sourceIdentitySha256'] = '0' * 64
                with self.assertRaisesRegex(ValueError, 'different inputs'):
                    reuse.restore(directory, changed)
            lock.write_text(lock.read_text().replace('158.0.0', '150.4.2'))
            with self.assertRaisesRegex(ValueError, 'locked V8'):
                reuse.check_inputs(manifest, lock)

    def test_missing_artifact_can_request_a_source_build(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp) / 'missing'
            with patch.object(reuse, 'bootstrap', return_value=False):
                self.assertFalse(reuse.restore(directory, {}))
            self.assertFalse(directory.exists())

    def test_build_local_helper_hash_can_vary_but_real_toolchain_fields_cannot(self):
        with tempfile.TemporaryDirectory() as temp:
            directory, manifest, _ = fixture(Path(temp))
            path = directory / 'native-toolchain-158.json'
            receipt = json.loads(path.read_text())
            key = manifest['receiptPolicy']['buildLocalDigestKey']
            receipt['toolSha256'][key] = 'b' * 64
            path.write_text(json.dumps(receipt))
            reuse.verify(directory, manifest)
            self.assertEqual(json.loads(path.read_text())['toolSha256'][key], 'b' * 64)
            receipt['clangVersion'] = 'evil clang'
            path.write_text(json.dumps(receipt))
            with self.assertRaisesRegex(ValueError, 'checksum'):
                reuse.verify(directory, manifest)

    def test_symlink_and_partial_cache_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            directory, manifest, _ = fixture(root)
            (directory / 'src_binding.rs').unlink()
            (directory / 'src_binding.rs').symlink_to(root / 'outside')
            with self.assertRaisesRegex(ValueError, 'invalid SDK file'):
                reuse.verify(directory, manifest)
            (directory / 'sdk-inputs.json').unlink()
            with self.assertRaises(FileNotFoundError):
                reuse.verify(directory, manifest)

    def test_artifact_absence_can_fall_back_but_wrong_provenance_cannot(self):
        manifest = json.loads(reuse.MANIFEST.read_text())
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp) / 'sdk'
            for response in [None, json.dumps({'expired': True}).encode()]:
                with patch.object(reuse, 'gh', return_value=response):
                    self.assertFalse(reuse.bootstrap(directory, manifest))
            artifact = manifest['artifact']
            wrong = {'expired': False, 'id': artifact['id'], 'name': artifact['name'],
                     'workflow_run': {'id': artifact['runId'], 'head_sha': 'wrong head'}}
            with patch.object(reuse, 'gh', return_value=json.dumps(wrong).encode()):
                with self.assertRaisesRegex(ValueError, 'provenance'):
                    reuse.bootstrap(directory, manifest)
            self.assertFalse(directory.exists())

    def test_corrupt_zip_is_rejected_before_sdk_files_are_installed(self):
        manifest = json.loads(reuse.MANIFEST.read_text())
        artifact = manifest['artifact']
        metadata = {'id': artifact['id'], 'name': artifact['name'],
                    'workflow_run': {'id': artifact['runId'], 'head_sha': artifact['headSha']}}
        def download(_arguments, output=None):
            if output is not None:
                output.write(b'corrupted zip')
                return b''
            return json.dumps(metadata).encode()
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp) / 'sdk'
            with patch.object(reuse, 'gh', side_effect=download), patch.object(reuse.subprocess, 'check_output', return_value=''):
                with self.assertRaisesRegex(ValueError, 'ZIP checksum'):
                    reuse.bootstrap(directory, manifest)
            self.assertFalse(directory.exists())


if __name__ == '__main__':
    unittest.main()
