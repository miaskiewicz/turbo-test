use super::*;

fn with_scope(f: impl FnOnce(&mut v8::PinScope)) {
    crate::runner::init_v8();
    let snapshot = crate::runner::framework_snapshot();
    let isolate = &mut v8::Isolate::new(snapshot.create_params());
    let _guard = turbo_dom_browser_env::browser_env::activate_isolate(isolate);
    v8::scope!(let scope, isolate);
    let context = snapshot.new_context(scope, false);
    let scope = &mut v8::ContextScope::new(scope, context);
    f(scope);
    turbo_dom_browser_env::browser_env::reset_isolate(scope);
}

fn checked(scope: &mut v8::PinScope, source: &str) {
    evaluate(scope, "UNIT_CHECK", source).unwrap();
}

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

#[test]
fn selection_is_explicit_except_for_snapshot_implied_emotion_support() {
    assert_eq!(selected("TURBO_JEST_DOM", None, false), Ok(false));
    assert_eq!(selected("TURBO_JEST_DOM", None, true), Ok(false));
    assert_eq!(selected("TURBO_EMOTION", None, false), Ok(false));
    assert_eq!(selected("TURBO_EMOTION", Some("false"), true), Ok(true));
    assert_eq!(selected("TURBO_JEST_DOM", Some("1"), false), Ok(true));
    assert_eq!(selected("TURBO_EMOTION", Some("true"), false), Ok(true));
    assert_eq!(selected("TURBO_EMOTION", Some("1"), true), Ok(true));
    assert!(selected("TURBO_EMOTION", Some("bad"), true).is_err());
}

#[test]
fn host_environment_adapter_keeps_the_existing_framework_usable() {
    with_scope(|scope| {
        install(scope).unwrap();
        checked(scope, "expect(3).toBeOneOf([2, 3]);");
    });
}

#[test]
fn disabled_installation_keeps_default_expect_and_creates_no_plugin_state() {
    with_scope(|scope| {
        install_with(scope, &mut |_| None).unwrap();
        install_snapshots(scope, false).unwrap();
        checked(
            scope,
            r#"
            if (globalThis.__ttPinnedMatcherInstalled !== undefined) throw Error('plugin loaded while off');
            if (typeof expect.toBeEven !== 'undefined') throw Error('default matcher changed');
            expect(3).toBeOneOf([2, 3]);
        "#,
        );
    });
}

#[test]
fn invalid_flags_fail_before_running_user_code() {
    with_scope(|scope| {
        let error = install_with(scope, &mut |name| {
            (name == "TURBO_EMOTION_SNAPSHOTS").then(|| "invalid".into())
        })
        .unwrap_err();
        assert!(error.contains("TURBO_EMOTION_SNAPSHOTS"));
        let error = install_with(scope, &mut |name| {
            (name == "TURBO_JEST_DOM").then(|| "invalid".into())
        })
        .unwrap_err();
        assert!(error.contains("TURBO_JEST_DOM"));
        checked(scope, "if (globalThis.__ttPinnedMatcherInstalled !== undefined) throw Error('invalid flag installed code');");
    });
}

#[test]
fn selected_real_matcher_bundles_install_and_repeated_install_is_idempotent() {
    with_scope(|scope| {
        let mut flags = |name: &str| (name != "TURBO_EMOTION_SNAPSHOTS").then(|| "1".into());
        install_with(scope, &mut flags).unwrap();
        install_with(scope, &mut flags).unwrap();
        checked(
            scope,
            r#"
            expect(4).toBeEven();
            expect({n:4}).toEqual({n:expect.toBeEven()});
            if (typeof expect.toBeInTheDocument !== 'function') throw Error('DOM matchers missing');
            if (typeof expect.toHaveStyleRule !== 'function') throw Error('Emotion matcher missing');
            if (globalThis.__ttPinnedMatcherInstalled.emotionSnapshots) throw Error('snapshot activated implicitly');
        "#,
        );
    });
}

