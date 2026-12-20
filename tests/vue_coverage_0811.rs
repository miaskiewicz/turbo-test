//! Genuine SFC compiler maps and threshold failures.
#![cfg(unix)]
mod common;
use common::{repo_root, turbo_test, Project};
const FLAGS: &[(&str, &str)] = &[("TURBO_VUE", "1"), ("TURBO_VUE_COMPAT", "1")];
fn project(name: &str) -> Project {
    let p = Project::new(name);
    p.file("package.json", r#"{"type":"module"}"#);
    p.file(
        "vitest.config.mjs",
        "export default {test:{environment:'node'}}",
    );
    let deps = repo_root().join("test/fixtures/plugin-vue-serializers/node_modules");
    assert!(
        deps.join("vue").is_dir(),
        "run npm run plugin-fixtures:install"
    );
    std::os::unix::fs::symlink(deps, p.path("node_modules")).unwrap();
    p.file(
        "Inline.vue",
        include_str!("data/vue_coverage_0811/Inline.vue"),
    );
    p.file(
        "External.vue",
        include_str!("data/vue_coverage_0811/External.vue"),
    );
    p.file(
        "template.html",
        include_str!("data/vue_coverage_0811/template.html"),
    );
    p
}
fn run(p: &Project, args: &[&str], flags: &[(&str, &str)]) -> (common::Run, String) {
    let mut cli = vec![
        "--reporter",
        "json",
        "--outputFile",
        "test-report.json",
        "--coverage",
        "--coverage-reporter",
        "lcov,json-summary",
        "--coverage-include",
        "*.vue,template.html",
        "--jobs",
        "1",
    ];
    cli.extend(args);
    let _ = std::fs::remove_file(p.path("test-report.json"));
    let _ = std::fs::remove_file(p.path("coverage/lcov.info"));
    let r = turbo_test(&p.dir, &cli, flags);
    let l = std::fs::read_to_string(p.path("coverage/lcov.info")).unwrap_or_default();
    (r, l)
}
fn test_report(p: &Project) -> serde_json::Value {
    serde_json::from_slice(
        &std::fs::read(p.path("test-report.json")).expect("fresh JSON report artifact"),
    )
    .unwrap()
}

fn section<'a>(lcov: &'a str, name: &str) -> &'a str {
    lcov.split("end_of_record")
        .find(|s| s.lines().any(|r| r.starts_with("SF:") && r.ends_with(name)))
        .unwrap_or_else(|| panic!("missing {name}: {lcov}"))
}
fn check(lcov: &str) {
    let own = section(lcov, "Inline.vue");
    assert!(own.contains("DA:3,"), "{lcov}");
    assert!(own.contains("DA:4,"), "{lcov}");
    assert!(
        own.lines().filter(|r| r.starts_with("BRDA:")).count() >= 4,
        "{lcov}"
    );
    assert!(
        !own.contains("DA:12,"),
        "generated CSS is not authored JS: {lcov}"
    );
    let html = section(lcov, "template.html");
    assert!(html.contains("DA:2,"), "{lcov}");
    assert!(
        html.lines().filter(|r| r.starts_with("BRDA:")).count() >= 2,
        "{lcov}"
    );
    assert!(!lcov.contains(".vue.ts"), "{lcov}");
}
#[test]
fn real_script_and_template_maps_cover_both_loader_modes() {
    let p = project("vue-coverage-mapped");
    let esm = include_str!("data/vue_coverage_0811/coverage.test.mjs");
    p.file("coverage.test.mjs", esm);
    let (r, l) = run(&p, &[], FLAGS);
    assert_eq!(r.code, Some(0), "{}", r.all());
    assert_eq!(test_report(&p)["numPassedTests"], 4);
    check(&l);
    std::fs::remove_file(p.path("coverage.test.mjs")).unwrap();
    p.file("coverage.test.cjs", &cjs(esm));
    let (r, l) = run(&p, &[], FLAGS);
    assert_eq!(r.code, Some(0), "{}", r.all());
    assert_eq!(test_report(&p)["numPassedTests"], 4);
    check(&l);
}
fn cjs(esm: &str) -> String {
    esm.replace(
        "import { test, expect } from 'vitest';",
        "const {test,expect}=require('vitest');",
    )
    .replace(
        "import { createSSRApp } from 'vue';",
        "const {createSSRApp}=require('vue');",
    )
    .replace(
        "import { renderToString } from '@vue/server-renderer';",
        "const {renderToString}=require('@vue/server-renderer');",
    )
    .replace(
        "import Inline, { choose } from './Inline.vue';",
        "const {default:Inline,choose}=require('./Inline.vue');",
    )
    .replace(
        "import External from './External.vue';",
        "const {default:External}=require('./External.vue');",
    )
    .replace("await Promise.resolve();", "")
}
#[test]
fn missing_arms_stay_zero_and_fail_a_branch_threshold() {
    let p = project("vue-coverage-missing-arm");
    p.file("one.test.mjs","import Component,{choose}from'./Inline.vue';import{createSSRApp}from'vue';import{renderToString}from'@vue/server-renderer';test('one',async()=>{expect(choose(true)).toBe('yes');expect(await renderToString(createSSRApp(Component,{shown:true}))).toContain('yes')});");
    let (r, l) = run(&p, &["--coverage-thresholds", "branches=100"], FLAGS);
    assert_ne!(r.code, Some(0), "{}", r.all());
    assert_eq!(test_report(&p)["numPassedTests"], 1);
    assert!(
        section(&l, "Inline.vue")
            .lines()
            .filter(|s| s.starts_with("BRDA:"))
            .any(|s| s.ends_with(",0")),
        "{l}"
    );
    assert!(
        section(&l, "Inline.vue").contains("DA:4,0"),
        "unexecuted return line must stay zero: {l}"
    );
    assert!(
        section(&l, "Inline.vue").contains("DA:10,0"),
        "unexecuted template arm must stay zero: {l}"
    );
}
#[test]
fn unsupported_preprocessor_mapping_is_a_clear_failure() {
    let p = project("vue-coverage-pug");
    p.file("Pug.vue", "<template lang='pug'>p hello</template>");
    p.file("one.test.mjs","import component from './Pug.vue';test('not reached',()=>expect(component).toBeDefined());");
    let (r, _) = run(&p, &[], FLAGS);
    assert_ne!(r.code, Some(0), "{}", r.all());
    assert!(
        r.all().contains("cannot map preprocessed pug templates"),
        "{}",
        r.all()
    );
}
#[test]
fn invalid_compiler_and_compatibility_values_fail_without_a_fake_report() {
    let p = project("vue-coverage-errors");
    p.file("one.test.mjs","import component from './Inline.vue';test('not reached',()=>expect(component).toBeDefined());");
    let mut flags = FLAGS.to_vec();
    flags.push(("TURBO_NODE_EXECUTABLE", "/missing/vue-compiler-node"));
    let (r, _) = run(&p, &[], &flags);
    assert_ne!(r.code, Some(0));
    assert!(
        r.all().contains("cannot start Node Vue compiler"),
        "{}",
        r.all()
    );
    let (r, _) = run(
        &p,
        &[],
        &[("TURBO_VUE", "1"), ("TURBO_VUE_COMPAT", "invalid")],
    );
    assert_ne!(r.code, Some(0));
    assert!(
        r.all().contains("Unsupported TURBO_VUE_COMPAT"),
        "{}",
        r.all()
    );
}

