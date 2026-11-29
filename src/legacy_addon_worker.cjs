'use strict';

// Experimental Node-side transport for #391, used only when the runner opts in.
// Dedicated descriptors keep addon stdout/stderr out of the protocol.
const fs = require('node:fs');
const path = require('node:path');
const MAX_LINE = 1024 * 1024;
const MAX_REFS = 4096;
const originalArrayIterator = Array.prototype[Symbol.iterator];
const arrayMethodNames = ['constructor', 'map', 'flatMap', 'filter', 'forEach', 'some', 'every',
  'find', 'findIndex', 'reduce', 'reduceRight', 'values', 'entries', 'keys', 'slice', 'includes'];
const originalArrayMethods = new Map(arrayMethodNames.map(key => [key, Array.prototype[key]]));
const refs = new Map();
const ids = new WeakMap();
let nextRef = 1;

function failure(code, message) {
  const error = new Error(message);
  error.code = code;
  throw error;
}
function getRef(id) {
  if (!Number.isSafeInteger(id) || !refs.has(id)) failure('ERR_BRIDGE_REF', 'Unknown reference');
  return refs.get(id);
}
function saveRef(value) {
  const existing = ids.get(value);
  if (existing && refs.has(existing)) return existing;
  if (refs.size >= MAX_REFS) failure('ERR_BRIDGE_LIMIT', 'Too many live references');
  const id = nextRef++;
  refs.set(id, value);
  ids.set(value, id);
  return id;
}
const MAX_DEPTH = 64;
function primitive(value) {
  return value === null || typeof value === 'boolean' || typeof value === 'string' ||
    (typeof value === 'number' && Number.isFinite(value) && !Object.is(value, -0));
}
function special(value) {
  if (value === undefined) return { type: 'undefined' };
  if (typeof value === 'bigint') return { type: 'bigint', value: String(value) };
  if (typeof value === 'number') return { type: 'number', value: Object.is(value, -0) ? '-0' : String(value) };
  return undefined;
}
function kind(value) {
  if (typeof value === 'function') return 'function';
  if (Array.isArray(value)) return 'array';
  if (Buffer.isBuffer(value)) return 'buffer';
  if (value instanceof Uint8Array) return 'uint8array';
  return 'object';
}
function encode(value) {
  if (primitive(value)) return value;
  const scalar = special(value);
  if (scalar) return scalar;
  if (value instanceof Promise) {
    value.catch(() => {});
    return failure('ERR_BRIDGE_VALUE', 'Promises are not supported');
  }
  if (typeof value === 'object' || typeof value === 'function') return { ref: saveRef(value), kind: kind(value) };
  return failure('ERR_BRIDGE_VALUE', 'Unsupported return value');
}
function readNumber(value) {
  const values = { 'NaN': NaN, 'Infinity': Infinity, '-Infinity': -Infinity, '-0': -0 };
  if (!Object.hasOwn(values, value)) return failure('ERR_BRIDGE_VALUE', 'Invalid special number');
  return values[value];
}
function readBytes(value) {
  if (typeof value !== 'string' || !/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/.test(value)) {
    return failure('ERR_BRIDGE_VALUE', 'Invalid base64 bytes');
  }
  const bytes = Buffer.from(value, 'base64');
  if (bytes.toString('base64') !== value) return failure('ERR_BRIDGE_VALUE', 'Noncanonical base64 bytes');
  return bytes;
}
function readBigint(value) {
  if (typeof value !== 'string' || !/^(?:0|-?[1-9][0-9]*)$/.test(value)) {
    return failure('ERR_BRIDGE_VALUE', 'Invalid bigint');
  }
  return BigInt(value);
}
function readObject(entries, depth) {
  if (!Array.isArray(entries)) return failure('ERR_BRIDGE_VALUE', 'Invalid object entries');
  const result = {};
  for (const entry of entries) {
    if (!Array.isArray(entry) || entry.length !== 2 || typeof entry[0] !== 'string' || Object.hasOwn(result, entry[0])) {
      return failure('ERR_BRIDGE_VALUE', 'Invalid or duplicate object key');
    }
    Object.defineProperty(result, entry[0], { value: decode(entry[1], depth + 1), enumerable: true, writable: true, configurable: true });
  }
  return result;
}
function readCollection(value, depth) {
  if (value.type === 'object') return readObject(value.value, depth);
  if (value.type === 'array' && Array.isArray(value.value)) return value.value.map(item => decode(item, depth + 1));
  return failure('ERR_BRIDGE_VALUE', 'Unsupported argument value');
}
function readTagged(value, depth) {
  if (value.type === 'undefined' && Object.keys(value).length === 1) return undefined;
  if (Object.keys(value).length !== 2 || !Object.hasOwn(value, 'value')) return failure('ERR_BRIDGE_VALUE', 'Invalid tagged value');
  return readTaggedValue(value, depth);
}
function readTaggedValue(value, depth) {
  switch (value.type) {
    case 'number': return readNumber(value.value);
    case 'bigint': return readBigint(value.value);
    case 'bytes': return readBytes(value.value);
    default: return readCollection(value, depth);
  }
}
function decodeObject(value, depth) {
  if (Object.hasOwn(value, 'ref')) {
    const keys = Object.keys(value);
    if (keys.length > 2 || (keys.length === 2 && !Object.hasOwn(value, 'kind'))) return failure('ERR_BRIDGE_VALUE', 'Invalid reference');
    return getRef(value.ref);
  }
  return readTagged(value, depth);
}
function decode(value, depth = 0) {
  if (depth > MAX_DEPTH) return failure('ERR_BRIDGE_LIMIT', 'Value nesting limit exceeded');
  if (primitive(value)) return value;
  if (!value || typeof value !== 'object' || Array.isArray(value)) return failure('ERR_BRIDGE_VALUE', 'Unsupported argument value');
  return decodeObject(value, depth);
}

