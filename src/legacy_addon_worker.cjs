'use strict';

// Experimental Node-side transport for #391, used only when the runner opts in.
// Dedicated descriptors keep addon stdout/stderr out of the protocol.
const fs = require('node:fs');
const path = require('node:path');
const { Worker, MessageChannel, receiveMessageOnPort } = require('node:worker_threads');
const nativePromiseThen = Promise.prototype.then;
const nativeNow = Date.now;
const nativeSetTimeout = setTimeout;
const callbackErrors = {TypeError,RangeError,SyntaxError,ReferenceError,Error};
const {isPromise,isNativeError} = require('node:util').types;
const promises = new Map();
const callbacks = new Map();
const callbackCalls = new Map();
const guestPromises = new Map();
const callbackInfo = new WeakMap();
const guestPromiseInfo = new WeakMap();
const namespaces = new Map();
let nextCallbackCall = 1;
let callbackDepth = 0;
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
  if (refs.size >= MAX_REFS || !Number.isSafeInteger(nextRef)) failure('ERR_BRIDGE_LIMIT', 'Too many live references');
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
  if (isPromise(value)) return 'promise';
  if (typeof value === 'function') return 'function';
  if (Array.isArray(value)) return 'array';
  if (Buffer.isBuffer(value)) return 'buffer';
  if (value instanceof Uint8Array) return 'uint8array';
  return 'object';
}
function codecOperation(operation) {
  try { return operation(); }
  catch (error) {
    if (!error.code && String(error.message).startsWith('Legacy addon bridge:')) {
      error.code = String(error.message).includes('limit') ? 'ERR_BRIDGE_LIMIT' : 'ERR_BRIDGE_VALUE';
    }
    throw error;
  }
}
function encode(value) {
  const graph = codecOperation(() => codecValues.encode(value));
  return graph.nodes.length ? graph : graph.roots[0];
}
function encodeReference(value, context = {}) {
  if (callbackInfo.has(value)) return {type:'callback',id:callbackInfo.get(value),constructible:false};
  if (guestPromiseInfo.has(value)) return {type:'guestPromise',id:guestPromiseInfo.get(value)};
  const owner = owners.encodeReference(value);
  if (owner !== undefined) return owner;
  if (isPromise(value)) return encodePromise(value);
  return encodeNodeReference(value,context);
}
function encodeNodeReference(value,context) {
  if (context.copy && typeof value !== 'function') return undefined;
  const wire = {ref:saveRef(value),kind:kind(value)};
  if (wire.kind === 'function') wire.constructible = reflection.isConstructible(value);
  return wire;
}
function decodeReference(wire) {
  if (wire.type === 'callback') return guestCallback(wire.id);
  if (wire.type === 'guestPromise') return guestPromise(wire.id);
  if (wire.type === 'localObject') return owners.decodeReference(wire);
  if (Object.hasOwn(wire,'ref')) return getRef(wire.ref);
  return undefined;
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
    case 'callback': return guestCallback(value.value);
    case 'guestPromise': return guestPromise(value.value);
    default: return readCollection(value, depth);
  }
}
function decode(value, depth = 0) {
  if (depth > MAX_DEPTH) return failure('ERR_BRIDGE_LIMIT', 'Value nesting limit exceeded');
  if (primitive(value)) return value;
  validateWireObject(value);
  const modern = ['graph','symbol','intrinsic','callback','guestPromise','localObject'].includes(value.type);
  if (modern || Object.hasOwn(value,'ref')) return codecOperation(() => codecValues.decode(value));
  return readTagged(value, depth);
}

