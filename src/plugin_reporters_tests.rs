use super::*;
use crate::runner::TestReport;
use std::sync::{Mutex, MutexGuard};

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct ReporterEnv {
    saved: Vec<(String, String)>,
    _lock: MutexGuard<'static, ()>,
}

fn reporter_key(key: &str) -> bool {
    key == "JEST_SUITE_NAME"
        || [
            "JEST_JUNIT_",
            "JEST_HTML_REPORTERS_",
            "JEST_SILENT_REPORTER_",
        ]
        .iter()
        .any(|prefix| key.starts_with(prefix))
}

impl ReporterEnv {
    fn new() -> Self {
        let lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let saved: Vec<_> = std::env::vars()
            .filter(|(key, _)| reporter_key(key))
            .collect();
        for (key, _) in &saved {
            std::env::remove_var(key);
        }
        Self { saved, _lock: lock }
    }

    fn set(&self, key: &str, value: &str) {
        assert!(reporter_key(key), "do not mutate unrelated runner flags");
        std::env::set_var(key, value);
    }
}

impl Drop for ReporterEnv {
    fn drop(&mut self) {
        for (key, _) in std::env::vars().filter(|(key, _)| reporter_key(key)) {
            std::env::remove_var(key);
        }
        for (key, value) in &self.saved {
            std::env::set_var(key, value);
        }
    }
}

fn options(reporter: Reporter, output: Option<&str>) -> Options {
    let mut opts = crate::cli::parse_args(["x.test.ts".to_string()], 1);
    opts.reporter = reporter;
    opts.output_file = output.map(str::to_string);
    opts
}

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
    let _env = ReporterEnv::new();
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
    let _env = ReporterEnv::new();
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
    let _env = ReporterEnv::new();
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
    let _env = ReporterEnv::new();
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
    let _env = ReporterEnv::new();
    let names = [PathBuf::from("broken.test.ts")];
    let error = crate::cli::file_result(0, &names[0], Err("load <error>".into()), 0.0);
    let html = render_html(&names, std::slice::from_ref(&error));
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
    let _env = ReporterEnv::new();
    assert_eq!(default_output(Reporter::Json), None);
    assert_eq!(default_output(Reporter::Silent), None);
    assert_eq!(
        escape("a\t\n\r\u{0}\u{b}🐕<&\"'"),
        "a\t\n\r🐕&lt;&amp;&quot;&apos;"
    );
}

#[test]
fn typed_silent_flags_reject_garbage() {
    let _env = ReporterEnv::new();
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
    let _env = ReporterEnv::new();
    assert!(validate_config_metadata(&serde_json::json!({"hasReporters": false})).is_ok());
    let error = validate_config_metadata(&serde_json::json!({"hasReporters": true})).unwrap_err();
    assert!(error.contains("does not load config reporters or reporter tuples"));
}

