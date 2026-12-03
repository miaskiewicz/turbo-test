//! Isolate-owned legacy-addon transport; callback dispatch never holds a transport borrow.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::legacy_addon_transport::LegacyAddonTransport;
use serde_json::Value;

struct Worker(Rc<State>);
#[derive(Default)]
struct State {
    transport: RefCell<Option<LegacyAddonTransport>>,
    responses: RefCell<HashMap<u64, Value>>,
    depth: Cell<usize>,
    generation: Cell<u64>,
}
struct RequestDepth(Rc<State>);
impl RequestDepth {
    fn enter(state: Rc<State>) -> Result<Self, String> {
        if state.depth.get() >= 32 {
            return Err("legacy addon request nesting limit exceeded".into());
        }
        state.depth.set(state.depth.get() + 1);
        Ok(Self(state))
    }
}
impl Drop for RequestDepth {
    fn drop(&mut self) {
        self.0.depth.set(self.0.depth.get() - 1);
    }
}
impl State {
    fn start(&self) -> Result<(), String> {
        if self.transport.borrow().is_some() {
            return Ok(());
        }
        let node = crate::process_compat::node_executable().ok_or("Node executable not found")?;
        let worker = LegacyAddonTransport::start(&node, Duration::from_secs(10))?;
        self.generation.set(self.generation.get().wrapping_add(1));
        *self.transport.borrow_mut() = Some(worker);
        Ok(())
    }
    fn invalidate(&self) {
        self.transport.borrow_mut().take();
        self.responses.borrow_mut().clear();
        self.generation.set(self.generation.get().wrapping_add(1));
    }
    fn begin(&self, message: Value) -> Result<(u64, Instant), String> {
        let mut transport = self.transport.borrow_mut();
        let transport = transport.as_mut().ok_or("legacy addon worker is closed")?;
        let deadline = transport.request_deadline()?;
        Ok((transport.begin_request(message)?, deadline))
    }
    fn next_frame(&self, deadline: Instant) -> Result<Value, String> {
        self.transport
            .borrow_mut()
            .as_mut()
            .ok_or("legacy addon worker is closed")?
            .read_frame_until(deadline)
    }
    fn send_frame(&self, frame: Value) -> Result<(), String> {
        self.transport
            .borrow_mut()
            .as_mut()
            .ok_or("legacy addon worker is closed")?
            .send_frame(frame)
    }
    fn retain_response(&self, frame: Value) -> Result<(), String> {
        let id = frame
            .get("id")
            .and_then(Value::as_u64)
            .ok_or("legacy addon response has invalid request id")?;
        if !frame.get("ok").is_some_and(Value::is_boolean) {
            return Err("legacy addon response is invalid".into());
        }
        let mut responses = self.responses.borrow_mut();
        if responses.len() >= 32 || responses.insert(id, frame).is_some() {
            return Err("legacy addon response nesting limit or duplicate response".into());
        }
        Ok(())
    }
}