#[test]
fn snapshots_imply_emotion_but_keep_other_matcher_families_off() {
    with_scope(|scope| {
        install_with(scope, &mut |name| {
            (name == "TURBO_EMOTION_SNAPSHOTS").then(|| "true".into())
        })
        .unwrap();
        checked(
            scope,
            r#"
            if (!globalThis.__ttPinnedMatcherInstalled.emotionSnapshots) throw Error('snapshot serializer missing');
            if (globalThis.__ttPinnedMatcherInstalled.dom) throw Error('DOM matchers activated implicitly');
            if (globalThis.__ttPinnedMatcherInstalled.extended) throw Error('extended matchers activated implicitly');
        "#,
        );
    });
}

#[test]
fn installation_surfaces_real_matcher_registration_errors() {
    with_scope(|scope| {
        checked(
            scope,
            "expect.extend = () => { throw Error('registration denied'); };",
        );
        let error = install_with(scope, &mut |name| {
            (name == "TURBO_JEST_DOM").then(|| "1".into())
        })
        .unwrap_err();
        assert!(error.contains("TURBO_JEST_DOM installation failed"));
        assert!(error.contains("registration denied"));
    });
}

#[test]
fn snapshot_setup_reports_missing_prerequisites_instead_of_succeeding() {
    with_scope(|scope| {
        let error = install_snapshots(scope, true).unwrap_err();
        assert!(error.contains("TURBO_EMOTION_SNAPSHOTS installation failed"));
        assert!(error.contains("TypeError"));
    });
}

#[test]
fn evaluation_preserves_success_syntax_and_runtime_errors() {
    with_scope(|scope| {
        checked(scope, "globalThis.pluginState = 42;");
        checked(
            scope,
            "if (globalThis.pluginState !== 42) throw Error('state lost');",
        );
        let syntax = evaluate(scope, "SYNTAX_FLAG", "const = ;").unwrap_err();
        assert!(syntax.contains("SYNTAX_FLAG installation failed: SyntaxError"));
        let thrown =
            evaluate(scope, "THROW_FLAG", "throw new Error('plugin sentinel');").unwrap_err();
        assert!(thrown.contains("THROW_FLAG installation failed: Error: plugin sentinel"));
        checked(
            scope,
            "if (globalThis.pluginState !== 42) throw Error('exception poisoned context');",
        );
    });
}

#[test]
fn termination_without_a_guest_exception_reports_failure_and_is_recoverable() {
    with_scope(|scope| {
        let callback = v8::Function::new(
            scope,
            |scope: &mut v8::PinScope, _: v8::FunctionCallbackArguments, _: v8::ReturnValue| {
                scope.terminate_execution();
            },
        )
        .unwrap();
        let name = v8::String::new(scope, "stopPlugin").unwrap();
        let global = scope.get_current_context().global(scope);
        global.set(scope, name.into(), callback.into()).unwrap();
        let result = evaluate(scope, "STOP_FLAG", "stopPlugin(); for (;;) {}");
        scope.cancel_terminate_execution();
        let error = result.unwrap_err();
        assert_eq!(
            error,
            "turbo-test: STOP_FLAG installation failed: execution terminated"
        );
        checked(scope, "1 + 1");
    });
}

#[test]
fn host_capture_requires_an_explicit_supported_matcher_flag() {
    assert!(!capture_enabled(&mut |_| None));
    for value in ["0", "false", "", "yes", "TRUE"] {
        assert!(!capture_enabled(&mut |_| Some(value.into())));
    }
    for target in CAPTURE_FLAGS {
        for value in ["1", "true"] {
            assert!(capture_enabled(
                &mut |name| (name == target).then(|| value.into())
            ));
        }
    }
}

#[test]
fn host_capture_prelude_is_installed_before_guest_process_changes() {
    with_scope(|scope| {
        let mut prelude = String::new();
        append_capture_flag(&mut prelude);
        assert!(prelude.starts_with("globalThis.__TT_MATCHER_PLUGIN_CAPTURES="));
        checked(scope, &prelude);
        checked(scope, "if (typeof __TT_MATCHER_PLUGIN_CAPTURES !== 'boolean') throw Error('host flag missing');");
    });
}

#[test]
fn installation_diagnostics_preserve_reported_and_absent_exception_messages() {
    assert_eq!(
        installation_error("MISSING", None),
        "turbo-test: MISSING installation failed: could not compile pinned plugin bundle"
    );
    assert_eq!(
        installation_error("REPORTED", Some("Error: original detail".into())),
        "turbo-test: REPORTED installation failed: Error: original detail"
    );
}
