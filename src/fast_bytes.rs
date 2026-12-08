//! Allocation-free byte fast calls. Natives are bound after snapshot restore, like
//! the runner's other callbacks; their pointers never enter a serialized blob.
use v8::fast_api::{CFunction, CFunctionInfo, CTypeInfo, Int64Representation, Type};

struct Info(CFunctionInfo);
unsafe impl Sync for Info {}
struct Overloads([CFunction; 1]);
unsafe impl Sync for Overloads {}
macro_rules! descriptor {
    ($args:ident, $info:ident, $overloads:ident, $fast:ident, $ret:ident, [$($arg:ident),*]) => {
        static $args: &[CTypeInfo] = &[Type::V8Value.as_info(), $(Type::$arg.as_info()),*];
        static $info: Info = Info(CFunctionInfo::new(Type::$ret.as_info(), $args, Int64Representation::Number));
        static $overloads: Overloads = Overloads([CFunction::new($fast as _, &$info.0)]);
    };
}
descriptor!(
    COMPARE_ARGS,
    COMPARE_INFO,
    COMPARE,
    compare_fast,
    Int32,
    [V8Value, V8Value]
);
descriptor!(
    READ_ARGS,
    READ_INFO,
    READ,
    read_fast,
    Float64,
    [V8Value, Uint32, Uint32, Bool]
);
descriptor!(
    WRITE_ARGS,
    WRITE_INFO,
    WRITE,
    write_fast,
    Bool,
    [V8Value, Uint32, Uint32, Bool, Float64]
);
descriptor!(
    ASCII_ARGS,
    ASCII_INFO,
    ASCII,
    ascii_fast,
    Int32,
    [SeqOneByteString, V8Value]
);

