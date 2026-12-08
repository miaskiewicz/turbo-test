use super::*;

#[test]
fn missing_cache_reports_failure_without_publishing_bytes() {
    crate::runner::init_v8();
    let isolate = &mut v8::Isolate::new(Default::default());
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let function = v8::Function::new(
        scope,
        |_: &mut v8::PinScope, _: v8::FunctionCallbackArguments, _: v8::ReturnValue| {},
    )
    .unwrap();
    assert!(write_cache(scope, function, None).is_some());
    assert!(property(scope, function.into(), "cachedDataProduced")
        .unwrap()
        .is_false());
    assert!(property(scope, function.into(), "cachedData")
        .unwrap()
        .is_undefined());
}
