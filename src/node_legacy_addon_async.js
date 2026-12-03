// Installed only for the explicitly enabled legacy-addon bridge.
globalThis.__ttCreateLegacyAsync = function (options) {
  const callbacks = new Map(), callbackIds = new WeakMap();
  const localPromises = new Map(), localPromiseIds = new WeakMap();
  const promises = new Map(), namespaces = new Map();
  const then = Promise.prototype.then;
  const errors = {TypeError,RangeError,SyntaxError,ReferenceError,Error};
  let nextCallback = 1, nextPromise = 1, timer = null, pendingLocal = 0;
  const timers = typeof __realTimers === 'object' ? __realTimers : {setTimeout,clearTimeout};
  function error(detail) {
    detail ||= {};
    const Constructor = Object.hasOwn(errors,detail.name) ? errors[detail.name] : errors.Error;
    const result = new Constructor(detail.message || 'Legacy addon operation failed');
    if (detail.name) result.name = detail.name;
    if (detail.code !== undefined) result.code = detail.code;
    if (typeof detail.stack === 'string') result.stack = detail.stack;
    return result;
  }
  function fail(message, code = 'ERR_BRIDGE_CALLBACK') {
    throw Object.assign(new TypeError(message), {code});
  }
  function errorField(value, key) {
    try { return typeof value?.[key] === 'string' ? value[key] : undefined; }
    catch { return undefined; }
  }
  function errorMessage(value) {
    const message = errorField(value,'message');
    if (message !== undefined) return message;
    try { return String(value); } catch { return 'Non-Error thrown'; }
  }
  function describe(value) {
    const code = errorField(value,'code'), stack = errorField(value,'stack');
    return {name:errorField(value,'name') || 'Error',message:errorMessage(value),
      ...(code === undefined ? {} : {code}),...(stack === undefined ? {} : {stack})};
  }
  function failureValue(frame) {
    return Object.hasOwn(frame,'thrown') ? options.decode(frame.thrown) : error(frame.error);
  }
  function thrownValue(value) {
    return globalThis.__ttLegacyIsNativeError(value) ? {} : {thrown:options.encode(value)};
  }
  function wantsPoll() { return callbacks.size > 0 || promises.size > 0 || pendingLocal > 0 || namespaces.size > 0; }
  function staleTimer() {
    return timer !== null && typeof __loop === 'object' && !__loop.macro.some(item => item.id === timer && item.gen === __loop.gen);
  }
  function ensurePoll() {
    if (staleTimer()) timer = null;
    if (timer === null && wantsPoll()) timer = timers.setTimeout(pump, 1);
    return wantsPoll();
  }
  function pump() {
    timer = null;
    const awaitingPromise = promises.size > 0;
    try { if (wantsPoll()) options.request({op:'poll'}); }
    catch (failure) { if (!awaitingPromise) throw failure; }
    ensurePoll();
  }
  function captureCallback(fn,settings) {
    return typeof __captureAsyncContext === 'function' && !settings.wire ? __captureAsyncContext(fn) : fn;
  }
  function registerCallback(fn, settings = {}) {
    const old = callbackIds.get(fn);
    if (old && callbacks.has(old)) { ensurePoll(); return old; }
    if (callbacks.size >= 4096 || !Number.isSafeInteger(nextCallback)) fail('Callback reference limit exceeded','ERR_BRIDGE_LIMIT');
    const id = nextCallback++;
    const invoke = captureCallback(fn,settings);
    callbacks.set(id,{fn:invoke,original:fn,wire:!!settings.wire}); callbackIds.set(fn,id); ensurePoll(); return id;
  }
  function releaseCallback(id) {
    if (!callbacks.has(id)) return false;
    const result = options.request({op:'releaseCallback',callback:id});
    callbacks.delete(id); return result;
  }
  function encodePromise(value) {
    const old = localPromiseIds.get(value);
    if (old && localPromises.has(old)) return {type:'guestPromise',id:old};
    if (localPromises.size >= 4096 || !Number.isSafeInteger(nextPromise)) fail('Promise reference limit exceeded','ERR_BRIDGE_LIMIT');
    const id = nextPromise++; localPromiseIds.set(value,id); localPromises.set(id,{value,pending:true}); pendingLocal++;
    then.call(value,value=>sendSettlement(id,true,value),error=>sendSettlement(id,false,error));
    ensurePoll(); return {type:'guestPromise',id};
  }
  function sendSettlement(id, ok, value) {
    const entry = localPromises.get(id);
    if (!entry || !entry.pending) return;
    entry.pending = false; pendingLocal--;
    const message = {op:'settleGuest',promise:id,ok};
    try {
      if (ok) message.value = options.encode(value);
      else Object.assign(message,{error:describe(value)},thrownValue(value));
      options.request(message);
    } catch (failure) { options.invalidate(failure); }
  }
  function encodeReference(value) {
    if (typeof value === 'function') return {type:'callback',id:registerCallback(value)};
    if (typeof globalThis.__ttIsPromise === 'function' && globalThis.__ttIsPromise(value)) return encodePromise(value);
    return undefined;
  }
  function promiseReference(wire) {
    const existing = options.reference(wire.ref);
    if (existing) return existing;
    if (promises.size >= 4096) fail('Promise reference limit exceeded','ERR_BRIDGE_LIMIT');
    let resolve, reject;
    const promise = new Promise((ok,no)=>{resolve=ok;reject=no;});
    promises.set(wire.ref,{promise,resolve,reject}); options.remember(wire,promise);
    ensurePoll(); return promise;
  }
  function settle(frame) {
    const pending = promises.get(frame.ref);
    if (!pending) return;
    promises.delete(frame.ref);
    try { if (frame.ok) pending.resolve(options.decode(frame.value)); else pending.reject(failureValue(frame)); }
    catch (failure) { pending.reject(failure); }
  }
  function invoke(frame) {
    const entry = callbacks.get(frame.callback);
    if (!entry || entry.wire !== !!frame.wire) fail('Unknown or released callback');
    if (entry.wire) return entry.fn(frame.args);
    const values = options.decodeMany(frame.args), receiver = options.decode(frame.receiver);
    const run = () => Reflect.apply(entry.fn,receiver,values);
    const value = typeof __hostCallback === 'function' ? __hostCallback(run) : run();
    if (!globalThis.__ttIsPromise(value)) options.prepareValue?.(value);
    return options.encode(value);
  }
  function bindings(frame) {
    const values = options.decode(frame.values);
    namespaces.set(frame.path,values);
    if (typeof globalThis.__ttLegacyBindingsChanged === 'function') globalThis.__ttLegacyBindingsChanged(frame.path,values);
  }
  function event(json) {
    const frame = JSON.parse(json);
    if (frame.event === 'settle') { settle(frame); return 'null'; }
    if (frame.event === 'bindings') { bindings(frame); return 'null'; }
    if (frame.event !== 'callback') fail('Unknown worker event');
    let response;
    try { response = {event:'callbackResult',call:frame.call,ok:true,value:invoke(frame)}; }
    catch (failure) { response = {event:'callbackResult',call:frame.call,ok:false,error:describe(failure),...thrownValue(failure)}; }
    return JSON.stringify(response);
  }
  function cancel(value) {
    const entry = options.entry(value);
    if (!entry || entry.kind !== 'promise') fail('cancel requires a remote Promise');
    const pending = promises.get(entry.id);
    if (!pending) return false;
    const cancelled = options.request({op:'cancel',ref:entry.id});
    if (!promises.has(entry.id)) return false;
    promises.delete(entry.id);
    pending.reject(Object.assign(new Error('Legacy addon operation cancelled'),{name:'AbortError',code:'ERR_BRIDGE_CANCELLED'}));
    return !!cancelled;
  }
  function releasePromise(id) {
    const pending = promises.get(id);
    if (!pending) return false;
    promises.delete(id);
    pending.reject(Object.assign(new Error('Legacy addon Promise reference has been released'),{code:'ERR_BRIDGE_RELEASED'}));
    return true;
  }
  function clear(failure = new Error('Legacy addon bridge disposed')) {
    if (timer !== null) timers.clearTimeout(timer);
    timer = null;
    for (const pending of promises.values()) pending.reject(failure);
    promises.clear(); callbacks.clear(); localPromises.clear(); namespaces.clear(); pendingLocal = 0;
  }
  function releaseLocal(value) {
    const id = callbackIds.get(value);
    if (id && callbacks.has(id)) return releaseCallback(id);
    const promiseId = localPromiseIds.get(value);
    if (!promiseId || !localPromises.has(promiseId)) return undefined;
    options.request({op:'releaseGuestPromise',promise:promiseId});
    const entry = localPromises.get(promiseId);
    if (entry.pending) pendingLocal--;
    localPromises.delete(promiseId); return true;
  }
  function localReference(wire) {
    if (wire.type === 'callback') {
      const entry = callbacks.get(wire.id);
      if (!entry) fail('Callback has been released');
      return entry.original;
    }
    if (wire.type === 'guestPromise') {
      const entry = localPromises.get(wire.id);
      if (!entry) fail('Guest Promise has been released');
      return entry.value;
    }
    return undefined;
  }
  return {error,failureValue,localReference,registerCallback,releaseCallback,encodeReference,promiseReference,event,clear,ensurePoll,cancel,releaseLocal,releasePromise,
    watchNamespace(path) { if (!namespaces.has(path)) namespaces.set(path,null); ensurePoll(); }};
};
