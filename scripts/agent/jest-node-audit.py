#!/usr/bin/env python3
"""Run identical probes in real Jest/Node, then assert turbo-test matches every row."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
FIXTURE=ROOT/'tests/data/jest-node-audit'


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--work',type=Path,required=True)
    parser.add_argument('--binary',type=Path,default=ROOT/'target/debug/turbo-test')
    args=parser.parse_args()
    args.work.mkdir(parents=True,exist_ok=True)
    for path in FIXTURE.iterdir():
        if path.is_file():shutil.copy2(path,args.work/path.name)
    data=args.work/'json';data.mkdir(exist_ok=True)
    for name,value in {'array':[{'name':'one'}],'object':{'name':'one'},'null':None,'string':'hello','number':42,'boolean':True,'bom':{'bom':True},'proto':{'__proto__':{'own':True}}}.items():
        text=json.dumps(value)
        (data/(name+'.json')).write_text(('\ufeff' if name=='bom' else '')+text)
        (data/(name+'.cjs')).write_text("module.exports = require('./"+name+".json');")
    (args.work/'jest.config.cjs').write_text("module.exports={testEnvironment:'node',transform:{},testMatch:['**/*.test.cjs']};")
    expected=args.work/'expected.json';observed=args.work/'observed.ndjson'
    expected.unlink(missing_ok=True);observed.unlink(missing_ok=True)
    env=os.environ.copy();env['TURBO_CHAI']=str(ROOT/'node_modules/chai/index.js');env['TURBO_CACHE_DIR']=str(args.work/'cache')
    reference_env=env.copy();reference_env.pop('TT_BRANCH_COVERAGE_DIR',None)
    jest=subprocess.run(['node','--experimental-vm-modules',str(ROOT/'node_modules/jest/bin/jest.js'),'--runInBand','--json','--outputFile',str(args.work/'jest.json')],cwd=args.work,env=reference_env,capture_output=True,text=True)
    (args.work/'jest.log').write_text(jest.stdout+jest.stderr)
    if jest.returncode:
        print(jest.stdout+jest.stderr);return jest.returncode
    observations=list(map(json.loads,observed.read_text().splitlines()))
    rows={row['name']:row['actual'] for row in observations}
    reference=json.loads((args.work/'jest.json').read_text())
    if len(rows)!=len(observations) or len(rows)!=reference['numPassedTests'] or reference['numPendingTests']:
        raise RuntimeError('Reference probe inventory has duplicates, missing rows, or skipped tests')
    expected.write_text(json.dumps(rows,indent=2)+'\n');observed.unlink()
    turbo=subprocess.run([str(args.binary.resolve()),'--compat','jest','--environment','node','--jobs','1','--reporter','json','--outputFile',str(args.work/'turbo.json')],cwd=args.work,env=env,capture_output=True,text=True)
    (args.work/'turbo.log').write_text(turbo.stdout+turbo.stderr)
    result=json.loads((args.work/'turbo.json').read_text())
    if result['numTotalTests']!=len(rows) or result['numPendingTests']:
        raise RuntimeError('Turbo probe inventory differs from the reference')
    print('Jest:',len(rows),'reference probes passed')
    print('Turbo:',result['numPassedTests'],'passed;',result['numFailedTests'],'failed')
    for suite in result['testResults']:
        for test in suite['assertionResults']:
            if test['status']!='passed':print(test['fullName']+': '+str(test.get('failureMessages',[])))
    return turbo.returncode


if __name__=='__main__':sys.exit(main())
