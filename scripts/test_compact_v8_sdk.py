import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('compact_sdk', Path(__file__).with_name('compact-v8-sdk.py'))
compact_sdk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(compact_sdk)


def fixture(root):
    target = root / 'turbo-test-v8-target'
    output = target / 'release/gn_out'
    (output / 'obj').mkdir(parents=True)
    (root / 'turbo-test-v8-source').mkdir()
    (root / 'turbo-v8-x64-bindgen').mkdir()
    (root / 'unrelated').write_text('keep')
    (output / 'args.gn').write_text('use_sysroot=false')
    (target / 'native-toolchain-158.json').write_text('{}')
    env = {'RUNNER_TEMP': str(root)}
    for key, name, data, checksum in [
        ('RUSTY_V8_ARCHIVE', 'obj/librusty_v8.a', b'archive', 'RUSTY_V8_ARCHIVE_SHA256'),
        ('RUSTY_V8_SRC_BINDING_PATH', 'src_binding.rs', b'binding', 'RUSTY_V8_SRC_BINDING_SHA256')]:
        path = output / name
        path.write_bytes(data)
        env[key] = str(path)
        env[checksum] = hashlib.sha256(data).hexdigest()
    return env


class CompactSdk(unittest.TestCase):
    def test_keeps_verified_outputs_and_only_removes_owned_build_trees(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            env = fixture(root)
            result = compact_sdk.compact(env)
            self.assertEqual(Path(result['RUSTY_V8_ARCHIVE']).read_bytes(), b'archive')
            self.assertEqual(Path(result['RUSTY_V8_SRC_BINDING_PATH']).read_bytes(), b'binding')
            self.assertEqual(result['RUSTY_V8_ARCHIVE_SHA256'], env['RUSTY_V8_ARCHIVE_SHA256'])
            self.assertEqual((root / 'unrelated').read_text(), 'keep')
            for name in ['turbo-test-v8-source', 'turbo-test-v8-target', 'turbo-v8-x64-bindgen']:
                self.assertFalse((root / name).exists())
            self.assertEqual((Path(result['RUSTY_V8_ARCHIVE']).parent / 'args.gn').read_text(), 'use_sysroot=false')

    def test_corruption_and_external_outputs_fail_before_deletion(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            env = fixture(root)
            env['RUSTY_V8_SRC_BINDING_SHA256'] = '0' * 64
            with self.assertRaisesRegex(ValueError, 'checksum'):
                compact_sdk.compact(env)
            self.assertTrue((root / 'turbo-test-v8-source').exists())
            env['RUSTY_V8_ARCHIVE'] = str(root / 'unrelated')
            with self.assertRaisesRegex(ValueError, 'outside'):
                compact_sdk.compact(env)
            self.assertTrue((root / 'turbo-test-v8-target').exists())


if __name__ == '__main__':
    unittest.main()
