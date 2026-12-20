//! Opt-in config evaluation and native JSX options; off remains the static default.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn run(project: &Project, env: &[(&str, &str)]) -> common::Run {
    turbo_test(&project.dir, &["--reporter", "json"], env)
}

#[test]
fn evaluated_mapper_preserves_spreads_order_and_disabled_default() {
    let p = Project::new("plugin-mapper");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file("jest.config.cjs", "const generated = {'^pick/.+$':'<rootDir>/src/good.js','^pick/(.*)$':'<rootDir>/src/bad.js'}; module.exports = () => ({testEnvironment:'node',moduleNameMapper:{...generated}});");
    p.file("src/good.js", "export const value = 42;");
    p.file("src/bad.js", "export const value = 0;");
    p.file(
        "value.test.ts",
        "import {value} from 'pick/name'; test('first mapper wins',()=>expect(value).toBe(42));",
    );
    let off = run(&p, &[]);
    assert_ne!(off.code, Some(0), "{}", off.all());
    let on = run(&p, &[("TURBO_TS_JEST_COMPAT", "1")]);
    assert_eq!(on.code, Some(0), "{}", on.all());
    assert_eq!(json_report(&on)["numPassedTests"], 1);
    let off_again = run(&p, &[]);
    assert_ne!(off_again.code, Some(0), "{}", off_again.all());
}

#[test]
fn nested_jest_config_keeps_invocation_cwd_for_computed_mappings() {
    let p = Project::new("plugin-mapper-cwd");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file(
        "config/jest.config.cjs",
        r#"module.exports = () => ({
            rootDir: '..',
            testEnvironment: 'node',
            moduleNameMapper: {
                '^@lib/(.*)$': process.cwd() + '/src/$1',
                '^@root$': '<rootDir>/src/value.js',
            },
        });"#,
    );
    p.file("src/value.js", "module.exports = 42;");
    p.file(
        "mapper.test.js",
        "test('nested config', () => { expect(require('@lib/value')).toBe(42); expect(require('@root')).toBe(42); });",
    );
    let result = turbo_test(
        &p.dir,
        &[
            "--config",
            "config/jest.config.cjs",
            "--reporter",
            "json",
            "mapper.test.js",
        ],
        &[("TURBO_TS_JEST_COMPAT", "1")],
    );
    assert_eq!(result.code, Some(0), "{}", result.all());
    assert_eq!(json_report(&result)["numPassedTests"], 1);
}

#[test]
fn bad_mapper_and_unsupported_ts_jest_options_fail_before_tests() {
    let p = Project::new("plugin-mapper-invalid");
    p.file("package.json", "{}");
    p.file("value.test.js", "throw new Error('test must not run');");
    p.file(
        "jest.config.cjs",
        "module.exports={moduleNameMapper:{'x': 5}};",
    );
    let invalid = run(&p, &[("TURBO_TS_JEST_COMPAT", "1")]);
    assert_eq!(invalid.code, Some(1));
    assert!(
        invalid.all().contains("targets must be strings"),
        "{}",
        invalid.all()
    );
    p.file(
        "jest.config.cjs",
        "module.exports={transform:{ts:['ts-jest',{diagnostics:true}]}};",
    );
    let unsupported = run(&p, &[("TURBO_TS_JEST_COMPAT", "1")]);
    assert_eq!(unsupported.code, Some(1));
    assert!(
        unsupported.all().contains("diagnostics must be false"),
        "{}",
        unsupported.all()
    );
}

