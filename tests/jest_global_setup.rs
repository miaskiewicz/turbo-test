//! Jest globalSetup / globalTeardown / moduleNameMapper (#335).
#![cfg(unix)]

mod common;
use common::{json_report, turbo_test, Project};

fn counts(r: &common::Run) -> (u64, u64) {
    let j = json_report(r);
    (
        j["numPassedTests"].as_u64().unwrap_or(0),
        j["numFailedTests"].as_u64().unwrap_or(0),
    )
}

/// #335: globalSetup runs a JS file once before all test suites.
/// It can export a default function or a module.exports function.
#[test]
fn global_setup_runs_before_tests() {
    let p = Project::new("jest-globalsetup-335");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "globalsetup" }"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node', globalSetup: './setup.js' };\n",
    );
    p.file(
        "setup.js",
        r#"
const fs = require('fs');
const path = require('path');
module.exports = async function () {
    fs.writeFileSync(path.join(__dirname, 'setup-ran.txt'), 'yes');
};
"#,
    );
    p.file(
        "a.test.js",
        r#"
const fs = require('fs');
const path = require('path');
test('globalSetup ran', () => {
    const flag = fs.readFileSync(path.join(__dirname, 'setup-ran.txt'), 'utf8');
    expect(flag).toBe('yes');
});
"#,
    );
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    let (pass, fail) = counts(&r);
    assert_eq!(
        (pass, fail),
        (1, 0),
        "globalSetup should run before tests: {}",
        r.all()
    );
}

/// jest's globalSetup: the path may use `<rootDir>` (the config's rootDir) or be rootDir-relative;
/// the function gets `(globalConfig, projectConfig)`; and `process.env` it sets reaches the test
/// files (jest runs it in the parent before forking workers: @shelf/jest-mongodb's MONGO_URL).
#[test]
fn global_setup_resolves_root_dir_and_shares_process_env() {
    for path in ["<rootDir>/../config/setup.js", "../config/setup.js"] {
        let p = Project::new("jest-globalsetup-rootdir");
        p.with_esbuild();
        p.file("package.json", r#"{ "name": "globalsetup" }"#);
        p.file(
            "jest.config.js",
            &format!(
                "module.exports = {{ rootDir: 'src', testEnvironment: 'node', globalSetup: '{}' }};\n",
                path
            ),
        );
        p.file(
            "config/setup.js",
            "module.exports = async (globalConfig, projectConfig) => {\n\
               process.env.FROM_GLOBAL_SETUP = 'yes';\n\
               process.env.ROOT_DIRS = [globalConfig.rootDir, projectConfig.rootDir].join('|');\n\
             };\n",
        );
        p.file(
            "src/a.test.js",
            "test('globalSetup env', () => {\n\
               expect(process.env.FROM_GLOBAL_SETUP).toBe('yes');\n\
               const [g, pr] = process.env.ROOT_DIRS.split('|');\n\
               expect(g.endsWith('/src')).toBe(true);\n\
               expect(pr).toBe(g);\n\
             });\n",
        );
        let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
        assert_eq!(counts(&r), (1, 0), "globalSetup {path}: {}", r.all());
    }
}

/// #335: globalTeardown runs a JS file once after all test suites.
#[test]
fn global_teardown_runs_after_tests() {
    let p = Project::new("jest-globalteardown-335");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "globalteardown" }"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node', globalTeardown: './teardown.js' };\n",
    );
    p.file(
        "teardown.js",
        r#"
const fs = require('fs');
const path = require('path');
module.exports = async function () {
    fs.writeFileSync(path.join(__dirname, 'teardown-ran.txt'), 'yes');
};
"#,
    );
    p.file(
        "a.test.js",
        "test('passes', () => { expect(1).toBe(1); });\n",
    );
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    let (pass, fail) = counts(&r);
    assert_eq!((pass, fail), (1, 0), "test should pass: {}", r.all());
    let flag = std::fs::read_to_string(p.dir.join("teardown-ran.txt")).unwrap_or_default();
    assert_eq!(flag, "yes", "globalTeardown should have run after tests");
}

