//! V8 binding for `node_sqlite`: `globalThis.__ttSqlite(requestJson)` returns the response JSON.

pub fn native_sqlite(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let request = args.get(0).to_rust_string_lossy(scope);
    if let Some(value) = v8::String::new(scope, &crate::node_sqlite::call(&request)) {
        rv.set(value.into());
    }
}
