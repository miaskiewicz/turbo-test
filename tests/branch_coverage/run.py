#!/usr/bin/env python3
"""Measure changed Rust and JavaScript branch outcomes in an isolated source overlay."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
SUITES = ['affected_runs', 'runner_c_microtask_order', 'runner_c_expect_surface', 'runner_c_vitest_gaps', 'unhandled_rejections', 'jest_custom_resolve', 'cli_help_427', 'vitest_v5_parity', 'jest_node_audit', 'jest_virtual_lifecycle', 'compat_0810', 'jest_global_setup', 'vm_compat_084',
          'vm_script_compile_084', 'tcp_compat_084', 'http_compat_084', 'https_client_089']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--base', default='a8b4c2b2dee39220ba60016173a17f019a722634')
    parser.add_argument('--work', type=Path, default=Path.home()/'.local/share/turbo-test/branch-coverage')
    args = parser.parse_args()
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    source, profiles, javascript = [work / name for name in ['source', 'profiles', 'javascript']]
    for directory in [profiles, javascript]:
        if directory.exists():
            shutil.rmtree(directory)
        directory.mkdir()
    subprocess.run(['node', str(ROOT/'tests/branch_coverage/prepare.cjs'), str(source), args.base], check=True)
    env = os.environ.copy()
    env.update(TT_PARITY_SOURCE_COMMIT=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(), RUSTC_BOOTSTRAP='1', RUSTFLAGS='-C instrument-coverage -Z coverage-options=branch',
               LLVM_PROFILE_FILE=str(profiles/'%m-%p.profraw'),
               TT_BRANCH_COVERAGE_DIR=str(javascript), CARGO_TARGET_DIR=str(ROOT/'target/jest-branch'))
    command = ['cargo', 'test', '--locked', '--offline', '--manifest-path', str(source/'Cargo.toml'), '--lib']
    for suite in SUITES:
        command += ['--test', suite]
    command += ['--message-format=json']
    log = work/'tests.log'
    with log.open('w') as stream:
        subprocess.run(command, cwd=ROOT, env=env, stdout=stream, stderr=subprocess.STDOUT, check=True)
    objects = set()
    for line in log.read_text().splitlines():
        try:
            item = json.loads(line)
        except json.JSONDecodeError:
            continue
        if item.get('reason') == 'compiler-artifact' and item.get('executable') and 'custom-build' not in item['target']['kind']:
            objects.add(item['executable'])
    if not objects:
        raise RuntimeError('No instrumented objects found')
    sysroot = Path(subprocess.check_output(['rustc', '--print', 'sysroot'], text=True).strip())
    tools = next((sysroot/'lib/rustlib').glob('*/bin/llvm-profdata')).parent
    raw = sorted(profiles.glob('*.profraw'))
    if not raw:
        raise RuntimeError('No Rust profiles found')
    (work/'profiles.txt').write_text('\n'.join(map(str, raw)))
    merged = work/'rust.profdata'
    subprocess.run([str(tools/'llvm-profdata'), 'merge', '-sparse', '-f', str(work/'profiles.txt'), '-o', str(merged)], check=True)
    objects = sorted(objects)
    command = [str(tools/'llvm-cov'), 'export', objects[0], '-instr-profile='+str(merged), '-skip-functions']
    for obj in objects[1:]:
        command += ['-object', obj]
    scope = json.loads((source/'branch-scope.json').read_text())
    command += ['--'] + [str(source/name) for name in scope['files'] if name.endswith('.rs')]
    with (work/'rust.json').open('w') as stream:
        subprocess.run(command, stdout=stream, check=True)
    subprocess.run(['node', str(ROOT/'tests/branch_coverage/check.cjs'), str(source/'branch-scope.json'),
                    str(work/'rust.json'), str(javascript), str(work/'report.json')], check=True)


if __name__ == '__main__':
    main()