/// #335: moduleNameMapper maps regex patterns to module paths.
#[test]
fn module_name_mapper_resolves_aliases() {
    let p = Project::new("jest-modulenamemapper-335");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "mapper" }"#);
    p.file(
        "jest.config.js",
        r#"module.exports = {
    testEnvironment: 'node',
    moduleNameMapper: { '^@src/(.*)$': '<rootDir>/src/$1' }
};
"#,
    );
    p.file(
        "src/helper.js",
        "module.exports = { greet: () => 'hello' };\n",
    );
    p.file(
        "a.test.js",
        r#"
const { greet } = require('@src/helper');
test('moduleNameMapper resolves @src/', () => {
    expect(greet()).toBe('hello');
});
"#,
    );
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    let (pass, fail) = counts(&r);
    assert_eq!(
        (pass, fail),
        (1, 0),
        "moduleNameMapper should resolve @src/ alias: {}",
        r.all()
    );
}

/// jest's moduleNameMapper keys are regexes, tried in order (first match wins); `$n` is the n-th
/// capture; a target may be a list (the first that resolves) or a `require.resolve(...)` call.
#[test]
fn module_name_mapper_matches_regexes_in_order() {
    let p = Project::new("jest-modulenamemapper-regex");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "mapper" }"#);
    p.file(
        "jest.config.js",
        r#"module.exports = {
    testEnvironment: 'node',
    moduleNameMapper: {
        '^lodash-es$': '<rootDir>/src/lodash.js',
        '\\.(css|less)$': '<rootDir>/styleMock.js',
        '^@/(.*)\\.svg$': '<rootDir>/svgMock.js',
        '^@/(.*)$': '<rootDir>/src/$1',
        '^v\\d{1,2}$': require.resolve('./v.js'),
        '^cfg/(\\w+)$': ['<rootDir>/missing/$1.js', '<rootDir>/config/$1.js'],
    },
};
"#,
    );
    p.file("src/lodash.js", "module.exports = 'lodash';\n");
    p.file("styleMock.js", "module.exports = 'style';\n");
    p.file("svgMock.js", "module.exports = 'svg';\n");
    p.file("src/thing.js", "module.exports = 'thing';\n");
    p.file("v.js", "module.exports = 'v';\n");
    p.file("config/dev.js", "module.exports = 'dev';\n");
    p.file(
        "a.test.js",
        r#"
test('regex keys, order, captures, lists, require.resolve', () => {
    expect(require('lodash-es')).toBe('lodash');
    expect(require('./theme.less')).toBe('style');
    expect(require('@/logo.svg')).toBe('svg');
    expect(require('@/thing')).toBe('thing');
    expect(require('v12')).toBe('v');
    expect(require('cfg/dev')).toBe('dev');
    expect(() => require('lodash-es/fp')).toThrow();
});
"#,
    );
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    assert_eq!(counts(&r), (1, 0), "{}", r.all());
}

/// jest runs globalSetup and globalTeardown in one context: teardown reads what setup left on
/// `globalThis` (a server / container handle). A failing teardown fails the run (exit 1).
#[test]
fn global_teardown_sees_setup_globals_and_its_failure_fails_the_run() {
    for (teardown, code) in [
        (
            "module.exports = () => { globalThis.__server.stop(); };\n",
            Some(0),
        ),
        (
            "module.exports = () => { throw new Error('teardown boom'); };\n",
            Some(1),
        ),
    ] {
        let p = Project::new("jest-global-shared");
        p.with_esbuild();
        p.file("package.json", r#"{ "name": "globalsetup" }"#);
        p.file(
            "jest.config.js",
            "module.exports = { testEnvironment: 'node', globalSetup: './setup.js', globalTeardown: './teardown.js' };\n",
        );
        p.file(
            "setup.js",
            "const fs = require('fs');\nmodule.exports = () => { globalThis.__server = { stop() { fs.writeFileSync(__dirname + '/stopped.txt', 'yes'); } }; };\n",
        );
        p.file("teardown.js", teardown);
        p.file("a.test.js", "test('t', () => {});\n");
        let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
        assert_eq!(r.code, code, "{}", r.all());
        if code == Some(0) {
            assert!(p.path("stopped.txt").exists(), "{}", r.all());
        } else {
            assert!(r.stderr.contains("teardown boom"), "{}", r.all());
        }
    }
}

/// globalSetup's `process.env` writes reach the test files as Node stores them: values coerced to
/// strings, deleted keys removed.
#[test]
fn global_setup_env_is_coerced_and_deletions_apply() {
    let p = Project::new("jest-global-env");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "globalsetup" }"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node', globalSetup: './setup.js' };\n",
    );
    p.file(
        "setup.js",
        "module.exports = () => { process.env.TT_PORT = 4000; process.env.TT_FLAG = true; delete process.env.TT_TO_DELETE; };\n",
    );
    p.file(
        "a.test.js",
        "test('env', () => expect([process.env.TT_PORT, process.env.TT_FLAG, process.env.TT_TO_DELETE]).toEqual(['4000', 'true', undefined]));\n",
    );
    let r = turbo_test(
        &p.dir,
        &["--reporter", "json", "--jobs", "1"],
        &[("TT_TO_DELETE", "x")],
    );
    assert_eq!(counts(&r), (1, 0), "{}", r.all());
}

