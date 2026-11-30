#![cfg(unix)]
mod common;
use common::{turbo_test, Project};

fn commit_baseline(p: &Project) {
    p.file(".gitignore", "node_modules/\n.tt-cache/\n.tt-tmp/\n");
    for args in [
        &["init", "-q"][..],
        &["add", "."][..],
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-qm",
            "baseline",
        ][..],
    ] {
        assert!(std::process::Command::new("git")
            .args(args)
            .current_dir(&p.dir)
            .status()
            .unwrap()
            .success());
    }
}

#[test]
fn changed_selects_imports_computed_after_a_quoted_prefix() {
    for expression in ["'./' + name", "`./` + name", "'./'.concat(name)"] {
        let p = Project::new("review-changed-computed-prefix");
        p.file("dep.js", "export const value = 1;");
        p.file("a.test.js", &format!("test('prefix', async () => {{ const name = 'dep.js'; const {{value}} = await import({expression}); expect(value).toBe(1); }});"));
        commit_baseline(&p);
        let baseline = turbo_test(&p.dir, &["--jobs", "1"], &[]);
        assert_eq!(baseline.code, Some(0), "{}", baseline.all());
        p.file("dep.js", "export const value = 2;");
        let changed = turbo_test(&p.dir, &["--changed", "--jobs", "1"], &[]);
        assert_eq!(changed.code, Some(1), "{expression}: {}", changed.all());
        assert!(changed.all().contains("a.test.js"), "{}", changed.all());
    }
}

#[test]
fn changed_selects_tests_when_a_forced_custom_config_changes() {
    let p = Project::new("review-changed-forced-config");
    p.file(
        "custom.config.js",
        "export default { test: { environment: 'jsdom' } };",
    );
    p.file(
        "a.test.js",
        "test('environment', () => expect(typeof document).toBe('object'));",
    );
    commit_baseline(&p);
    let baseline = turbo_test(
        &p.dir,
        &["--config", "custom.config.js", "--jobs", "1"],
        &[],
    );
    assert_eq!(baseline.code, Some(0), "{}", baseline.all());
    p.file(
        "custom.config.js",
        "export default { test: { environment: 'node' } };",
    );
    let changed = turbo_test(
        &p.dir,
        &["--config", "custom.config.js", "--changed", "--jobs", "1"],
        &[],
    );
    assert_eq!(changed.code, Some(1), "{}", changed.all());
    assert!(changed.all().contains("a.test.js"), "{}", changed.all());
}
