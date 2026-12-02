use super::*;

#[test]
fn rejection_hooks_are_optional_during_isolate_startup_and_disposal() {
    crate::runner::init_v8();
    let params = crate::runner::framework_snapshot().create_params();
    let isolate = &mut v8::Isolate::new(params);
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    scope.set_promise_reject_callback(rejected);
    let resolver = v8::PromiseResolver::new(scope).unwrap();
    let reason = v8::Integer::new(scope, 42);
    assert_eq!(resolver.reject(scope, reason.into()), Some(true));
    checkpoint(scope);
    let summary = v8::Object::new(scope);
    finish(scope, summary);
    let promise = resolver.get_promise(scope);
    assert_eq!(promise.state(), v8::PromiseState::Rejected);
    assert_eq!(promise.result(scope).integer_value(scope), Some(42));
    let resolved = v8::PromiseResolver::new(scope).unwrap();
    assert_eq!(resolved.resolve(scope, reason.into()), Some(true));
    assert_eq!(resolved.reject(scope, reason.into()), Some(true));
    assert_eq!(
        resolved.get_promise(scope).state(),
        v8::PromiseState::Fulfilled
    );
}
