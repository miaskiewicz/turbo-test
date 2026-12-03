use super::*;
use serde_json::json;

fn with_scope(f: impl FnOnce(&mut v8::PinScope)) {
    crate::runner::init_v8();
    let isolate = &mut v8::Isolate::new(crate::runner::framework_snapshot().create_params());
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    f(&mut v8::ContextScope::new(scope, context));
}
fn run<'s>(scope: &mut v8::PinScope<'s, '_>, code: &str) -> Option<v8::Local<'s, v8::Value>> {
    let source = v8::String::new(scope, code).unwrap();
    v8::Script::compile(scope, source, None)?.run(scope)
}
fn bind(scope: &mut v8::PinScope, name: &str, callback: impl v8::MapFnTo<v8::FunctionCallback>) {
    let key = v8::String::new(scope, name).unwrap();
    let function = v8::Function::new(scope, callback).unwrap();
    scope
        .get_current_context()
        .global(scope)
        .set(scope, key.into(), function.into());
}

#[test]
fn depth_limit_unwinds_without_poisoning_future_requests() {
    let state = Rc::new(State::default());
    state.depth.set(31);
    let depth = RequestDepth::enter(Rc::clone(&state)).unwrap();
    assert!(RequestDepth::enter(Rc::clone(&state))
        .err()
        .unwrap()
        .contains("nesting limit"));
    assert_eq!(state.depth.get(), 32);
    drop(depth);
    assert_eq!(state.depth.get(), 31);
    drop(RequestDepth::enter(Rc::clone(&state)).unwrap());
    assert_eq!(state.depth.get(), 31);
}

#[test]
fn retained_responses_validate_status_duplicates_and_capacity() {
    let state = State::default();
    assert!(state
        .retain_response(json!({"id":1,"ok":"yes"}))
        .unwrap_err()
        .contains("invalid"));
    state.retain_response(json!({"id":1,"ok":true})).unwrap();
    assert!(state
        .retain_response(json!({"id":1,"ok":false}))
        .unwrap_err()
        .contains("duplicate"));
    assert_eq!(
        take_response(&state, 1).unwrap().unwrap(),
        r#"{"id":1,"ok":false}"#
    );
    for id in 0..32 {
        state.retain_response(json!({"id":id,"ok":true})).unwrap();
    }
    assert!(state
        .retain_response(json!({"id":33,"ok":true}))
        .unwrap_err()
        .contains("nesting limit"));
    state.invalidate();
    assert!(state.responses.borrow().is_empty());
    assert!(ensure_generation(&state, 0)
        .unwrap_err()
        .contains("invalidated"));
}

#[test]
fn request_frames_cannot_impersonate_worker_events() {
    assert!(message(r#"{"event":"callback"}"#)
        .unwrap_err()
        .contains("cannot contain an event"));
    let event = json!({"event":"callback","call":7});
    assert!(validate_callback_response(
        &event,
        &json!({"event":"callbackResult","call":8,"ok":true})
    )
    .unwrap_err()
    .contains("invalid response"));
    assert!(
        validate_callback_response(&event, &json!({"event":"callbackResult","call":7,"ok":0}))
            .unwrap_err()
            .contains("invalid status")
    );
    assert!(validate_callback_response(
        &event,
        &json!({"event":"callbackResult","call":7,"ok":false})
    )
    .is_ok());
}

#[test]
fn invalid_event_handlers_leave_no_pending_exception() {
    with_scope(|scope| {
        let state = State::default();
        let event = json!({"event":"callback","call":7});
        assert!(
            dispatch_event(scope, &state, 0, &json!({"event":"unknown"}))
                .unwrap_err()
                .contains("unknown event")
        );
        run(
            scope,
            "globalThis.__ttLegacyAddonEvent = () => { throw Error('handler failure'); }",
        )
        .unwrap();
        assert!(call_event(scope, &event)
            .unwrap_err()
            .contains("handler threw"));
        assert!(run(scope, "1+1").unwrap().is_int32());
        bind(scope, "closeBridge", native_request);
        run(scope, r#"globalThis.__ttLegacyAddonEvent = () => { closeBridge('{"op":"__close"}'); return '{"event":"callbackResult","call":7,"ok":true}'; }"#).unwrap();
        let shared = worker(scope);
        assert!(
            dispatch_event(scope, &shared, shared.generation.get(), &event)
                .unwrap_err()
                .contains("changed during callback")
        );
    });
}

#[test]
fn native_error_brand_and_explicit_close_do_not_start_workers() {
    with_scope(|scope| {
        bind(scope, "isNativeError", native_is_error);
        bind(scope, "closeBridge", native_request);
        let result = run(scope, r#"isNativeError(new Error('x')) && !isNativeError({message:'x'}) && JSON.parse(closeBridge('{"op":"__close"}')).value === true"#).unwrap();
        assert!(result.is_true());
        assert!(worker(scope).transport.borrow().is_none());
    });
}
