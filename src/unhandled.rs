//! V8 rejection events route through the owning test realm, including foreign VM Promises.
use std::rc::Rc;

struct Hooks {
    event: v8::Global<v8::Function>,
    checkpoint: v8::Global<v8::Function>,
    summary: v8::Global<v8::Function>,
}

fn function(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    name: &str,
) -> v8::Global<v8::Function> {
    let global = v8::Local::new(scope, global);
    let name = v8::String::new(scope, name).unwrap();
    let value = global.get(scope, name.into()).unwrap();
    let function = v8::Local::<v8::Function>::try_from(value).unwrap();
    v8::Global::new(scope, function)
}

pub(crate) fn install(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    let hooks = Hooks {
        event: function(scope, global, "__ttPromiseRejection"),
        checkpoint: function(scope, global, "__ttFlushUnhandledRejections"),
        summary: function(scope, global, "__ttUnhandledSummary"),
    };
    // Isolate slots are drained before V8 disposal, so these Globals cannot outlive their heap.
    scope.set_slot(Rc::new(hooks));
    scope.set_promise_reject_callback(rejected);
}

extern "C" fn rejected(message: v8::PromiseRejectMessage) {
    let event = match message.get_event() {
        v8::PromiseRejectEvent::PromiseRejectWithNoHandler => 0,
        v8::PromiseRejectEvent::PromiseHandlerAddedAfterReject => 1,
        _ => return,
    };
    v8::callback_scope!(unsafe scope, &message);
    let Some(hooks) = scope.get_slot::<Rc<Hooks>>().cloned() else {
        return;
    };
    let callback = v8::Local::new(scope, &hooks.event);
    let event = v8::Integer::new(scope, event);
    let reason = message
        .get_value()
        .unwrap_or_else(|| v8::undefined(scope).into());
    let owner = scope.get_continuation_preserved_embedder_data();
    let receiver = v8::undefined(scope).into();
    let _ = callback.call(
        scope,
        receiver,
        &[event.into(), message.get_promise().into(), reason, owner],
    );
}

pub(crate) fn checkpoint(scope: &mut v8::PinScope) {
    let Some(hooks) = scope.get_slot::<Rc<Hooks>>().cloned() else {
        return;
    };
    let callback = v8::Local::new(scope, &hooks.checkpoint);
    let receiver = v8::undefined(scope).into();
    let _ = callback.call(scope, receiver, &[]);
}

pub(crate) fn finish(scope: &mut v8::PinScope, summary: v8::Local<v8::Object>) {
    let Some(hooks) = scope.get_slot::<Rc<Hooks>>().cloned() else {
        return;
    };
    let callback = v8::Local::new(scope, &hooks.summary);
    let receiver = v8::undefined(scope).into();
    let _ = callback.call(scope, receiver, &[summary.into()]);
}

#[cfg(test)]
#[path = "unhandled_tests.rs"]
mod tests;
