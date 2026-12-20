//! Explicit reporter compatibility. No package discovery or default changes.
use crate::cli::{FileResult, Options, Reporter};
use crate::runner::TestCase;
use std::path::{Path, PathBuf};

const JUNIT_KEYS: &[&str] = &[
    "JEST_SUITE_NAME",
    "JEST_JUNIT_OUTPUT_DIR",
    "JEST_JUNIT_OUTPUT_NAME",
    "JEST_JUNIT_OUTPUT_FILE",
    "JEST_JUNIT_CLASSNAME",
    "JEST_JUNIT_SUITE_NAME",
    "JEST_JUNIT_TITLE",
    "JEST_JUNIT_ANCESTOR_SEPARATOR",
    "JEST_JUNIT_ADD_FILE_ATTRIBUTE",
    "JEST_JUNIT_REPORT_TEST_SUITE_ERRORS",
];
const HTML_KEYS: &[&str] = &[
    "JEST_HTML_REPORTERS_PUBLIC_PATH",
    "JEST_HTML_REPORTERS_FILE_NAME",
    "JEST_HTML_REPORTERS_PAGE_TITLE",
];
const SILENT_KEYS: &[&str] = &[
    "JEST_SILENT_REPORTER_DOTS",
    "JEST_SILENT_REPORTER_SHOW_PATHS",
];

pub fn enabled() -> bool {
    flag_enabled(std::env::var("TURBO_REPORTER_COMPAT").ok().as_deref())
}

fn flag_enabled(value: Option<&str>) -> bool {
    matches!(value, Some("1" | "true"))
}

pub fn parse(name: &str) -> Option<Reporter> {
    parse_enabled(name, enabled())
}

fn parse_enabled(name: &str, enabled: bool) -> Option<Reporter> {
    if !enabled {
        return None;
    }
    match name {
        "junit" | "jest-junit" => Some(Reporter::JestJunit),
        "html" | "jest-html-reporters" => Some(Reporter::Html),
        "silent" | "jest-silent-reporter" => Some(Reporter::Silent),
        "default" | "dot" | "json" | "tap" | "tap-flat" | "verbose" => None,
        _ => Some(Reporter::Unsupported),
    }
}

