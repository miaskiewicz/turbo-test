//! Function bodies retain the compiler options and the realm that owns their globals.
use super::*;

fn property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = v8::String::new(scope, name)?;
    object.get(scope, key.into())
}
fn parameters<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<Vec<v8::Local<'s, v8::String>>> {
    let array = v8::Local::<v8::Array>::try_from(value).ok()?;
    (0..array.length())
        .map(|index| array.get_index(scope, index)?.try_into().ok())
        .collect()
}
fn extensions<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
) -> Option<Vec<v8::Local<'s, v8::Object>>> {
    let value = property(scope, options, "contextExtensions")?;
    if value.is_undefined() {
        return Some(Vec::new());
    }
    let array = v8::Local::<v8::Array>::try_from(value).ok()?;
    (0..array.length())
        .map(|index| array.get_index(scope, index)?.try_into().ok())
        .collect()
}
fn cache_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
) -> Option<Vec<u8>> {
    let value = property(scope, options, "cachedData")?;
    let view = v8::Local::<v8::ArrayBufferView>::try_from(value).ok()?;
    let mut bytes = vec![0; view.byte_length()];
    view.copy_contents(&mut bytes);
    Some(bytes)
}
fn host_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    id: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Data> {
    let options = v8::PrimitiveArray::new(scope, 2);
    let marker = v8::String::new(scope, "turbo-test:vm-function").unwrap();
    options.set(scope, 0, marker.into());
    let id = v8::Integer::new(scope, id.int32_value(scope).unwrap_or(0));
    options.set(scope, 1, id.into());
    options.into()
}
pub(crate) fn import_loader_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Data>,
) -> Option<i32> {
    let options = v8::Local::<v8::FixedArray>::try_from(data).ok()?;
    if options.length() != 2 {
        return None;
    }
    let marker = option_value(scope, options, 0)?;
    if marker.to_rust_string_lossy(scope) != "turbo-test:vm-function" {
        return None;
    }
    let value = option_value(scope, options, 1)?;
    value.int32_value(scope)
}
fn option_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::FixedArray>,
    index: usize,
) -> Option<v8::Local<'s, v8::Value>> {
    array.get(scope, index)?.try_into().ok()
}
fn bridge_key<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Private> {
    let name = v8::String::new(scope, "turbo-test:vm-import-bridge").unwrap();
    v8::Private::for_api(scope, Some(name))
}
pub(crate) fn import_bridge<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Function>> {
    let global = scope.get_current_context().global(scope);
    let key = bridge_key(scope);
    let private = global.get_private(scope, key)?;
    if private.is_function() {
        return private.try_into().ok();
    }
    property(scope, global, "__ttVmImport")?.try_into().ok()
}
fn compile<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Function>> {
    let code = args.get(0).to_string(scope)?;
    let parameters = parameters(scope, args.get(1))?;
    let options = v8::Local::<v8::Object>::try_from(args.get(3)).ok()?;
    let extensions = extensions(scope, options)?;
    let host_options = host_options(scope, args.get(4));
    let line = property(scope, options, "lineOffset")?
        .int32_value(scope)
        .unwrap_or(0);
    let column = property(scope, options, "columnOffset")?
        .int32_value(scope)
        .unwrap_or(0);
    let origin = v8::ScriptOrigin::new(
        scope,
        args.get(2),
        line,
        column,
        false,
        0,
        None,
        false,
        false,
        false,
        Some(host_options),
    );
    compile_source(scope, code, &origin, &parameters, &extensions, options)
}
fn compile_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    code: v8::Local<'s, v8::String>,
    origin: &v8::ScriptOrigin,
    parameters: &[v8::Local<v8::String>],
    extensions: &[v8::Local<v8::Object>],
    options: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Function>> {
    use v8::script_compiler as sc;
    let cache = cache_bytes(scope, options);
    let mut source = match &cache {
        Some(bytes) => {
            sc::Source::new_with_cached_data(code, Some(origin), v8::CachedData::new(bytes))
        }
        None => sc::Source::new(code, Some(origin)),
    };
    let mode = if cache.is_some() {
        sc::CompileOptions::ConsumeCodeCache
    } else {
        sc::CompileOptions::NoCompileOptions
    };
    let function = sc::compile_function(
        scope,
        &mut source,
        parameters,
        extensions,
        mode,
        sc::NoCacheReason::NoReason,
    )?;
    cache_result(scope, function, &source, options)?;
    Some(function)
}
fn set_property(
    scope: &mut v8::PinScope,
    function: v8::Local<v8::Function>,
    name: &str,
    value: v8::Local<v8::Value>,
) -> Option<()> {
    let key = v8::String::new(scope, name)?;
    function.set(scope, key.into(), value)?;
    Some(())
}
fn cache_result<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    function: v8::Local<'s, v8::Function>,
    source: &v8::script_compiler::Source,
    options: v8::Local<'s, v8::Object>,
) -> Option<()> {
    if let Some(data) = source.get_cached_data() {
        let rejected = v8::Boolean::new(scope, data.rejected());
        set_property(scope, function, "cachedDataRejected", rejected.into())?;
    }
    if property(scope, options, "produceCachedData")?.is_true() {
        produce_cache(scope, function)?;
    }
    Some(())
}
fn produce_cache(scope: &mut v8::PinScope, function: v8::Local<v8::Function>) -> Option<()> {
    write_cache(scope, function, function.create_code_cache())
}
fn write_cache(
    scope: &mut v8::PinScope,
    function: v8::Local<v8::Function>,
    cache: Option<v8::UniqueRef<v8::CachedData<'static>>>,
) -> Option<()> {
    let produced = v8::Boolean::new(scope, cache.is_some());
    set_property(scope, function, "cachedDataProduced", produced.into())?;
    if let Some(cache) = cache {
        let store = v8::ArrayBuffer::new_backing_store_from_vec(cache.to_vec()).make_shared();
        let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
        let bytes = v8::Uint8Array::new(scope, buffer, 0, cache.len())?;
        set_property(scope, function, "cachedData", bytes.into())?;
    }
    Some(())
}
pub fn native_compile_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue,
) {
    let Ok(anchor) = v8::Local::<v8::Function>::try_from(args.get(5)) else {
        if let Some(function) = compile(scope, &args) {
            rv.set(function.into());
        }
        return;
    };
    let _ = with_context(scope, &args, anchor, &mut rv, compile_operation);
}
fn compile_operation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = bridge_key(scope);
    scope
        .get_current_context()
        .global(scope)
        .set_private(scope, key, args.get(7));
    compile(scope, args).map(Into::into)
}
fn with_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    anchor: v8::Local<'s, v8::Function>,
    rv: &mut v8::ReturnValue,
    operation: for<'a> fn(
        &mut v8::PinScope<'a, '_>,
        &v8::FunctionCallbackArguments<'a>,
    ) -> Option<v8::Local<'a, v8::Value>>,
) -> Option<()> {
    let context = anchor.get_creation_context(scope);
    let context = required_context(scope, context, "Invalid VM context anchor")?;
    let scope = &mut v8::ContextScope::new(scope, context);
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    if transfer_bindings(tc, anchor, args.get(6), 0).is_none() {
        tc.rethrow();
        return None;
    }
    let result = operation(tc, args).map(|value| v8::Global::new(tc, value));
    let anchor = v8::Global::new(tc, anchor);
    let sandbox = v8::Global::new(tc, args.get(6));
    finish_evaluation(tc, &anchor, &sandbox, 0, false, result, rv);
    Some(())
}
pub fn native_call_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue,
) {
    let Ok(anchor) = v8::Local::<v8::Function>::try_from(args.get(5)) else {
        return;
    };
    let _ = with_context(scope, &args, anchor, &mut rv, call_operation);
}
fn call_operation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Value>> {
    let function = v8::Local::<v8::Function>::try_from(args.get(0)).ok()?;
    let array = v8::Local::<v8::Array>::try_from(args.get(2)).ok()?;
    let values: Option<Vec<_>> = (0..array.length())
        .map(|index| array.get_index(scope, index))
        .collect();
    function.call(scope, args.get(1), &values?)
}

pub fn native_namespace(
    _scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    rv.set_bool(args.get(0).is_module_namespace_object());
}

#[cfg(test)]
#[path = "vm_function_tests.rs"]
mod tests;
