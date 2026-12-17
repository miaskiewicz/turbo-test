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
    let snapshots = enabled(
        "TURBO_EMOTION_SNAPSHOTS",
        std::env::var("TURBO_EMOTION_SNAPSHOTS").ok().as_deref(),
    )?;
    for (name, source) in PLUGINS {
        if selected(name, snapshots)? {
            evaluate(scope, name, source)?;
        }
    }
    install_snapshots(scope, snapshots)
}

fn selected(name: &str, snapshots: bool) -> Result<bool, String> {
    let active = enabled(name, std::env::var(name).ok().as_deref())?;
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
    if result.is_some() {
        return Ok(());
    }
    let message = tc
        .exception()
        .map(|error| error.to_rust_string_lossy(tc))
        .unwrap_or_else(|| "could not compile pinned plugin bundle".into());
    Err(format!("turbo-test: {name} installation failed: {message}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_require_an_explicit_supported_value() {
        for value in [None, Some("0"), Some("false")] {
            assert_eq!(enabled("FLAG", value), Ok(false));
        }
        for value in [Some("1"), Some("true")] {
            assert_eq!(enabled("FLAG", value), Ok(true));
        }
        for value in ["", "yes", "TRUE", "2"] {
            assert!(enabled("FLAG", Some(value)).unwrap_err().contains("FLAG"));
        }
    }
}
