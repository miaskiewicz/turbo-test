#!/usr/bin/env python3
"""Compare runner decisions, errors and traces, including intentional failing suites."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
HEADER="""import * as V from 'vitest';
import {test,describe,expect,vi,beforeAll,afterAll,beforeEach,afterEach,onTestFinished,onTestFailed} from 'vitest';
import fs from 'node:fs';
const log=[];
Object.defineProperty(log,'push',{value(...items){const size=Array.prototype.push.apply(this,items);fs.writeFileSync('trace.json',JSON.stringify(this));return size;}});
afterAll(()=>fs.writeFileSync('trace.json',JSON.stringify(log)));
"""
CASES=[
 ('default-clearMocks',"const fn=vi.fn();beforeAll(()=>fn('setup'));test('first',()=>{log.push(fn.mock.calls.length);fn('one');});test('second',()=>log.push(fn.mock.calls.length));",{},{}),
 ('explicit-clearMocks-false',"const fn=vi.fn();beforeAll(()=>fn('setup'));test('first',()=>{log.push(fn.mock.calls.length);fn('one');});test('second',()=>log.push(fn.mock.calls.length));",{'clearMocks':False},{}),
 ('unawaited-resolves',"test('unawaited',()=>{expect(Promise.resolve(1)).resolves.toBe(1);log.push('body');});",{},{}),
 ('unawaited-rejects',"test('unawaited',()=>{expect(Promise.reject(Error('x'))).rejects.toThrow('x');log.push('body');});",{},{}),
 ('awaited-resolves-control',"test('awaited',async()=>{await expect(Promise.resolve(1)).resolves.toBe(1);log.push('body');});",{},{}),
 ('soft-failure',"test('soft',()=>{expect.soft(1).toBe(2);log.push('continued');});",{},{}),
 ('assertions-count',"test('count',()=>{expect.assertions(2);expect(1).toBe(1);});",{},{}),
 ('hasAssertions',"test('count',()=>{expect.hasAssertions();});",{},{}),
 ('poll-late-callback',"test('late',async()=>{await expect.poll(()=>new Promise(r=>setTimeout(()=>r(42),40)),{timeout:10,interval:1}).toBe(42);log.push('late accepted');});",{},{}),
 ('nested-mock-rejected',"describe('nested',()=>{vi.mock('./value.js',()=>({n:9}));test('body',async()=>log.push((await import('./value.js')).n));});",{},{'value.js':'export const n=1;'}),
 ('nested-hoisted-rejected',"describe('nested',()=>{const value=vi.hoisted(()=>42);test('body',()=>log.push(value));});",{},{}),
 ('top-level-mock-control',"vi.mock('./value.js',()=>({n:9}));test('body',async()=>log.push((await import('./value.js')).n));",{},{'value.js':'export const n=1;'}),
 ('aroundEach-lifecycle',"V.aroundEach(async(run)=>{log.push('around-before');await run();log.push('around-after');});beforeEach(()=>log.push('before'));afterEach(()=>log.push('after'));test('body',()=>log.push('body'));",{},{}),
 ('aroundAll-lifecycle',"V.aroundAll(async(run)=>{log.push('around-all-before');await run();log.push('around-all-after');});beforeAll(()=>log.push('before'));test('body',()=>log.push('body'));",{},{}),
 ('hook-cleanup-order',"beforeEach(()=>{log.push('before1');return()=>log.push('cleanup1');});beforeEach(()=>{log.push('before2');return()=>log.push('cleanup2');});afterEach(()=>log.push('after1'));afterEach(()=>log.push('after2'));test('body',()=>{onTestFinished(()=>log.push('finished1'));onTestFinished(()=>log.push('finished2'));log.push('body');});",{},{}),
 ('failed-hooks-order',"afterEach(()=>log.push('after'));test('body',()=>{onTestFinished(()=>log.push('finished'));onTestFailed(()=>log.push('failed'));throw Error('expected failure');});",{},{}),
 ('dynamic-skip-finished',"afterEach(()=>log.push('after'));test('body',ctx=>{onTestFinished(()=>log.push('finished'));ctx.skip();log.push('unreachable');});",{},{}),
 ('skip-false',"test('body',ctx=>{ctx.skip(false);log.push('continued');});",{},{}),
 ('retry-state-and-hooks',"let n=0;beforeEach(()=>log.push('before'));afterEach(()=>log.push('after'));test('retry',{retry:1},()=>{log.push('attempt:'+ ++n);expect(n).toBe(2);});",{},{}),
 ('test-fails-control',"test.fails('expected',()=>{throw Error('expected');});test.fails('unexpected',()=>{});",{},{}),
 ('fixture-file-lifetime',"let n=0;const t=test.extend({value:[async({},use)=>{log.push('setup');await use(++n);log.push('cleanup');},{scope:'file'}]});t('one',({value})=>log.push(value));t('two',({value})=>log.push(value));",{},{}),
 ('fixture-auto',"const t=test.extend({auto:[async({},use)=>{log.push('setup');await use(42);log.push('cleanup');},{auto:true}]});t('body',()=>log.push('body'));",{},{}),
 ('fixture-worker-scope',"let n=0;const t=test.extend({value:[async({},use)=>{await use(++n);},{scope:'worker'}]});t('one',({value})=>log.push(value));t('two',({value})=>log.push(value));",{},{}),
 ('conditional-tests',"test.skipIf(true)('skip',()=>log.push('bad'));test.runIf(true)('run',()=>log.push('ok'));test.todo('todo');",{},{}),
 ('removed-sequential-api',"test('removed',()=>log.push([typeof test.sequential,typeof describe.sequential]));",{},{}),
 ('task-title-pretty-format',"test.each([{id:'alpha'},{id:'beta'}])('row $id',row=>log.push(row.id));test.for([{n:1}])('obj $n',({n})=>log.push(n));",{},{}),
 ('name-filter-new-separator',"describe('outer',()=>describe('inner',()=>test('body',()=>log.push('ran'))));",{},{}),
 ('name-filter-old-separator',"describe('outer',()=>describe('inner',()=>test('body',()=>log.push('ran'))));",{},{}),
 ('global-setup-nonfunction',"test('body',()=>log.push('body'));",{'globalSetup':'./setup.js'},{'setup.js':'export default 42;'}),
 ('global-setup-throw',"test('body',()=>log.push('body'));",{'globalSetup':'./setup.js'},{'setup.js':"export default ()=>{throw Error('setup sentinel');};"}),
 ('setup-file-order',"test('body',()=>log.push(globalThis.auditOrder));",{'setupFiles':['./setup-a.js','./setup-b.js'],'sequence':{'setupFiles':'list'}},{'setup-a.js':"globalThis.auditOrder=['a'];",'setup-b.js':"globalThis.auditOrder.push('b');"}),
 ('provide-inject',"test('body',()=>log.push(V.inject('answer')));",{'provide':{'answer':42}},{}),
 ('expect-requireAssertions-config',"test('body',()=>log.push('no assertions'));",{'expect':{'requireAssertions':True}},{}),
 ('inline-projects-inherit-root',"test('body',()=>log.push(Boolean(globalThis.auditParentSetup)));",{'setupFiles':['./setup.js'],'projects':[{'test':{'name':'one'}},{'test':{'name':'two'}}]},{'setup.js':'globalThis.auditParentSetup=true;'}),
 ('parent-config-lookup',"test('body',()=>log.push(Boolean(globalThis.auditParentSetup)));",{'setupFiles':['./setup.js'],'__cwd':'sub'},{'setup.js':'globalThis.auditParentSetup=true;'}),
 ('fixture-default-scope-control',"let n=0;const t=test.extend({value:async({},use)=>{log.push('setup');await use(++n);log.push('cleanup');}});t('one',({value})=>log.push(value));t('two',({value})=>log.push(value));",{},{}),
 ('restoreMocks-control',"const object={f:()=>1};beforeAll(()=>vi.spyOn(object,'f').mockReturnValue(2));test('body',()=>log.push(object.f()));",{'restoreMocks':True},{}),
 ('inline-projects-explicit-no-extend',"test('body',()=>log.push(Boolean(globalThis.auditParentSetup)));",{'setupFiles':['./setup.js'],'projects':[{'extends':False,'test':{'name':'isolated','environment':'node'}}]},{'setup.js':'globalThis.auditParentSetup=true;'}),

]


def snapshot(work,code):
    report=work/'result.json';trace=work/'trace.json'
    data={'exit':code,'trace':json.loads(trace.read_text()) if trace.exists() else None,'tests':[]}
    if report.exists():
        value=json.loads(report.read_text())
        for suite in value['testResults']:
            data['tests'] += [{'title':t['title'],'ancestors':t['ancestorTitles'],'status':t['status']} for t in suite['assertionResults']]
        data['suite_errors']=sum(not s['assertionResults'] and s['status']=='failed' for s in value['testResults'])
    else:data['no_report']=True
    return data


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--work',type=Path,required=True);p.add_argument('--binary',type=Path,default=ROOT/'target/debug/turbo-test');p.add_argument('--report',type=Path,required=True);p.add_argument('--profiles',nargs='+',default=['node','jsdom']);a=p.parse_args()
    env=os.environ.copy();env['TURBO_CHAI']=str(ROOT/'node_modules/chai/index.js');report={'vitest':json.load(open(ROOT/'node_modules/vitest/package.json'))['version'],'excluded_invalid_probes':[{'name':'context.try','reason':'No such public API in Vitest5.1.2; internal TestTryOptions is not a context API.'}],'cases':[]}
    for profile in a.profiles:
        for name,source,options,files in CASES:
            work=a.work/profile/name;work.mkdir(parents=True,exist_ok=True)
            if not (work/'node_modules').exists():(work/'node_modules').symlink_to(ROOT/'node_modules',target_is_directory=True)
            (work/'package.json').write_text('{"type":"module"}')
            options=options.copy();relative=options.pop('__cwd','.')
            launch=work/relative;launch.mkdir(parents=True,exist_ok=True)
            (launch/'audit.test.js').write_text(HEADER+source)
            config={'environment':profile,'maxWorkers':1,'fileParallelism':False,'testTimeout':1000,**options}
            (work/'vitest.config.mjs').write_text('export default {test:'+json.dumps(config)+'};')
            for path,text in files.items():(work/path).write_text(text)
            extra=[]
            if name=='name-filter-new-separator':extra=['-t','outer > inner > body']
            if name=='name-filter-old-separator':extra=['-t','outer inner body']
            results=[]
            for engine in ['vitest','turbo']:
                for path in ['result.json','trace.json']:(launch/path).unlink(missing_ok=True)
                command=['node',str(ROOT/'node_modules/vitest/vitest.mjs'),'run','--reporter=json','--outputFile=result.json',*extra] if engine=='vitest' else [str(a.binary.resolve()),'--compat','vitest','--environment',profile,'--jobs','1','--reporter','json','--outputFile','result.json',*extra]
                child=env.copy();child['TURBO_CACHE_DIR']=str(work/'cache')
                try:
                    run=subprocess.run(command,cwd=launch,env=child,capture_output=True,text=True,timeout=30)
                    (work/(engine+'.log')).write_text(run.stdout+run.stderr);value=snapshot(launch,run.returncode)
                except subprocess.TimeoutExpired as e:
                    value={'timeout':True};(work/(engine+'.log')).write_text(str(e))
                results.append(value)
                if (launch/'result.json').exists():(launch/'result.json').replace(work/(engine+'.json'))
            negative={'failed-hooks-order','unawaited-resolves','unawaited-rejects','soft-failure','assertions-count','hasAssertions','poll-late-callback','nested-mock-rejected','nested-hoisted-rejected','test-fails-control','global-setup-nonfunction','global-setup-throw','expect-requireAssertions-config'}
            if results[0].get('timeout') or results[0].get('exit')!=(1 if name in negative else 0):
                raise RuntimeError('Invalid reference behavior for '+name+': '+json.dumps(results[0]))
            row={'name':name,'profile':profile,'match':results[0]==results[1],'reference':results[0],'turbo':results[1]};report['cases'].append(row)
            print(profile+'/'+name+': '+('match' if row['match'] else 'GAP'),flush=True)
    report['summary']={'cases':len(report['cases']),'matching':sum(r['match'] for r in report['cases']),'different':sum(not r['match'] for r in report['cases'])}
    a.report.parent.mkdir(parents=True,exist_ok=True);a.report.write_text(json.dumps(report,indent=2)+'\n');print(report['summary']);return 1 if report['summary']['different'] else 0


if __name__=='__main__':sys.exit(main())