/// moduleNameMapper as jest evaluates it, within what reading the config text can know: a key
/// whose value is computed (`path.join(...)`) is skipped instead of breaking the specifiers it
/// matches; literal entries next to a spread still apply (with a warning that the spread is not
/// read); template literals; ECMAScript lookaround; `require.resolve('pkg')` is resolved from the
/// config's directory.
#[test]
fn module_name_mapper_handles_what_jest_configs_write() {
    let p = Project::new("jest-modulenamemapper-forms");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "mapper" }"#);
    p.file(
        "jest.config.js",
        r#"const path = require('path');
const extra = { '^extra$': '<rootDir>/extra.js' };
module.exports = {
    testEnvironment: 'node',
    moduleNameMapper: {
        ...extra,
        '^real$': path.join(__dirname, 'computed.js'),
        '^tpl$': `<rootDir>/tpl.js`,
        '^(?!keep)(\\w+)-mapped$': '<rootDir>/mapped.js',
        '^cfg$': require.resolve('cfgpkg'),
    },
};
"#,
    );
    p.file(
        "node_modules/real/package.json",
        r#"{ "name": "real", "main": "i.js" }"#,
    );
    p.file("node_modules/real/i.js", "module.exports = 'real';\n");
    p.file("tpl.js", "module.exports = 'tpl';\n");
    p.file("mapped.js", "module.exports = 'mapped';\n");
    p.file(
        "node_modules/keep-mapped/package.json",
        r#"{ "name": "keep-mapped", "main": "i.js" }"#,
    );
    p.file(
        "node_modules/keep-mapped/i.js",
        "module.exports = 'kept';\n",
    );
    p.file(
        "node_modules/cfgpkg/package.json",
        r#"{ "name": "cfgpkg", "main": "i.js" }"#,
    );
    p.file("node_modules/cfgpkg/i.js", "module.exports = 'root cfg';\n");
    p.file(
        "sub/node_modules/cfgpkg/package.json",
        r#"{ "name": "cfgpkg", "main": "i.js" }"#,
    );
    p.file(
        "sub/node_modules/cfgpkg/i.js",
        "module.exports = 'shadowed cfg';\n",
    );
    p.file(
        "sub/a.test.js",
        r#"
test('jest config forms', () => {
    expect(require('real')).toBe('real');
    expect(require('tpl')).toBe('tpl');
    expect(require('foo-mapped')).toBe('mapped');
    expect(require('keep-mapped')).toBe('kept');
    expect(require('cfg')).toBe('root cfg');
});
"#,
    );
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    assert_eq!(counts(&r), (1, 0), "{}", r.all());
    assert!(
        r.stderr.contains("moduleNameMapper") && r.stderr.contains("spread"),
        "warns about the unread spread: {}",
        r.all()
    );
}