#[test]
fn classic_jsx_and_selected_tsconfig_are_opt_in_and_cache_isolated() {
    let p = Project::new("plugin-react-options");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file(
        "project.json",
        r#"{"compilerOptions":{"baseUrl":".","paths":{"@selected/*":["src/*"]}}}"#,
    );
    p.file("src/value.ts", "export const value = 'chosen';");
    p.file("view.test.tsx", "import {value} from '@selected/value'; const h=(type,props,...children)=>({type,props,children}); const Fragment='fragment'; test('classic custom JSX',()=>{ const tree=<><main title={value}>hello</main></>; expect(tree.type).toBe('fragment'); expect(tree.children[0].props.title).toBe('chosen'); expect(tree.children[0].children).toEqual(['hello']); });");
    let options = r#"{"jsxRuntime":"classic","jsxFactory":"h","jsxFragment":"Fragment"}"#;
    let env = [
        ("TURBO_VITE_COMPAT", "1"),
        ("TURBO_REACT_OPTIONS", options),
        ("TURBO_TSCONFIG_PROJECT", "project.json"),
    ];
    let on = run(&p, &env);
    assert_eq!(on.code, Some(0), "{}", on.all());
    assert_eq!(json_report(&on)["numPassedTests"], 1);
    let off = run(
        &p,
        &[
            ("TURBO_REACT_OPTIONS", options),
            ("TURBO_TSCONFIG_PROJECT", "project.json"),
        ],
    );
    assert_ne!(off.code, Some(0), "{}", off.all());
    let on_again = run(&p, &env);
    assert_eq!(on_again.code, Some(0), "{}", on_again.all());
}

