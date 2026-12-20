//! Explicit, pinned upstream matcher integrations. Defaults load no plugin code.
const PLUGINS: [(&str, &str); 3] = [
    (
        "TURBO_JEST_EXTENDED",
        include_str!("../vendor/plugin-matchers/extended.js"),
    ),
    (
        "TURBO_JEST_DOM",
        include_str!("../vendor/plugin-matchers/dom.js"),
    ),
    (
        "TURBO_EMOTION",
        include_str!("../vendor/plugin-matchers/emotion.js"),
    ),
];

const CAPTURE_FLAGS: [&str; 8] = [
    "TURBO_JEST_DOM",
    "TURBO_JEST_EXTENDED",
    "TURBO_EMOTION",
    "TURBO_EMOTION_SNAPSHOTS",
    "TURBO_AXE",
    "TURBO_MOCK_EXTENDED",
    "TURBO_WEBSOCKET_MOCK",
    "TURBO_FETCH_MOCK",
];

fn capture_enabled(lookup: &mut dyn FnMut(&str) -> Option<String>) -> bool {
    CAPTURE_FLAGS
        .iter()
        .any(|name| matches!(lookup(name).as_deref(), Some("1" | "true")))
}

/// Capture host flags before guest setup can replace process or mutate its env.
pub(crate) fn append_capture_flag(prelude: &mut String) {
    let active = capture_enabled(&mut |name| std::env::var(name).ok());
    prelude.push_str(&format!(
        "globalThis.__TT_MATCHER_PLUGIN_CAPTURES={active};"
    ));
}

fn enabled(name: &str, value: Option<&str>) -> Result<bool, String> {
    match value {
        None | Some("0" | "false") => Ok(false),
        Some("1" | "true") => Ok(true),
        Some(value) => Err(format!(
            "turbo-test: {name}={value:?}; expected 0, 1, false or true"
        )),
    }
}

/// Install after DOM and host setup, before user setup files. Errors are load errors.
pub(crate) fn install(scope: &mut v8::PinScope) -> Result<(), String> {
    install_with(scope, &mut |name| std::env::var(name).ok())
}

fn install_with(
    scope: &mut v8::PinScope,
    lookup: &mut dyn FnMut(&str) -> Option<String>,
) -> Result<(), String> {
    let snapshots = enabled(
        "TURBO_EMOTION_SNAPSHOTS",
        lookup("TURBO_EMOTION_SNAPSHOTS").as_deref(),
    )?;
    for (name, source) in PLUGINS {
        if selected(name, lookup(name).as_deref(), snapshots)? {
            evaluate(scope, name, source)?;
        }
    }
    install_snapshots(scope, snapshots)
}

fn selected(name: &str, value: Option<&str>, snapshots: bool) -> Result<bool, String> {
    let active = enabled(name, value)?;
    Ok(active || (name == "TURBO_EMOTION" && snapshots))
}

fn install_snapshots(scope: &mut v8::PinScope, snapshots: bool) -> Result<(), String> {
    if !snapshots {
        return Ok(());
    }
    evaluate(
        scope,
        "TURBO_EMOTION_SNAPSHOTS",
        include_str!("plugin_emotion_snapshots.js"),
    )
}

fn evaluate(scope: &mut v8::PinScope, name: &str, source: &str) -> Result<(), String> {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let result = v8::String::new(tc, source)
        .and_then(|code| v8::Script::compile(tc, code, None))
        .and_then(|script| script.run(tc));
    if tc.has_terminated() {
        return Err(installation_error(
            name,
            Some("execution terminated".into()),
        ));
    }
    if result.is_some() {
        return Ok(());
    }
    let message = tc.exception().map(|error| error.to_rust_string_lossy(tc));
    Err(installation_error(name, message))
}

fn installation_error(name: &str, message: Option<String>) -> String {
    let message = message.unwrap_or_else(|| "could not compile pinned plugin bundle".into());
    format!("turbo-test: {name} installation failed: {message}")
}

#[cfg(test)]
#[path = "plugin_matchers_tests.rs"]
mod tests;
