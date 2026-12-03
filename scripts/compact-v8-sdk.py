#!/usr/bin/env python3
"""Keep verified SDK outputs, then remove this job's disposable source/build trees."""
import importlib.util
import os
from pathlib import Path
import shutil

spec = importlib.util.spec_from_file_location('native_flags', Path(__file__).with_name('v8-native-flags.py'))
native_flags = importlib.util.module_from_spec(spec)
spec.loader.exec_module(native_flags)


def compact(env):
    root = Path(env['RUNNER_TEMP']).resolve(strict=True)
    source = root / 'turbo-test-v8-source'
    target = root / 'turbo-test-v8-target'
    disposable = [source, target, root / 'turbo-v8-x64-bindgen']
    if any(path.is_symlink() for path in disposable):
        raise ValueError('SDK build directories must not be symlinks')
    expected = {'RUSTY_V8_ARCHIVE': target / 'release/gn_out/obj/librusty_v8.a',
                'RUSTY_V8_SRC_BINDING_PATH': target / 'release/gn_out/src_binding.rs'}
    for key, path in expected.items():
        if Path(env[key]).resolve(strict=True) != path:
            raise ValueError('SDK output is outside this job build directory: ' + key)
    native_flags.native_flags(env)
    destination = root / 'turbo-test-release-sdk/x86_64-unknown-linux-gnu'
    destination.mkdir(parents=True, exist_ok=False)
    updated = dict(env)
    for key, path in expected.items():
        copied = destination / path.name
        shutil.copy2(path, copied)
        updated[key] = str(copied)
    for path in [target / 'release/gn_out/args.gn', target / 'native-toolchain-158.json']:
        shutil.copy2(path, destination / path.name)
    native_flags.native_flags(updated)
    for path in disposable:
        if path.exists():
            shutil.rmtree(path)
    return {key: updated[key] for key in ('RUSTY_V8_ARCHIVE', 'RUSTY_V8_SRC_BINDING_PATH',
            'RUSTY_V8_ARCHIVE_SHA256', 'RUSTY_V8_SRC_BINDING_SHA256')}


if __name__ == '__main__':
    for key, value in compact(os.environ).items():
        print(key + '=' + value)