function validateWireObject(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return failure('ERR_BRIDGE_VALUE','Unsupported argument value');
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
  if (request.args?.type === 'graph') return codecOperation(() => codecValues.decodeMany(request.args));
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
const requestOperations = {
  reflect:request=>codecOperation(() => reflection.execute(getRef(request.ref),request.method,request.args)),
  releaseLocal:request=>owners.invalidate(request.wire),
  cancel:request=>cancelPromise(request.ref),
  releaseCallback:request=>callbacks.delete(request.callback),
  settleGuest:settleGuestPromise,
  releaseGuestPromise:request=>guestPromises.delete(request.promise),
  ping:()=> 'pong', getSymbolFor,
  getToStringTag:request=>Reflect.get(getRef(request.ref),Symbol.toStringTag),
  hasIteratorOverride,
  set:executeProperty,has:executeProperty,hasOwn:executeProperty,delete:executeProperty,
  apply:executeCall,construct:executeCall,
};
function executeRequest(request) {
  if (Object.hasOwn(requestOperations,request.op)) return requestOperations[request.op](request);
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
      cancelPromise(request.ref);
      return refs.delete(request.ref);
    default: return failure('ERR_BRIDGE_REQUEST', 'Unknown operation');
  }
}
function respond(response) {
  if (response.event !== 'bindings') flushBindings();
  let data = JSON.stringify(response) + '\n';
  if (Buffer.byteLength(data) > MAX_LINE) {
    const error = Object.assign(new Error('Response too large'), {code:'ERR_BRIDGE_LIMIT'});
    if (response.event === 'callback') throw error;
    const rejected = errorResponse(response.id, error);
    if (response.event === 'settle') Object.assign(rejected, {event:'settle',ref:response.ref});
    data = JSON.stringify(rejected) + '\n';
  }
  io.port.postMessage({write:data});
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
function thrownValue(value) {
  return isNativeError(value) ? {} : {thrown:encode(value)};
}
function receivedFailure(frame) {
  return Object.hasOwn(frame,'thrown') ? decode(frame.thrown) : receivedError(frame.error);
}
function errorResponse(id, error) {
  const code = errorField(error, 'code');
  const stack = errorField(error, 'stack');
  return { id, ok: false, ...thrownValue(error), error: {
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
  if (request.op === 'snapshot') return codecOperation(() => codecValues.encodeCopyDeep(getRef(request.ref)));
  if (request.op === 'reflect') return executeRequest(request);
  if (request.op === 'getArrayMethod') return getArrayMethod(request);
  return encode(executeRequest(request));
}
function processLine(line) {
  let id = null;
  try {
    const request = parseRequest(line);
    if (request.event === 'callbackResult') return finishCallback(request);
    id = request.id;
    if (request.op === 'poll') return nativeSetTimeout(() => respond({id,ok:true,value:true}), 1);
    if (request.op === 'loadImport') return loadImport(request);
    respond({ id, ok: true, value: responseValue(request) });
  } catch (error) {
    respond(errorResponse(id, error));
  }
}
function acceptLine(line) {
  let frame;
  try { frame = JSON.parse(line); } catch { return processLine(line); }
  if (frame?.event === 'callbackResult') return finishCallback(frame);
  processLine(line);
}
function readIncoming(message) {
  if (message.line !== undefined) return acceptLine(message.line);
  if (message.error) respond(errorResponse(null, Object.assign(new Error(message.error.message), {code:message.error.code})));
  if (message.end) io.port.postMessage({shutdown:true});
  if (message.closed) process.exit(0);
}
function finishCallback(frame) {
  const pending = callbackCalls.get(frame.call);
  if (!pending) return failure('ERR_BRIDGE_CALLBACK', 'Unknown callback completion');
  if (typeof frame.ok !== 'boolean') return failure('ERR_BRIDGE_CALLBACK', 'Invalid callback completion');
  pending.frame = frame;
}
function receivedError(detail) {
  detail ||= {};
  const Constructor = Object.hasOwn(callbackErrors,detail.name) ? callbackErrors[detail.name] : callbackErrors.Error;
  const error = new Constructor(detail.message || 'Guest callback failed');
  if (detail.name) error.name = detail.name;
  if (detail.code !== undefined) error.code = detail.code;
  if (typeof detail.stack === 'string') error.stack = detail.stack;
  return error;
}
function waitForCallback(pending, raw) {
  const deadline = nativeNow() + 10000;
  while (!pending.frame) {
    const sequence = Atomics.load(io.wake, 0);
    const item = receiveMessageOnPort(io.port);
    if (item) { readIncoming(item.message); continue; }
    const remaining = deadline - nativeNow();
    if (remaining <= 0) failure('ERR_BRIDGE_TIMEOUT', 'Guest callback timed out');
    Atomics.wait(io.wake, 0, sequence, remaining);
  }
  if (!pending.frame.ok) throw receivedFailure(pending.frame);
  return raw ? pending.frame.value : decode(pending.frame.value);
}
function callGuest(callback, receiver, values, settings = {}) {
  if (callbackDepth >= 32 || callbackCalls.size >= 4096) failure('ERR_BRIDGE_LIMIT', 'Callback nesting limit exceeded');
  if (!Number.isSafeInteger(nextCallbackCall)) failure('ERR_BRIDGE_LIMIT', 'Callback id exhausted');
  const call = nextCallbackCall++, pending = {frame:null};
  callbackCalls.set(call, pending); callbackDepth++;
  try {
    respond({event:'callback',call,callback,wire:!!settings.wire,args:settings.wire ? values : codecOperation(() => codecValues.encodeMany(values)),receiver:encode(receiver)});
    return waitForCallback(pending,settings.wire);
  } finally { callbackDepth--; callbackCalls.delete(call); }
}
function guestCallback(id) {
  if (!Number.isSafeInteger(id) || id < 1) failure('ERR_BRIDGE_CALLBACK', 'Invalid callback id');
  if (callbacks.has(id)) return callbacks.get(id);
  if (callbacks.size >= 4096) failure('ERR_BRIDGE_LIMIT', 'Too many callback references');
  const callback = {invoke(...values) {
    if (!callbacks.has(id)) failure('ERR_BRIDGE_CALLBACK_RELEASED','Guest callback has been released');
    return callGuest(id, this, values);
  }}.invoke;
  callbackInfo.set(callback,id); callbacks.set(id, callback); return callback;
}
function guestPromise(id) {
  if (!Number.isSafeInteger(id) || id < 1) failure('ERR_BRIDGE_VALUE', 'Invalid guest Promise id');
  if (guestPromises.has(id)) return guestPromises.get(id).promise;
  if (guestPromises.size >= 4096) failure('ERR_BRIDGE_LIMIT', 'Too many guest Promises');
  let resolve, reject;
  const promise = new Promise((ok, no) => {resolve=ok;reject=no;});
  guestPromiseInfo.set(promise,id); guestPromises.set(id, {promise,resolve,reject,settled:false}); return promise;
}
function settleGuestPromise(request) {
  const pending = guestPromises.get(request.promise);
  if (!pending) failure('ERR_BRIDGE_VALUE', 'Unknown guest Promise');
  if (pending.settled) return false;
  pending.settled = true;
  if (request.ok) pending.resolve(decode(request.value));
  else pending.reject(receivedFailure(request));
  return true;
}
function settlePromise(id, state, ok, value) {
  if (state.cancelled) return;
  if (ok) {
    try { return respond({event:'settle',ref:id,ok:true,value:encode(value)}); }
    catch (error) { return respond({...errorResponse(null,error),event:'settle',ref:id}); }
  }
  respond({...errorResponse(null,value),event:'settle',ref:id});
}
function encodePromise(value) {
  const ref = saveRef(value);
  if (!promises.has(ref)) {
    const state = {cancelled:false}; promises.set(ref,state);
    nativePromiseThen.call(value, value => settlePromise(ref,state,true,value), error => settlePromise(ref,state,false,error));
  }
  return {ref,kind:'promise'};
}
function cancelPromise(ref) {
  const state = promises.get(ref);
  if (!state) return false;
  state.cancelled = true; promises.delete(ref); return true;
}
function loadImport(request) {
  if (callbackDepth) return respond(errorResponse(request.id,Object.assign(new Error('Async module import during synchronous callback is unsupported'),{code:'ERR_BRIDGE_REENTRANT_IMPORT'})));
  if (typeof request.path !== 'string' || !path.isAbsolute(request.path)) return respond(errorResponse(request.id,new TypeError('Expected absolute module path')));
  import(require('node:url').pathToFileURL(request.path).href).then(
    value => { namespaces.set(request.path,{value,previous:new Map()}); respond({id:request.id,ok:true,value:encode(value)}); },
    error => respond(errorResponse(request.id,error)));
}

function flushBindings() {
  for (const [modulePath, state] of namespaces) {
    const changed = {};
    for (const key of Object.keys(state.value)) {
      const value = state.value[key];
      if (state.previous.has(key) && Object.is(state.previous.get(key),value)) continue;
      state.previous.set(key,value); Object.defineProperty(changed,key,{value,enumerable:true});
    }
    if (Object.keys(changed).length) respond({event:'bindings',path:modulePath,values:codecValues.encodeCopy(changed)});
  }
}

// A separate I/O thread continues receiving nested requests while a synchronous guest
// callback blocks this thread. Main-thread net/fs reads would deadlock or steal frames.
function ioThread() {
  const {workerData} = require('node:worker_threads');
  const fs = require('node:fs');
  const port = workerData.port, wake = new Int32Array(workerData.wake);
  const maximum = 1024*1024;
  let pending = Buffer.alloc(0), overflow = false, output;
  function post(message) { port.postMessage(message); Atomics.add(wake,0,1); Atomics.notify(wake,0); }
  function part(chunk, ended) {
    if (!overflow && pending.length+chunk.length <= maximum) pending=Buffer.concat([pending,chunk]);
    else overflow=true;
    if (!ended) return;
    if (overflow) post({error:{code:'ERR_BRIDGE_LIMIT',message:'Request too large'}});
    else post({line:pending.toString('utf8')});
    pending=Buffer.alloc(0); overflow=false;
  }
  function receive(chunk) {
    let start=0;
    for (let index=0;index<chunk.length;index++) {
      if (chunk[index]!==10) continue;
      part(chunk.subarray(start,index),true); start=index+1;
    }
    part(chunk.subarray(start),false);
  }
  function ended() {
    if (overflow) post({error:{code:'ERR_BRIDGE_LIMIT',message:'Request too large'}});
    else if (pending.length) post({error:{code:'ERR_BRIDGE_REQUEST',message:'Incomplete request'}});
    post({end:true});
  }
  function writeSync(text) {
    const bytes=Buffer.from(text);
    for(let offset=0;offset<bytes.length;) offset+=fs.writeSync(3,bytes,offset,bytes.length-offset);
  }
  const endpoint=process.env.TURBO_LEGACY_BRIDGE_ENDPOINT;
  if (endpoint) {
    const split=endpoint.lastIndexOf(':');
    output=require('node:net').createConnection({host:endpoint.slice(0,split),port:Number(endpoint.slice(split+1))});
    output.setNoDelay(true);
    output.on('connect',()=>output.write(JSON.stringify({bridgeToken:process.env.TURBO_LEGACY_BRIDGE_TOKEN})+'\n'));
    output.on('data',receive).on('end',ended).on('error',error=>post({error:{code:'ERR_BRIDGE_IO',message:error.message},end:true}));
  } else {
    output={write:writeSync};
    // Socket reads are pollable: a blocking libuv fs.read can prevent worker teardown.
    new (require('node:net').Socket)({fd:4,readable:true,writable:false})
      .on('data',receive).on('end',ended).on('error',error=>post({error:{code:'ERR_BRIDGE_IO',message:error.message},end:true}));
  }
  port.on('message',message=>{
    if (!message.shutdown) return output.write(message.write);
    if (typeof output.end === 'function') output.end(()=>post({closed:true}));
    else post({closed:true});
  });
}
const createValues = typeof __ttCreateLegacyValues === 'function' ? __ttCreateLegacyValues : require('./legacy_addon_values.cjs');
const createReflection = typeof __ttCreateLegacyReflection === 'function' ? __ttCreateLegacyReflection : require('./legacy_addon_reflection.cjs');
const createOwners = typeof __ttCreateLegacyOwners === 'function' ? __ttCreateLegacyOwners : require('./legacy_addon_owners.cjs');
const codecValues = createValues({origin:'worker',encodeReference,decodeReference});
const reflection = createReflection(codecValues);
const owners = createOwners(codecValues,reflection,{
  registerCallback() { return failure('ERR_BRIDGE_CALLBACK','Worker owner callbacks are unavailable'); },
  releaseCallback(id) { return callbacks.delete(id); },
  invokeCallback(id,request,settings) { return callGuest(id,undefined,request,settings); },
},{origin:'worker',isPromise});
const channel = new MessageChannel();
const wakeBuffer = new SharedArrayBuffer(4);
const io = {port:channel.port1,wake:new Int32Array(wakeBuffer)};
new Worker('('+ioThread.toString()+')()', {eval:true,workerData:{port:channel.port2,wake:wakeBuffer},transferList:[channel.port2]});
io.port.on('message',readIncoming);
