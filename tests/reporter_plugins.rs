//! Native opt-in reporter end-to-end checks; old reporter defaults stay unchanged.
#![cfg(unix)]
mod common;
use common::{turbo_test, Project, Run};

fn fixture(name: &str) -> Project {
    let p = Project::new(name);
    p.file("package.json", r#"{"type":"commonjs"}"#);
    p.file(
        "mixed.test.cjs",
        r#"
        describe('outer <&>', () => {
          test('pass "one"', () => expect(1).toBe(1));
          test('fail <script>', () => expect('a&b').toBe('c<d'));
          test.skip('skip', () => {});
          test.todo('todo');
        });
    "#,
    );
    p.file(
        "pass.test.cjs",
        "test('pass', () => { console.log('guest console'); expect(1).toBe(1); });",
    );
    p.file("load.test.cjs", "throw new Error('load <error>');");
    p
}

fn run(p: &Project, args: &[&str], extra: &[(&str, &str)]) -> Run {
    let mut env = vec![
        ("TURBO_REPORTER_COMPAT", "1"),
        ("TURBO_ENV", "node"),
        ("TURBO_TEST_COMPAT", "jest"),
    ];
    env.extend_from_slice(extra);
    turbo_test(&p.dir, args, &env)
}

#[test]
fn disabled_html_stays_text_and_junit_stays_vitest() {
    let p = fixture("reporter-disabled");
    let off = [("TURBO_REPORTER_COMPAT", "0")];
    let html = run(&p, &["--reporter", "html", "pass.test.cjs"], &off);
    assert_eq!(html.code, Some(0), "{}", html.all());
    assert!(html.stdout.contains("PASS"));
    assert!(!p.path("jest_html_reporters.html").exists());
    let junit = run(&p, &["--reporter", "junit", "mixed.test.cjs"], &off);
    assert_eq!(junit.code, Some(1));
    assert!(junit.stdout.contains("name=\"vitest tests\""));
    assert!(!p.path("junit.xml").exists());
}

#[test]
fn junit_supports_templates_paths_skips_and_reset() {
    let p = fixture("reporter-junit");
    let env = [
        ("JEST_JUNIT_OUTPUT_DIR", "reports"),
        ("JEST_JUNIT_OUTPUT_NAME", "custom.xml"),
        ("JEST_SUITE_NAME", "all <&>"),
        ("JEST_JUNIT_TITLE", "{filename}:{classname}:{title}"),
        ("JEST_JUNIT_CLASSNAME", "{suitename}/{title}"),
        ("JEST_JUNIT_ADD_FILE_ATTRIBUTE", "true"),
    ];
    let result = run(&p, &["--reporter", "jest-junit", "mixed.test.cjs"], &env);
    assert_eq!(result.code, Some(1), "{}", result.all());
    let xml = std::fs::read_to_string(p.path("reports/custom.xml")).unwrap();
    assert!(
        xml.contains("name=\"all &lt;&amp;&gt;\" tests=\"3\" failures=\"1\""),
        "{xml}"
    );
    assert!(xml.contains("name=\"mixed.test.cjs:outer &lt;&amp;&gt;:pass &quot;one&quot;\""));
    assert!(xml.contains("file=\"mixed.test.cjs\""));
    assert_eq!(xml.matches("<skipped/>").count(), 1);
    assert!(xml.contains("<failure>"));
    let again = run(
        &p,
        &[
            "--reporter",
            "jest-junit",
            "--outputFile",
            "reports/custom.xml",
            "pass.test.cjs",
        ],
        &[],
    );
    assert_eq!(again.code, Some(0), "{}", again.all());
    let xml = std::fs::read_to_string(p.path("reports/custom.xml")).unwrap();
    assert!(!xml.contains("fail &lt;script&gt;"));
    assert!(xml.contains("failures=\"0\""));
}

#[test]
fn junit_reports_load_errors_when_requested_and_file_override_wins() {
    let p = fixture("reporter-junit-load");
    let result = run(
        &p,
        &["--reporter", "jest-junit", "load.test.cjs"],
        &[
            ("JEST_JUNIT_OUTPUT_FILE", "direct.xml"),
            ("JEST_JUNIT_OUTPUT_DIR", "ignored"),
            ("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "true"),
        ],
    );
    assert_eq!(result.code, Some(1), "{}", result.all());
    let xml = std::fs::read_to_string(p.path("direct.xml")).unwrap();
    assert!(xml.contains("errors=\"1\""));
    assert!(xml.contains("<error>"));
    assert!(xml.contains("load &lt;error&gt;"));
    assert!(!p.path("ignored").exists());
}

#[test]
fn html_keeps_failures_skips_todo_and_escapes_guest_text() {
    let p = fixture("reporter-html");
    let result = run(
        &p,
        &["--reporter", "html", "mixed.test.cjs"],
        &[
            ("JEST_HTML_REPORTERS_PUBLIC_PATH", "reports"),
            ("JEST_HTML_REPORTERS_FILE_NAME", "custom.html"),
            ("JEST_HTML_REPORTERS_PAGE_TITLE", "title <&>"),
        ],
    );
    assert_eq!(result.code, Some(1), "{}", result.all());
    let html = std::fs::read_to_string(p.path("reports/custom.html")).unwrap();
    assert!(html.contains("<title>title &lt;&amp;&gt;</title>"));
    assert!(html.contains("<td>failed</td>"));
    assert!(html.contains("<td>skipped</td>"));
    assert!(html.contains("<td>todo</td>"));
    assert!(!html.contains("<script>"));
    let load = run(
        &p,
        &[
            "--reporter",
            "html",
            "--outputFile",
            "load.html",
            "load.test.cjs",
        ],
        &[],
    );
    assert_eq!(load.code, Some(1));
    assert!(std::fs::read_to_string(p.path("load.html"))
        .unwrap()
        .contains("load &lt;error&gt;"));
}

#[test]
fn silent_hides_passes_and_console_but_keeps_failure_and_load_error() {
    let p = fixture("reporter-silent");
    let pass = run(&p, &["--reporter", "silent", "pass.test.cjs"], &[]);
    assert_eq!(pass.code, Some(0), "{}", pass.all());
    assert_eq!(pass.stdout, "");
    assert_eq!(pass.stderr, "");
    let mixed = run(
        &p,
        &["--reporter", "silent", "mixed.test.cjs"],
        &[("JEST_SILENT_REPORTER_SHOW_PATHS", "true")],
    );
    assert_eq!(mixed.code, Some(1));
    assert!(mixed.stdout.is_empty());
    assert!(mixed.stderr.contains("mixed.test.cjs"));
    assert!(mixed.stderr.contains("fail <script>"));
    let load = run(&p, &["--reporter", "silent", "load.test.cjs"], &[]);
    assert_eq!(load.code, Some(1));
    assert!(load.stderr.contains("load <error>"));
    let dots = run(
        &p,
        &["--reporter", "silent", "pass.test.cjs"],
        &[("JEST_SILENT_REPORTER_DOTS", "1")],
    );
    assert_eq!(dots.stderr, ".\n");
}

#[test]
fn unsupported_options_and_write_errors_fail_clearly() {
    let p = fixture("reporter-errors");
    let option = run(
        &p,
        &["--reporter", "jest-junit", "pass.test.cjs"],
        &[("JEST_JUNIT_UNIQUE_OUTPUT_NAME", "true")],
    );
    assert_eq!(option.code, Some(2));
    assert!(option
        .stderr
        .contains("unsupported reporter option JEST_JUNIT_UNIQUE_OUTPUT_NAME"));
    let template = run(
        &p,
        &["--reporter", "jest-junit", "pass.test.cjs"],
        &[("JEST_JUNIT_TITLE", "{unknown}")],
    );
    assert_eq!(template.code, Some(2));
    assert!(template.stderr.contains("unsupported reporter template"));
    let bool_error = run(
        &p,
        &["--reporter", "silent", "pass.test.cjs"],
        &[("JEST_SILENT_REPORTER_DOTS", "garbage")],
    );
    assert_eq!(bool_error.code, Some(2));
    assert!(bool_error.stderr.contains("requires true, false, 1 or 0"));
    let false_dots = run(
        &p,
        &["--reporter", "silent", "pass.test.cjs"],
        &[("JEST_SILENT_REPORTER_DOTS", "false")],
    );
    assert_eq!(false_dots.code, Some(0));
    assert!(false_dots.stderr.is_empty());
    let unknown = run(&p, &["--reporter", "not-real", "pass.test.cjs"], &[]);
    assert_eq!(unknown.code, Some(2));
    assert!(unknown.stderr.contains("unsupported reporter"));
    p.file("blocked", "file");
    let write = run(
        &p,
        &[
            "--reporter",
            "html",
            "--outputFile",
            "blocked/out.html",
            "pass.test.cjs",
        ],
        &[],
    );
    assert_eq!(write.code, Some(1));
    assert!(write.stderr.contains("failed to write --outputFile"));
}
