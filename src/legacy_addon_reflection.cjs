'use strict';

// One reflection policy for Node-owned references and reversed local-receiver references.
function __ttCreateLegacyReflection(codec, options = {}) {
  const map = Function.call.bind(Array.prototype.map);
  const includes = Function.call.bind(Array.prototype.includes);
  const operations = new Set(['get','set','has','deleteProperty','ownKeys',
    'getOwnPropertyDescriptor','defineProperty','getPrototypeOf','setPrototypeOf',
    'isExtensible','preventExtensions','apply','construct']);
  function fail(message) { throw new TypeError(`Legacy addon bridge: ${message}`); }
  function execute(target, method, args, prepareResult = options.prepareResult) {
    if (!operations.has(method)) return fail('unsupported reflection operation');
    const values = codec.decodeMany(args);
    const result = Reflect[method](target,...values);
    prepareResult?.(result,method);
    if (method === 'ownKeys' || method === 'getOwnPropertyDescriptor') return codec.encodeCopy(result);
    return codec.encode(result);
  }
  function isConstructible(value) {
    try { Reflect.construct(new Proxy(value,{construct:()=>({})}),[]); return true; }
    catch { return false; }
  }
  function targetFor(info) {
    if (info.kind !== 'function') return info.kind === 'array' ? [] : {};
    if (typeof info.constructible !== 'boolean') fail('function reference lacks constructibility metadata');
    return info.constructible ? function () {}.bind(null) : (..._args)=>{};
  }
  function invariantValue(target, key) {
    const descriptor = Reflect.getOwnPropertyDescriptor(target,key);
    if (!descriptor || descriptor.configurable) return null;
    if (Object.hasOwn(descriptor,'value') && !descriptor.writable) return {value:descriptor.value};
    if (Object.hasOwn(descriptor,'get') && descriptor.get === undefined) return {value:undefined};
    return null;
  }
  function lockDescriptor(target, key, descriptor) {
    if (descriptor && !descriptor.configurable) {
      if (!Reflect.defineProperty(target,key,descriptor)) fail('remote descriptor conflicts with local proxy invariants');
    }
    return descriptor;
  }
  function syncProperties(target, send) {
    const keys = send('ownKeys',[]);
    for (const key of Reflect.ownKeys(target)) {
      if (!includes(keys,key) && !Reflect.deleteProperty(target,key)) fail('remote keys conflict with local proxy invariants');
    }
    for (const key of keys) {
      const descriptor = send('getOwnPropertyDescriptor',[key]);
      if (!Reflect.defineProperty(target,key,descriptor)) fail('remote descriptor conflicts with local proxy invariants');
    }
  }
  function synchronize(target, send) {
    syncProperties(target,send);
    if (!Reflect.setPrototypeOf(target,send('getPrototypeOf',[]))) fail('remote prototype conflicts with local proxy invariants');
    Reflect.preventExtensions(target);
  }
  function ownKeys(target, send) {
    if (!send('isExtensible',[])) synchronize(target,send);
    return send('ownKeys',[]);
  }
  function descriptor(target, key, send) {
    const result = send('getOwnPropertyDescriptor',[key]);
    if (!Reflect.isExtensible(target)) synchronize(target,send);
    return lockDescriptor(target,key,result);
  }
  function referenceValue(value) {
    if (value === null || !includes(['object','function'],typeof value)) return;
    options.prepareValue?.(value);
    if (codec.reference(value) === undefined) fail('value requires owner-reference support before remote mutation');
  }
  function descriptorFlag(value, current, key) {
    if (Object.hasOwn(value,key)) return value[key];
    return current?.[key] ?? false;
  }
  function lockedDescriptor(value, current) {
    if (descriptorFlag(value,current,'configurable')) return;
    if (Object.hasOwn(value,'get')) referenceValue(value.get);
    if (Object.hasOwn(value,'set')) referenceValue(value.set);
    if (!descriptorFlag(value,current,'writable') && Object.hasOwn(value,'value')) referenceValue(value.value);
  }
  function define(target, key, value, send) {
    lockedDescriptor(value,send('getOwnPropertyDescriptor',[key]));
    const result = send('defineProperty',[key,value]);
    if (result) lockDescriptor(target,key,send('getOwnPropertyDescriptor',[key]));
    return result;
  }
  function extensible(target, send) {
    const result = send('isExtensible',[]);
    if (!result && Reflect.isExtensible(target)) synchronize(target,send);
    return result;
  }
  function prevent(target, send) {
    const result = send('preventExtensions',[]);
    if (result) synchronize(target,send);
    return result;
  }
  function prototype(target, send) {
    if (!extensible(target,send)) return Reflect.getPrototypeOf(target);
    return send('getPrototypeOf',[]);
  }
  function setPrototype(target, value, send) {
    referenceValue(value);
    const result = send('setPrototypeOf',[value]);
    if (result && !Reflect.isExtensible(target)) Reflect.setPrototypeOf(target,value);
    return result;
  }
  function get(target, key, receiver, send) {
    const invariant = invariantValue(target,key);
    if (invariant) return invariant.value;
    if (!Reflect.isExtensible(target)) synchronize(target,send);
    prepareReceiver(receiver);
    return send('get',[key,receiver]);
  }
  function prepareReceiver(receiver) {
    options.prepareReceiver?.(receiver);
    referenceValue(receiver);
  }
  function set(key,value,receiver,send) { prepareReceiver(receiver); return send('set',[key,value,receiver]); }
  function apply(receiver, args, send) {
    prepareReceiver(receiver);
    return send('apply',[receiver,args]);
  }
  function traps(target, send, getProxy) {
    return {
      get(_target,key,receiver) { return get(target,key,receiver,send); },
      set(_target,key,value,receiver) { return set(key,value,receiver,send); },
      has(_target,key) { return send('has',[key]); },
      deleteProperty(_target,key) { const result=send('deleteProperty',[key]); if(result) Reflect.deleteProperty(target,key); return result; },
      ownKeys() { return ownKeys(target,send); },
      getOwnPropertyDescriptor(_target,key) { return descriptor(target,key,send); },
      defineProperty(_target,key,value) { return define(target,key,value,send); },
      getPrototypeOf() { return prototype(target,send); },
      setPrototypeOf(_target,value) { return setPrototype(target,value,send); },
      isExtensible() { return extensible(target,send); },
      preventExtensions() { return prevent(target,send); },
      apply(_target,receiver,args) { return apply(receiver,args,send); },
      construct(_target,args,newTarget) { if (newTarget !== getProxy()) fail('cross-realm subclass construction is unsupported'); return send('construct',[args,newTarget]); },
    };
  }
  function proxy(info, exchange) {
    const target = targetFor(info);
    const send = (method,args) => codec.decode(exchange(method,codec.encodeMany(args)));
    let result;
    const handlers = traps(target,send,()=>result);
    const checked = Object.fromEntries(map(Object.entries(handlers),([name,fn]) => [name,(...args) => {
      if (info.active === false) fail('reference has been released');
      return fn(...args);
    }]));
    result = new Proxy(target,checked);
    return result;
  }
  return {execute,proxy,isConstructible};
}
if (typeof module !== 'undefined') module.exports = __ttCreateLegacyReflection;
