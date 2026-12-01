#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn jest_native_esm_cached_graph_does_not_materialize_unused_factories() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-esm-cached-graph-{environment}"));
        p.file(
            "package.json",
            r###"{"private":true}
"###,
        );
        p.file(
            "cache.test.cjs",
            r###"test('cached real module does not run later dependency factory', async()=>{
 const first=await import('./subject.mjs');let calls=0;
 jest.unstable_mockModule('node:os',()=>{calls++;return{platform:()=> 'fake'}});
 const second=await import('./subject.mjs');
 expect(second).toBe(first);expect(calls).toBe(0);
});
test('cached module still imports when later dependency mock factory throws', async()=>{
 const first=await import('./cached-throw.mjs');
 jest.unstable_mockModule('node:path',()=>{throw new Error('unused cached dependency factory')});
 const second=await import('./cached-throw.mjs');expect(second).toBe(first);
});
"###,
        );
        p.file("lifecycle.test.cjs", r###"beforeEach(()=>{jest.resetModules();jest.unstable_unmockModule('node:os')});
test('cached transitive graph skips later factory but new importer uses it',async()=>{
 const leaf=await import('./subject.mjs');let calls=0;
 jest.unstable_mockModule('node:os',()=>{calls++;return{platform:()=> 'fake'}});
 expect((await import('./parent.mjs')).value).toBe(leaf.value);expect(calls).toBe(0);
 expect((await import('./fresh.mjs')).value).toBe('fake');expect(calls).toBe(1);
});
test('reset removes cached dependency skip',async()=>{
 await import('./subject.mjs');let calls=0;
 jest.unstable_mockModule('node:os',()=>{calls++;return{platform:()=> 'reset-fake'}});
 jest.resetModules();expect((await import('./subject.mjs')).value).toBe('reset-fake');expect(calls).toBe(1);
});
test('isolation refreshes real graph and restores outer cache',async()=>{
 const outer=await import('./subject.mjs');let calls=0;
 jest.unstable_mockModule('node:os',()=>{calls++;return{platform:()=> 'isolate-fake'}});
 await jest.isolateModulesAsync(async()=>{expect((await import('./subject.mjs')).value).toBe('isolate-fake')});
 expect(calls).toBe(1);expect(await import('./subject.mjs')).toBe(outer);expect(calls).toBe(1);
});
"###);
        p.file(
            "subject.mjs",
            r###"import {platform} from 'node:os'; export const value=platform();
"###,
        );
        p.file(
            "cached-throw.mjs",
            r###"import {basename} from 'node:path'; export const value=basename('/real');
"###,
        );
        p.file(
            "parent.mjs",
            r###"export {value} from './subject.mjs';
"###,
        );
        p.file(
            "fresh.mjs",
            r###"import {platform} from 'node:os';export const value=platform();
"###,
        );
        p.file(
            "jest.config.cjs",
            &format!("module.exports={{testEnvironment:'{environment}',transform:{{}}}};"),
        );
        let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 5, "{}", run.all());
    }
}