/// The shapes a global script takes: a package's script named by module (`pkg/setup`), an ES
/// module's `export default`, a script with side effects only (no function to call), and one that
/// fails to load (exit 1, its error on stderr).
#[test]
fn global_scripts_by_module_name_default_export_side_effect_and_load_failure() {
    let cases: [(&str, &str, &str, Option<i32>); 4] = [
        (
            "setup-pkg/setup",
            "node_modules/setup-pkg/setup.js",
            "module.exports = () => { process.env.TT_SETUP = 'pkg'; };\n",
            Some(0),
        ),
        (
            "./setup.js",
            "setup.js",
            "module.exports = { default: async () => { process.env.TT_SETUP = 'default'; } };\n",
            Some(0),
        ),
        (
            "./setup.js",
            "setup.js",
            "process.env.TT_SETUP = 'side effect';\n",
            Some(1),
        ),
        (
            "./setup.js",
            "setup.js",
            "require('./missing-dep');\n",
            Some(1),
        ),
    ];
    for (i, (config_path, file, body, code)) in cases.iter().enumerate() {
        let p = Project::new(&format!("jest-global-shapes-{i}"));
        p.with_esbuild();
        p.file("package.json", r#"{ "name": "globalsetup" }"#);
        p.file(
            "jest.config.js",
            &format!(
                "module.exports = {{ testEnvironment: 'node', globalSetup: '{config_path}' }};\n"
            ),
        );
        p.file(file, body);
        p.file(
            "a.test.js",
            "test('ran', () => expect(typeof process.env.TT_SETUP).toBe('string'));\n",
        );
        let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
        assert_eq!(r.code, *code, "case {i}: {}", r.all());
        if *code == Some(1) {
            assert!(
                r.stderr.contains("globalSetup failed")
                    && r.stderr.contains(if i == 2 {
                        "must export a function"
                    } else {
                        "missing-dep"
                    }),
                "case {i}: {}",
                r.all()
            );
        }
    }
}

/// A `$` not followed by a group number stays literal in a target; a mapper the config builds in
/// code (`moduleNameMapper: mapper`) cannot be read from its text and is reported, not silently
/// dropped.
#[test]
fn module_name_mapper_literal_dollar_and_unreadable_mapper() {
    let p = Project::new("jest-modulenamemapper-dollar");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "mapper" }"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node', moduleNameMapper: { '^dollar$': '<rootDir>/$lib.js' } };\n",
    );
    p.file("$lib.js", "module.exports = 'dollar';\n");
    p.file(
        "a.test.js",
        "test('$', () => expect(require('dollar')).toBe('dollar'));\n",
    );
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    assert_eq!(counts(&r), (1, 0), "{}", r.all());

    let q = Project::new("jest-modulenamemapper-variable");
    q.with_esbuild();
    q.file("package.json", r#"{ "name": "mapper" }"#);
    q.file(
        "jest.config.js",
        "const mapper = { '^x$': '<rootDir>/x.js' };\nmodule.exports = { testEnvironment: 'node', moduleNameMapper: mapper };\n",
    );
    q.file("a.test.js", "test('t', () => {});\n");
    let r = turbo_test(&q.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    assert_eq!(counts(&r), (1, 0), "{}", r.all());
    assert!(
        r.stderr.contains("moduleNameMapper") && r.stderr.contains("not an object literal"),
        "{}",
        r.all()
    );

    // a mapper whose text does not parse (here a stray token) is reported too
    let b = Project::new("jest-modulenamemapper-broken");
    b.with_esbuild();
    b.file("package.json", r#"{ "name": "mapper" }"#);
    b.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node', moduleNameMapper: { '^x$': '<rootDir>/x.js' %% } };\n",
    );
    b.file("a.test.js", "test('t', () => {});\n");
    let r = turbo_test(&b.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    assert!(r.stderr.contains("does not parse"), "{}", r.all());
}

/// jest loads globalSetup and globalTeardown with one require cache: a module both require is one
/// instance, so the handle setup's `start()` keeps is there for teardown's `stop()`.
#[test]
fn global_setup_and_teardown_share_module_instances() {
    let p = Project::new("jest-global-modules");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "globalsetup" }"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node', globalSetup: './setup.js', globalTeardown: './teardown.js' };\n",
    );
    p.file(
        "server.js",
        "let handle;\nexports.start = () => { handle = { up: true }; };\nexports.stop = () => { if (!handle) throw new Error('stop: no server started'); handle = undefined; };\n",
    );
    p.file(
        "setup.js",
        "module.exports = () => require('./server').start();\n",
    );
    p.file(
        "teardown.js",
        "module.exports = () => require('./server').stop();\n",
    );
    p.file("a.test.js", "test('t', () => {});\n");
    let r = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    assert_eq!(r.code, Some(0), "{}", r.all());
    assert!(!r.stderr.contains("no server started"), "{}", r.all());
}

