//! Experimental isolate-owned transport for explicitly selected legacy addon packages.
use std::cell::RefCell;
use std::time::Duration;

use crate::legacy_addon_transport::LegacyAddonTransport;

struct Worker(RefCell<Option<LegacyAddonTransport>>);

pub(crate) fn enabled() -> bool {
    std::env::var("TURBO_LEGACY_ADDON_BRIDGE").as_deref() == Ok("1")
}

fn request(scope: &mut v8::PinScope, json: &str) -> Result<String, String> {
    let message = serde_json::from_str(json).map_err(|e| format!("invalid bridge request: {e}"))?;
    if scope.get_slot::<Worker>().is_none() {
        scope.set_slot(Worker(RefCell::new(None)));
    }
    let mut worker = scope.get_slot::<Worker>().unwrap().0.borrow_mut();
    if worker.is_none() {
        let node = crate::process_compat::node_executable().ok_or("Node executable not found")?;
        *worker = Some(LegacyAddonTransport::start(&node, Duration::from_secs(10))?);
    }
    let result = worker.as_mut().unwrap().request_raw(message);
    match result {
        Ok(response) => Ok(response),
        Err(error) => {
            worker.take();
            Err(error)
        }
    }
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
        Err(message) => {
            let message = v8::String::new(scope, &message).unwrap();
            let error = v8::Exception::error(scope, message);
            scope.throw_exception(error);
        }
    }
}
