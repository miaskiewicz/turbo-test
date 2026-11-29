// Experimental synchronous proxies. The runner installs this only with the bridge flag.
(() => {
  const references = new Map();
  const metadata = new WeakMap();

  function invalidate() {
    for (const entry of references.values()) entry.active = false;
    references.clear();
  }
  function request(message) {
    let response;
    try { response = JSON.parse(globalThis.__ttLegacyAddonRequest(JSON.stringify(message))); }
    catch (error) { invalidate(); throw error; }
    if (!response.ok) {
      const detail = response.error;
      const ErrorType = { TypeError, RangeError, SyntaxError, ReferenceError }[detail.name] || Error;
      const error = new ErrorType(detail.message);
      error.name = detail.name;
      if (detail.code !== undefined) error.code = detail.code;
      if (typeof detail.stack === 'string') error.stack = detail.stack;
      throw error;
    }
    return response.value;
  }
  function fail(message) { throw new TypeError(`Legacy addon bridge: ${message}`); }
  function entryFor(value) {
    const entry = metadata.get(value);
    if (entry && !entry.active) fail('remote reference has been released');
    return entry;
  }
  function scalar(value) {
    if (value === undefined) return { type: 'undefined' };
    if (typeof value === 'bigint') return { type: 'bigint', value: String(value) };
    if (typeof value === 'number' && (!Number.isFinite(value) || Object.is(value, -0))) {
      return { type: 'number', value: Object.is(value, -0) ? '-0' : String(value) };
    }
    return value;
  }
  function scalarArgument(value) {
    if (typeof value === 'symbol') fail('symbols are unsupported');
    return scalar(value);
  }
  function ownEntries(value, seen) {
    if (Object.getOwnPropertySymbols(value).length) fail('symbol keys are unsupported');
    const descriptors = Object.getOwnPropertyDescriptors(value);
    return Object.keys(descriptors).map(key => {
      const descriptor = descriptors[key];
      if (!('value' in descriptor)) fail('accessor properties are unsupported');
      if (!descriptor.enumerable) fail('non-enumerable properties are unsupported');
      if (!descriptor.writable || !descriptor.configurable) fail('custom property descriptors are unsupported');
      return [key, encode(descriptor.value, seen)];
    });
  }
  function encodeArray(value, seen) {
    if (!Object.getOwnPropertyDescriptor(value, 'length').writable) fail('read-only array length is unsupported');
    const keys = Reflect.ownKeys(value);
    if (keys.length !== value.length + 1) fail('sparse arrays or extra properties are unsupported');
    const items = [];
    for (let index = 0; index < value.length; index++) {
      const descriptor = Object.getOwnPropertyDescriptor(value, String(index));
      validateArrayEntry(descriptor);
      items.push(encode(descriptor.value, seen));
    }
    return { type: 'array', value: items };
  }
  function validateArrayEntry(descriptor) {
    if (!descriptor || !('value' in descriptor)) fail('array accessors are unsupported');
    if (!descriptor.enumerable) fail('non-enumerable array entries are unsupported');
    if (!descriptor.writable || !descriptor.configurable) fail('custom array descriptors are unsupported');
  }
  function encodeBytes(value) {
    if (value.byteLength > 700000) fail('binary argument exceeds limit');
    const keys = Reflect.ownKeys(value);
    const count = value instanceof Uint8Array ? value.length : 0;
    if (keys.length !== count || keys.some((key, index) => key !== String(index))) {
      fail('binary objects with extra properties are unsupported');
    }
    return { type: 'bytes', value: Buffer.from(value).toString('base64') };
  }
  function encodeObject(value, seen) {
    if (seen.has(value)) fail('cyclic or shared arguments are unsupported');
    if (seen.size >= 64) fail('argument object limit exceeded');
    seen.add(value);
    if (value instanceof Uint8Array || value instanceof ArrayBuffer) return encodeBytes(value);
    if (Array.isArray(value)) return encodeArray(value, seen);
    if (Object.getPrototypeOf(value) !== Object.prototype) fail('non-plain objects are unsupported');
    return { type: 'object', value: ownEntries(value, seen) };
  }
  function encode(value, seen = new Set()) {
    if (value === null || (typeof value !== 'object' && typeof value !== 'function')) {
      return scalarArgument(value);
    }
    const entry = entryFor(value);
    if (entry) return { ref: entry.id };
    if (typeof value === 'function') fail('callbacks are unsupported');
    return encodeObject(value, seen);
  }
  function decodeObject(value) {
    if (value.type === 'undefined') return undefined;
    if (value.type === 'bigint') return BigInt(value.value);
    if (value.type === 'number') return Number(value.value);
    return decodeComposite(value);
  }
  function decodeComposite(value) {
    if (value.type === 'bytes') return Buffer.from(value.value, 'base64');
    if (value.type === 'array') return value.value.map(decode);
    if (value.type === 'object') return Object.fromEntries(value.value.map(([k, v]) => [k, decode(v)]));
    if (Object.hasOwn(value, 'ref')) return proxy(value);
    return fail('invalid worker response');
  }
  function decode(value) {
    return value !== null && typeof value === 'object' ? decodeObject(value) : value;
  }
  function keyFor(key) {
    if (typeof key !== 'string') fail('symbol properties are unsupported');
    return key;
  }
  function encodeArgs(args) {
    const seen = new Set();
    return args.map(arg => encode(arg, seen));
  }
  function encodeReceiver(receiver) {
    if (receiver !== undefined && receiver !== null && !entryFor(receiver)) {
      fail('local receivers are unsupported');
    }
    return encode(receiver);
  }
  function remote(entry, op, extra = {}) {
    if (!entry.active) fail('remote reference has been released');
    return decode(request({ op, ref: entry.id, ...extra }));
  }
  const localArrayMethods = new Set(['map', 'flatMap', 'filter', 'forEach', 'some', 'every',
    'find', 'findIndex', 'reduce', 'reduceRight', 'values', 'entries', 'keys', 'slice', 'includes']);
  const localArrayConstructor = Array;
  const localArrayIterator = Array.prototype[Symbol.iterator];
  const localArrayBuiltins = new Map([...localArrayMethods].map(key => [key, Array.prototype[key]]));
  function arrayProperty(entry, key) {
    if (!entry.active) fail('remote reference has been released');
    if (key === Symbol.iterator) {
      if (remote(entry, 'hasIteratorOverride')) fail('custom array iterators are unsupported');
      return localArrayIterator;
    }
    const result = request({ op: 'getArrayMethod', ref: entry.id, key });
    if (!result.original) return decode(result.value);
    return key === 'constructor' ? localArrayConstructor : localArrayBuiltins.get(key);
  }
  function hasInstance(entry, value) {
    if (!entry.active) fail('remote reference has been released');
    const item = entryFor(value);
    if (!item) return false;
    return !!request({ op: 'instanceof', ref: item.id, constructor: entry.id });
  }
  function symbolProperty(entry, key) {
    if (key === Symbol.toStringTag) return remote(entry, 'getToStringTag');
    if (Symbol.keyFor(key) !== undefined) return remote(entry, 'getSymbolFor', { key: Symbol.keyFor(key) });
    if (key === Symbol.hasInstance && entry.kind === 'function') return value => hasInstance(entry, value);
    return fail('symbol properties are unsupported');
  }
  function isLocalArrayProperty(key) {
    return key === Symbol.iterator || key === 'constructor' || localArrayMethods.has(key);
  }
  function proxyGet(entry, key) {
    if (entry.kind === 'array' && isLocalArrayProperty(key)) {
      return arrayProperty(entry, key);
    }
    if (typeof key === 'symbol') return symbolProperty(entry, key);
    if (entry.kind === 'function' && ['call', 'apply', 'bind'].includes(key)) {
      fail('function call/apply/bind properties are unsupported; use Reflect.apply');
    }
    return remote(entry, 'get', { key: keyFor(key) });
  }
  function handler(entry) {
    return {
      get(_target, key) { return proxyGet(entry, key); },
      set(_target, key, value) { return remote(entry, 'set', { key: keyFor(key), value: encode(value) }); },
      has(_target, key) { return remote(entry, 'has', { key: keyFor(key) }); },
      deleteProperty(_target, key) { return remote(entry, 'delete', { key: keyFor(key) }); },
      apply(_target, receiver, args) { return remote(entry, 'apply', { receiver: encodeReceiver(receiver), args: encodeArgs(args) }); },
      construct(_target, args) { return remote(entry, 'construct', { args: encodeArgs(args) }); },
      ownKeys() { return fail('property enumeration is unsupported; use snapshot'); },
      getOwnPropertyDescriptor() { return fail('property descriptors are unsupported'); },
      defineProperty() { return fail('property descriptors are unsupported'); },
      getPrototypeOf() { return fail('prototype inspection is unsupported'); },
      setPrototypeOf() { return fail('prototype mutation is unsupported'); },
      preventExtensions() { return fail('preventExtensions is unsupported'); },
    };
  }
  function proxy(value) {
    const old = references.get(value.ref);
    if (old) return old.proxy;
    const entry = { id: value.ref, kind: value.kind, active: true };
    const target = value.kind === 'function' ? function () {} : value.kind === 'array' ? [] : {};
    entry.proxy = new Proxy(target, handler(entry));
    references.set(entry.id, entry);
    metadata.set(entry.proxy, entry);
    return entry.proxy;
  }
  globalThis.__ttLegacyAddonBridge = Object.freeze({
    load(path) { return decode(request({ op: 'load', path })); },
    snapshot(value) {
      const entry = entryFor(value);
      if (!entry) fail('snapshot requires a remote reference');
      return remote(entry, 'snapshot');
    },
    release(value) {
      const entry = entryFor(value);
      if (!entry) fail('release requires a remote reference');
      const result = remote(entry, 'release');
      entry.active = false;
      references.delete(entry.id);
      return result;
    },
  });
})();