#[test]
fn junit_retains_hook_and_run_level_errors_beside_passing_cases() {
    let _env = ReporterEnv::new();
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
    let _env = ReporterEnv::new();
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

#[test]
fn flags_and_all_reporter_aliases_keep_old_defaults_without_env_mutation() {
    let _env = ReporterEnv::new();
    for value in [None, Some("0"), Some("false"), Some(""), Some("garbage")] {
        assert!(!flag_enabled(value));
    }
    for value in [Some("1"), Some("true")] {
        assert!(flag_enabled(value));
    }
    assert_eq!(
        enabled(),
        flag_enabled(std::env::var("TURBO_REPORTER_COMPAT").ok().as_deref())
    );
    assert_eq!(parse("html"), parse_enabled("html", enabled()));
    for name in ["default", "dot", "json", "tap", "tap-flat", "verbose"] {
        assert_eq!(parse_enabled(name, true), None);
    }
    for (reporter, prefix) in [
        (Reporter::JestJunit, "JEST_JUNIT_"),
        (Reporter::Html, "JEST_HTML_REPORTERS_"),
        (Reporter::Silent, "JEST_SILENT_REPORTER_"),
    ] {
        assert_eq!(plugin_kind(reporter).unwrap().0, prefix);
    }
    assert!(plugin_kind(Reporter::Default).is_none());
    assert!(validate_config_metadata(&serde_json::json!({})).is_ok());
    assert!(validate_config_metadata(&serde_json::json!({"hasReporters": null})).is_ok());
}

#[test]
fn preparation_covers_each_reporter_and_cli_output_precedence() {
    let env = ReporterEnv::new();
    assert!(prepare(&mut options(Reporter::Default, None)).is_ok());
    assert!(prepare(&mut options(Reporter::Unsupported, None))
        .unwrap_err()
        .contains("unsupported reporter"));
    env.set("JEST_JUNIT_OUTPUT_FILE", "environment.xml");
    let mut junit = options(Reporter::JestJunit, None);
    prepare(&mut junit).unwrap();
    assert_eq!(junit.output_file.as_deref(), Some("environment.xml"));
    let mut explicit = options(Reporter::JestJunit, Some("cli.xml"));
    prepare(&mut explicit).unwrap();
    assert_eq!(explicit.output_file.as_deref(), Some("cli.xml"));
    env.set("JEST_HTML_REPORTERS_PUBLIC_PATH", "reports");
    env.set("JEST_HTML_REPORTERS_FILE_NAME", "tests.html");
    let mut html = options(Reporter::Html, None);
    prepare(&mut html).unwrap();
    assert_eq!(
        html.output_file.as_deref().map(Path::new),
        Some(Path::new("reports/tests.html"))
    );
    let mut silent = options(Reporter::Silent, None);
    prepare(&mut silent).unwrap();
    assert_eq!(silent.output_file, None);
    assert!(prepare(&mut options(Reporter::Silent, Some("out")))
        .unwrap_err()
        .contains("does not support --outputFile"));
    assert!(reject_silent_output(&options(Reporter::Default, Some("out"))).is_ok());
}

#[test]
fn preparation_rejects_all_invalid_option_families_before_work() {
    let env = ReporterEnv::new();
    env.set("JEST_JUNIT_UNIQUE_OUTPUT_NAME", "true");
    assert!(prepare(&mut options(Reporter::JestJunit, None))
        .unwrap_err()
        .contains("UNIQUE_OUTPUT_NAME"));
    std::env::remove_var("JEST_JUNIT_UNIQUE_OUTPUT_NAME");
    env.set("JEST_JUNIT_TITLE", "{unknown}");
    assert!(prepare(&mut options(Reporter::JestJunit, None))
        .unwrap_err()
        .contains("unsupported reporter template"));
    env.set("JEST_JUNIT_TITLE", "{title");
    assert!(prepare(&mut options(Reporter::JestJunit, None))
        .unwrap_err()
        .contains("unclosed"));
    env.set("JEST_JUNIT_TITLE", "{title}");
    env.set("JEST_JUNIT_ADD_FILE_ATTRIBUTE", "garbage");
    assert!(prepare(&mut options(Reporter::JestJunit, None))
        .unwrap_err()
        .contains("ADD_FILE_ATTRIBUTE requires"));
    env.set("JEST_JUNIT_ADD_FILE_ATTRIBUTE", "true");
    env.set("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "garbage");
    assert!(prepare(&mut options(Reporter::JestJunit, None))
        .unwrap_err()
        .contains("REPORT_TEST_SUITE_ERRORS requires"));
    env.set("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "true");
    assert!(prepare(&mut options(Reporter::JestJunit, None)).is_ok());
    env.set("JEST_HTML_REPORTERS_OPEN_REPORT", "true");
    assert!(prepare(&mut options(Reporter::Html, None))
        .unwrap_err()
        .contains("OPEN_REPORT"));
    env.set("JEST_SILENT_REPORTER_DOTS", "bad");
    assert!(prepare(&mut options(Reporter::Silent, None))
        .unwrap_err()
        .contains("DOTS requires"));
    env.set("JEST_SILENT_REPORTER_DOTS", "false");
    env.set("JEST_SILENT_REPORTER_SHOW_PATHS", "bad");
    assert!(prepare(&mut options(Reporter::Silent, None))
        .unwrap_err()
        .contains("SHOW_PATHS requires"));
}

#[test]
fn output_paths_cover_fallbacks_root_tokens_and_absolute_override() {
    let _env = ReporterEnv::new();
    let cwd = Path::new("/repo");
    let empty = |_: &str| None;
    assert_eq!(
        output_path(Reporter::JestJunit, empty, cwd)
            .as_deref()
            .map(Path::new),
        Some(Path::new("./junit.xml"))
    );
    assert_eq!(
        output_path(Reporter::Html, empty, cwd)
            .as_deref()
            .map(Path::new),
        Some(Path::new("./jest_html_reporters.html"))
    );
    assert_eq!(output_path(Reporter::Default, empty, cwd), None);
    let values = [
        ("JEST_JUNIT_OUTPUT_DIR", "<rootDir>/xml"),
        ("JEST_JUNIT_OUTPUT_NAME", "custom.xml"),
    ];
    let get = |key: &str| {
        values
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.to_string())
    };
    assert_eq!(
        output_path(Reporter::JestJunit, get, cwd)
            .as_deref()
            .map(Path::new),
        Some(Path::new("/repo/xml/custom.xml"))
    );
    let values = [
        ("TURBO_ROOT", "/chosen"),
        ("JEST_JUNIT_OUTPUT_FILE", "<rootDir>/direct.xml"),
        ("JEST_JUNIT_OUTPUT_DIR", "ignored"),
    ];
    let get = |key: &str| {
        values
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.to_string())
    };
    assert_eq!(
        output_path(Reporter::JestJunit, get, cwd)
            .as_deref()
            .map(Path::new),
        Some(Path::new("/chosen/direct.xml"))
    );
    let values = [
        ("JEST_HTML_REPORTERS_PUBLIC_PATH", "/html"),
        ("JEST_HTML_REPORTERS_FILE_NAME", "custom.html"),
    ];
    let get = |key: &str| {
        values
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.to_string())
    };
    assert_eq!(
        output_path(Reporter::Html, get, cwd)
            .as_deref()
            .map(Path::new),
        Some(Path::new("/html/custom.html"))
    );
    assert!(default_output(Reporter::JestJunit)
        .unwrap()
        .ends_with("junit.xml"));
    assert!(default_output(Reporter::Html)
        .unwrap()
        .ends_with("jest_html_reporters.html"));
}

