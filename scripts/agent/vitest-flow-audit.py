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
 ('local-file-snapshot-hints', 'test(\'body\',async({expect:own})=>{await own(\'one\').toMatchFileSnapshot(\'one.txt\',\'file hint\');await own(\'two\').toMatchFileSnapshot(\'two.txt\');own(\'one\').toMatchInlineSnapshot(\'"one"\',\'inline hint\');log.push(\'snapshots passed\');});', {}, {'one.txt': 'one', 'two.txt': 'two'}),
 ('standalone-local-poll', "test('body',async()=>{const own=V.createExpect();await own.poll(()=>1).toBe(1);log.push(own.getState().assertionCalls);});", {}, {}),
 ('module-local-expect', "const own=V.createExpect();own(1).toBe(1);log.push(own.getState().assertionCalls);test('body',()=>log.push('body'));", {}, {}),
 ('concurrent-local-snapshots', "test.concurrent('one',async({expect:own})=>{await new Promise(r=>setTimeout(r,20));own({name:'one'}).toMatchSnapshot();log.push('one');});test.concurrent('two',async({expect:own})=>{await new Promise(r=>setTimeout(r,5));own({name:'two'}).toMatchSnapshot();log.push('two');});", {}, {}),
 ('context-local-state-marker', "test('body',context=>{log.push(context._local);const own=context.expect;log.push(context._local);own.assertions(1);own(1).toBe(1);log.push([own.getState().assertionCalls,expect.getState().assertionCalls]);});", {}, {}),
 ('local-assertion-state-retry-reset', "let tries=0;test('body',{retry:1},({expect:own})=>{own.assertions(1);own(1).toBe(1);log.push(own.getState().assertionCalls);if(tries++===0)throw Error('retry');});", {}, {}),
 ('local-hasAssertions-failure', "test('body',({expect:own})=>{own.hasAssertions();log.push('body');});", {}, {}),
 ('local-assertions-failure', "test('body',({expect:own})=>{own.assertions(2);own(1).toBe(1);log.push('body');});", {}, {}),
 ('local-required-assertions-config', "test('body',({expect:own})=>{log.push(typeof own);});", {'expect': {'requireAssertions': True}}, {}),
 ('concurrent-local-assertion-counts', "test.concurrent('one',async({expect:own})=>{own.assertions(1);await new Promise(r=>setTimeout(r,20));own(1).toBe(1);log.push('one');});test.concurrent('two',async({expect:own})=>{own.assertions(1);await new Promise(r=>setTimeout(r,5));own(2).toBe(2);log.push('two');});", {}, {}),
 ('concurrent-local-unawaited-assertion', "test.concurrent('one',async({expect:own})=>{await new Promise(r=>setTimeout(r,20));own(Promise.resolve(1)).resolves.toBe(1);log.push('one');});test.concurrent('two',async()=>{await new Promise(r=>setTimeout(r,5));log.push('two');});", {}, {}),
 ('concurrent-local-custom-context', "expect.extend({toBeOwner(value,name){return {pass:this.currentTestName===name,message:()=>this.currentTestName+' != '+name};}});test.concurrent('one',async({expect:own})=>{await new Promise(r=>setTimeout(r,20));own(1).toBeOwner('one');log.push('one');});test.concurrent('two',async({expect:own})=>{await new Promise(r=>setTimeout(r,5));own(2).toBeOwner('two');log.push('two');});", {}, {}),
 ('concurrent-local-poll', "test.concurrent('one',async({expect:own})=>{own.assertions(1);await new Promise(r=>setTimeout(r,20));await own.poll(()=>1).toBe(1);log.push('one');});test.concurrent('two',async({expect:own})=>{own.assertions(1);await new Promise(r=>setTimeout(r,5));own(2).toBe(2);log.push('two');});", {}, {}),
 ('concurrent-local-soft-assertion', "test.concurrent('one',async({expect:own})=>{await new Promise(r=>setTimeout(r,20));own.soft(1).toBe(2);log.push('one after soft');});test.concurrent('two',async({expect:own})=>{await new Promise(r=>setTimeout(r,5));own(2).toBe(2);log.push('two');});", {}, {}),
 ('createExpect-bound-task-after-await', "test.concurrent('one',async({task})=>{await new Promise(r=>setTimeout(r,20));const own=V.createExpect(task);log.push(own.getState().currentTestName);await own(Promise.resolve(1)).resolves.toBe(1);});test.concurrent('two',async()=>{await new Promise(r=>setTimeout(r,5));log.push('two');});", {}, {}),
 ('fixture-null-extend-errors', "const results=[];for(const value of [undefined,null]){try{test.extend(value);results.push('accepted');}catch(error){results.push(error.name);}}test('body',()=>log.push(results));", {}, {}),
 ('fixture-null-scoped-errors', "const results=[];for(const value of [undefined,null]){try{test.scoped(value);results.push('accepted');}catch(error){results.push(error.name);}}test('body',()=>log.push(results));", {}, {}),
 ('suite-hook-awaited-assertions', "beforeAll(async()=>{await expect(Promise.resolve(42)).resolves.toBe(42);await expect(Promise.reject(Error('expected'))).rejects.toThrow('expected');log.push('setup');});test('body',()=>log.push('body'));", {}, {}),
 ('top-level-awaited-assertions', "await expect(Promise.resolve(42)).resolves.toBe(42);await expect(Promise.reject(Error('expected'))).rejects.toThrow('expected');test('body',()=>log.push('body'));", {}, {}),
 ('fixture-nested-inherited-scope-rejected', "const base=test.extend({value:[1,{scope:'file'}]});describe('nested',()=>{const child=base.extend({value:2});child('body',({value})=>log.push(value));});", {}, {}),
 ('fixture-override-error-details', "let detail;try{const base=test.extend({value:[1,{scope:'file',auto:false}]});base.extend({value:[2,{scope:'test',auto:true}]});}catch(error){detail=[error.name,error.message,error.errors?.map(inner=>[inner.name,inner.message])];}test('body',()=>log.push(detail));", {}, {}),
 ('fixture-override-single-error-details', "let detail;try{const base=test.extend({value:[1,{scope:'file'}]});base.extend({value:[2,{scope:'test'}]});}catch(error){detail=[error.name,error.message,error.constructor.name];}test('body',()=>log.push(detail));", {}, {}),
 ('fixture-override-auto-rejected', "const base=test.extend({value:[1,{scope:'worker',auto:true}]});const child=base.extend({value:[2,{scope:'worker',auto:false}]});child('body',({value})=>log.push(value));", {}, {}),
 ('fixture-override-options-retained', "const base=test.extend({value:[1,{scope:'file',auto:false}]});const child=base.extend({value:[2,{scope:'file',auto:false}]});child('body',({value})=>log.push(value));", {}, {}),
 ('fixture-inherited-auto', "const base=test.extend({value:[1,{scope:'file',auto:true}]});const child=base.extend({value:async({},use)=>{log.push('open');await use(2);log.push('close');}});child('one',()=>log.push('one'));child('two',()=>log.push('two'));", {}, {}),
 ('fixture-inherited-injection', "const base=test.extend({value:[1,{injected:true}]});const child=base.extend({value:2});child('body',({value})=>log.push(value));", {'provide': {'value': 42}}, {}),
 ('fixture-inherited-file-scope', "const base=test.extend({value:[async({},use)=>{await use(1);},{scope:'file'}]});const child=base.extend({value:async({},use)=>{log.push('open');await use(2);log.push('close');}});child('one',({value})=>log.push(['one',value]));child('two',({value})=>log.push(['two',value]));", {}, {}),
 ('fixture-override-scope-rejected', "const base=test.extend({value:[1,{scope:'worker'}]});const child=base.extend({value:[2,{scope:'test'}]});child('body',({value})=>log.push(value));", {}, {}),
 ('fixture-nested-file-scope-rejected', "describe('nested',()=>{const child=test.extend({value:[2,{scope:'file'}]});child('body',({value})=>log.push(value));});", {}, {}),
 ('poll-timeout-after-retry', "test('body',async()=>{let n=0;try{await expect.poll(()=>++n===1?1:new Promise(()=>{}),{timeout:20,interval:1}).toBe(99);}catch(error){log.push([error.name,error.message,error.cause?.message]);}log.push('body passed');});", {}, {}),
 ('dynamic-mock-and-unmock', "test('body',async()=>{log.push((await import('./dep.js')).n);vi.doMock('./dep.js',()=>({n:2}));log.push((await import('./dep.js')).n);vi.doUnmock('./dep.js');log.push((await import('./dep.js')).n);});", {}, {'dep.js':'export const n=1;'}),
 ('project-file-identity', "test('body',({task})=>log.push([task.file.id,task.file.projectName,task.id]));", {'name':'identity-project'}, {}),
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
 ('global-setup-provide-cleanup',"test('body',()=>log.push(V.inject('answer')));",{'globalSetup':'./setup.js'},{'setup.js':"import fs from 'node:fs';export default project=>{project.provide('answer',42);return ()=>{const log=JSON.parse(fs.readFileSync('trace.json','utf8'));log.push('cleanup');fs.writeFileSync('trace.json',JSON.stringify(log));};};"}),
 ('global-setup-named',"test('body',()=>log.push(V.inject('named')));",{'globalSetup':'./setup.js'},{'setup.js':"export function setup(project){project.provide('named','ok');} export function teardown(){}"}),
 ('global-setup-missing',"test('body',()=>log.push('bad'));",{'globalSetup':'./missing.js'},{}),
 ('global-teardown-failure',"test('body',()=>log.push('body'));",{'globalSetup':'./setup.js'},{'setup.js':"export default ()=>()=>{throw Error('cleanup sentinel');};"}),
 ('setup-file-order',"test('body',()=>log.push(globalThis.auditOrder));",{'setupFiles':['./setup-a.js','./setup-b.js'],'sequence':{'setupFiles':'list'}},{'setup-a.js':"globalThis.auditOrder=['a'];",'setup-b.js':"globalThis.auditOrder.push('b');"}),
 ('provide-inject',"test('body',()=>log.push(V.inject('answer')));",{'provide':{'answer':42}},{}),
 ('expect-requireAssertions-config',"test('body',()=>log.push('no assertions'));",{'expect':{'requireAssertions':True}},{}),
 ('inline-projects-inherit-root',"test('body',()=>log.push(Boolean(globalThis.auditParentSetup)));",{'setupFiles':['./setup.js'],'projects':[{'test':{'name':'one'}},{'test':{'name':'two'}}]},{'setup.js':'globalThis.auditParentSetup=true;'}),
 ('parent-config-lookup',"test('body',()=>log.push(Boolean(globalThis.auditParentSetup)));",{'setupFiles':['./setup.js'],'__cwd':'sub'},{'setup.js':'globalThis.auditParentSetup=true;'}),
 ('fixture-default-scope-control',"let n=0;const t=test.extend({value:async({},use)=>{log.push('setup');await use(++n);log.push('cleanup');}});t('one',({value})=>log.push(value));t('two',({value})=>log.push(value));",{},{}),
 ('restoreMocks-control',"const object={f:()=>1};beforeAll(()=>vi.spyOn(object,'f').mockReturnValue(2));test('body',()=>log.push(object.f()));",{'restoreMocks':True},{}),
 ('inline-projects-explicit-no-extend',"test('body',()=>log.push(Boolean(globalThis.auditParentSetup)));",{'setupFiles':['./setup.js'],'projects':[{'extends':False,'test':{'name':'isolated','environment':'node'}}]},{'setup.js':'globalThis.auditParentSetup=true;'}),

 ('fixture-lazy-unused', "const t=test.extend({unused:async({},use)=>{log.push('bad');await use(1);}});t('body',()=>log.push('body'));", {}, {}),
 ('fixture-dependent-cleanup', "const t=test.extend({first:async({},use)=>{log.push('first+');await use(1);log.push('first-');},second:async({first},use)=>{log.push('second+');await use(first+1);log.push('second-');}});t('body',({second})=>log.push(second));", {}, {}),
 ('fixture-alias-default', "const t=test.extend({value:42});t('body',({value:alias=9})=>log.push(alias));", {}, {}),
 ('fixture-nested-destructure', "const t=test.extend({object:{value:42},second:7});t('body',({object:{value},second})=>log.push([value,second]));", {}, {}),
 ('fixture-file-nested-lifetime', "let n=0;const t=test.extend({value:[async({},use)=>{log.push('setup');await use(++n);log.push('cleanup');},{scope:'file'}]});describe('a',()=>t('one',({value})=>log.push(value)));describe('b',()=>t('two',({value})=>log.push(value)));", {}, {}),
 ('fixture-scoped-override', "const t=test.extend({value:1});t('one',({value})=>log.push(value));describe('inner',()=>{t.override({value:2});t('two',({value})=>log.push(value));});t('three',({value})=>log.push(value));", {}, {}),
 ('fixture-setup-failure', "const t=test.extend({value:async()=>{log.push('setup');throw Error('fixture setup');}});t('body',({value})=>log.push('bad'));", {}, {}),
 ('fixture-teardown-primitive', "const t=test.extend({value:async({},use)=>{await use(42);throw 'teardown sentinel';}});t('body',({value})=>log.push(value));", {}, {}),
 ('fixture-teardown-failure', "const t=test.extend({value:async({},use)=>{await use(1);log.push('cleanup');throw Error('fixture teardown');}});t('body',({value})=>log.push(value));", {}, {}),
 ('fixture-scope-conflict', "const t=test.extend({first:1,second:[async({first},use)=>{await use(first);},{scope:'file'}]});t('body',({second})=>log.push('bad'));", {}, {}),
 ('fixture-cycle', "const t=test.extend({first:async({second},use)=>{await use(second);},second:async({first},use)=>{await use(first);}});t('body',({first})=>log.push('bad'));", {}, {}),
 ('fixture-array-with-timeout-property', "const t=test.extend({value:[async({},use)=>{await new Promise(()=>{});await use(1);},{timeout:10}]});t('body',({value})=>log.push('bad'));", {'testTimeout': 100}, {}),
 ('aroundEach-no-run', "V.aroundEach(async()=>log.push('around'));test('body',()=>log.push('bad'));", {}, {}),
 ('aroundEach-double-run', "V.aroundEach(async run=>{await run();await run();});test('body',()=>log.push('body'));", {}, {}),
 ('aroundEach-throws-after', "V.aroundEach(async run=>{await run();log.push('after');throw Error('around');});test('body',()=>log.push('body'));", {}, {}),
 ('aroundEach-nested', "V.aroundEach(async run=>{log.push('outer+');await run();log.push('outer-');});describe('child',()=>{V.aroundEach(async run=>{log.push('inner+');await run();log.push('inner-');});test('body',()=>log.push('body'));});", {}, {}),
 ('aroundAll-no-run', "V.aroundAll(async()=>log.push('around'));test('body',()=>log.push('bad'));", {}, {}),
 ('local-expect-required-count', "test('body',ctx=>{const local=V.createExpect(ctx.task);local.assertions(2);local(1).toBe(1);log.push('body');});", {}, {}),
 ('soft-custom-async', "expect.extend({async toFailAudit(){return {pass:false,message:()=> 'soft sentinel'};}});test('body',async()=>{await expect.soft(1).toFailAudit();log.push('continued');});", {}, {}),
 ('soft-chai-style', "test('body',()=>{expect.soft(1).to.equal(2);log.push('continued');});", {}, {}),
 ('global-setup-rich-provide', "test('body',()=>{const x=V.inject('rich');log.push([x.big.toString(),x.map.get('x'),x.self===x,x.date.toISOString()]);});", {'globalSetup': './setup.js'}, {'setup.js': "export default project=>{const x={big:42n,map:new Map([['x',7]]),date:new Date(0)};x.self=x;project.provide('rich',x);};"}),
 ('inline-projects-distinct-provide', "test('body',()=>log.push(V.inject('name')));", {'projects': [{'test': {'name': 'one', 'provide': {'name': 'one'}}}, {'test': {'name': 'two', 'provide': {'name': 'two'}}}]}, {}),

 ('forced-config-missing',"test('body',()=>log.push('bad'));",{'__config':'missing.mjs'},{}),

 ('inline-projects-task-name',"test('body',ctx=>log.push(ctx.task.file.projectName));",{'projects':[{'test':{'name':'one'}},{'test':{'name':'two'}}]},{}),

 ('base-fixture-scoped-empty',"test.scoped({});test('body',()=>log.push('body'));",{},{}),
 ('base-fixture-scoped-new',"test.scoped({answer:42});test('body',({answer})=>log.push(answer));",{},{}),

 ('benchmark-provider-missing-default', "test('body',async({bench})=>{try{await bench('work',()=>1).run();log.push('bad');}catch(error){log.push([error.name,error.message]);}});", {'__benchmark': True, 'benchmark': {'provider': './provider.js'}}, {'provider.js': 'export const value=1;'}),
 ('benchmark-provider-load-error', "test('body',async({bench})=>{try{await bench('work',()=>1).run();log.push('bad');}catch(error){log.push([error.name,error.message]);}});", {'__benchmark': True, 'benchmark': {'provider': './provider.js'}}, {'provider.js': "throw Error('load sentinel');"}),
 ('benchmark-provider-empty-result', "test('body',async({bench})=>{try{await bench('work',()=>1).run();log.push('bad');}catch(error){log.push([error.name,error.message]);}});", {'__benchmark': True, 'benchmark': {'provider': './provider.js'}}, {'provider.js': 'export default {run(){return [];}};'}),
 ('benchmark-provider-wrong-name', "test('body',async({bench})=>{try{await bench('work',()=>1).run();log.push('bad');}catch(error){log.push([error.name,error.message]);}});", {'__benchmark': True, 'benchmark': {'provider': './provider.js'}}, {'provider.js': "export default {run(){return [{name:'other',state:'completed',latency:{mean:1},throughput:{mean:1},period:1,totalTime:1}];}};"}),
 ('benchmark-custom-provider', "test('body',async({bench})=>{const result=await bench('work',()=>1).run({time:1,iterations:2,warmup:false});log.push([result.name,result.state,result.latency.mean]);});", {'__benchmark': True, 'benchmark': {'provider': './provider.js'}}, {'provider.js': "export default {async run({registrations}){return [{name:registrations[0].name,state:'completed',latency:{mean:42},throughput:{mean:1},period:42,totalTime:42}];}};"}),
 ('benchmark-provider-absolute', "test('body',async({bench})=>{const result=await bench('work',()=>1).run({time:1,iterations:2,warmup:false});log.push([result.name,result.state,result.latency.mean]);});", {'__benchmark': True, 'root': '.', 'benchmark': {'provider': './provider.js'}}, {'provider.js': "export default {async run({registrations}){return [{name:registrations[0].name,state:'completed',latency:{mean:42},throughput:{mean:1},period:42,totalTime:42}];}};"}),

 ('fixture-worker-cross-file-lifetime', "import {t} from './fixture.js';t('one',({worker})=>log.push(worker));", {'isolate': False}, {'fixture.js': "import {test,afterEach} from 'vitest';import fs from 'node:fs';export function count(key){const file='counts.json',counts=fs.existsSync(file)?JSON.parse(fs.readFileSync(file,'utf8')):{};counts[key]=(counts[key]||0)+1;fs.writeFileSync(file,JSON.stringify(counts));}export const t=test.extend({worker:[async({},use)=>{count('setup');await use(42);count('cleanup');},{scope:'worker'}]});afterEach(()=>count('body'));", 'second.test.js': "import {t} from './fixture.js';t('two',({worker})=>{if(worker!==42)throw Error('wrong fixture');});"}),


 ('fixture-injected-existing', "const t=test.extend({value:[1,{injected:true}]});t('body',({value})=>log.push(value));", {'provide': {'value': 42}}, {}),
 ('fixture-injected-fallback', "const t=test.extend({value:[1,{injected:true}]});t('body',({value})=>log.push(value));", {}, {}),
 ('fixture-invalid-scope', "const t=test.extend({value:[1,{scope:'unknown'}]});t('body',({value})=>log.push(value));", {}, {}),
 ('fixture-missing-use', "const t=test.extend({value:async()=>{log.push('setup');}});t('body',({value})=>log.push('bad'));", {}, {}),
 ('fixture-unknown-dependency', "const t=test.extend({value:async({missing},use)=>{await use(missing);}});t('body',({value})=>log.push('bad'));", {}, {}),
 ('fixture-builtin-dependency', "const t=test.extend({value:async({task},use)=>{await use(task.name);}});t('body',({value})=>log.push(value));", {}, {}),
 ('fixture-default-string', "const t=test.extend({base:42,value:async({base='x\\\\y'},use)=>{await use(base);}});t('body',({value})=>log.push(value));", {}, {}),
 ('aroundEach-invalid-function', "V.aroundEach(42);test('body',()=>log.push('bad'));", {}, {}),
 ('local-expect-soft', "test('body',ctx=>{const local=V.createExpect(ctx.task);local.soft(1).toBe(2);log.push('continued');});", {}, {}),

 ('explicit-isolate-overrides-config', "import {t} from './fixture.js';t('one',({worker})=>log.push(worker));", {'isolate': False, '__args': ['--isolate']}, {'fixture.js': "import {test,afterEach} from 'vitest';import fs from 'node:fs';export function count(key){const file='counts.json',counts=fs.existsSync(file)?JSON.parse(fs.readFileSync(file,'utf8')):{};counts[key]=(counts[key]||0)+1;fs.writeFileSync(file,JSON.stringify(counts));}export const t=test.extend({worker:[async({},use)=>{count('setup');await use(42);count('cleanup');},{scope:'worker'}]});afterEach(()=>count('body'));", 'second.test.js': "import {t} from './fixture.js';t('two',({worker})=>{if(worker!==42)throw Error('wrong fixture');});"}),
 ('explicit-no-isolate-overrides-config', "import {t} from './fixture.js';t('one',({worker})=>log.push(worker));", {'isolate': True, '__args': ['--no-isolate']}, {'fixture.js': "import {test,afterEach} from 'vitest';import fs from 'node:fs';export function count(key){const file='counts.json',counts=fs.existsSync(file)?JSON.parse(fs.readFileSync(file,'utf8')):{};counts[key]=(counts[key]||0)+1;fs.writeFileSync(file,JSON.stringify(counts));}export const t=test.extend({worker:[async({},use)=>{count('setup');await use(42);count('cleanup');},{scope:'worker'}]});afterEach(()=>count('body'));", 'second.test.js': "import {t} from './fixture.js';t('two',({worker})=>{if(worker!==42)throw Error('wrong fixture');});"}),

 ('aroundAll-throws-after', "V.aroundAll(async run=>{log.push('before');await run();log.push('after');throw Error('around sentinel');});test('body',()=>log.push('body'));", {}, {}),
 ('global-setup-commonjs', "test('body',()=>log.push(process.env.GLOBAL_SETUP_COMMONJS));", {'globalSetup': './setup.cjs'}, {'setup.cjs': "module.exports=()=>{process.env.GLOBAL_SETUP_COMMONJS='set';};"}),
 ('global-setup-invalid-return', "test('body',()=>log.push('bad'));", {'globalSetup': './setup.js'}, {'setup.js': 'export default ()=>42;'}),
 ('unawaited-without-stack', "test('body',()=>{const RealError=Error;globalThis.Error=class extends RealError{constructor(...args){super(...args);delete this.stack;}};try{expect(Promise.resolve(1)).resolves.toBe(1);}finally{globalThis.Error=RealError;}log.push('body');});", {}, {}),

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
    if (work/'counts.json').exists():data['counts']=json.loads((work/'counts.json').read_text())
    if (work/'__snapshots__').exists():data['snapshots']={p.name:p.read_text() for p in sorted((work/'__snapshots__').glob('*.snap'))}
    return data


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--work',type=Path,required=True);p.add_argument('--binary',type=Path,default=ROOT/'target/debug/turbo-test');p.add_argument('--report',type=Path,required=True);p.add_argument('--profiles',nargs='+',default=['node','jsdom']);p.add_argument('--cases',nargs='+');a=p.parse_args()
    env=os.environ.copy();env['NO_COLOR']='1';env.pop('FORCE_COLOR',None);env.pop('FORCE_TTY',None);env['TURBO_CHAI']=str(ROOT/'node_modules/chai/index.js');report={'comparison_environment':{'NO_COLOR':'1','FORCE_COLOR':None,'FORCE_TTY':None},'vitest':json.load(open(ROOT/'node_modules/vitest/package.json'))['version'],'excluded_invalid_probes':[{'name':'context.try','reason':'No such public API in Vitest5.1.2; internal TestTryOptions is not a context API.'},{'name':'worker-fixture-cleanup-error-exit','reason':'Vitest 5.1.2 itself exits 0 on a thrown worker cleanup. Native must exit 1; checked by worker_fixture_cleanup_failure_fails_ci in tests/vitest_v5_parity.rs.'}],'cases':[]}
    for profile in a.profiles:
        for name,source,options,files in CASES:
            if a.cases and name not in a.cases:continue
            work=a.work/profile/name;work.mkdir(parents=True,exist_ok=True)
            if not (work/'node_modules').exists():(work/'node_modules').symlink_to(ROOT/'node_modules',target_is_directory=True)
            (work/'package.json').write_text('{"type":"module"}')
            options=options.copy();relative=options.pop('__cwd','.');forced=options.pop('__config',None);benchmark=options.pop('__benchmark',False);flags=options.pop('__args',[])
            launch=work/relative;launch.mkdir(parents=True,exist_ok=True)
            if name=='concurrent-local-snapshots':(launch/'__snapshots__/audit.test.js.snap').unlink(missing_ok=True)
            (launch/('audit.bench.js' if benchmark else 'audit.test.js')).write_text(HEADER+source)
            config={'environment':profile,'maxWorkers':1,'fileParallelism':False,'testTimeout':1000,**options}
            if name=='benchmark-provider-absolute':config['benchmark']['provider']=str(work.resolve()/'provider.js')
            (work/'vitest.config.mjs').write_text('export default {test:'+json.dumps(config)+'};')
            for path,text in files.items():(work/path).write_text(text)
            extra=(['--config',forced] if forced else [])+flags
            if name=='name-filter-new-separator':extra=['-t','outer > inner > body']
            if name=='name-filter-old-separator':extra=['-t','outer inner body']
            results=[]
            for engine in ['vitest','turbo']:
                for path in ['result.json','trace.json','counts.json']:(launch/path).unlink(missing_ok=True)
                command=['node',str(ROOT/'node_modules/vitest/vitest.mjs'),*(['bench','--run'] if benchmark else ['run']),'--reporter=json','--outputFile=result.json',*extra] if engine=='vitest' else [str(a.binary.resolve()),*(['bench'] if benchmark else []),'--compat','vitest','--environment',profile,'--jobs','1','--reporter','json','--outputFile','result.json',*extra]
                child=env.copy();child['TURBO_CACHE_DIR']=str(work/'cache')
                try:
                    run=subprocess.run(command,cwd=launch,env=child,capture_output=True,text=True,timeout=30)
                    (work/(engine+'.log')).write_text(run.stdout+run.stderr);value=snapshot(launch,run.returncode)
                except subprocess.TimeoutExpired as e:
                    value={'timeout':True};(work/(engine+'.log')).write_text(str(e))
                results.append(value)
                if (launch/'result.json').exists():(launch/'result.json').replace(work/(engine+'.json'))
            negative={'local-hasAssertions-failure','local-assertions-failure','local-required-assertions-config','concurrent-local-unawaited-assertion','concurrent-local-soft-assertion','fixture-nested-inherited-scope-rejected','fixture-override-auto-rejected','fixture-override-scope-rejected','fixture-nested-file-scope-rejected','fixture-teardown-primitive','aroundAll-throws-after','global-setup-invalid-return','unawaited-without-stack','fixture-invalid-scope','fixture-missing-use','fixture-unknown-dependency','aroundEach-invalid-function','local-expect-soft','forced-config-missing','fixture-setup-failure','fixture-teardown-failure','fixture-scope-conflict','fixture-cycle','aroundEach-no-run','aroundEach-double-run','aroundEach-throws-after','aroundAll-no-run','soft-custom-async','soft-chai-style','failed-hooks-order','unawaited-resolves','unawaited-rejects','soft-failure','assertions-count','hasAssertions','poll-late-callback','nested-mock-rejected','nested-hoisted-rejected','test-fails-control','global-setup-nonfunction','global-setup-throw','global-setup-missing','global-teardown-failure','expect-requireAssertions-config'}
            if results[0].get('timeout') or results[0].get('exit')!=(1 if name in negative else 0):
                raise RuntimeError('Invalid reference behavior for '+name+': '+json.dumps(results[0]))
            row={'name':name,'profile':profile,'match':results[0]==results[1],'reference':results[0],'turbo':results[1]};report['cases'].append(row)
            a.report.parent.mkdir(parents=True,exist_ok=True);a.report.write_text(json.dumps(report,indent=2)+'\n')
            print(profile+'/'+name+': '+('match' if row['match'] else 'GAP'),flush=True)
    report['summary']={'cases':len(report['cases']),'matching':sum(r['match'] for r in report['cases']),'different':sum(not r['match'] for r in report['cases'])}
    a.report.parent.mkdir(parents=True,exist_ok=True);a.report.write_text(json.dumps(report,indent=2)+'\n');print(report['summary']);return 1 if report['summary']['different'] else 0


if __name__=='__main__':sys.exit(main())
