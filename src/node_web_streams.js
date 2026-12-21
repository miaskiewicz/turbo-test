// Web stream classes beyond the core streams: queuing strategies (Streams spec), the text codec
// streams (Encoding spec) and the compression streams (Compression spec). Node 18 has them as
// globals and in `stream/web` (stable 21); a host that already provides one keeps its own.
const __wsInspect = Symbol.for('nodejs.util.inspect.custom');
const __wsCodeError = (Type, code, message) => Object.assign(new Type(message), { code });
// The classes' accessors are enumerable on the prototype, as Node defines them.
const __wsFinish = (name, cls, accessors) => {
  Object.defineProperty(cls.prototype, Symbol.toStringTag, { value: name, configurable: true });
  for (const key of accessors) {
    Object.defineProperty(cls.prototype, key, { ...Object.getOwnPropertyDescriptor(cls.prototype, key), enumerable: true });
  }
  return cls;
};
const __wsReceived = (value) => {
  if (value === null || value === undefined) return String(value);
  if (typeof value === 'function') return `function ${value.name}`;
  if (typeof value === 'string') return `type string ('${value.length > 25 ? `${value.slice(0, 25)}...` : value}')`;
  return `type ${typeof value} (${String(value)})`;
};
const __wsStrategyInit = (init) => {
  if (init === null || typeof init !== 'object') {
    throw __wsCodeError(TypeError, 'ERR_INVALID_ARG_TYPE', `The "init" argument must be of type object. Received ${__wsReceived(init)}`);
  }
  if (init.highWaterMark === undefined) throw __wsCodeError(TypeError, 'ERR_MISSING_OPTION', 'init.highWaterMark is required');
  return +init.highWaterMark;
};
if (typeof globalThis.CountQueuingStrategy === 'undefined') {
  const size = function size() { return 1; };
  class CountQueuingStrategy {
    #highWaterMark;
    constructor(init) { this.#highWaterMark = __wsStrategyInit(init); }
    get highWaterMark() { return this.#highWaterMark; }
    get size() { void this.#highWaterMark; return size; }
    [__wsInspect](depth, options, inspect) { return `CountQueuingStrategy ${inspect({ highWaterMark: this.#highWaterMark }, options)}`; }
  }
  globalThis.CountQueuingStrategy = __wsFinish('CountQueuingStrategy', CountQueuingStrategy, ['highWaterMark', 'size']);
}
if (typeof globalThis.ByteLengthQueuingStrategy === 'undefined') {
  const size = function size(chunk) { return chunk.byteLength; };
  class ByteLengthQueuingStrategy {
    #highWaterMark;
    constructor(init) { this.#highWaterMark = __wsStrategyInit(init); }
    get highWaterMark() { return this.#highWaterMark; }
    get size() { void this.#highWaterMark; return size; }
    [__wsInspect](depth, options, inspect) { return `ByteLengthQueuingStrategy ${inspect({ highWaterMark: this.#highWaterMark }, options)}`; }
  }
  globalThis.ByteLengthQueuingStrategy = __wsFinish('ByteLengthQueuingStrategy', ByteLengthQueuingStrategy, ['highWaterMark', 'size']);
}
// A throw in transform or flush must error both sides, as the Streams spec says.
const __wsGuarded = (controller, fn) => {
  try { return fn(); } catch (error) { controller.error(error); throw error; }
};
const __wsIsHighSurrogate = (unit) => unit >= 0xd800 && unit <= 0xdbff;
if (typeof globalThis.TextEncoderStream === 'undefined') {
  // The encoder holds back a trailing high surrogate until the next chunk completes the pair.
  const encodeChunk = (state, text, controller) => {
    let value = state.pending + text;
    state.pending = '';
    if (value && __wsIsHighSurrogate(value.charCodeAt(value.length - 1))) {
      state.pending = value.slice(-1);
      value = value.slice(0, -1);
    }
    if (value) controller.enqueue(state.encoder.encode(value));
  };
  class TextEncoderStream {
    #transform;
    constructor() {
      const state = { pending: '', encoder: new TextEncoder() };
      this.#transform = new TransformStream({
        transform: (chunk, controller) => __wsGuarded(controller, () => encodeChunk(state, String(chunk), controller)),
        flush: (controller) => { if (state.pending) controller.enqueue(state.encoder.encode(state.pending)); },
      });
    }
    get encoding() { void this.#transform; return 'utf-8'; }
    get readable() { return this.#transform.readable; }
    get writable() { return this.#transform.writable; }
  }
  globalThis.TextEncoderStream = __wsFinish('TextEncoderStream', TextEncoderStream, ['encoding', 'readable', 'writable']);
}
if (typeof globalThis.TextDecoderStream === 'undefined') {
  // As Node: only a missing chunk is rejected here, TextDecoder#decode rejects the other bad chunks.
  const decodeChunk = (decoder, chunk, controller) => {
    if (chunk === undefined) throw __wsCodeError(TypeError, 'ERR_INVALID_ARG_TYPE', 'The "chunk" argument must be of type string. Received undefined');
    const text = decoder.decode(chunk, { stream: true });
    if (text) controller.enqueue(text);
  };
  const flushDecoder = (decoder, controller) => {
    const text = decoder.decode();
    if (text) controller.enqueue(text);
    controller.terminate();
  };
  class TextDecoderStream {
    #decoder;
    #transform;
    constructor(label = 'utf-8', options = {}) {
      const decoder = new TextDecoder(label, options);
      this.#decoder = decoder;
      this.#transform = new TransformStream({
        transform: (chunk, controller) => __wsGuarded(controller, () => decodeChunk(decoder, chunk, controller)),
        flush: (controller) => __wsGuarded(controller, () => flushDecoder(decoder, controller)),
      });
    }
    get encoding() { return this.#decoder.encoding; }
    get fatal() { return this.#decoder.fatal; }
    get ignoreBOM() { return this.#decoder.ignoreBOM; }
    get readable() { return this.#transform.readable; }
    get writable() { return this.#transform.writable; }
  }
  globalThis.TextDecoderStream = __wsFinish('TextDecoderStream', TextDecoderStream, ['encoding', 'fatal', 'ignoreBOM', 'readable', 'writable']);
}
// CompressionStream and DecompressionStream wrap the zlib streams of the Node backend
// (node_compression_streams.js). A DOM context activates the backend on first construction, so
// the classes exist everywhere from the start, as they do in Vitest's jsdom environment.
const __wsBackendStreams = (name) => {
  if (!__runtimeEnsureBackend() || !globalThis.__ttCompressionStreams) throw __runtimeBackendError(name);
  return globalThis.__ttCompressionStreams[name];
};
const __wsLazyClass = (name) => {
  const lazy = { [name]: class {
    #impl;
    constructor(format) { this.#impl = new (__wsBackendStreams(name))(format); }
    get readable() { return this.#impl.readable; }
    get writable() { return this.#impl.writable; }
  } }[name];
  return __wsFinish(name, lazy, ['readable', 'writable']);
};
if (typeof globalThis.CompressionStream === 'undefined') globalThis.CompressionStream = __wsLazyClass('CompressionStream');
if (typeof globalThis.DecompressionStream === 'undefined') globalThis.DecompressionStream = __wsLazyClass('DecompressionStream');
