'use strict';

// Plain local receivers stay on their owning side. The other side receives a synchronous
// reflection proxy, rather than a copy whose successful writes would disappear.
function __ttCreateLegacyOwners(codec, reflection, callbacks, options = {}) {
  const origin = options.origin || 'guest';
  const owned = new WeakMap(), byId = new Map(), foreign = new Map(), proxyWires = new WeakMap();
  const limit = options.maxReferences || 4096;
  const isPromise = options.isPromise || (value => value instanceof Promise);
  function fail(message) { throw new TypeError(`Legacy addon bridge: ${message}`); }
  function ordinaryPrototype(prototype) {
    if (prototype === null || prototype === Object.prototype) return true;
    const constructor = Object.getOwnPropertyDescriptor(prototype,'constructor');
    if (constructor && constructor.value !== Object) fail('local receivers must be ordinary objects or arrays');
    return true;
  }
  function ordinary(value) {
    if (!value || typeof value !== 'object') return false;
    if (codec.isIntrinsic(value) || options.isRemote?.(value)) return false;
    return Array.isArray(value) || ordinaryPrototype(Object.getPrototypeOf(value));
  }
  function register(value) {
    const existing = owned.get(value);
    if (existing?.active) return existing;
    if (byId.size >= limit) fail('local receiver reference limit exceeded');
    const entry = {value,active:true};
    const invoke = request => {
      if (!entry.active) fail('local receiver reference has been released');
      return reflection.execute(value,request.method,request.args,prepareResult);
    };
    entry.id = callbacks.registerCallback(invoke,{wire:true});
    entry.wire = {type:'localObject',owner:origin,callback:entry.id,kind:Array.isArray(value)?'array':'object'};
    owned.set(value,entry); byId.set(entry.id,entry);
    return entry;
  }
  function returnedValue(value) {
    if (!value || typeof value !== 'object') return;
    if (codec.isIntrinsic(value) || options.isRemote?.(value) || isPromise(value)) return;
    registerGraph(value);
  }
  function prepareResult(value, method) {
    if (method === 'ownKeys') return;
    if (method === 'getOwnPropertyDescriptor') {
      if (value && Object.hasOwn(value,'value')) returnedValue(value.value);
      return;
    }
    returnedValue(value);
  }
  function addChildren(value, pending, depth) {
    for (const descriptor of Object.values(Object.getOwnPropertyDescriptors(value))) {
      if (Object.hasOwn(descriptor,'value')) pending.push([descriptor.value,depth + 1]);
    }
    for (const key of Object.getOwnPropertySymbols(value)) {
      const descriptor = Object.getOwnPropertyDescriptor(value,key);
      if (Object.hasOwn(descriptor,'value')) pending.push([descriptor.value,depth + 1]);
    }
    pending.push([Object.getPrototypeOf(value),depth + 1]);
  }
  function graphValues(value) {
    const pending = [[value,0]], seen = new Set();
    while (pending.length) {
      const [item,depth] = pending.pop();
      if (!ordinary(item) || seen.has(item)) continue;
      if (depth > 64 || seen.size >= 256) fail('local receiver graph limit exceeded');
      seen.add(item); addChildren(item,pending,depth);
    }
    return [...seen];
  }
  function validateRoot(value) {
    if (typeof value === 'function' && !options.isRemote?.(value)) fail('local receivers must be ordinary objects or arrays');
  }
  function registerGraph(value) {
    validateRoot(value);
    const values = graphValues(value), added = [];
    try {
      for (const item of values) {
        if (owned.get(item)?.active) continue;
        added.push(register(item));
      }
    } catch (error) {
      for (const entry of added) release(entry.value);
      throw error;
    }
    return value;
  }
  function encodeReference(value) {
    const owner = owned.get(value);
    if (owner?.active) return owner.wire;
    const remote = proxyWires.get(value);
    if (remote && !remote.entry.active) fail('local receiver reference has been released');
    return remote?.wire;
  }
  function ownValue(wire) {
    const entry = byId.get(wire.callback);
    if (!entry?.active) return fail('local receiver reference has been released');
    return entry.value;
  }
  function decodeReference(wire) {
    if (wire.type !== 'localObject') return undefined;
    if (!Number.isSafeInteger(wire.callback) || wire.callback < 1) fail('invalid local receiver reference');
    if (wire.owner === origin) return ownValue(wire);
    if (typeof wire.owner !== 'string' || !['object','array'].includes(wire.kind)) fail('invalid local receiver kind');
    return foreignValue(wire);
  }
  function foreignValue(wire) {
    const key = `${wire.owner}:${wire.callback}`;
    if (foreign.has(key)) return foreign.get(key).proxy;
    if (foreign.size >= limit) fail('local receiver proxy limit exceeded');
    const entry = {kind:wire.kind,active:true};
    entry.proxy = reflection.proxy(entry,(method,args) => callbacks.invokeCallback(wire.callback,{method,args},{wire:true}));
    foreign.set(key,entry); proxyWires.set(entry.proxy,{wire,entry});
    return entry.proxy;
  }
  function release(value) {
    const entry = owned.get(value);
    if (!entry?.active) return false;
    entry.active = false; byId.delete(entry.id); callbacks.releaseCallback(entry.id);
    return true;
  }
  function invalidate(wire) {
    const entry = foreign.get(`${wire.owner}:${wire.callback}`);
    if (!entry) return false;
    entry.active = false;
    foreign.delete(`${wire.owner}:${wire.callback}`);
    return true;
  }
  function clear(options = {}) {
    for (const entry of byId.values()) { entry.active = false; if (options.releaseCallbacks !== false) callbacks.releaseCallback(entry.id); }
    for (const entry of foreign.values()) entry.active = false;
    byId.clear(); foreign.clear();
  }
  return {registerGraph,encodeReference,decodeReference,release,invalidate,clear};
}
if (typeof module !== 'undefined') module.exports = __ttCreateLegacyOwners;
