// CompressionStream / DecompressionStream (Compression spec; Node 18, stable 21) on the streaming
// zlib classes of node_zlib.js: formats 'gzip', 'deflate' and 'deflate-raw'. Backend-only, as zlib
// is: node_web_streams.js defines the shared globals, which delegate to these classes.
const __csFormats = {
  compress: { gzip: 'Gzip', deflate: 'Deflate', 'deflate-raw': 'DeflateRaw' },
  decompress: { gzip: 'Gunzip', deflate: 'Inflate', 'deflate-raw': 'InflateRaw' },
};
const __csTypeError = (className, detail, code) => Object.assign(new TypeError(`Failed to construct '${className}': 1st argument ${detail}`), { code });
// Node's webidl enum conversion of the format argument.
function __csFormat(className, direction, format) {
  if (typeof format === 'symbol') throw __csTypeError(className, 'is a Symbol and cannot be converted to a string.', 'ERR_INVALID_ARG_TYPE');
  const name = `${format}`;
  if (!Object.hasOwn(__csFormats[direction], name)) {
    throw __csTypeError(className, `'${name}' is not a valid enum value of type CompressionFormat.`, 'ERR_INVALID_ARG_VALUE');
  }
  return __csFormats[direction][name];
}
const __csBytes = (chunk) => {
  const view = ArrayBuffer.isView(chunk);
  if (!view && !(chunk instanceof ArrayBuffer) && !(typeof SharedArrayBuffer === 'function' && chunk instanceof SharedArrayBuffer)) {
    throw Object.assign(new TypeError('The "chunk" argument must be an instance of SharedArrayBuffer, ArrayBuffer or ArrayBufferView.'), { code: 'ERR_INVALID_ARG_TYPE' });
  }
  return view ? Buffer.from(chunk.buffer, chunk.byteOffset, chunk.byteLength) : Buffer.from(chunk);
};
// As Node 22 reports a failed codec: a TypeError carrying the zlib error's code, with the zlib
// error as its cause and no message, except trailing junk, which keeps its message.
function __csError(error) {
  if (error instanceof TypeError) return error;
  const junk = error.code === 'ERR_TRAILING_JUNK_AFTER_STREAM_END';
  const wrapped = junk ? new TypeError(error.message) : new TypeError(undefined, { cause: error });
  return Object.assign(wrapped, { code: error.code });
}
const __csTry = (fn) => { try { fn(); } catch (_) { /* the stream already finished */ } };
// The failure reaches a pending close and later writes.
function __csFailWritable(pair, error) {
  pair.failed = { error };
  if (pair.writable) __csTry(() => pair.writable.error(error));
  if (pair.closing) pair.closing.reject(error);
}
// A codec error or an abort also reaches a pending read.
function __csFail(pair, error) {
  __csTry(() => pair.readable.error(error));
  __csFailWritable(pair, error);
}
function __csSource(pair) {
  return new ReadableStream({
    start(controller) {
      pair.readable = controller;
      pair.codec.on('data', (data) => controller.enqueue(new Uint8Array(data.buffer, data.byteOffset, data.byteLength)));
      pair.codec.on('end', () => __csTry(() => controller.close()));
      pair.codec.on('error', (error) => __csFail(pair, __csError(error)));
    },
    cancel(reason) { pair.codec.destroy(); __csFailWritable(pair, reason); },
  });
}
const __csWrite = (pair, chunk) => new Promise((resolve, reject) => {
  if (pair.failed) return reject(pair.failed.error);
  pair.codec.write(__csBytes(chunk), (error) => (error ? reject(__csError(error)) : resolve()));
});
const __csClose = (pair) => new Promise((resolve, reject) => {
  if (pair.failed) return reject(pair.failed.error);
  pair.closing = { reject };
  pair.codec.once('end', resolve);
  pair.codec.end();
});
function __csSink(pair) {
  return new WritableStream({
    start(controller) {
      pair.writable = controller;
      if (pair.failed) controller.error(pair.failed.error);
    },
    write: (chunk) => __csWrite(pair, chunk),
    close: () => __csClose(pair),
    abort(reason) { pair.codec.destroy(); __csFail(pair, reason); },
  });
}
function __csClass(name, direction) {
  // Node's decompression streams reject bytes after the end of the stream.
  const options = direction === 'decompress' ? { rejectGarbageAfterEnd: true } : undefined;
  const stream = { [name]: class {
    #readable;
    #writable;
    constructor(format) {
      const pair = { codec: new __nodeZlib[__csFormat(name, direction, format)](options), readable: null, writable: null, closing: null, failed: null };
      this.#readable = __csSource(pair);
      this.#writable = __csSink(pair);
    }
    get readable() { return this.#readable; }
    get writable() { return this.#writable; }
  } }[name];
  Object.defineProperty(stream.prototype, Symbol.toStringTag, { value: name, configurable: true });
  for (const key of ['readable', 'writable']) {
    Object.defineProperty(stream.prototype, key, { ...Object.getOwnPropertyDescriptor(stream.prototype, key), enumerable: true });
  }
  return stream;
}
Object.defineProperty(globalThis, '__ttCompressionStreams', {
  value: { CompressionStream: __csClass('CompressionStream', 'compress'), DecompressionStream: __csClass('DecompressionStream', 'decompress') },
  configurable: true,
});