function ordinaryDescriptor(descriptor) {
  return descriptor && descriptor.enumerable && descriptor.writable && descriptor.configurable && Object.hasOwn(descriptor, 'value');
}
function snapshotObject(value, seen, depth) {
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype) return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot exotic object');
  const entries = [];
  for (const key of Reflect.ownKeys(value)) {
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    if (typeof key !== 'string' || !ordinaryDescriptor(descriptor)) {
      return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot symbols, accessors or hidden properties');
    }
    entries.push([key, snapshot(descriptor.value, seen, depth + 1)]);
  }
  return { type: 'object', value: entries };
}
function snapshotArray(value, seen, depth) {
  if (!Object.getOwnPropertyDescriptor(value, 'length').writable || Reflect.ownKeys(value).length !== value.length + 1) return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot sparse or extended array');
  const result = [];
  for (let i = 0; i < value.length; i++) {
    const descriptor = Object.getOwnPropertyDescriptor(value, String(i));
    if (!ordinaryDescriptor(descriptor)) return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot sparse array or accessor');
    result.push(snapshot(descriptor.value, seen, depth + 1));
  }
  return { type: 'array', value: result };
}
function snapshotBytes(value) {
  if (Reflect.ownKeys(value).length !== value.length) return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot bytes with extra properties');
  return { type: 'bytes', value: Buffer.from(value).toString('base64') };
}
function snapshotStructured(value, state, depth) {
  if (!value || typeof value !== 'object') return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot this value');
  if (state.seen.has(value)) return failure('ERR_BRIDGE_VALUE', 'Cannot snapshot cycles or shared references');
  state.seen.add(value);
  if (value instanceof Uint8Array) return snapshotBytes(value);
  return Array.isArray(value) ? snapshotArray(value, state, depth) : snapshotObject(value, state, depth);
}
function snapshot(value, state = { seen: new Set(), remaining: 10000 }, depth = 0) {
  if (depth > MAX_DEPTH || --state.remaining < 0) return failure('ERR_BRIDGE_LIMIT', 'Value nesting or size limit exceeded');
  if (primitive(value)) return value;
  const scalar = special(value);
  if (scalar) return scalar;
  return snapshotStructured(value, state, depth);
}

