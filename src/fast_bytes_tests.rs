use super::*;
fn run<'s>(scope: &mut v8::PinScope<'s, '_>, code: &str) -> v8::Local<'s, v8::Value> {
    let source = v8::String::new(scope, code).unwrap();
    v8::Script::compile(scope, source, None)
        .unwrap()
        .run(scope)
        .unwrap()
}
#[test]
fn optimized_byte_calls_execute_and_fallbacks_preserve_storage() {
    crate::runner::init_v8();
    let isolate = &mut v8::Isolate::new(crate::runner::framework_snapshot().create_params());
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let global = context.global(scope);
    install(scope, global);
    let result = run(
        scope,
        r#"(() => {
      const a = new Uint8Array(new ArrayBuffer(128));
      const b = new Uint8Array(new ArrayBuffer(128));
      function compare() { return __ttFastCompare(a,b); }
      function read() { return __ttFastRead(a,0,4,true); }
      function write() { return __ttFastWrite(a,0,4,true,42); }
      function ascii() { return __ttFastAscii('abc',b); }
      for(let i=0;i<100000;i++) { compare(); read(); write(); ascii(); }
      if(read()!==42 || !write() || ascii()!==3 || b[2]!==99) return 'failure 1';
      if(__ttFastCompare(a,a)!==0 || __ttFastCompare({},b)!==2) return 'failure 2';
      if(!Number.isNaN(__ttFastRead(a,200,4,true))) return 'failure 3';
      if(!Number.isNaN(__ttFastRead(a,0,0,true))) return 'failure 4';
      if(!Number.isNaN(__ttFastRead(a,0,7,true))) return 'failure 5';
      if(__ttFastWrite(a,200,4,true,0) || __ttFastWrite(a,0,4,true,NaN)) return 'failure 6';
      if(__ttFastWrite(a,0,0,true,0) || __ttFastWrite(a,0,7,true,0)) return 'failure 7';
      if(__ttFastAscii('é',b)!==-1 || __ttFastAscii('€',b)!==-1) return 'failure 8';
      if(__ttFastAscii('ab',new Uint8Array(new ArrayBuffer(1)))!==-1) return 'failure 9';
      let coerced = 0;
      const output = new Uint8Array([19,20,21]);
      const invalid = {toString(){coerced++;throw Error('must not coerce');}};
      for (const source of [null, undefined, 42, invalid]) {
        if (__ttFastAscii(source,output)!==-1) return 'invalid ASCII source accepted';
      }
      if(coerced || String(output)!=='19,20,21') return 'invalid ASCII source changed storage';
      const small = new Uint8Array(4);
      const wroteSmall = __ttFastWrite(small,0,4,true,42);
      if(small[0] !== (wroteSmall ? 42 : 0)) return 'small write was lost';
      const before = small[0], encodedSmall = __ttFastAscii('x',small);
      if(small[0] !== (encodedSmall === 1 ? 120 : before)) return 'small ASCII write was lost';
      const shared = new Uint8Array(new SharedArrayBuffer(4));
      if(__ttFastCompare(shared,a)!==2 || __ttFastWrite(shared,0,1,true,1)) return 'failure 12';
      return true;
    })()"#,
    );
    assert!(result.is_true(), "{}", result.to_rust_string_lossy(scope));
    for (index, count) in FAST_CALLS.iter().enumerate() {
        assert!(
            count.load(std::sync::atomic::Ordering::Relaxed) > 0,
            "fast callback {index} never ran"
        );
    }
    run(scope, "globalThis.detachedBuffer = new ArrayBuffer(16); globalThis.detachedView = new Uint8Array(detachedBuffer);");
    let key = v8::String::new(scope, "detachedBuffer").unwrap();
    let buffer = v8::Local::<v8::ArrayBuffer>::try_from(
        context.global(scope).get(scope, key.into()).unwrap(),
    )
    .unwrap();
    assert_eq!(buffer.detach(None), Some(true));
    assert!(run(scope, "__ttFastCompare(detachedView,new Uint8Array(0))===0 && Number.isNaN(__ttFastRead(detachedView,0,1,true)) && !__ttFastWrite(detachedView,0,1,true,7)").is_true());
}
