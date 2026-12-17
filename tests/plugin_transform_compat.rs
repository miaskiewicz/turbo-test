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
    p.with_esbuild();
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