function getObjectAndKey(request) {
  if (typeof request.key !== 'string') failure('ERR_BRIDGE_REQUEST', 'Expected string key');
  return [getRef(request.ref), request.key];
}
function member(request) {
  const [object, key] = getObjectAndKey(request);
  return [object, Reflect.get(object, key)];
}
function args(request) {
  if (!Array.isArray(request.args)) failure('ERR_BRIDGE_REQUEST', 'Expected argument array');
  const values = [];
  for (let i = 0; i < request.args.length; i++) values.push(decode(request.args[i]));
  return values;
}
function invoke(request) {
  const [object, fn] = member(request);
  if (typeof fn !== 'function') failure('ERR_BRIDGE_VALUE', 'Property is not callable');
  return Reflect.apply(fn, object, args(request));
}
function executeProperty(request) {
  const [object, key] = getObjectAndKey(request);
  switch (request.op) {
    case 'set': return Reflect.set(object, key, decode(request.value));
    case 'has': return Reflect.has(object, key);
    case 'hasOwn': return Object.hasOwn(object, key);
    case 'delete': return Reflect.deleteProperty(object, key);
  }
}
function executeCall(request) {
  const fn = getRef(request.ref);
  if (typeof fn !== 'function') failure('ERR_BRIDGE_VALUE', 'Reference is not callable');
  if (request.op === 'construct') return Reflect.construct(fn, args(request));
  return Reflect.apply(fn, Object.hasOwn(request, 'receiver') ? decode(request.receiver) : undefined, args(request));
}
function hasIteratorOverride(request) {
  const value = getRef(request.ref);
  if (!Array.isArray(value)) return failure('ERR_BRIDGE_VALUE', 'Reference is not an array');
  return Reflect.get(value, Symbol.iterator) !== originalArrayIterator;
}
function getSymbolFor(request) {
  if (typeof request.key !== 'string') return failure('ERR_BRIDGE_REQUEST', 'Expected string symbol key');
  return Reflect.get(getRef(request.ref), Symbol.for(request.key));
}
function getArrayMethod(request) {
  if (typeof request.key !== 'string' || !originalArrayMethods.has(request.key)) {
    return failure('ERR_BRIDGE_REQUEST', 'Unsupported array method');
  }
  const array = getRef(request.ref);
  if (!Array.isArray(array)) return failure('ERR_BRIDGE_VALUE', 'Reference is not an array');
  const value = Reflect.get(array, request.key);
  if (value === originalArrayMethods.get(request.key)) return { type: 'arrayMethod', original: true };
  return { type: 'arrayMethod', original: false, value: encode(value) };
}
function executeRequest(request) {
  if (request.op === 'ping') return 'pong';
  if (request.op === 'getSymbolFor') return getSymbolFor(request);
  if (request.op === 'getToStringTag') return Reflect.get(getRef(request.ref), Symbol.toStringTag);
  if (request.op === 'hasIteratorOverride') return hasIteratorOverride(request);
  if (['set', 'has', 'hasOwn', 'delete'].includes(request.op)) return executeProperty(request);
  if (['apply', 'construct'].includes(request.op)) return executeCall(request);
  return execute(request);
}
function load(request) {
  if (typeof request.path !== 'string' || !path.isAbsolute(request.path)) {
    failure('ERR_BRIDGE_REQUEST', 'Expected absolute module path');
  }
  return require(request.path);
}
function execute(request) {
  switch (request.op) {
    case 'load': return load(request);
    case 'get': return member(request)[1];
    case 'call': return invoke(request);
    case 'instanceof': return getRef(request.ref) instanceof getRef(request.constructor);
    case 'release':
      getRef(request.ref);
      return refs.delete(request.ref);
    default: return failure('ERR_BRIDGE_REQUEST', 'Unknown operation');
  }
}
function writeAll(bytes) {
  for (let offset = 0; offset < bytes.length;) {
    offset += fs.writeSync(3, bytes, offset, bytes.length - offset);
  }
}
function respond(response) {
  let data = Buffer.from(JSON.stringify(response) + '\n');
  if (data.length > MAX_LINE) {
    data = Buffer.from(JSON.stringify(errorResponse(response.id,
      Object.assign(new Error('Response too large'), { code: 'ERR_BRIDGE_LIMIT' }))) + '\n');
  }
  writeAll(data);
}
function errorField(error, field) {
  try { return typeof error?.[field] === 'string' ? error[field] : undefined; }
  catch { return undefined; }
}
function errorMessage(error) {
  const message = errorField(error, 'message');
  if (message !== undefined) return message;
  try { return String(error); } catch { return 'Non-Error thrown'; }
}
function errorResponse(id, error) {
  const code = errorField(error, 'code');
  const stack = errorField(error, 'stack');
  return { id, ok: false, error: {
    name: errorField(error, 'name') ?? 'Error',
    message: errorMessage(error),
    ...(code === undefined ? {} : { code }),
    ...(stack === undefined ? {} : { stack }),
  } };
}
function validId(id) {
  return Number.isSafeInteger(id) || (typeof id === 'string' && Buffer.byteLength(id) <= 128);
}
function parseRequest(line) {
  let request;
  try { request = JSON.parse(line); } catch { failure('ERR_BRIDGE_REQUEST', 'Invalid JSON'); }
  if (!request || typeof request !== 'object' || Array.isArray(request)) {
    failure('ERR_BRIDGE_REQUEST', 'Expected request object');
  }
  if (!validId(request.id)) {
    failure('ERR_BRIDGE_REQUEST', 'Expected request id');
  }
  return request;
}
function responseValue(request) {
  if (request.op === 'snapshot') return snapshot(getRef(request.ref));
  if (request.op === 'getArrayMethod') return getArrayMethod(request);
  return encode(executeRequest(request));
}
function processLine(line) {
  let id = null;
  try {
    const request = parseRequest(line);
    id = request.id;
    const value = responseValue(request);
    respond({ id, ok: true, value });
  } catch (error) {
    respond(errorResponse(id, error));
  }
}
let pending = Buffer.alloc(0);
let overflow = false;
function consumePart(part, ended) {
  if (!overflow && pending.length + part.length <= MAX_LINE) pending = Buffer.concat([pending, part]);
  else overflow = true;
  if (!ended) return;
  if (overflow) respond(errorResponse(null, Object.assign(new Error('Request too large'), { code: 'ERR_BRIDGE_LIMIT' })));
  else processLine(pending.toString('utf8'));
  pending = Buffer.alloc(0);
  overflow = false;
}
fs.createReadStream(null, { fd: 4 }).on('data', chunk => {
  let start = 0;
  for (let i = 0; i < chunk.length; i++) {
    if (chunk[i] !== 10) continue;
    consumePart(chunk.subarray(start, i), true);
    start = i + 1;
  }
  consumePart(chunk.subarray(start), false);
}).on('end', () => {
  if (overflow) respond(errorResponse(null, Object.assign(new Error('Request too large'), { code: 'ERR_BRIDGE_LIMIT' })));
  else if (pending.length) respond(errorResponse(null, Object.assign(new Error('Incomplete request'), { code: 'ERR_BRIDGE_REQUEST' })));
  process.exit(0);
});