#[test]
fn coverage_all_keeps_unused_sfc_branches_and_fails_closed_on_bad_sources() {
    let p = project("vue-coverage-all");
    p.file(
        "coverage.test.mjs",
        include_str!("data/vue_coverage_0811/coverage.test.mjs"),
    );
    p.file("Unused.vue","<script lang='ts'>declare function phantom():void; export function never(value:boolean){if(value)return 1;return 2;}export default {};</script><template><p>unused</p></template>");
    let (r, lcov) = run(
        &p,
        &["--coverage-all", "--coverage-thresholds", "branches=100"],
        FLAGS,
    );
    assert_eq!(r.code, Some(1), "{}", r.all());
    assert!(
        r.all().contains("coverage threshold FAILURES"),
        "{}",
        r.all()
    );
    assert_eq!(test_report(&p)["numPassedTests"], 4);
    let unused = section(&lcov, "Unused.vue");
    assert!(
        unused.contains(",never"),
        "real runtime function must remain: {lcov}"
    );
    assert!(
        !unused.contains("phantom"),
        "erased declarations are not runtime functions: {lcov}"
    );
    assert!(
        unused
            .lines()
            .filter(|row| row.starts_with("DA:"))
            .all(|row| row.ends_with(",0")),
        "{lcov}"
    );
    assert!(
        unused
            .lines()
            .filter(|row| row.starts_with("BRDA:"))
            .count()
            >= 2,
        "{lcov}"
    );
    assert!(
        unused
            .lines()
            .filter(|row| row.starts_with("BRDA:"))
            .all(|row| matches!(row.rsplit(',').next(), Some("0" | "-"))),
        "{lcov}"
    );
    p.file(
        "Unsupported.vue",
        "<template lang='pug'>p not mapped</template>",
    );
    let (r, _) = run(&p, &["--coverage-all"], FLAGS);
    assert_ne!(r.code, Some(0), "{}", r.all());
    assert!(
        r.all().contains("Vue coverage-all compile failed"),
        "{}",
        r.all()
    );
    assert!(
        r.all().contains("cannot map preprocessed pug templates"),
        "{}",
        r.all()
    );
}

