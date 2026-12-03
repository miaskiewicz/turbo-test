#!/usr/bin/env python3
"""Reuse only the reviewed Linux SDK bytes; never turn corruption into a cache miss."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib
import zipfile

MANIFEST = Path(__file__).with_name('v8-linux-sdk.json')
FILES = {'librusty_v8.a', 'src_binding.rs', 'args.gn', 'native-toolchain-158.json'}


def digest(path):
    with Path(path).open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def fingerprint(manifest):
    return hashlib.sha256(json.dumps(manifest, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def check_inputs(manifest, lock):
    if (manifest['schema'], manifest['target'], manifest['variant'], manifest['baseline']) != (
            1, 'x86_64-unknown-linux-gnu', 'default', 'ubuntu-22.04-glibc-2.35'):
        raise ValueError('unsupported SDK input graph')
    crates = [p for p in tomllib.loads(Path(lock).read_text())['package'] if p['name'] == 'turbo-dom-v8']
    if len(crates) != 1 or any(crates[0].get(k) != v for k, v in manifest['crate'].items()):
        raise ValueError('locked V8 crate differs from the reviewed SDK')
    if set(manifest['files']) != FILES:
        raise ValueError('SDK file inventory differs')


def verify(directory, manifest, marker=True):
    directory = Path(directory)
    if directory.is_symlink():
        raise ValueError('SDK directory must not be a symlink')
    if marker:
        recorded = json.loads((directory / 'sdk-inputs.json').read_text())
        if recorded['manifestSha256'] != fingerprint(manifest):
            raise ValueError('SDK cache belongs to different inputs')
    for name, entry in manifest['files'].items():
        path = directory / name
        if path.is_symlink() or not path.is_file() or path.stat().st_size != entry['size']:
            raise ValueError('invalid SDK file: ' + name)
        allowed = [entry['sha256']]
        if name == 'native-toolchain-158.json':
            allowed += entry.get('allowedSha256', [])
        if digest(path) not in allowed:
            if name != 'native-toolchain-158.json' or not receipt_matches(path, manifest):
                raise ValueError('SDK checksum mismatch: ' + name)


def receipt_matches(path, manifest):
    policy = manifest['receiptPolicy']
    receipt = json.loads(Path(path).read_text())
    key = policy['buildLocalDigestKey']
    recorded = receipt['toolSha256'][key]
    if len(recorded) != 64 or any(c not in '0123456789abcdef' for c in recorded):
        return False
    receipt['toolSha256'][key] = '<build-local-executable-digest>'
    return fingerprint(receipt) == policy['semanticSha256']


def seal(directory, manifest, origin):
    verify(directory, manifest, marker=False)
    (Path(directory) / 'sdk-inputs.json').write_text(json.dumps({
        'manifestSha256': fingerprint(manifest), 'origin': origin,
        'sourceIdentitySha256': manifest['sourceIdentitySha256']}) + '\n')


def gh(arguments, output=None):
    result = subprocess.run(['gh', *arguments], stdout=output or subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=180, check=False)
    if result.returncode:
        error = result.stderr.decode(errors='replace')
        if 'HTTP 404' in error or 'HTTP 410' in error:
            return None
        raise RuntimeError('SDK artifact request failed: ' + error)
    return result.stdout if output is None else b''


def bootstrap(directory, manifest):
    artifact = manifest['artifact']
    if artifact['repository'] != 'miaskiewicz/turbo-test':
        raise ValueError('unexpected SDK artifact repository')
    endpoint = f"repos/{artifact['repository']}/actions/artifacts/{artifact['id']}"
    encoded = gh(['api', endpoint])
    if encoded is None:
        return False
    metadata = json.loads(encoded)
    if metadata.get('expired'):
        return False
    expected = (artifact['id'], artifact['name'], artifact['runId'], artifact['headSha'])
    actual = (metadata['id'], metadata['name'], metadata['workflow_run']['id'], metadata['workflow_run']['head_sha'])
    if actual != expected:
        raise ValueError('SDK artifact provenance differs')
    with tempfile.TemporaryDirectory(prefix='sdk-download-', dir=Path(directory).parent) as temp:
        archive = Path(temp) / 'sdk.zip'
        help_text = subprocess.check_output(['gh', 'api', '--help'], text=True)
        flags = ['--allow-escape-sequences'] if '--allow-escape-sequences' in help_text else []
        with archive.open('wb') as stream:
            if gh(['api', *flags, endpoint + '/zip'], output=stream) is None:
                return False
        if digest(archive) != artifact['sha256']:
            raise ValueError('SDK artifact ZIP checksum mismatch')
        staging = Path(temp) / 'verified'
        staging.mkdir()
        with zipfile.ZipFile(archive) as bundle:
            names = bundle.namelist()
            for name, entry in manifest['files'].items():
                if names.count(entry['path']) != 1:
                    raise ValueError('SDK artifact member inventory differs: ' + name)
                if bundle.getinfo(entry['path']).file_size != entry['size']:
                    raise ValueError('SDK artifact member size differs: ' + name)
                with bundle.open(entry['path']) as source, (staging / name).open('wb') as target:
                    shutil.copyfileobj(source, target)
        seal(staging, manifest, 'reviewed-ci-artifact')
        staging.rename(directory)
    return True


def restore(directory, manifest):
    directory = Path(directory)
    if directory.exists() or directory.is_symlink():
        verify(directory, manifest)
        return True
    directory.parent.mkdir(parents=True, exist_ok=True)
    return bootstrap(directory, manifest)


def environment(directory, manifest):
    verify(directory, manifest)
    directory = Path(directory).resolve(strict=True)
    if any(ord(c) < 32 for c in str(directory)):
        raise ValueError('invalid SDK output path')
    return '\n'.join([
        'RUSTY_V8_ARCHIVE=' + str(directory / 'librusty_v8.a'),
        'RUSTY_V8_SRC_BINDING_PATH=' + str(directory / 'src_binding.rs'),
        'RUSTY_V8_ARCHIVE_SHA256=' + manifest['files']['librusty_v8.a']['sha256'],
        'RUSTY_V8_SRC_BINDING_SHA256=' + manifest['files']['src_binding.rs']['sha256']]) + '\n'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('mode', choices=['restore', 'seal'])
    parser.add_argument('--directory', type=Path, required=True)
    parser.add_argument('--manifest', type=Path, default=MANIFEST)
    parser.add_argument('--lock', type=Path, default=Path('Cargo.lock'))
    parser.add_argument('--env-file', type=Path, required=True)
    parser.add_argument('--result-file', type=Path, required=True)
    args = parser.parse_args()
    manifest = json.loads(args.manifest.read_text())
    check_inputs(manifest, args.lock)
    if args.mode == 'seal':
        seal(args.directory, manifest, 'verified-source-build')
        ready = True
    else:
        ready = restore(args.directory, manifest)
    args.result_file.write_text('true\n' if ready else 'false\n')
    if ready:
        args.env_file.write_text(environment(args.directory, manifest))
        print('Verified Linux SDK ready; source build not needed.' if args.mode == 'restore' else 'Fresh source SDK matches reviewed bytes.')
    else:
        print('Reviewed SDK unavailable; source build required.')


if __name__ == '__main__':
    main()