#[cfg(test)]
static FAST_CALLS: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];
fn record_fast(_index: usize) {
    #[cfg(test)]
    FAST_CALLS[_index].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

fn private_view(value: v8::Local<v8::Value>) -> Option<v8::Local<v8::Uint8Array>> {
    let view = v8::Local::<v8::Uint8Array>::try_from(value).ok()?;
    if view.has_buffer() && view.get_backing_store()?.is_shared() {
        return None;
    }
    Some(view)
}
fn with_bytes<R>(value: v8::Local<v8::Value>, body: impl FnOnce(&[u8]) -> R) -> Option<R> {
    let view = private_view(value)?;
    let mut storage = [0; v8::TYPED_ARRAY_MAX_SIZE_IN_HEAP];
    Some(body(view.get_contents(&mut storage)))
}
fn with_output<R>(value: v8::Local<v8::Value>, body: impl FnOnce(&mut [u8]) -> R) -> Option<R> {
    let view = private_view(value)?;
    // GetContents copies on-heap arrays. Never write into that temporary copy.
    if !view.has_buffer() {
        return None;
    }
    let length = view.byte_length();
    let pointer = view.data().cast::<u8>();
    if pointer.is_null() {
        return None;
    }
    // No guest callback, allocation or GC can run while this slice is borrowed.
    Some(body(unsafe {
        std::slice::from_raw_parts_mut(pointer, length)
    }))
}
fn compare_values(left: v8::Local<v8::Value>, right: v8::Local<v8::Value>) -> i32 {
    with_bytes(left, |left| {
        with_bytes(right, |right| match left.cmp(right) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })
    })
    .flatten()
    .unwrap_or(2)
}
fn compare_fast(
    _: v8::Local<v8::Object>,
    left: v8::Local<v8::Value>,
    right: v8::Local<v8::Value>,
) -> i32 {
    record_fast(0);
    compare_values(left, right)
}
fn compare_slow(
    _: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    rv.set_int32(compare_values(args.get(0), args.get(1)));
}
fn read_value(value: v8::Local<v8::Value>, offset: u32, size: u32, little: bool) -> f64 {
    if size == 0 || size > 6 {
        return f64::NAN;
    }
    with_bytes(value, |bytes| {
        let bytes = bytes.get(offset as usize..(offset as usize).checked_add(size as usize)?)?;
        let mut result = 0u64;
        for index in 0..size as usize {
            let at = if little {
                size as usize - 1 - index
            } else {
                index
            };
            result = result * 256 + bytes[at] as u64;
        }
        Some(result as f64)
    })
    .flatten()
    .unwrap_or(f64::NAN)
}
fn read_fast(
    _: v8::Local<v8::Object>,
    value: v8::Local<v8::Value>,
    offset: u32,
    size: u32,
    little: bool,
) -> f64 {
    record_fast(1);
    read_value(value, offset, size, little)
}
fn read_slow(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let offset = args.get(1).uint32_value(scope).unwrap_or(u32::MAX);
    let size = args.get(2).uint32_value(scope).unwrap_or(0);
    rv.set_double(read_value(
        args.get(0),
        offset,
        size,
        args.get(3).boolean_value(scope),
    ));
}
fn write_value(
    value: v8::Local<v8::Value>,
    offset: u32,
    size: u32,
    little: bool,
    number: f64,
) -> bool {
    if size == 0 || size > 6 || !number.is_finite() || number < 0.0 {
        return false;
    }
    with_output(value, |bytes| {
        let Some(bytes) = bytes.get_mut(offset as usize..offset as usize + size as usize) else {
            return false;
        };
        let bits = number as u64;
        for index in 0..size as usize {
            let at = if little {
                index
            } else {
                size as usize - 1 - index
            };
            bytes[at] = (bits >> (index * 8)) as u8;
        }
        true
    })
    .unwrap_or(false)
}
fn write_fast(
    _: v8::Local<v8::Object>,
    value: v8::Local<v8::Value>,
    offset: u32,
    size: u32,
    little: bool,
    number: f64,
) -> bool {
    record_fast(2);
    write_value(value, offset, size, little, number)
}
fn write_slow(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let offset = args.get(1).uint32_value(scope).unwrap_or(u32::MAX);
    let size = args.get(2).uint32_value(scope).unwrap_or(0);
    let number = args.get(4).number_value(scope).unwrap_or(f64::NAN);
    rv.set_bool(write_value(
        args.get(0),
        offset,
        size,
        args.get(3).boolean_value(scope),
        number,
    ));
}
fn ascii_value(source: &[u8], output: v8::Local<v8::Value>) -> i32 {
    if !source.is_ascii() {
        return -1;
    }
    with_output(output, |bytes| {
        let Some(target) = bytes.get_mut(..source.len()) else {
            return -1;
        };
        target.copy_from_slice(source);
        source.len() as i32
    })
    .unwrap_or(-1)
}
fn ascii_fast(
    _: v8::Local<v8::Object>,
    source: *const v8::fast_api::FastApiOneByteString,
    output: v8::Local<v8::Value>,
) -> i32 {
    record_fast(3);
    ascii_value(unsafe { &*source }.as_bytes(), output)
}
fn ascii_slow(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let Ok(source) = v8::Local::<v8::String>::try_from(args.get(0)) else {
        rv.set_int32(-1);
        return;
    };
    rv.set_int32(ascii_value(
        source.to_rust_string_lossy(scope).as_bytes(),
        args.get(1),
    ));
}
pub(crate) fn install(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    bind(scope, global, "__ttFastCompare", compare_slow, &COMPARE);
    bind(scope, global, "__ttFastRead", read_slow, &READ);
    bind(scope, global, "__ttFastWrite", write_slow, &WRITE);
    bind(scope, global, "__ttFastAscii", ascii_slow, &ASCII);
    let key = v8::String::new(scope, "__ttFastBytesEnabled").unwrap();
    let enabled = v8::Boolean::new(
        scope,
        std::env::var("TURBO_FAST_BYTES").as_deref() != Ok("0"),
    );
    global.set(scope, key.into(), enabled.into());
}
fn bind(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    name: &str,
    slow: impl v8::MapFnTo<v8::FunctionCallback>,
    fast: &'static Overloads,
) {
    let template = v8::FunctionTemplate::builder(slow)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build_fast(scope, &fast.0);
    let function = template.get_function(scope).unwrap();
    let key = v8::String::new(scope, name).unwrap();
    global.set(scope, key.into(), function.into());
}

#[cfg(test)]
#[path = "fast_bytes_tests.rs"]
mod tests;