fn env(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

fn plugin_kind(reporter: Reporter) -> Option<(&'static str, &'static [&'static str])> {
    match reporter {
        Reporter::JestJunit => Some(("JEST_JUNIT_", JUNIT_KEYS)),
        Reporter::Html => Some(("JEST_HTML_REPORTERS_", HTML_KEYS)),
        Reporter::Silent => Some(("JEST_SILENT_REPORTER_", SILENT_KEYS)),
        _ => None,
    }
}

pub fn prepare(opts: &mut Options) -> Result<(), String> {
    if opts.reporter == Reporter::Unsupported {
        return Err("unsupported reporter with TURBO_REPORTER_COMPAT=1".into());
    }
    let Some((prefix, keys)) = plugin_kind(opts.reporter) else {
        return Ok(());
    };
    validate_options(prefix, keys, std::env::vars().map(|(key, _)| key))?;
    validate_kind(opts.reporter)?;
    reject_silent_output(opts)?;
    if opts.output_file.is_none() {
        opts.output_file = default_output(opts.reporter);
    }
    Ok(())
}

/// Reject config reporter options rather than silently ignoring third-party behavior.
pub(crate) fn validate_config_metadata(value: &serde_json::Value) -> Result<(), String> {
    if value["hasReporters"].as_bool() == Some(true) {
        return Err("TURBO_REPORTER_COMPAT does not load config reporters or reporter tuples; remove reporters from config and use explicit --reporter plus documented environment options".into());
    }
    Ok(())
}

fn validate_kind(reporter: Reporter) -> Result<(), String> {
    match reporter {
        Reporter::JestJunit => validate_templates(),
        Reporter::Silent => validate_silent(),
        _ => Ok(()),
    }
}

fn validate_silent() -> Result<(), String> {
    for key in SILENT_KEYS {
        parse_bool(key, &env(key, ""))?;
    }
    Ok(())
}

fn parse_bool(key: &str, value: &str) -> Result<bool, String> {
    match value {
        "" | "0" | "false" => Ok(false),
        "1" | "true" => Ok(true),
        _ => Err(format!("{key} requires true, false, 1 or 0")),
    }
}

fn silent_enabled(key: &str) -> bool {
    parse_bool(key, &env(key, "")).unwrap_or(false)
}

fn reject_silent_output(opts: &Options) -> Result<(), String> {
    if opts.reporter == Reporter::Silent && opts.output_file.is_some() {
        return Err("silent reporter does not support --outputFile".into());
    }
    Ok(())
}

fn validate_options(
    prefix: &str,
    keys: &[&str],
    vars: impl Iterator<Item = String>,
) -> Result<(), String> {
    for key in vars.filter(|key| key.starts_with(prefix)) {
        if !keys.contains(&key.as_str()) {
            return Err(format!(
                "unsupported reporter option {key}; see docs/PLUGIN-REPORTERS.md"
            ));
        }
    }
    Ok(())
}

fn validate_templates() -> Result<(), String> {
    for key in [
        "JEST_JUNIT_CLASSNAME",
        "JEST_JUNIT_TITLE",
        "JEST_JUNIT_SUITE_NAME",
    ] {
        validate_template(&env(key, ""))?;
    }
    for key in [
        "JEST_JUNIT_ADD_FILE_ATTRIBUTE",
        "JEST_JUNIT_REPORT_TEST_SUITE_ERRORS",
    ] {
        let value = env(key, "false");
        if value != "true" && value != "false" {
            return Err(format!("{key} requires true or false"));
        }
    }
    Ok(())
}

fn validate_template(template: &str) -> Result<(), String> {
    let mut rest = template;
    while let Some((_, tail)) = rest.split_once('{') {
        let Some((key, next)) = tail.split_once('}') else {
            return Err("unclosed reporter template placeholder".into());
        };
        if !["classname", "title", "filepath", "filename", "suitename"].contains(&key) {
            return Err(format!(
                "unsupported reporter template placeholder {{{key}}}"
            ));
        }
        rest = next;
    }
    Ok(())
}

pub fn default_output(reporter: Reporter) -> Option<String> {
    let cwd = std::env::current_dir().unwrap_or_default();
    output_path(reporter, |key| std::env::var(key).ok(), &cwd)
}

fn output_path(
    reporter: Reporter,
    get: impl Fn(&str) -> Option<String>,
    cwd: &Path,
) -> Option<String> {
    let path = match reporter {
        Reporter::JestJunit => junit_output(&get),
        Reporter::Html => {
            PathBuf::from(get("JEST_HTML_REPORTERS_PUBLIC_PATH").unwrap_or_else(|| ".".into()))
                .join(
                    get("JEST_HTML_REPORTERS_FILE_NAME")
                        .unwrap_or_else(|| "jest_html_reporters.html".into()),
                )
        }
        _ => return None,
    };
    let root = get("TURBO_ROOT").unwrap_or_else(|| cwd.to_string_lossy().into_owned());
    Some(path.to_string_lossy().replace("<rootDir>", &root))
}

fn junit_output(get: impl Fn(&str) -> Option<String>) -> PathBuf {
    if let Some(path) = get("JEST_JUNIT_OUTPUT_FILE") {
        return path.into();
    }
    PathBuf::from(get("JEST_JUNIT_OUTPUT_DIR").unwrap_or_else(|| ".".into()))
        .join(get("JEST_JUNIT_OUTPUT_NAME").unwrap_or_else(|| "junit.xml".into()))
}

fn escape(text: &str) -> String {
    let clean: String = text.chars().filter(|ch| valid_xml(*ch)).collect();
    crate::cli::xml_esc(&clean)
}

fn valid_xml(ch: char) -> bool {
    matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

fn template(value: &str, vars: &[(&str, String)]) -> String {
    vars.iter().fold(value.to_string(), |text, (key, value)| {
        text.replacen(&format!("{{{key}}}"), value, 1)
    })
}

fn vars(file: &str, title: &str, ancestors: &[String], suite: &str) -> Vec<(&'static str, String)> {
    vec![
        ("filepath", file.into()),
        (
            "filename",
            Path::new(file)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        ),
        ("suitename", suite.into()),
        (
            "classname",
            ancestors.join(&env("JEST_JUNIT_ANCESTOR_SEPARATOR", " ")),
        ),
        ("title", title.into()),
    ]
}

fn skipped(status: &str) -> bool {
    matches!(status, "skipped" | "pending")
}

pub fn render_junit(names: &[PathBuf], res: &[FileResult]) -> String {
    let tests: usize = res
        .iter()
        .flat_map(|r| &r.tests)
        .filter(|case| case.status != "todo")
        .count();
    let failures: u32 = res.iter().map(|r| r.failed).sum();
    let errors: usize = res.iter().map(junit_error_count).sum();
    let suites = res
        .iter()
        .map(|r| junit_suite(&names[r.idx].to_string_lossy(), r))
        .collect::<String>();
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"{}\" tests=\"{tests}\" failures=\"{failures}\" errors=\"{errors}\">{suites}\n</testsuites>", escape(&env("JEST_SUITE_NAME", "jest tests")))
}

fn junit_suite(file: &str, result: &FileResult) -> String {
    if result.tests.is_empty() {
        return junit_load_error(file, result);
    }
    let title = result.tests[0]
        .ancestors
        .first()
        .map_or("undefined", String::as_str);
    let values = vars(file, title, &[], title);
    let name = template(&env("JEST_JUNIT_SUITE_NAME", "{title}"), &values);
    let mut cases = result
        .tests
        .iter()
        .map(|case| junit_case(file, title, case))
        .collect::<String>();
    let extras = extra_errors(result);
    for (name, message) in &extras {
        cases.push_str(&error_case(name, message));
    }
    let pending = result
        .tests
        .iter()
        .filter(|case| skipped(&case.status))
        .count();
    format!("\n<testsuite name=\"{}\" tests=\"{}\" failures=\"{}\" errors=\"{}\" skipped=\"{pending}\" time=\"{}\">{cases}\n</testsuite>", escape(&name), result.tests.iter().filter(|case| case.status != "todo").count(), result.failed, extras.len(), result.dur_ms / 1000.0)
}

fn junit_error_count(result: &FileResult) -> usize {
    if !result.tests.is_empty() {
        return extra_errors(result).len();
    }
    usize::from(result.failed_file && env("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "false") == "true")
}

fn extra_errors(result: &FileResult) -> Vec<(String, String)> {
    let mut errors: Vec<_> = result
        .suite_errors
        .iter()
        .map(|suite| {
            let message = suite
                .errors
                .iter()
                .map(|error| error.message.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            (suite.name.clone(), message)
        })
        .collect();
    if !result.file_message.is_empty() {
        errors.push(("file error".into(), result.file_message.clone()));
    }
    errors.extend(
        result
            .unhandled_errors
            .iter()
            .map(|message| ("unhandled error".into(), message.clone())),
    );
    if result.failed_file && result.failed == 0 && errors.is_empty() {
        errors.push(("file failure".into(), result.line.clone()));
    }
    errors
}

fn error_case(name: &str, message: &str) -> String {
    format!("<testcase classname=\"Test suite failed\" name=\"{}\" time=\"0\"><error>{}</error></testcase>", escape(name), escape(message))
}

fn junit_load_error(file: &str, result: &FileResult) -> String {
    if !result.failed_file || env("JEST_JUNIT_REPORT_TEST_SUITE_ERRORS", "false") != "true" {
        return String::new();
    }
    format!("\n<testsuite name=\"{}\" tests=\"0\" failures=\"0\" errors=\"1\"><testcase classname=\"Test suite failed to run\" name=\"{}\" time=\"0\"><error>{}</error></testcase></testsuite>", escape(file), escape(file), escape(&file_errors(result)))
}

fn junit_case(file: &str, suite: &str, case: &TestCase) -> String {
    let values = vars(file, &case.title, &case.ancestors, suite);
    let class = template(&env("JEST_JUNIT_CLASSNAME", "{classname} {title}"), &values);
    let name = template(&env("JEST_JUNIT_TITLE", "{classname} {title}"), &values);
    let file_attr = if env("JEST_JUNIT_ADD_FILE_ATTRIBUTE", "false") == "true" {
        format!(" file=\"{}\"", escape(file))
    } else {
        String::new()
    };
    format!(
        "\n<testcase classname=\"{}\" name=\"{}\" time=\"{}\"{file_attr}>{}</testcase>",
        escape(&class),
        escape(&name),
        case.duration_ms / 1000.0,
        junit_body(case)
    )
}

fn junit_body(case: &TestCase) -> String {
    if skipped(&case.status) {
        return "<skipped/>".into();
    }
    if case.status != "failed" {
        return String::new();
    }
    let failures: Vec<&str> = case
        .failure_messages
        .iter()
        .flatten()
        .map(String::as_str)
        .collect();
    if failures.is_empty() {
        return format!("<failure>{}</failure>", escape(&case.message));
    }
    failures
        .iter()
        .map(|text| format!("<failure>{}</failure>", escape(text)))
        .collect()
}

pub fn render_html(names: &[PathBuf], res: &[FileResult]) -> String {
    let title = escape(&env("JEST_HTML_REPORTERS_PAGE_TITLE", "Test Report"));
    let sections = res
        .iter()
        .map(|r| html_suite(&names[r.idx].to_string_lossy(), r))
        .collect::<String>();
    format!("<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>{title}</title><body><h1>{title}</h1>{sections}</body></html>")
}

fn html_suite(file: &str, result: &FileResult) -> String {
    let cases = result
        .tests
        .iter()
        .map(|case| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{:.3}</td><td><pre>{}</pre></td></tr>",
                escape(&case.name),
                escape(&case.status),
                case.duration_ms,
                escape(&case.message)
            )
        })
        .collect::<String>();
    let error = if result.failed_file {
        format!(
            "<pre class=\"error\">{}</pre>",
            escape(&file_errors(result))
        )
    } else {
        String::new()
    };
    format!("<section><h2>{}</h2><p>{} passed; {} failed</p>{error}<table><thead><tr><th>Test</th><th>Status</th><th>ms</th><th>Failure</th></tr></thead><tbody>{cases}</tbody></table></section>", escape(file), result.passed, result.failed)
}

pub fn render_silent(names: &[PathBuf], res: &[FileResult]) -> String {
    let mut out = String::new();
    for result in res {
        if silent_enabled("JEST_SILENT_REPORTER_DOTS") {
            out.push('.');
        }
        if result.failed_file {
            out.push_str(&silent_failure(
                &names[result.idx].to_string_lossy(),
                result,
            ));
        }
    }
    if silent_enabled("JEST_SILENT_REPORTER_DOTS") {
        out.push('\n');
    }
    out
}

fn silent_failure(file: &str, result: &FileResult) -> String {
    let path = if !silent_enabled("JEST_SILENT_REPORTER_SHOW_PATHS") {
        String::new()
    } else {
        format!("\n{file}")
    };
    let failures: String = result
        .tests
        .iter()
        .filter(|case| case.status == "failed")
        .map(|case| format!("\n{}\n{}", case.name, case.message))
        .collect();
    format!("{path}{failures}\n{}\n", file_errors(result))
}

fn file_errors(result: &FileResult) -> String {
    let mut messages = vec![result.error_msg.clone(), result.file_message.clone()];
    messages.extend(
        result
            .suite_errors
            .iter()
            .flat_map(|suite| &suite.errors)
            .map(|error| error.message.clone()),
    );
    messages.retain(|message| !message.is_empty());
    messages.join("\n")
}

#[cfg(test)]
#[path = "plugin_reporters_tests.rs"]
mod tests;