#[test]
fn unsupported_react_options_fail_clearly() {
    let p = Project::new("plugin-react-invalid");
    p.file("value.test.js", "throw new Error('test must not run');");
    let result = run(
        &p,
        &[
            ("TURBO_VITE_COMPAT", "1"),
            ("TURBO_REACT_OPTIONS", r#"{"babel":{}}"#),
        ],
    );
    assert_eq!(result.code, Some(1));
    assert!(
        result.all().contains("Unsupported React option babel"),
        "{}",
        result.all()
    );
}

#[test]
fn combined_flags_evaluate_the_selected_config_only_once() {
    let p = Project::new("plugin-combined-config");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file("jest.config.cjs", "require('node:fs').appendFileSync(__dirname+'/count','1'); module.exports={testEnvironment:'node',moduleNameMapper:{}};");
    p.file("value.test.js", "test('passes',()=>expect(1).toBe(1));");
    let result = run(
        &p,
        &[
            ("TURBO_TS_JEST_COMPAT", "1"),
            ("TURBO_REPORTER_COMPAT", "1"),
        ],
    );
    assert_eq!(result.code, Some(0), "{}", result.all());
    assert_eq!(std::fs::read_to_string(p.path("count")).unwrap(), "1");
}

#[test]
fn reporter_metadata_uses_selected_vitest_instead_of_adjacent_jest() {
    let p = Project::new("plugin-selected-config");
    p.file("package.json", "{}");
    p.file(
        "jest.config.cjs",
        "throw new Error('wrong config evaluated');",
    );
    p.file("vitest.config.mjs", "import fs from 'node:fs'; fs.appendFileSync(new URL('./count', import.meta.url),'1'); export default {test:{reporters:[]}};");
    p.file("value.test.js", "throw new Error('test must not run');");
    let result = run(&p, &[("TURBO_REPORTER_COMPAT", "1")]);
    assert_eq!(result.code, Some(1));
    assert!(result.all().contains("reporters"), "{}", result.all());
    assert!(
        !result.all().contains("wrong config evaluated"),
        "{}",
        result.all()
    );
    assert_eq!(std::fs::read_to_string(p.path("count")).unwrap(), "1");
    let wrong = run(
        &p,
        &[
            ("TURBO_TS_JEST_COMPAT", "1"),
            ("TURBO_REPORTER_COMPAT", "1"),
        ],
    );
    assert_eq!(wrong.code, Some(1));
    assert!(
        wrong.all().contains("selected config to be a Jest config"),
        "{}",
        wrong.all()
    );
    assert_eq!(std::fs::read_to_string(p.path("count")).unwrap(), "1");
}

#[test]
fn selected_project_inherited_metadata_is_opt_in() {
    let p = Project::new("plugin-metadata-inheritance");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file("base.json", r#"{"compilerOptions":{"target":"ES2021","module":"CommonJS","experimentalDecorators":true,"emitDecoratorMetadata":true}}"#);
    p.file("project.json", r#"{"extends":"./base.json"}"#);
    p.file("tsconfig.json", r#"{"extends":"./base.json"}"#);
    p.file("jest.config.cjs", "module.exports={testEnvironment:'node',transform:{ts:['ts-jest',{tsconfig:'<rootDir>/project.json',diagnostics:false}]}};");
    p.file("metadata.test.ts", "let captured; Reflect.metadata=(key,type)=>(target,name)=>{captured=type;}; function field(){if(captured!==Number)throw new Error('inherited metadata missing');} class Model{@field score!:number;} test('metadata',()=>expect(captured).toBe(Number));");
    let off = run(&p, &[]);
    assert_ne!(off.code, Some(0), "{}", off.all());
    let on = run(&p, &[("TURBO_TS_JEST_COMPAT", "1")]);
    assert_eq!(on.code, Some(0), "{}", on.all());
    assert_eq!(json_report(&on)["numPassedTests"], 1);
}

#[test]
fn same_cache_selected_project_reloads_parent_target_and_jsx_options() {
    let p = Project::new("plugin-project-cache");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file("project.json", r#"{"extends":"./parent.json"}"#);
    p.file("view.test.tsx", "const h1=(type,props)=>({kind:'one'}); const h2=(type,props)=>({kind:'two'}); class Model{score:number;} test('selected config content',()=>{expect(Object.hasOwn(new Model(),'score')).toBe(process.env.EXPECT_DEFINED==='1');expect((<main/>).kind).toBe(process.env.EXPECT_KIND);});");
    let flags = [
        ("TURBO_VITE_COMPAT", "1"),
        ("TURBO_TSCONFIG_PROJECT", "project.json"),
        ("TURBO_REACT_OPTIONS", r#"{"jsxRuntime":"classic"}"#),
    ];
    for (options, defined, kind) in [
        (
            r#"{"target":"ES2021","jsx":"react","jsxFactory":"h1"}"#,
            "0",
            "one",
        ),
        (
            r#"{"target":"ES2022","jsx":"react","jsxFactory":"h1"}"#,
            "1",
            "one",
        ),
        (
            r#"{"target":"ES2022","jsx":"react","jsxFactory":"h2"}"#,
            "1",
            "two",
        ),
    ] {
        p.file(
            "parent.json",
            &format!(r#"{{"compilerOptions":{options}}}"#),
        );
        let mut env = flags.to_vec();
        env.extend([("EXPECT_DEFINED", defined), ("EXPECT_KIND", kind)]);
        let result = run(&p, &env);
        assert_eq!(result.code, Some(0), "{}", result.all());
        assert_eq!(json_report(&result)["numPassedTests"], 1);
    }
}

#[test]
fn same_cache_ts_jest_project_reloads_parent_metadata() {
    let p = Project::new("plugin-metadata-cache");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file("project.json", r#"{"extends":"./parent.json"}"#);
    p.file("jest.config.cjs", "module.exports={testEnvironment:'node',transform:{ts:['ts-jest',{tsconfig:'<rootDir>/project.json',diagnostics:false}]}};");
    p.file("metadata.test.ts", "let captured; Reflect.metadata=(key,type)=>(target,name)=>{captured=type;}; function field(){} class Model{@field score!:number;} test('selected metadata content',()=>expect(captured===Number).toBe(process.env.EXPECT_METADATA==='1'));");
    for expected in ["1", "0", "1"] {
        let enabled = expected == "1";
        p.file("parent.json", &format!(r#"{{"compilerOptions":{{"target":"ES2021","module":"CommonJS","experimentalDecorators":true,"emitDecoratorMetadata":{enabled}}}}}"#));
        let result = run(
            &p,
            &[("TURBO_TS_JEST_COMPAT", "1"), ("EXPECT_METADATA", expected)],
        );
        assert_eq!(result.code, Some(0), "{}", result.all());
        assert_eq!(json_report(&result)["numPassedTests"], 1);
    }
}

#[test]
fn default_ts_jest_project_discovers_inherited_metadata_without_explicit_project() {
    let p = Project::new("plugin-default-metadata");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file("base.json", r#"{"compilerOptions":{"target":"ES2021","module":"CommonJS","experimentalDecorators":true,"emitDecoratorMetadata":true}}"#);
    p.file("tsconfig.json", r#"{"extends":"./base.json"}"#);
    p.file(
        "jest.config.cjs",
        "module.exports={testEnvironment:'node',preset:'ts-jest'};",
    );
    p.file("metadata.test.ts", "let captured; Reflect.metadata=(key,type)=>(target,name)=>{captured=type;}; function field(){if(captured!==Number)throw new Error('inherited metadata missing');} class Model{@field score!:number;} test('default metadata',()=>expect(captured).toBe(Number));");
    let off = run(&p, &[]);
    assert_ne!(off.code, Some(0), "{}", off.all());
    let on = run(&p, &[("TURBO_TS_JEST_COMPAT", "1")]);
    assert_eq!(on.code, Some(0), "{}", on.all());
    assert_eq!(json_report(&on)["numPassedTests"], 1);
}

#[test]
fn ts_jest_requires_config_while_reporter_only_can_use_runner_defaults() {
    let p = Project::new("plugin-missing-config");
    p.file(
        "value.test.js",
        "test('ordinary defaults',()=>expect(1).toBe(1));",
    );
    let ts_jest = run(&p, &[("TURBO_TS_JEST_COMPAT", "1")]);
    assert_eq!(ts_jest.code, Some(1));
    assert!(
        ts_jest
            .all()
            .contains("TURBO_TS_JEST_COMPAT requires a Jest config"),
        "{}",
        ts_jest.all()
    );
    let reporter = run(&p, &[("TURBO_REPORTER_COMPAT", "1")]);
    assert_eq!(reporter.code, Some(0), "{}", reporter.all());
    assert_eq!(json_report(&reporter)["numPassedTests"], 1);
}

#[test]
fn blank_persistent_typescript_output_falls_back_to_real_oneshot_compiler() {
    let p = Project::new("plugin-worker-blank");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file(
        "jest.config.cjs",
        "module.exports={testEnvironment:'node'};",
    );
    p.file("tsconfig.json", r#"{"compilerOptions":{"experimentalDecorators":true,"emitDecoratorMetadata":true,"module":"CommonJS"}}"#);
    p.file(
        "node_modules/typescript/package.json",
        r#"{"name":"typescript","main":"index.js"}"#,
    );
    let real = serde_json::to_string(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("node_modules/typescript")
            .to_string_lossy(),
    )
    .unwrap();
    p.file("node_modules/typescript/index.js", &format!("const ts=require({real}); const fs=require('node:fs'); module.exports={{...ts, transpileModule(...args){{const worker=process.argv.length===2; fs.appendFileSync(__dirname+'/mode.log',worker?'worker-blank\\n':'oneshot-real\\n'); return worker?{{outputText:'   '}}:ts.transpileModule(...args);}}}};"));
    p.file("model.ts", "Reflect.metadata=(key,value)=>(target)=>{target[key]=value;}; function tag(target){} @tag export class Model{constructor(public value:number){}} export const parameterType=Model['design:paramtypes']?.[0];");
    p.file("model.test.ts", "import {Model,parameterType} from './model'; test('oneshot preserves metadata after blank worker result',()=>{expect(parameterType).toBe(Number);expect(new Model(42).value).toBe(42);});");
    let result = run(&p, &[]);
    assert_eq!(result.code, Some(0), "{}", result.all());
    assert_eq!(json_report(&result)["numPassedTests"], 1);
    let modes = std::fs::read_to_string(p.path("node_modules/typescript/mode.log")).unwrap();
    assert!(modes.contains("worker-blank\n"), "{modes}");
    assert!(modes.contains("oneshot-real\n"), "{modes}");
}

#[test]
fn opted_in_jsx_options_transform_dependency_packages_without_native_default_bypass() {
    let p = Project::new("plugin-dependency-jsx");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file(
        "node_modules/jsx-package/package.json",
        r#"{"name":"jsx-package","main":"index.jsx"}"#,
    );
    p.file("node_modules/jsx-package/index.jsx", "const h=(type,props)=>({type,props,origin:'dependency'}); exports.view=<main data-id='dep'/>;");
    p.file("view.test.ts", "import {view} from 'jsx-package';test('package JSX uses chosen factory',()=>{expect(view.type).toBe('main');expect(view.props['data-id']).toBe('dep');expect(view.origin).toBe('dependency');});");
    let off = run(&p, &[]);
    assert_ne!(off.code, Some(0), "{}", off.all());
    let on = run(
        &p,
        &[
            ("TURBO_VITE_COMPAT", "1"),
            (
                "TURBO_REACT_OPTIONS",
                r#"{"jsxRuntime":"classic","jsxFactory":"h"}"#,
            ),
        ],
    );
    assert_eq!(on.code, Some(0), "{}", on.all());
    assert_eq!(json_report(&on)["numPassedTests"], 1);
    let off_again = run(&p, &[]);
    assert_ne!(off_again.code, Some(0), "{}", off_again.all());
}

#[test]
fn reporter_only_config_runs_once_and_preserves_config_evaluation_errors() {
    let p = Project::new("plugin-reporter-config-paths");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file("jest.config.cjs", "require('node:fs').appendFileSync(__dirname+'/config-runs','1');module.exports={testEnvironment:'node'};");
    p.file(
        "value.test.js",
        "test('reporter-only normal config',()=>expect(1).toBe(1));",
    );
    let good = run(&p, &[("TURBO_REPORTER_COMPAT", "1")]);
    assert_eq!(good.code, Some(0), "{}", good.all());
    assert_eq!(json_report(&good)["numPassedTests"], 1);
    assert_eq!(std::fs::read_to_string(p.path("config-runs")).unwrap(), "1");
    p.file(
        "jest.config.cjs",
        "throw new Error('selected reporter config failure');",
    );
    p.file(
        "value.test.js",
        "throw new Error('test body must not run');",
    );
    let failed = run(&p, &[("TURBO_REPORTER_COMPAT", "1")]);
    assert_eq!(failed.code, Some(1), "{}", failed.all());
    assert!(
        failed.all().contains("selected reporter config failure"),
        "{}",
        failed.all()
    );
    assert!(
        !failed.all().contains("test body must not run"),
        "{}",
        failed.all()
    );
}

#[test]
fn explicit_project_compiler_errors_stop_before_test_body() {
    let p = Project::new("plugin-project-config-error");
    p.with_esbuild().with_typescript();
    p.file(
        "project.json",
        r#"{"extends":"./missing-parent-config.json"}"#,
    );
    p.file(
        "value.test.ts",
        "throw new Error('test body must not run');",
    );
    let result = run(
        &p,
        &[
            ("TURBO_VITE_COMPAT", "1"),
            ("TURBO_TSCONFIG_PROJECT", "project.json"),
        ],
    );
    assert_eq!(result.code, Some(1), "{}", result.all());
    assert!(
        result.all().contains("missing-parent-config.json"),
        "{}",
        result.all()
    );
    assert!(
        result.all().contains("Cannot read file"),
        "{}",
        result.all()
    );
    assert!(
        !result.all().contains("test body must not run"),
        "{}",
        result.all()
    );
}

#[test]
fn reused_environment_preserves_optional_install_load_errors() {
    for flag in ["TURBO_JEST_DOM", "TURBO_CANVAS_MOCK"] {
        let p = Project::new("plugin-reuse-install-error");
        p.file("package.json", "{}");
        p.file(
            "value.test.js",
            "throw new Error('test body must not run');",
        );
        let result = run(&p, &[("TURBO_REUSE_ISOLATE", "1"), (flag, "invalid")]);
        assert_eq!(result.code, Some(1), "{flag}: {}", result.all());
        let report = json_report(&result);
        assert_eq!(report["numFailedTestSuites"], 1, "{flag}: {}", result.all());
        assert_eq!(report["numPassedTests"], 0, "{flag}: {}", result.all());
        assert!(result.all().contains(flag), "{flag}: {}", result.all());
        assert!(
            !result.all().contains("test body must not run"),
            "{flag}: {}",
            result.all()
        );
    }
}
