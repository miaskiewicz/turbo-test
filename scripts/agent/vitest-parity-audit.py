#!/usr/bin/env python3
"""Compare executable probes against real Vitest; retain every mismatch and error."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

ROOT=Path(__file__).resolve().parents[2]
FIXTURE=ROOT/'tests/data/vitest-512-audit'


def run(command,work,env,log):
    start=time.monotonic()
    result=subprocess.run(command,cwd=work,env=env,capture_output=True,text=True,timeout=120)
    log.write_text(result.stdout+result.stderr)
    return result.returncode,time.monotonic()-start


def rows(path):
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--work',type=Path,required=True)
    parser.add_argument('--binary',type=Path,default=ROOT/'target/debug/turbo-test')
    parser.add_argument('--profiles',nargs='+',default=['node','jsdom'])
    parser.add_argument('--report',type=Path,required=True)
    parser.add_argument('--benchmark',action='store_true')
    args=parser.parse_args()
    env=os.environ.copy();env['NO_COLOR']='1';env.pop('FORCE_COLOR',None);env.pop('FORCE_TTY',None);env['TURBO_CHAI']=str(ROOT/'node_modules/chai/index.js')
    report={'comparison_environment':{'NO_COLOR':'1','FORCE_COLOR':None,'FORCE_TTY':None},'vitest':json.loads((ROOT/'node_modules/vitest/package.json').read_text())['version'],
            'node':subprocess.check_output(['node','--version'],text=True).strip(),
            'turbo_commit':env.get('TT_PARITY_SOURCE_COMMIT') or subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
            'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'excluded_invalid_probes':[{'name':'isWhenChain export','reason':'Internal helper, not a Vitest 5.1.2 public export; executable reference rejected the invented API.'}],'profiles':{}}
    for profile in args.profiles:
        work=args.work/profile;work.mkdir(parents=True,exist_ok=True)
        modules=work/'node_modules'
        if not modules.exists():modules.symlink_to(ROOT/'node_modules',target_is_directory=True)
        for path in FIXTURE.iterdir():
            if path.is_file():shutil.copy2(path,work/path.name)
        if args.benchmark:shutil.copy2(FIXTURE/'benchmark.fixture.js',work/'audit.bench.js')
        (work/'package.json').write_text('{"type":"module"}')
        (work/'vitest.config.mjs').write_text("export default {test:{environment:"+json.dumps(profile)+",globals:false,maxWorkers:1,fileParallelism:false,isolate:true,testTimeout:2000}};")
        for name in ['expected.json','observed.ndjson','errors.ndjson','vitest.json','turbo.json']:(work/name).unlink(missing_ok=True)
        code,wall=run(['node',str(ROOT/'node_modules/vitest/vitest.mjs'),*(['bench','--run'] if args.benchmark else ['run']),'--reporter=json','--outputFile=vitest.json'],work,env,work/'vitest.log')
        reference=rows(work/'observed.ndjson');reference_errors=rows(work/'errors.ndjson')
        if code:
            print('Invalid reference:',profile);print((work/'vitest.log').read_text()[-16000:])
            if (work/'vitest.json').exists():
                invalid=json.loads((work/'vitest.json').read_text())
                for suite in invalid['testResults']:
                    for test in suite['assertionResults']:
                        if test['status']=='failed':print(test['fullName'],test.get('failureMessages'))
            return 2
        result=json.loads((work/'vitest.json').read_text())
        expected={row['name']:row['actual'] for row in reference}
        if len(expected)!=len(reference) or len(reference)!=result['numPassedTests'] or result['numPendingTests'] or reference_errors:
            raise RuntimeError('Reference inventory incomplete, duplicated or skipped')
        (work/'expected.json').write_text(json.dumps(expected,indent=2)+'\n')
        (work/'observed.ndjson').unlink();(work/'errors.ndjson').unlink(missing_ok=True)
        child=env.copy();child['TURBO_CACHE_DIR']=str(work/'cache')
        if profile=='jsdom':
            for variable,package in [('TURBO_MIME','mime')]:
                child[variable]=subprocess.check_output(['node','-p','require.resolve('+json.dumps(package)+')'],cwd=ROOT,text=True).strip()
        turbo_code,turbo_wall=run([str(args.binary.resolve()),*(['bench'] if args.benchmark else []),'--compat','vitest','--environment',profile,'--jobs','1','--reporter','json','--outputFile','turbo.json'],work,child,work/'turbo.log')
        actual={row['name']:row['actual'] for row in rows(work/'observed.ndjson')};errors={row['name']:row['error'] for row in rows(work/'errors.ndjson')}
        mismatches=[]
        for name,value in expected.items():
            if name in errors or name not in actual or value!=actual[name]:mismatches.append({'name':name,'reference':value,'turbo':actual.get(name),'error':errors.get(name),'missing':name not in actual})
        native=json.loads((work/'turbo.json').read_text())
        data={'reference_probes':len(expected),'reference_wall_seconds':wall,'turbo_wall_seconds':turbo_wall,'turbo_passed':native['numPassedTests'],'turbo_failed':native['numFailedTests'],'turbo_exit':turbo_code,'matching':len(expected)-len(mismatches),'mismatches':mismatches,'reference':expected}
        if native['numTotalTests']!=len(expected):data['inventory_error']={'expected':len(expected),'reported':native['numTotalTests'],'suite_messages':[s.get('message') for s in native['testResults'] if s.get('message')]}
        report['profiles'][profile]=data
        print(profile+': '+str(len(expected))+' reference probes; '+str(data['matching'])+' match; '+str(len(mismatches))+' gaps')
        for mismatch in mismatches:print('  '+mismatch['name']+': '+json.dumps(mismatch,ensure_ascii=False)[:1400])
    args.report.parent.mkdir(parents=True,exist_ok=True);args.report.write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
    return 1 if any(p['mismatches'] or p.get('inventory_error') for p in report['profiles'].values()) else 0


if __name__=='__main__':sys.exit(main())
