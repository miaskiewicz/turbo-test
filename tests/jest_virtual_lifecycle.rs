//! Jest CommonJS virtual module factory, cache and isolation contracts.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn virtual_factories_cache_and_isolation_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("virtual-lifecycle-{environment}"));
        p.with_esbuild();
        p.file(
            "tsconfig.json",
            r#"{"compilerOptions":{"module":"CommonJS","esModuleInterop":false}}"#,
        );
        p.file("package.json", r#"{"name":"virtual-lifecycle"}"#);
        p.file("jest.config.js", "module.exports = {};\n");
        p.file("concurrent.test.ts", r###"let mockConcurrentRuns = 0;
let mockCrossRuns = 0;
jest.mock('virtual-concurrent-parity', () => ({ generation: ++mockConcurrentRuns, token: {} }), { virtual: true });
jest.mock('virtual-cross-parity', () => ({ generation: ++mockCrossRuns }), { virtual: true });
test('concurrent first imports share one factory result', async () => {
 expect(mockConcurrentRuns).toBe(0);
 const [a,b,c] = await Promise.all([import('virtual-concurrent-parity'),import('virtual-concurrent-parity'),import('virtual-concurrent-parity')]);
 expect(mockConcurrentRuns).toBe(1); expect(a).toBe(b); expect(b).toBe(c); expect(a.token).toBe(c.token);
});
test('a bare virtual mock is shared across importer directories', async () => {
 const { load } = require('./sub/importer');
 const a = await load(); const b = await import('virtual-cross-parity');
 expect(a).toBe(b); expect(mockCrossRuns).toBe(1);
});
"###);
        p.file(
            "sub/importer.ts",
            r###"export const load = () => import('virtual-cross-parity');
"###,
        );
        p.file("lifecycle.test.ts", r###"test('resetModules re-evaluates the virtual factory but keeps its registration', async () => {
 let runs=0; jest.doMock('virtual-reset-parity',()=>({generation:++runs}),{virtual:true});
 const first=await import('virtual-reset-parity'); expect(first.generation).toBe(1);
 jest.resetModules(); const second=await import('virtual-reset-parity');
 expect(second.generation).toBe(2); expect(second).not.toBe(first);
});
test('remocking a cached virtual module takes effect after resetModules', async () => {
 jest.doMock('virtual-remock-parity',()=>({value:'A'}),{virtual:true});
 const first=await import('virtual-remock-parity'); expect(first.value).toBe('A');
 jest.doMock('virtual-remock-parity',()=>({value:'B'}),{virtual:true});
 expect((await import('virtual-remock-parity')).value).toBe('A');
 jest.resetModules(); expect((await import('virtual-remock-parity')).value).toBe('B');
});
for(const method of ['unmock','dontMock']) test(method+' disables an already imported virtual module', async () => {
 const spec='virtual-disable-'+method; jest.doMock(spec,()=>({value:1}),{virtual:true});
 expect((await import(spec)).value).toBe(1);
 const disable=jest[method]; disable(spec);
 let rejected=false; try{await import(spec)}catch{rejected=true}; expect(rejected).toBe(true);
});
"###);
        p.file("unmock-first.test.ts", r###"jest.mock('virtual-disabled-first',()=>({value:1}),{virtual:true});
test('dontMock disables a still-lazy virtual factory',async()=>{
 jest.dontMock('virtual-disabled-first');
 let rejected=false;try{await import('virtual-disabled-first')}catch{rejected=true};expect(rejected).toBe(true);
});
"###);
        p.file("errors.test.ts", r###"const thrownError=Object.assign(new Error('same factory error'),{code:'E_FACTORY'});
const cases=[['Error',thrownError],['string','factory string'],['zero',0],['false',false],['symbol',Symbol.for('factory parity')]];
for(const [name,value] of cases)test('virtual factory preserves thrown '+name,async()=>{
 const spec='virtual-error-'+name; jest.doMock(spec,()=>{throw value},{virtual:true});
 let rejected=false,received;try{await import(spec)}catch(error){rejected=true;received=error};
 expect(rejected).toBe(true);expect(received).toBe(value);
});
"###);
        p.file("builtin.test.ts", r###"test('a regular builtin mock serves require and dynamic import',async()=>{
 jest.doMock('node:os',()=>({marker:'REGULAR',platform:()=> 'mock-platform'}));
 expect(require('node:os').marker).toBe('REGULAR'); expect((await import('node:os')).marker).toBe('REGULAR');
 expect(typeof jest.requireActual('node:os').platform).toBe('function');
});
test('a virtual builtin mock serves require and dynamic import',async()=>{
 jest.doMock('node:path',()=>({marker:'VIRTUAL',join:()=> 'mock-path'}),{virtual:true});
 expect(require('node:path').marker).toBe('VIRTUAL'); expect((await import('node:path')).marker).toBe('VIRTUAL');
 expect(typeof jest.requireActual('node:path').join).toBe('function');
});
"###);
        p.file("builtin-alias.test.ts", r###"for(const [spec,alias,virtual] of [['fs','node:fs',false],['node:url','url',false],['os','node:os',true],['node:path','path',true]])test('builtin mock aliases '+spec,async()=>{
 const mocked={marker:'MOCK-'+spec}; jest.doMock(spec,()=>mocked,virtual?{virtual:true}:undefined);
 expect(require(spec)).toBe(mocked); expect(require(alias)).toBe(mocked);
 expect(await import(spec)).toBe(mocked); expect(await import(alias)).toBe(mocked);
});
"###);
        p.file("returns.test.ts", r###"const returnedFunction=()=>42;
const cases=[['undefined',undefined],['null',null],['zero',0],['false',false],['string','RETURNED'],['function',returnedFunction]];
for(const [name,value] of cases)test('virtual factory may return '+name,async()=>{
 const spec='virtual-return-'+name; jest.doMock(spec,()=>value,{virtual:true});
 expect(require(spec)).toBe(value); expect(await import(spec)).toBe(value);
});
"###);
        p.file("nullish.native.test.ts", r###"for(const [name,value] of [['null',null],['undefined',undefined]])test('native retains exact nullish factory throw '+name,async()=>{
 const spec='virtual-nullish-'+name; jest.doMock(spec,()=>{throw value},{virtual:true});
 let rejected=false,received;try{await import(spec)}catch(error){rejected=true;received=error};
 expect(rejected).toBe(true);expect(received).toBe(value);
});
"###);
        p.file("isolation.test.ts", r###"test('virtual doMock registers a factory without evaluating it',()=>{
 let runs=0; jest.doMock('virtual-lazy-doMock',()=>({n:++runs}),{virtual:true});
 expect(runs).toBe(0); expect(require('virtual-lazy-doMock').n).toBe(1); expect(runs).toBe(1);
});
test('isolateModules drops inner first-load cache and inherits an outer cached mock',()=>{
 let runs=0; jest.doMock('virtual-isolate-sync',()=>({n:++runs}),{virtual:true});
 let inner; jest.isolateModules(()=>{inner=require('virtual-isolate-sync')});
 expect(inner.n).toBe(1); const outer=require('virtual-isolate-sync'); expect(outer.n).toBe(2); expect(outer).not.toBe(inner);
 let inherited; jest.isolateModules(()=>{inherited=require('virtual-isolate-sync')});
 expect(inherited).toBe(outer); expect(require('virtual-isolate-sync')).toBe(outer); expect(runs).toBe(2);
});
test('isolateModulesAsync drops inner first-load cache and restores the outer scope',async()=>{
 let runs=0; jest.doMock('virtual-isolate-async',()=>({n:++runs}),{virtual:true});
 let inner; await jest.isolateModulesAsync(async()=>{inner=await import('virtual-isolate-async')});
 expect(inner.n).toBe(1); const outer=await import('virtual-isolate-async'); expect(outer.n).toBe(2); expect(outer).not.toBe(inner);
 let inherited; await jest.isolateModulesAsync(async()=>{inherited=await import('virtual-isolate-async')});
 expect(inherited).toBe(outer); expect(await import('virtual-isolate-async')).toBe(outer); expect(runs).toBe(2);
});
"###);
        p.file("re-enable.extra.test.ts", r###"test('remocking a known virtual spec needs no virtual option',()=>{jest.doMock('virtual-reenable',()=>({n:1}),{virtual:true});expect(require('virtual-reenable').n).toBe(1);jest.dontMock('virtual-reenable');jest.doMock('virtual-reenable',()=>({n:2}));expect(require('virtual-reenable').n).toBe(1);jest.resetModules();expect(require('virtual-reenable').n).toBe(2)});
test('a failed virtual factory is retried on the next module load',()=>{let calls=0;const error=new Error('factory');jest.doMock('virtual-retry',()=>{if(++calls===1)throw error;return {calls}},{virtual:true});expect(()=>require('virtual-retry')).toThrow(error);expect(require('virtual-retry').calls).toBe(2)});
"###);
        let r = turbo_test(
            &p.dir,
            &[
                "--reporter",
                "json",
                "--jobs",
                "1",
                "--environment",
                environment,
            ],
            &[],
        );
        let report = json_report(&r);
        assert_eq!(report["numPassedTests"].as_u64(), Some(31), "{}", r.all());
        assert_eq!(report["numFailedTests"].as_u64(), Some(0), "{}", r.all());
    }
}
