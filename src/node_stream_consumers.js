// Consume real async streams, preserving split UTF-8 bytes and stream errors.
async function __consumeBuffer(stream) {
  const chunks = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  return Buffer.concat(chunks);
}
async function __consumeArrayBuffer(stream) {
  const bytes = await __consumeBuffer(stream);
  return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
}
const __streamConsumers = {
  buffer: __consumeBuffer,
  arrayBuffer: __consumeArrayBuffer,
  text: async stream => new TextDecoder().decode(await __consumeBuffer(stream)),
  json: async stream => JSON.parse(await __streamConsumers.text(stream)),
  blob: async stream => new Blob([await __consumeBuffer(stream)]),
};
function __consoleStream(stream) {
  if (!stream || typeof stream.write !== 'function') throw new TypeError('Console expects a writable stream');
  return stream;
}
class __NodeConsole {
  constructor(stdout, stderr) {
    const options = stdout && stdout.stdout ? stdout : { stdout, stderr };
    this._stdout = __consoleStream(options.stdout);
    this._stderr = __consoleStream(options.stderr || options.stdout);
    for (const name of ['log', 'info', 'debug', 'warn', 'error', 'dir', 'assert']) this[name] = this[name].bind(this);
  }
  log(...args) { this._stdout.write(__util.format(...args) + '\n'); }
  info(...args) { this.log(...args); }
  debug(...args) { this.log(...args); }
  warn(...args) { this._stderr.write(__util.format(...args) + '\n'); }
  error(...args) { this.warn(...args); }
  dir(value, options) { this.log(__util.inspect(value, options)); }
  assert(value, ...args) { if (!value) this.warn('Assertion failed:', ...args); }
}
const __nodeConsole = globalThis.console;
__nodeConsole.Console = __NodeConsole;