#[test]
fn xml_character_and_template_boundaries_are_not_silently_reinterpreted() {
    let _env = ReporterEnv::new();
    for ch in [
        '\t',
        '\n',
        '\r',
        ' ',
        '\u{d7ff}',
        '\u{e000}',
        '\u{fffd}',
        '\u{10000}',
        '\u{10ffff}',
    ] {
        assert!(valid_xml(ch));
    }
    for ch in [
        '\0', '\u{8}', '\u{b}', '\u{c}', '\u{e}', '\u{1f}', '\u{fffe}', '\u{ffff}',
    ] {
        assert!(!valid_xml(ch));
    }
    assert_eq!(escape("<&\"'>&\0"), "&lt;&amp;&quot;&apos;&gt;&amp;");
    assert_eq!(template("literal", &[]), "literal");
    assert!(validate_template("literal }").is_ok());
    assert!(validate_template("{filepath}/{filename}/{suitename}/{classname}/{title}").is_ok());
    let variables = vars("/", "title", &[], "suite");
    assert_eq!(template("{filename}:{classname}", &variables), ":");
}

#[test]
fn junit_cases_cover_custom_templates_file_attrs_and_every_status() {
    let env = ReporterEnv::new();
    let mut case = fixture().tests.remove(0);
    assert!(junit_body(&case).is_empty());
    for status in ["skipped", "pending"] {
        case.status = status.into();
        assert_eq!(junit_body(&case), "<skipped/>");
    }
    case.status = "todo".into();
    assert!(junit_body(&case).is_empty());
    case.status = "failed".into();
    case.message = "failure <message>".into();
    case.failure_messages = vec![None];
    assert_eq!(
        junit_body(&case),
        "<failure>failure &lt;message&gt;</failure>"
    );
    case.failure_messages = vec![Some("stack <one>".into()), None, Some("stack & two".into())];
    assert_eq!(
        junit_body(&case),
        "<failure>stack &lt;one&gt;</failure><failure>stack &amp; two</failure>"
    );
    env.set("JEST_JUNIT_ANCESTOR_SEPARATOR", "/");
    env.set("JEST_JUNIT_TITLE", "{filename}:{classname}:{title}");
    env.set("JEST_JUNIT_CLASSNAME", "{suitename}");
    env.set("JEST_JUNIT_ADD_FILE_ATTRIBUTE", "true");
    case.ancestors = vec!["outer".into(), "inner".into()];
    let xml = junit_case("dir/x.ts", "suite <&>", &case);
    assert!(xml.contains("classname=\"suite &lt;&amp;&gt;\""));
    assert!(xml.contains("file=\"dir/x.ts\""));
    assert!(xml.contains("name=\"x.ts:outer/inner:pass &lt;tag&gt;\""));
    env.set("JEST_JUNIT_ADD_FILE_ATTRIBUTE", "false");
    assert!(!junit_case("x.ts", "suite", &case).contains(" file="));
}

