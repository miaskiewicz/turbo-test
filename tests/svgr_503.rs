//! Real, opt-in SVGR alongside the preserved default stub and asset loader.
#![cfg(unix)]
mod common;
use common::{json_report, repo_root, turbo_test, Project};

fn project(name: &str) -> Project {
    let p = Project::new(name);
    p.file("package.json", r#"{"name":"svgr-503","type":"module"}"#);
    let modules = repo_root().join("tests/data/svgr_503/node_modules");
    assert!(
        modules.join("@svgr/core").exists(),
        "run npm ci --prefix tests/data/svgr_503"
    );
    std::os::unix::fs::symlink(modules, p.path("node_modules")).unwrap();
    p.file("icon.svg", include_str!("data/svgr_503/icon.svg"));
    p
}

fn passed(p: &Project, source: &str, env: &[(&str, &str)]) {
    p.file("a.test.js", source);
    let r = turbo_test(
        &p.dir,
        &["--environment", "node", "--reporter", "json"],
        env,
    );
    let report = json_report(&r);
    assert_eq!(r.code, Some(0), "{}", r.all());
    assert_eq!(report["numPassedTests"], 1, "{}", r.all());
    assert_eq!(report["numFailedTests"], 0, "{}", r.all());
}

#[test]
fn opt_in_real_content_options_and_default_stub_coexist() {
    let p = project("svgr-503-real");
    passed(
        &p,
        r#"
import Icon, { ReactComponent } from './icon.svg?react';
test('off keeps stub despite installed plugins', () => {
 expect(Icon).toBe(ReactComponent);
 const svg=Icon.render({id:'stub'},null);
 expect(svg.type).toBe('svg');
 expect(svg.props.children).toBeUndefined();
});"#,
        &[],
    );
    passed(
        &p,
        r#"
import Icon from './icon.svg?react';
import url from './icon.svg?url';
test('on keeps SVG children and props', () => {
 const svg=Icon({id:'real',width:99});
 expect(svg.type).toBe('svg');
 expect(svg.props.id).toBe('real');
 expect(svg.props.width).toBe(99);
 expect(svg.props.viewBox).toBe('0 0 24 12');
 expect(svg.props.children[1].type).toBe('g');
 expect(svg.props.children[1].props.children[0].props.fill).toBe('#123456');
 expect(typeof url).toBe('string');
});"#,
        &[("TURBO_SVGR", "1")],
    );
    passed(
        &p,
        r#"
import {Icon} from './icon.svg?react';
test('named ref options are explicit', () => {
 const ref={}; const svg=Icon.render({id:'ref'},ref);
 expect(svg.props.ref).toBe(ref);
 expect(svg.props.width).toBeUndefined();
});"#,
        &[
            ("TURBO_SVGR", "1"),
            (
                "TURBO_SVGR_OPTIONS",
                r#"{"ref":true,"dimensions":false,"exportType":"named","namedExport":"Icon"}"#,
            ),
        ],
    );
}

#[test]
fn invalid_inputs_and_options_never_fall_back_to_stub() {
    let p = project("svgr-503-errors");
    p.file("broken.svg", "<svg><g></svg>");
    passed(
        &p,
        r#"
test('compile errors stay observable', () => {
 expect(()=>require('./broken.svg?react')).toThrow('SVGR transform failed');
 expect(()=>require('./missing.svg?react')).toThrow('SVGR transform failed');
});"#,
        &[("TURBO_SVGR", "1")],
    );
    passed(
        &p,
        r#"
test('unsupported hooks fail explicitly', () => {
 expect(()=>require('./icon.svg?react')).toThrow('Unsupported TURBO_SVGR_OPTIONS key: plugins');
});"#,
        &[
            ("TURBO_SVGR", "1"),
            ("TURBO_SVGR_OPTIONS", r#"{"plugins":[]}"#),
        ],
    );
}

#[test]
fn changed_svg_has_fresh_content_in_same_cache() {
    let p = project("svgr-503-cache");
    let source = r#"
import Icon from './icon.svg?react';
test('content follows source', () => {
 expect(Icon({}).props.children[1].props.children[0].props.fill).toBe('__COLOR__');
});"#;
    passed(
        &p,
        &source.replace("__COLOR__", "#123456"),
        &[("TURBO_SVGR", "1")],
    );
    p.file(
        "icon.svg",
        &include_str!("data/svgr_503/icon.svg").replace("#123456", "#abcdef"),
    );
    passed(
        &p,
        &source.replace("__COLOR__", "#abcdef"),
        &[("TURBO_SVGR", "1")],
    );
}

#[test]
fn missing_compiler_dependencies_are_load_errors() {
    let p = Project::new("svgr-503-deps");
    p.file("package.json", r#"{"name":"svgr-no-deps"}"#);
    p.file("icon.svg", "<svg/>");
    passed(
        &p,
        r#"
test('missing packages are explicit', async () => {
 await expect(import('./icon.svg?react')).rejects.toThrow('SVGR transform failed');
 await expect(import('./icon.svg?react')).rejects.toThrow("Cannot find module '@svgr/core'");
});"#,
        &[("TURBO_SVGR", "1")],
    );
}

#[test]
fn invalid_supported_option_values_are_explicit_errors() {
    let p = project("svgr-503-option-values");
    for options in [
        r#"{"expandProps":"garbage"}"#,
        r#"{"ref":"yes"}"#,
        r#"{"exportType":"wrong"}"#,
        r#"{"svgProps":[]}"#,
    ] {
        passed(
            &p,
            r#"
test('bad values are rejected', () => {
 expect(()=>require('./icon.svg?react')).toThrow('Invalid TURBO_SVGR_OPTIONS value:');
});"#,
            &[("TURBO_SVGR", "1"), ("TURBO_SVGR_OPTIONS", options)],
        );
    }
}

#[test]
fn missing_svg_import_is_a_file_load_failure() {
    let p = project("svgr-503-missing-import");
    p.file("a.test.js", "import Icon from './missing.svg?react'; test('cannot run',()=>expect(Icon).toBeDefined());");
    let r = turbo_test(
        &p.dir,
        &["--environment", "node", "--reporter", "json"],
        &[("TURBO_SVGR", "1")],
    );
    assert_ne!(r.code, Some(0), "{}", r.all());
    assert!(r.all().contains("SVGR transform failed"), "{}", r.all());
    assert_eq!(json_report(&r)["numFailedTestSuites"], 1, "{}", r.all());
}

#[test]
fn real_transform_uses_runner_react_alias() {
    let p = project("svgr-503-react-alias");
    p.file("custom-react.js", r#"
import * as actual from './node_modules/react/index.js';
export const createElement = (...args) => actual.cloneElement(actual.createElement(...args), {'data-alias':true});
"#);
    let alias = format!("react\u{1f}{}", p.path("custom-react.js").display());
    passed(
        &p,
        r#"
import Icon from './icon.svg?react';
test('React alias is the exact renderer instance', () => {
 expect(Icon({}).props['data-alias']).toBe(true);
 expect(Icon({}).props.children[1].props['data-alias']).toBe(true);
});"#,
        &[("TURBO_SVGR", "1"), ("TURBO_ALIAS", &alias)],
    );
}

#[test]
fn react_import_binding_keeps_svg_text_and_attributes_literal() {
    let p = project("svgr-503-react-literals");
    p.file(
        "literal.svg",
        r#"<svg><text>from 'react'</text><path data-note="import X from 'react'" /></svg>"#,
    );
    passed(
        &p,
        r#"
import Icon from './literal.svg?react';
test('SVG literals are content, never module imports', () => {
 const svg=Icon({});
 expect(svg.props.children[0].props.children).toBe("from 'react'");
 expect(svg.props.children[1].props['data-note']).toBe("import X from 'react'");
});"#,
        &[("TURBO_SVGR", "1")],
    );
}