#[test]
fn explicit_e2e_config_selects_its_global_hooks_and_root() {
    let p = Project::new("jest-explicit-e2e-globals");
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"explicit-e2e\"}");
    p.file(
        "jest.config.js",
        "module.exports = { globalSetup: './wrong.cjs' };",
    );
    p.file(
        "wrong.cjs",
        "module.exports = () => { throw new Error('wrong default config'); };",
    );
    p.file("test/jest-e2e.cjs", "module.exports = { rootDir: '.', testEnvironment: 'node', globalSetup: './setup.cjs', globalTeardown: './teardown.cjs' };");
    p.file("test/setup.cjs", "module.exports = (g, p) => { if (g.rootDir !== p.rootDir) throw new Error('root mismatch'); process.env.FORCED_ROOT = g.rootDir; globalThis.chosen = 42; };");
    p.file("test/teardown.cjs", "module.exports = (g) => require('fs').writeFileSync(require('path').join(g.rootDir, 'done.txt'), String(globalThis.chosen));");
    p.file(
        "test/selected.test.js",
        "test('selected setup ran', () => expect(process.env.FORCED_ROOT).toBe(__dirname));",
    );
    let run = turbo_test(
        &p.dir,
        &[
            "--config",
            "test/jest-e2e.cjs",
            "test/selected.test.js",
            "--reporter",
            "json",
            "--jobs",
            "1",
        ],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(counts(&run), (1, 0), "{}", run.all());
    assert_eq!(
        std::fs::read_to_string(p.path("test/done.txt")).unwrap(),
        "42"
    );
}

#[test]
fn explicit_config_owns_setup_phases_aliases_and_mock_reset() {
    let p = Project::new("jest-explicit-runtime");
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"explicit-runtime\"}");
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file("test/selected.cjs", "module.exports = { value: 41 };");
    p.file("test/early.cjs", "process.env.EARLY_CONFIG = 'selected';");
    p.file("test/after.cjs", "globalThis.selectedSpy = jest.fn(); beforeEach(() => { expect(process.env.EARLY_CONFIG).toBe('selected'); });");
    p.file("test/jest-e2e.cjs", "module.exports = { testMatch: ['**/*.test.js'], setupFiles: ['./early.cjs'], setupFilesAfterEnv: ['./after.cjs'], clearMocks: true, moduleNameMapper: { '^chosen$': '<rootDir>/selected.cjs' } };");
    p.file("test/nested/selected.test.js", "const chosen = require('chosen'); test('first', () => { expect(chosen.value).toBe(41); expect(selectedSpy).toHaveBeenCalledTimes(0); selectedSpy(); }); test('second', () => expect(selectedSpy).toHaveBeenCalledTimes(0));");
    let run = turbo_test(
        &p.dir,
        &[
            "--config",
            "test/jest-e2e.cjs",
            "test/nested/selected.test.js",
            "--reporter",
            "json",
            "--jobs",
            "1",
        ],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(counts(&run), (2, 0), "{}", run.all());
}

#[test]
fn selected_and_ancestor_jest_config_disable_injected_globals_in_nested_files() {
    for explicit in [false, true] {
        let p = Project::new("jest-nested-inject-globals");
        p.with_esbuild();
        p.file("package.json", "{\"name\":\"nested-inject-globals\"}");
        let config = if explicit {
            "test/jest-e2e.cjs"
        } else {
            "jest.config.js"
        };
        p.file(
            config,
            "module.exports = { testEnvironment: 'node', injectGlobals: false };",
        );
        p.file("test/nested/selected.test.js", "const {test,expect} = require('@jest/globals'); test('only imports expose APIs', () => { expect(globalThis.test).toBeUndefined(); expect(globalThis.expect).toBeUndefined(); expect(globalThis.jest).toBeUndefined(); });");
        let mut args = vec![
            "test/nested/selected.test.js",
            "--reporter",
            "json",
            "--jobs",
            "1",
        ];
        if explicit {
            args.extend(["--config", config]);
        }
        let run = turbo_test(&p.dir, &args, &[]);
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(counts(&run), (1, 0), "{}", run.all());
    }
}