#[test]
fn junit_empty_load_error_and_file_suite_counters_cover_edge_states() {
    let env = ReporterEnv::new();
    let names = [PathBuf::from("x.ts")];
    assert!(render_junit(&[], &[]).contains("tests=\"0\" failures=\"0\" errors=\"0\""));
    let mut result = crate::cli::file_result(0, &names[0], Err("load <bad>".into()), 0.0);
    assert_eq!(junit_error_count(&result), 0);
    assert!(junit_load_error("x.ts", &result).is_empty());
    env.set("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "true");
    assert_eq!(junit_error_count(&result), 1);
    let xml = render_junit(&names, &[result.clone()]);
    assert!(xml.contains("errors=\"1\""));
    assert!(xml.contains("<error>load &lt;bad&gt;</error>"));
    result.failed_file = false;
    assert_eq!(junit_error_count(&result), 0);
    assert!(junit_load_error("x.ts", &result).is_empty());
    let mut result = fixture();
    result.tests[0].ancestors.clear();
    env.set("JEST_SUITE_NAME", "root <&>");
    env.set("JEST_JUNIT_SUITE_NAME", "{filename}:{title}");
    let xml = render_junit(&names, &[result]);
    assert!(xml.contains("name=\"root &lt;&amp;&gt;\""));
    assert!(xml.contains("name=\"x.ts:undefined\""));
}

#[test]
fn hook_file_and_run_errors_cover_fallback_and_messages_without_false_success() {
    let _env = ReporterEnv::new();
    let mut result = fixture();
    assert!(extra_errors(&result).is_empty());
    result.failed = 0;
    assert_eq!(
        extra_errors(&result),
        vec![("file failure".into(), result.line.clone())]
    );
    result.failed_file = false;
    assert!(extra_errors(&result).is_empty());
    result.failed_file = true;
    result.file_message = "file <error>".into();
    result.error_msg = "load & error".into();
    result.suite_errors = vec![crate::runner::SuiteError {
        name: "hook".into(),
        errors: vec![crate::failure::ErrorInfo {
            message: "hook error".into(),
            ..Default::default()
        }],
        ..Default::default()
    }];
    result.unhandled_errors = vec!["run error".into()];
    assert_eq!(extra_errors(&result).len(), 3);
    assert_eq!(junit_error_count(&result), 3);
    let messages = file_errors(&result);
    assert!(messages.contains("file <error>"));
    assert!(messages.contains("load & error"));
    assert!(messages.contains("hook error"));
    let xml = junit_suite("x.ts", &result);
    assert!(xml.contains("errors=\"3\""));
    assert!(xml.contains("name=\"hook\""));
    assert!(xml.contains("<error>run error</error>"));
    result.suite_errors[0].errors.clear();
    assert_eq!(extra_errors(&result)[0], ("hook".into(), "".into()));
}

#[test]
fn html_covers_empty_files_custom_titles_and_passing_case_markup() {
    let env = ReporterEnv::new();
    env.set("JEST_HTML_REPORTERS_PAGE_TITLE", "custom <title> & name");
    let html = render_html(&[], &[]);
    assert!(html.contains("<title>custom &lt;title&gt; &amp; name</title>"));
    let mut result = fixture();
    result.tests.clear();
    result.failed_file = false;
    let empty = html_suite("file <name>", &result);
    assert!(empty.contains("<tbody></tbody>"));
    assert!(!empty.contains("class=\"error\""));
    result.tests = fixture().tests;
    let cases = html_suite("file", &result);
    assert!(cases.contains("<td>passed</td>"));
    assert!(cases.contains("<td>failed</td>"));
}

#[test]
fn silent_covers_typed_flags_paths_dots_empty_suites_and_real_failure_text() {
    let env = ReporterEnv::new();
    let names = [PathBuf::from("file.ts")];
    let mut passing = fixture();
    passing.failed_file = false;
    assert!(render_silent(&[], &[]).is_empty());
    assert!(render_silent(&names, &[passing.clone()]).is_empty());
    env.set("JEST_SILENT_REPORTER_DOTS", "true");
    assert_eq!(render_silent(&names, &[passing.clone()]), ".\n");
    assert_eq!(render_silent(&[], &[]), "\n");
    env.set("JEST_SILENT_REPORTER_DOTS", "false");
    env.set("JEST_SILENT_REPORTER_SHOW_PATHS", "true");
    let failed = render_silent(&names, &[fixture()]);
    assert!(failed.contains("file.ts"));
    assert!(failed.contains("outer > fail & bad"));
    assert!(!failed.contains("outer > pass <tag>"));
    env.set("JEST_SILENT_REPORTER_SHOW_PATHS", "false");
    assert!(!render_silent(&names, &[fixture()]).contains("file.ts"));
    env.set("JEST_SILENT_REPORTER_DOTS", "garbage");
    assert!(!silent_enabled("JEST_SILENT_REPORTER_DOTS"));
    passing.tests.clear();
    assert!(render_silent(&names, &[passing]).is_empty());
}
