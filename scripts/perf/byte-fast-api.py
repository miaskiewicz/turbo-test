#!/usr/bin/env python3
"""Fixed-source, one-worker A/B CPU receipt for the byte Fast API switch."""
import argparse
import hashlib
import json
import os
import platform
from pathlib import Path
import resource
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / 'tests/data/compat-0810/byte-bench.test.cjs'


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def run(binary, scratch, enabled):
    env = os.environ.copy()
    env.update(TURBO_FAST_BYTES=str(enabled), TURBO_CHAI=str(ROOT / 'node_modules/chai/index.js'),
               TURBO_CACHE_DIR=str(scratch / str(enabled)), TURBO_LEGACY_REPORTER='1')
    command = [str(binary), '--compat', 'jest', '--environment', 'node', '--jobs', '1',
               '--reporter', 'json', str(FIXTURE)]
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    started = time.monotonic()
    result = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, check=True)
    elapsed = time.monotonic() - started
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    report = json.loads(result.stdout)
    if report['numPassedTests'] != 3 or report['numFailedTests'] != 0:
        raise ValueError('benchmark inventory or assertions changed')
    return {'fast': enabled, 'wall_s': elapsed,
            'child_cpu_s': after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime,
            'load_average': os.getloadavg(), 'passed': report['numPassedTests']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=ROOT / 'target/release/turbo-test')
    parser.add_argument('--scratch', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve()
    args.scratch.mkdir(parents=True, exist_ok=True)
    source = hashlib.sha256()
    for path in sorted((ROOT / 'src').glob('*')):
        if path.is_file():
            source.update(path.name.encode()); source.update(path.read_bytes())
    processes = subprocess.run(['ps', '-axo', 'pid,pcpu,comm'], capture_output=True, text=True)
    background = []
    for line in processes.stdout.splitlines()[1:]:
        fields = line.split(None, 2)
        if len(fields) == 3:
            background.append({'cpu_percent': float(fields[1]), 'name': Path(fields[2]).name})
    background.sort(key=lambda item: item['cpu_percent'], reverse=True)
    evidence = {'host': platform.platform(), 'cpu_count': os.cpu_count(),
                'background_processes': background[:12],
                'background_processes_status': processes.returncode,
                'binary_sha256': digest(binary), 'fixture_sha256': digest(FIXTURE),
                'source_sha256': source.hexdigest(), 'workers': 1,
                'cache_policy': 'separate mode caches; one warmup each; no cache clearing',
                'v8_flags': os.environ.get('TURBO_V8_FLAGS'),
                'sdk_archive_sha256': os.environ.get('RUSTY_V8_ARCHIVE_SHA256'),
                'sdk_binding_sha256': os.environ.get('RUSTY_V8_SRC_BINDING_SHA256'),
                'warmups': [run(binary, args.scratch, mode) for mode in [0, 1]], 'runs': []}
    for mode in [0, 1, 1, 0, 0, 1, 1, 0]:
        item = run(binary, args.scratch, mode)
        evidence['runs'].append(item)
        print(json.dumps(item), flush=True)
    medians = {mode: statistics.median(item['child_cpu_s'] for item in evidence['runs'] if item['fast'] == mode)
               for mode in [0, 1]}
    evidence['median_child_cpu_s'] = medians
    evidence['cpu_reduction_percent'] = 100 * (1 - medians[1] / medians[0])
    args.output.write_text(json.dumps(evidence, indent=2) + '\n')
    print(json.dumps({'median_child_cpu_s': medians, 'cpu_reduction_percent': evidence['cpu_reduction_percent']}))


if __name__ == '__main__':
    main()