#[test]
fn explicit_vitest_config_keeps_its_setup_and_runtime_without_jest_hooks() {
    let p = Project::new("vitest-explicit-over-jest");
    p.with_esbuild();
    p.file("package.json", "{\"name\":\"explicit-vitest\"}");
    p.file(
        "jest.config.js",
        "module.exports = { globalSetup: './wrong.cjs' };",
    );
    p.file(
        "wrong.cjs",
        "module.exports = () => { throw new Error('wrong Jest hook'); };",
    );
    p.file(
        "vitest.config.js",
        "export default { test: { setupFiles: ['./wrong-vitest.js'] } };",
    );
    p.file("wrong-vitest.js", "throw new Error('wrong Vitest setup');");
    p.file("test/vitest.e2e.mjs", "export default { test: { environment: 'node', setupFiles: ['./selected.js'], clearMocks: true } };");
    p.file("test/selected.js", "globalThis.selectedSpy = vi.fn();");
    p.file("test/nested/selected.test.js", "test('first', () => { expect(typeof document).toBe('undefined'); selectedSpy(); }); test('second', () => expect(selectedSpy).toHaveBeenCalledTimes(0));");
    let run = turbo_test(
        &p.dir,
        &[
            "--config",
            "test/vitest.e2e.mjs",
            "test/nested/selected.test.js",
            "--reporter",
            "json",
            "--jobs",
            "1",
        ],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(counts(&run), (2, 0), "{}", run.all());
}

#[test]
fn explicit_framework_config_controls_dependency_export_conditions() {
    for (framework, expected, config) in [
        (
            "jest",
            "require",
            "module.exports = { testEnvironment: 'node' };",
        ),
        (
            "vitest",
            "import",
            "export default { test: { environment: 'node' } };",
        ),
        (
            "jest-dom",
            "import",
            "module.exports = { testEnvironment: 'jsdom' };",
        ),
    ] {
        let p = Project::new("explicit-framework-conditions");
        p.with_esbuild();
        p.file("package.json", "{\"name\":\"explicit-conditions\"}");
        p.file(
            "jest.config.js",
            "module.exports = { testEnvironment: 'node' };",
        );
        p.file(
            "vitest.config.js",
            "export default { test: { environment: 'node' } };",
        );
        p.file("node_modules/conditioned/package.json", r#"{"name":"conditioned","exports":{"import":"./import.mjs","require":"./require.cjs"}}"#);
        p.file(
            "node_modules/conditioned/import.mjs",
            "export const kind = 'import';",
        );
        p.file(
            "node_modules/conditioned/require.cjs",
            "exports.kind = 'require';",
        );
        let config_path = format!("test/{framework}.custom.cjs");
        p.file(&config_path, config);
        p.file("test/nested/selected.test.ts", &format!("import {{kind}} from 'conditioned'; test('condition',()=>expect(kind).toBe('{expected}'));"));
        let run = turbo_test(
            &p.dir,
            &[
                "--config",
                &config_path,
                "test/nested/selected.test.ts",
                "--reporter",
                "json",
                "--jobs",
                "1",
            ],
            &[],
        );
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(counts(&run), (1, 0), "{}", run.all());
    }
}

#[test]
fn global_setup_receives_test_path_executor_and_requested_workers() {
    for filtered in [false, true] {
        let p = Project::new("jest-global-selection");
        p.with_esbuild();
        p.file("package.json", "{\"name\":\"global-selection\"}");
        p.file(
            "jest.config.js",
            "module.exports = { testEnvironment: 'node', globalSetup: './setup.cjs' };",
        );
        p.file("setup.cjs", r#"module.exports = (g, p) => {
            if (g.maxWorkers !== 2 || g.onlyChanged !== false || g.findRelatedTests !== false) throw new Error('run flags missing');
            if (g.rootDir !== p.rootDir) throw new Error('roots differ');
            const executor = g.testPathPatterns.toExecutor({ rootDir: p.rootDir });
            const path = require('path');
            if (!executor.isMatch(path.join(p.rootDir, 'one.test.js'))) throw new Error('selected file missed');
            if (executor.isMatch(path.join(p.rootDir, 'two.test.js')) === g.testPathPatterns.isSet()) throw new Error('filter state differs');
            process.env.PATTERN_CONFIG_RAN = 'yes';
        };"#);
        p.file(
            "one.test.js",
            "test('one',()=>expect(process.env.PATTERN_CONFIG_RAN).toBe('yes'));",
        );
        p.file(
            "two.test.js",
            "test('two',()=>expect(process.env.PATTERN_CONFIG_RAN).toBe('yes'));",
        );
        let mut args = vec!["--reporter", "json", "--jobs", "2"];
        if filtered {
            args.push("one");
        }
        let run = turbo_test(&p.dir, &args, &[]);
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(
            counts(&run),
            (if filtered { 1 } else { 2 }, 0),
            "{}",
            run.all()
        );
    }
}

#[test]
fn global_hooks_dynamically_import_esm_with_tla_metadata_and_shared_identity() {
    let p = Project::new("jest-global-dynamic-import");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file("jest.config.cjs", "module.exports = { testEnvironment: 'node', globalSetup: './setup.cjs', globalTeardown: './teardown.cjs' };");
    p.file("helper.mjs", "globalThis.helperLoads = (globalThis.helperLoads || 0) + 1; export const value = await Promise.resolve(42); export const url = import.meta.url; export const loads = () => globalThis.helperLoads;");
    p.file("setup.cjs", "const {join} = require('node:path'); const {pathToFileURL} = require('node:url'); module.exports = async () => { const m = await import('./helper.mjs'); const url = pathToFileURL(join(__dirname, 'helper.mjs')).href; const same = await import(url); if (m !== same || m.url !== url || m.loads() !== 1) throw new Error('module identity or metadata'); globalThis.setupModule = m; process.env.DYNAMIC_GLOBAL_SETUP = String(m.value); };");
    p.file("teardown.cjs", "module.exports = async () => { const m = await import('./helper.mjs'); if (m !== globalThis.setupModule || m.loads() !== 1) throw new Error('teardown lost module'); require('node:fs').writeFileSync(require('node:path').join(__dirname, 'dynamic-teardown.txt'), String(m.value)); };");
    p.file(
        "one.test.js",
        "test('async global setup', () => expect(process.env.DYNAMIC_GLOBAL_SETUP).toBe('42'));",
    );
    let run = turbo_test(
        &p.dir,
        &["one.test.js", "--jobs", "1", "--reporter", "json"],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(counts(&run), (1, 0), "{}", run.all());
    assert_eq!(
        std::fs::read_to_string(p.path("dynamic-teardown.txt")).unwrap(),
        "42"
    );
}

#[test]
fn global_hook_dynamic_import_rejections_fail_setup_or_teardown() {
    for hook in ["globalSetup", "globalTeardown"] {
        let p = Project::new("jest-global-dynamic-rejection");
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            &format!("module.exports = {{ testEnvironment: 'node', {hook}: './hook.cjs' }};"),
        );
        p.file(
            "hook.cjs",
            "module.exports = async () => { await import('./missing-global.mjs'); };",
        );
        p.file("one.test.js", "test('body', () => require('node:fs').writeFileSync(require('node:path').join(__dirname, 'body-ran.txt'), 'yes'));");
        let run = turbo_test(&p.dir, &["one.test.js", "--jobs", "1"], &[]);
        assert_eq!(run.code, Some(1), "{}", run.all());
        assert!(run.stderr.contains("missing-global.mjs"), "{}", run.all());
        assert_eq!(p.path("body-ran.txt").exists(), hook == "globalTeardown");
    }
}

#[test]
fn invalid_global_hook_exports_fail_like_real_jest() {
    for hook in ["globalSetup", "globalTeardown"] {
        for export in ["{}", "42", "{default:42}"] {
            let p = Project::new("jest-invalid-global-export");
            p.file("package.json", "{}");
            p.file(
                "jest.config.cjs",
                &format!(
                    "module.exports={{testEnvironment:'node',transform:{{}},{hook}:'./hook.cjs'}};"
                ),
            );
            p.file("hook.cjs", &format!("module.exports={export};"));
            p.file("one.test.cjs", "test('body',()=>expect(1).toBe(1));");
            let jest = common::repo_root().join("node_modules/jest/bin/jest.js");
            let reference = common::run_exe(
                "node",
                &p.dir,
                &[jest.to_str().unwrap(), "--runInBand"],
                &[],
            );
            assert_eq!(reference.code, Some(1), "{}", reference.all());
            assert!(
                reference.all().contains("must export a function"),
                "{}",
                reference.all()
            );
            let run = turbo_test(&p.dir, &["--jobs", "1"], &[]);
            assert_eq!(run.code, Some(1), "{}", run.all());
            assert!(
                run.all().contains("must export a function"),
                "{}",
                run.all()
            );
        }
    }
}
