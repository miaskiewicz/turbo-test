import hashlib
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('flags', Path(__file__).with_name('v8-native-flags.py'))
flags = importlib.util.module_from_spec(spec)
spec.loader.exec_module(flags)


def sdk_env(root):
    library = root / 'librusty_v8.a'
    binding = root / 'src_binding.rs'
    binding.write_text('// test binding')
    return {'RUSTY_V8_ARCHIVE': str(library),
            'RUSTY_V8_ARCHIVE_SHA256': hashlib.sha256(library.read_bytes()).hexdigest(),
            'RUSTY_V8_SRC_BINDING_PATH': str(binding),
            'RUSTY_V8_SRC_BINDING_SHA256': hashlib.sha256(binding.read_bytes()).hexdigest()}


class NativeFlags(unittest.TestCase):
    def test_preserves_flags_and_rejects_bad_sdk_bytes(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / 'librusty_v8.a').write_bytes(b'test archive')
            env = sdk_env(root)
            env['RUSTFLAGS'] = '-Clink-arg=-Wl,--compress-debug-sections=zlib'
            result = flags.native_flags(env)
            self.assertEqual(result, [env['RUSTFLAGS'], '-L', 'native=' + str(root.resolve())])
            self.assertTrue(flags.environment_line(env).startswith('RUSTFLAGS='))
            self.assertIn('--compress-debug-sections=zlib', flags.environment_line(env))
            env['CARGO_ENCODED_RUSTFLAGS'] = '-C\x1fopt-level=1'
            self.assertEqual(flags.native_flags(env)[:2], ['-C', 'opt-level=1'])
            self.assertTrue(flags.environment_line(env).startswith('CARGO_ENCODED_RUSTFLAGS='))
            env['CARGO_ENCODED_RUSTFLAGS'] = ''
            self.assertEqual(flags.native_flags(env)[:1], ['-L'])
            (root / 'src_binding.rs').write_text('corrupted')
            with self.assertRaisesRegex(ValueError, 'checksum'):
                flags.native_flags(env)

    @unittest.skipIf(os.name == 'nt', 'native compiler smoke uses Unix archive tools')
    def test_real_native_link_survives_missing_cached_library(self):
        with tempfile.TemporaryDirectory(prefix='sdk flags ') as temp:
            root = Path(temp)
            (root / 'test.c').write_text('int sdk_cache_probe(void) { return 17; }\n')
            subprocess.run(['cc', '-c', str(root / 'test.c'), '-o', str(root / 'test.o')], check=True)
            subprocess.run(['ar', 'rcs', str(root / 'librusty_v8.a'), str(root / 'test.o')], check=True)
            env = sdk_env(root)
            self.assertTrue(flags.environment_line(env).startswith('CARGO_ENCODED_RUSTFLAGS='))
            source = root / 'lib.rs'
            source.write_text('#[link(name="rusty_v8", kind="static")] extern "C" { fn sdk_cache_probe() -> i32; }\npub fn answer() -> i32 { unsafe { sdk_cache_probe() } }\n')
            command = ['rustc', '--edition=2021', '--crate-type=rlib', '--crate-name=sdk_probe', str(source), '-L', 'native=' + str(root / 'missing-cache'), '-o', str(root / 'libsdk_probe.rlib')]
            failed = subprocess.run(command, capture_output=True, text=True)
            self.assertNotEqual(failed.returncode, 0)
            self.assertIn('could not find native static library', failed.stderr)
            subprocess.run([*command, *flags.native_flags(env)], check=True)
            (root / 'main.rs').write_text('fn main() { assert_eq!(sdk_probe::answer(), 17); }\n')
            subprocess.run(['rustc', '--edition=2021', str(root / 'main.rs'), '--extern', 'sdk_probe=' + str(root / 'libsdk_probe.rlib'), '-o', str(root / 'probe')], check=True)
            subprocess.run([str(root / 'probe')], check=True)


if __name__ == '__main__':
    unittest.main()
