#!/usr/bin/env python3
"""Keep the verified SDK discoverable even when a cached build-script path is stale."""
import hashlib
import os
from pathlib import Path

SEPARATOR = '\x1f'


def native_flags(env):
    paths = []
    for key, checksum in (('RUSTY_V8_ARCHIVE', 'RUSTY_V8_ARCHIVE_SHA256'),
                          ('RUSTY_V8_SRC_BINDING_PATH', 'RUSTY_V8_SRC_BINDING_SHA256')):
        path = Path(env[key]).resolve(strict=True)
        if any(ord(char) < 32 for char in str(path)):
            raise ValueError('control character in SDK path')
        if not path.is_file():
            raise ValueError('not a regular SDK file: ' + key)
        with path.open('rb') as stream:
            actual = hashlib.file_digest(stream, 'sha256').hexdigest()
        if actual != env[checksum].lower():
            raise ValueError('verified SDK checksum mismatch: ' + key)
        paths.append(path)
    if paths[0].name not in ('librusty_v8.a', 'rusty_v8.lib'):
        raise ValueError('unexpected native SDK library name')
    encoded = env.get('CARGO_ENCODED_RUSTFLAGS')
    if encoded is None:
        flags = env.get('RUSTFLAGS', '').split()
    else:
        flags = encoded.split(SEPARATOR) if encoded else []
    return [*flags, '-L', 'native=' + str(paths[0].parent)]


def environment_line(env):
    flags = native_flags(env)
    if any('\n' in flag or '\r' in flag for flag in flags):
        raise ValueError('multiline Rust flags cannot be exported')
    # Keep tarpaulin's normal RUSTFLAGS instrumentation path when encoding is not needed.
    encoded = 'CARGO_ENCODED_RUSTFLAGS' in env or any(any(c.isspace() for c in flag) for flag in flags)
    key, separator = ('CARGO_ENCODED_RUSTFLAGS', SEPARATOR) if encoded else ('RUSTFLAGS', ' ')
    return key + '=' + separator.join(flags)


if __name__ == '__main__':
    print(environment_line(os.environ))
