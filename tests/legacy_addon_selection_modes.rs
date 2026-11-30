#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn project() -> Project {
    let p = Project::new("legacy-selection-modes");
    p.with_esbuild();
    p.file("package.json", r#"{"type":"module"}"#);
    p.file("vitest.config.js", "export default {test:{globals:true}};");
    p.file("node_modules/example-legacy/package.json", r#"{"name":"example-legacy","type":"module","exports":{".":{"import":"./index.mjs","require":"./index.cjs"},"./sub":{"import":"./sub.mjs","require":"./sub.cjs"}}}"#);
    p.file("node_modules/example-legacy/index.cjs", "module.exports={mode:'require',where:typeof globalThis.__nativeRequire==='function'?'runner':'worker'};");
    p.file("node_modules/example-legacy/index.mjs", "export const where=typeof globalThis.__nativeRequire==='function'?'runner':'worker'; export const mode='import'; export let count=0; export function increment(){return ++count}; await Promise.resolve(); export default {where,mode}; export function later(){setTimeout(()=>{count=11},5)};");
    p.file("node_modules/example-legacy/sub.cjs", "module.exports={mode:'require-sub',where:typeof globalThis.__nativeRequire==='function'?'runner':'worker'};");
    p.file("node_modules/example-legacy/sub.mjs", "export const mode='import-sub'; export const where=typeof globalThis.__nativeRequire==='function'?'runner':'worker'; export default {mode,where};");
    p.file(
        "node_modules/example-legacy/private.cjs",
        "module.exports=42;",
    );
    p
}
fn run(p: &Project) {
    let result = turbo_test(
        &p.dir,
        &["--environment", "node", "--jobs", "1", "--reporter", "json"],
        &[
            ("TURBO_LEGACY_ADDON_BRIDGE", "1"),
            ("TURBO_LEGACY_ADDON_PACKAGES", "example-legacy"),
        ],
    );
    assert_eq!(result.code, Some(0), "{}", result.all());
    assert_eq!(
        json_report(&result)["numFailedTests"],
        0,
        "{}",
        result.all()
    );
}
#[test]
fn selects_static_and_dynamic_esm_with_live_named_exports() {
    let p = project();
    p.file("case.test.js", r#"
import {createRequire} from 'node:module'; const require=createRequire(import.meta.url);
import addon,{where,mode,count,increment} from 'example-legacy';
import sub,{mode as subMode} from 'example-legacy/sub';
test('ESM export conditions, TLA and live bindings',async()=>{
 expect(where).toBe('worker'); expect(mode).toBe('import'); expect(addon.where).toBe('worker');
 expect(subMode).toBe('import-sub'); expect(sub.where).toBe('worker');
 const cjs=require('example-legacy'); expect(cjs.mode).toBe('require'); expect(cjs.where).toBe('worker');
 expect(count).toBe(0); expect(increment()).toBe(1); expect(count).toBe(1);
 const dynamic=await import('example-legacy'); expect(dynamic.count).toBe(1);
 expect(dynamic.increment()).toBe(2); expect(count).toBe(2); expect(dynamic.count).toBe(2);
 expect(require('example-legacy')).toBe(cjs);
 expect(require('example-legacy/sub').mode).toBe('require-sub');
 expect(()=>require('example-legacy/private')).toThrow();
});
test('Node timers publish live bindings without another RPC',async()=>{
 const ns=await import('example-legacy'); ns.later();
 await new Promise(resolve=>setTimeout(resolve,25));
 expect(ns.count).toBe(11); expect(count).toBe(11);
});
"#);
    run(&p);
}
#[test]
fn selected_static_esm_mocks_win_without_loading_the_worker_module() {
    let p = project();
    p.file(
        "node_modules/example-legacy/index.mjs",
        "throw new Error('real module must not execute');",
    );
    p.file("case.test.js",r#"
vi.mock('example-legacy',()=>({default:{where:'mock'},where:'mock',mode:'mock'}));
import addon,{where} from 'example-legacy';
test('mock priority',async()=>{expect(where).toBe('mock');expect(addon.where).toBe('mock');expect((await import('example-legacy')).where).toBe('mock')});
"#);
    run(&p);
}
#[test]
fn selected_esm_errors_do_not_fall_back_to_execution_in_the_runner() {
    let p = project();
    p.file("node_modules/example-legacy/index.mjs","if(typeof globalThis.__nativeRequire!=='function') throw new Error('selected ESM worker failure'); export const answer=42;");
    p.file("case.test.js",r#"test('worker load failure',async()=>{await expect(import('example-legacy')).rejects.toThrow('selected ESM worker failure');await expect(import('example-legacy')).rejects.toThrow('selected ESM worker failure')});"#);
    run(&p);
}