#[test]
fn unicode_and_mixed_cjs_esm_compilations_keep_their_own_offsets() {
    let p = project("vue-coverage-unicode-mixed");
    p.file("Unicode.vue","<script lang='ts'>\nconst label='😀'; export function unicode(flag:boolean){return flag ? label : 'no'}\nexport default {props:{shown:Boolean}}\n</script>\n<template><p title='😀' v-if='shown'>yes</p><p v-else>no</p></template>\n");
    p.file("mixed.test.mjs","import{createRequire}from'node:module';import{createSSRApp}from'vue';import{renderToString}from'@vue/server-renderer';const cjs=createRequire(import.meta.url)('./Unicode.vue');const esm=await import('./Unicode.vue');test('CJS after ESM compile',async()=>{expect(cjs.unicode(true)).toBe('😀');expect(await renderToString(createSSRApp(cjs.default,{shown:true}))).toContain('>yes<')});test('ESM other arms',async()=>{expect(esm.unicode(false)).toBe('no');expect(await renderToString(createSSRApp(esm.default,{shown:false}))).toContain('>no<')});");
    let (r, lcov) = run(&p, &[], FLAGS);
    assert_eq!(r.code, Some(0), "{}", r.all());
    assert_eq!(test_report(&p)["numPassedTests"], 2);
    let own = section(&lcov, "Unicode.vue");
    assert!(own.contains("DA:2,"), "{lcov}");
    assert!(own.contains("DA:5,"), "{lcov}");
    assert!(
        own.lines().filter(|row| row.starts_with("BRDA:")).count() >= 4,
        "{lcov}"
    );
    assert!(
        own.lines()
            .filter(|row| row.starts_with("BRDA:"))
            .all(|row| row.rsplit(',').next().unwrap().parse::<u64>().unwrap_or(0) > 0),
        "{lcov}"
    );
}

#[test]
fn external_script_blocks_keep_the_real_module_coverage_path() {
    let p = project("vue-coverage-external-script");
    p.file("external.js","export function externalChoice(flag){\nif(flag)return 'up';\nreturn 'down';\n}\nexport default {props:{shown:Boolean}};");
    p.file(
        "FromScript.vue",
        "<script src='./external.js'></script><template><p>external script</p></template>",
    );
    p.file("external.test.mjs","import component,{externalChoice}from'./FromScript.vue';test('real external script',()=>{expect(component).toBeDefined();expect(externalChoice(true)).toBe('up');expect(externalChoice(false)).toBe('down')});");
    let (r, lcov) = run(&p, &["--coverage-include", "external.js"], FLAGS);
    assert_eq!(r.code, Some(0), "{}", r.all());
    assert_eq!(test_report(&p)["numPassedTests"], 1);
    let own = section(&lcov, "external.js");
    assert!(own.contains(",externalChoice"), "{lcov}");
    assert!(
        own.lines().filter(|row| row.starts_with("BRDA:")).count() >= 2,
        "{lcov}"
    );
    assert!(
        own.lines()
            .filter(|row| row.starts_with("BRDA:"))
            .all(|row| row.rsplit(',').next().unwrap().parse::<u64>().unwrap_or(0) > 0),
        "{lcov}"
    );
    assert!(!lcov.contains(".vue.ts"), "{lcov}");
}

#[test]
fn coverage_all_rejects_invalid_mode_after_successful_plain_js_tests() {
    let p = project("vue-coverage-all-invalid-mode");
    p.file("plain.js", "export const value=42;");
    p.file(
        "plain.test.mjs",
        "import{value}from'./plain.js';test('plain still runs',()=>expect(value).toBe(42));",
    );
    let (r, _) = run(
        &p,
        &["--coverage-all"],
        &[("TURBO_VUE", "1"), ("TURBO_VUE_COMPAT", "invalid")],
    );
    assert_eq!(r.code, Some(1), "{}", r.all());
    assert_eq!(test_report(&p)["numPassedTests"], 1);
    assert!(
        r.all().contains("Vue coverage-all configuration"),
        "{}",
        r.all()
    );
    assert!(
        r.all().contains("Unsupported TURBO_VUE_COMPAT"),
        "{}",
        r.all()
    );
}
