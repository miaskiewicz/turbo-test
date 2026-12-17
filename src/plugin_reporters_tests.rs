use super::*;
use crate::runner::TestReport;

fn fixture() -> FileResult {
    let cases = [
        ("pass <tag>", "passed", ""),
        (
            "fail & bad",
            "failed",
            "<script>alert(1)</script> & bad\u{1}",
        ),
        ("skip", "skipped", ""),
        ("todo", "todo", ""),
    ]
    .map(|(title, status, message)| TestCase {
        title: title.into(),
        name: format!("outer > {title}"),
        ancestors: vec!["outer".into()],
        status: status.into(),
        message: message.into(),
        duration_ms: 20.0,
        ..Default::default()
    })
    .to_vec();
    crate::cli::file_result(
        0,
        Path::new("x.test.ts"),
        Ok(TestReport {
            passed: 1,
            failed: 1,
            tests: cases,
            ..Default::default()
        }),
        80.0,
    )
}

#[test]
fn parsing_is_explicit_and_rejects_unknown_enabled_modes() {
    for (name, expected) in [
        ("junit", Reporter::JestJunit),
        ("jest-junit", Reporter::JestJunit),
        ("html", Reporter::Html),
        ("jest-html-reporters", Reporter::Html),
        ("silent", Reporter::Silent),
        ("jest-silent-reporter", Reporter::Silent),
    ] {
        assert_eq!(parse_enabled(name, true), Some(expected));
        assert_eq!(parse_enabled(name, false), None);
    }
    assert_eq!(parse_enabled("tap", true), None);
    assert_eq!(
        parse_enabled("not-a-reporter", true),
        Some(Reporter::Unsupported)
    );
}

#[test]
fn only_supported_options_are_accepted() {
    assert!(validate_options(
        "JEST_JUNIT_",
        JUNIT_KEYS,
        ["JEST_JUNIT_TITLE".into(), "OTHER_ENV".into()].into_iter()
    )
    .is_ok());
    let error = validate_options(
        "JEST_JUNIT_",
        JUNIT_KEYS,
        ["JEST_JUNIT_UNIQUE_OUTPUT_NAME".into()].into_iter(),
    )
    .unwrap_err();
    assert!(error.contains("unsupported reporter option JEST_JUNIT_UNIQUE_OUTPUT_NAME"));
    assert!(validate_options(
        "JEST_HTML_REPORTERS_",
        HTML_KEYS,
        ["JEST_HTML_REPORTERS_OPEN_REPORT".into()].into_iter()
    )
    .is_err());
    assert!(validate_options(
        "JEST_SILENT_REPORTER_",
        SILENT_KEYS,
        ["JEST_SILENT_REPORTER_SHOW_WARNINGS".into()].into_iter()
    )
    .is_err());
}

#[test]
fn templates_have_exact_variables_and_errors() {
    let values = vars(
        "src/x.ts",
        "test & one",
        &["outer".into(), "inner".into()],
        "outer",
    );
    assert_eq!(
        template(
            "{filename}/{classname}/{title}/{suitename}/{filepath}",
            &values
        ),
        "x.ts/outer inner/test & one/outer/src/x.ts"
    );
    assert!(validate_template("{filename} {title}").is_ok());
    assert!(validate_template("{displayName}")
        .unwrap_err()
        .contains("unsupported"));
    assert!(validate_template("{title")
        .unwrap_err()
        .contains("unclosed"));
    assert_eq!(template("{title} {title}", &values), "test & one {title}");
}

#[test]
fn xml_and_html_keep_statuses_and_escape_all_guest_text() {
    let names = [PathBuf::from("x<&.test.ts")];
    let results = [fixture()];
    let xml = render_junit(&names, &results);
    assert!(xml.contains("tests=\"3\" failures=\"1\""));
    assert!(xml.contains("skipped=\"1\""));
    assert!(xml.contains("name=\"outer pass &lt;tag&gt;\""));
    assert_eq!(xml.matches("<skipped/>").count(), 1);
    assert!(xml.contains("<failure>&lt;script&gt;alert(1)&lt;/script&gt; &amp; bad</failure>"));
    assert!(!xml.contains('\u{1}'));
    let html = render_html(&names, &results);
    assert!(html.contains("x&lt;&amp;.test.ts"));
    assert!(html.contains("<td>skipped</td>"));
    assert!(html.contains("<td>todo</td>"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!html.contains("<script>"));
}

#[test]
fn html_and_silent_report_load_errors_without_success_fallback() {
    let names = [PathBuf::from("broken.test.ts")];
    let error = crate::cli::file_result(0, &names[0], Err("load <error>".into()), 0.0);
    let html = render_html(&names, &[error.clone()]);
    assert!(html.contains("class=\"error\">load &lt;error&gt;"));
    let silent = render_silent(&names, &[error]);
    assert!(silent.contains("load <error>"));
    let mut passing = fixture();
    passing.failed_file = false;
    assert_eq!(render_silent(&names, &[passing]), "");
    assert!(render_silent(&names, &[fixture()]).contains("outer > fail & bad"));
}

#[test]
fn non_plugin_reporters_keep_output_defaults() {
    assert_eq!(default_output(Reporter::Json), None);
    assert_eq!(default_output(Reporter::Silent), None);
    assert_eq!(
        escape("a\t\n\r\u{0}\u{b}🐕<&\"'"),
        "a\t\n\r🐕&lt;&amp;&quot;&apos;"
    );
}

#[test]
fn typed_silent_flags_reject_garbage() {
    for value in ["1", "true"] {
        assert_eq!(parse_bool("key", value), Ok(true));
    }
    for value in ["0", "false", ""] {
        assert_eq!(parse_bool("key", value), Ok(false));
    }
    assert!(parse_bool("JEST_SILENT_REPORTER_DOTS", "garbage")
        .unwrap_err()
        .contains("requires true, false, 1 or 0"));
}

#[test]
fn parsed_config_reporters_fail_before_the_suite() {
    assert!(validate_config_metadata(&serde_json::json!({"hasReporters": false})).is_ok());
    let error = validate_config_metadata(&serde_json::json!({"hasReporters": true})).unwrap_err();
    assert!(error.contains("does not load config reporters or reporter tuples"));
}

#[test]
fn junit_retains_hook_and_run_level_errors_beside_passing_cases() {
    let names = [PathBuf::from("hooks.test.ts")];
    let mut result = fixture();
    result.failed = 0;
    result.file_message = "hook <failure>".into();
    result.unhandled_errors = vec!["unhandled & error".into()];
    let xml = render_junit(&names, &[result]);
    assert!(xml.contains("errors=\"2\""));
    assert!(xml.contains("<error>hook &lt;failure&gt;</error>"));
    assert!(xml.contains("<error>unhandled &amp; error</error>"));
}

#[test]
fn title_braces_do_not_expand_earlier_template_variables() {
    let values = vars(
        "src/x.ts",
        "literal {classname} {suitename}",
        &["outer".into()],
        "outer",
    );
    assert_eq!(
        template("{classname}|{title}", &values),
        "outer|literal {classname} {suitename}"
    );
}