pub(crate) fn enabled() -> bool {
    std::env::var("TURBO_LEGACY_ADDON_BRIDGE").as_deref() == Ok("1")
}
fn worker(scope: &mut v8::PinScope) -> Rc<State> {
    if scope.get_slot::<Worker>().is_none() {
        scope.set_slot(Worker(Rc::new(State::default())));
    }
    Rc::clone(&scope.get_slot::<Worker>().unwrap().0)
}
fn message(json: &str) -> Result<Value, String> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| format!("invalid bridge request: {error}"))?;
    let object = value
        .as_object()
        .ok_or("bridge request must be an object")?;
    if object.contains_key("event") {
        return Err("bridge request cannot contain an event".into());
    }
    Ok(value)
}
fn request(scope: &mut v8::PinScope, json: &str) -> Result<String, String> {
    let message = message(json)?;
    let state = worker(scope);
    if message.get("op").and_then(Value::as_str) == Some("__close") {
        state.invalidate();
        return Ok("{\"ok\":true,\"value\":true}".into());
    }
    let _depth = RequestDepth::enter(Rc::clone(&state))?;
    state.start()?;
    let generation = state.generation.get();
    let result = drive_request(scope, &state, generation, message);
    if result.is_err() {
        state.invalidate();
    }
    result
}
fn ensure_generation(state: &State, generation: u64) -> Result<(), String> {
    if state.generation.get() != generation {
        return Err("legacy addon worker was invalidated during a nested call".into());
    }
    Ok(())
}
fn take_response(state: &State, id: u64) -> Result<Option<String>, String> {
    state
        .responses
        .borrow_mut()
        .remove(&id)
        .map(|response| serde_json::to_string(&response).map_err(|error| error.to_string()))
        .transpose()
}
fn route_frame(
    scope: &mut v8::PinScope,
    state: &State,
    generation: u64,
    frame: Value,
) -> Result<(), String> {
    if frame.get("event").is_some() {
        dispatch_event(scope, state, generation, &frame)
    } else {
        state.retain_response(frame)
    }
}
fn route_next(
    scope: &mut v8::PinScope,
    state: &State,
    generation: u64,
    deadline: Instant,
) -> Result<(), String> {
    let frame = state.next_frame(deadline)?;
    route_frame(scope, state, generation, frame)
}
fn drive_request(
    scope: &mut v8::PinScope,
    state: &State,
    generation: u64,
    message: Value,
) -> Result<String, String> {
    let (id, deadline) = state.begin(message)?;
    loop {
        ensure_generation(state, generation)?;
        if let Some(response) = take_response(state, id)? {
            return Ok(response);
        }
        route_next(scope, state, generation, deadline)?;
    }
}

fn dispatch_event(
    scope: &mut v8::PinScope,
    state: &State,
    generation: u64,
    frame: &Value,
) -> Result<(), String> {
    match frame.get("event").and_then(Value::as_str) {
        Some("callback") => {
            let response = call_event(scope, frame)?;
            if state.generation.get() != generation {
                return Err("legacy addon worker changed during callback".into());
            }
            validate_callback_response(frame, &response)?;
            state.send_frame(response)
        }
        Some("settle" | "bindings") => {
            call_event(scope, frame)?;
            Ok(())
        }
        _ => Err("legacy addon worker sent an unknown event".into()),
    }
}
fn validate_callback_response(event: &Value, response: &Value) -> Result<(), String> {
    if response.get("event").and_then(Value::as_str) != Some("callbackResult")
        || response.get("call") != event.get("call")
    {
        return Err("legacy addon callback returned an invalid response".into());
    }
    if !response.get("ok").is_some_and(Value::is_boolean) {
        return Err("legacy addon callback returned an invalid status".into());
    }
    Ok(())
}
fn call_event(scope: &mut v8::PinScope, frame: &Value) -> Result<Value, String> {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let result = call_event_function(tc, frame);
    if result.is_err() {
        tc.reset();
    }
    result
}
fn call_event_function(scope: &mut v8::PinScope, frame: &Value) -> Result<Value, String> {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__ttLegacyAddonEvent")
        .ok_or("legacy addon event key unavailable")?;
    let function = global
        .get(scope, key.into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        .ok_or("legacy addon callback handler unavailable")?;
    let json = serde_json::to_string(frame).map_err(|error| error.to_string())?;
    let argument = v8::String::new(scope, &json).ok_or("legacy addon event is too large")?;
    let result = function
        .call(scope, global.into(), &[argument.into()])
        .ok_or("legacy addon event handler threw")?;
    let response = result.to_rust_string_lossy(scope);
    serde_json::from_str(&response)
        .map_err(|error| format!("legacy addon callback returned invalid JSON: {error}"))
}

pub(crate) fn native_request(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let result = if args.get(0).is_string() {
        let json = args.get(0).to_rust_string_lossy(scope);
        request(scope, &json)
    } else {
        Err("bridge request must be a JSON string".to_string())
    };
    match result {
        Ok(response) => rv.set(v8::String::new(scope, &response).unwrap().into()),
        Err(message) => crate::node_compat::throw_error(scope, &message),
    }
}

/// Genuine V8 Error brand; unlike instanceof this also recognizes other realms.
pub(crate) fn native_is_error(
    _scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    rv.set_bool(args.get(0).is_native_error());
}

#[cfg(all(test, unix))]
#[path = "legacy_addon_bridge_tests.rs"]
mod tests;
