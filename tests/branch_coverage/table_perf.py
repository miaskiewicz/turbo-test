#!/usr/bin/env python3
"""Alternate warmed table workloads between two binaries; retain every measured run."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import resource
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline', type=Path, required=True)
    parser.add_argument('--fixed', type=Path, required=True)
    parser.add_argument('--work', type=Path, default=Path('/private/tmp/turbo-test-jest-table-perf'))
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    (args.work/'jest.config.cjs').write_text("module.exports={testEnvironment:'node',transform:{}};")
    fixture = """const {Console}=require('node:console');const {Writable}=require('node:stream');
test('table repeated small rows',()=>{let bytes=0;const out=new Writable({write(c,e,cb){bytes+=c.length;cb();}});const c=new Console(out);const rows=Array.from({length:1000},(_,i)=>({n:i,text:'row'}));for(let i=0;i<100;i++)c.table(rows);expect(bytes).toBeGreaterThan(1000000);});
"""
    (args.work/'table.test.cjs').write_text(fixture)
    binaries = {'baseline':args.baseline.resolve(), 'fixed':args.fixed.resolve()}

    def run(label):
        env = os.environ.copy()
        env['TURBO_CHAI'] = str(ROOT/'node_modules/chai/index.js')
        env['TURBO_CACHE_DIR'] = str(args.work/('cache-'+label))
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.perf_counter()
        result = subprocess.run([str(binaries[label]), '--compat', 'jest', '--environment', 'node',
                                 '--jobs', '1', '--reporter', 'json'], cwd=args.work, env=env,
                                capture_output=True, text=True, check=True)
        wall = time.perf_counter()-start
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        report = json.loads(result.stdout)
        if report['numPassedTests'] != 1 or report['numFailedTests'] or report['numPendingTests']:
            raise RuntimeError('Workload did not pass exactly one test')
        return {'binary':label, 'wall_seconds':wall,
                'child_cpu_seconds':after.ru_utime+after.ru_stime-before.ru_utime-before.ru_stime}

    warmups = [run(label) for _ in range(2) for label in binaries]
    runs = [run(label) for index in range(4)
            for label in (['baseline','fixed'] if index % 2 == 0 else ['fixed','baseline'])]
    medians = {label:{key:statistics.median(row[key] for row in runs if row['binary']==label)
                      for key in ['wall_seconds','child_cpu_seconds']} for label in binaries}
    receipt = {'platform':platform.platform(), 'cpu_count':os.cpu_count(), 'load_average':os.getloadavg(),
               'fixture_sha256':hashlib.sha256(fixture.encode()).hexdigest(),
               'binary_sha256':{label:hashlib.sha256(path.read_bytes()).hexdigest() for label,path in binaries.items()},
               'cache_policy':'Separate caches; two warmups per binary; eight alternating measured runs; no discarded run.',
               'workload':'100 Console.table calls, 1000 object rows each; output size asserted.',
               'warmups':warmups,'runs':runs,'medians':medians,
               'child_cpu_change_percent':100*(medians['fixed']['child_cpu_seconds']/medians['baseline']['child_cpu_seconds']-1)}
    args.output.write_text(json.dumps(receipt,indent=2)+'\n')
    print(json.dumps({'medians':medians,'child_cpu_change_percent':receipt['child_cpu_change_percent']},indent=2))


if __name__ == '__main__':
    main()
