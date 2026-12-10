// Stream-backed Console instances, separate from the runner's captured global console.
function __consoleStream(stream) {
  if (!stream || typeof stream.write !== 'function') throw Object.assign(new TypeError('Console expects a writable stream'), {code:'ERR_CONSOLE_WRITABLE_STREAM'});
  return stream;
}
const __consoleMethodNames = ['log','info','debug','warn','error','dir','assert','count','countReset','group','groupCollapsed','groupEnd','time','timeLog','timeEnd','trace','table','clear'];
function __consoleOptions(stdout, stderr, ignoreErrors) {
  return stdout && stdout.stdout ? stdout : { stdout, stderr, ignoreErrors };
}
function __consoleWriteError(stream) {
  return error => {
    if (error && !stream._writableState?.errorEmitted && stream.listenerCount('error') === 0) stream.once('error', __noop);
  };
}
function __consoleWrite(stream, text, ignoreErrors) {
  if (!ignoreErrors) return stream.write(text);
  try {
    if (stream.listenerCount('error') === 0) stream.once('error', __noop);
    stream.write(text, __consoleWriteError(stream));
  } catch (error) {
    if (error instanceof RangeError && /call stack/i.test(error.message)) throw error;
  } finally { stream.removeListener('error', __noop); }
}
function __consoleGroupWidth(value = 2) {
  if (typeof value !== 'number') throw Object.assign(new TypeError('groupIndentation must be a number'), {code:'ERR_INVALID_ARG_TYPE'});
  if (!Number.isInteger(value) || value < 0 || value > 1000) throw Object.assign(new RangeError('Invalid groupIndentation'), { code: 'ERR_OUT_OF_RANGE' });
  return value;
}
function __NodeConsole(stdout, stderr, ignoreErrors = true) {
  if (!(this instanceof __NodeConsole)) return new __NodeConsole(stdout, stderr, ignoreErrors);
  const options = __consoleOptions(stdout, stderr, ignoreErrors);
  this._stdout = __consoleStream(options.stdout); this._stderr = __consoleStream(options.stderr || options.stdout);
  this._ignoreErrors = options.ignoreErrors !== false; this._inspectOptions = options.inspectOptions || {};
  this._groupWidth = __consoleGroupWidth(options.groupIndentation);
  this._indent = ''; this._counts = new Map(); this._times = new Map();
  for (const name of __consoleMethodNames) this[name] = this[name].bind(this);
}
function __consoleWarn(message) {
  const emit = globalThis.__ttJestProject ? __emitProcessWarning : process.emitWarning;
  emit.call(process, message);
}
function __consoleMissing(kind, label) { __consoleWarn(kind + " '" + label + "' does not exist"); }
function __consoleTimer(console, label, args, remove) {
  label = `${label}`;
  if (!console._times.has(label)) { __consoleWarn("No such label '" + label + "' for console." + (remove ? 'timeEnd' : 'timeLog') + '()'); return; }
  const elapsed = process.hrtime(console._times.get(label));
  console.log(label + ': ' + (elapsed[0] * 1000 + elapsed[1] / 1e6).toFixed(3) + 'ms', ...args);
  if (remove) console._times.delete(label);
}
let __consoleHostTerm;
class __ConsoleMethods {
  _write(stream, args) {
    let text = __util.format(...args);
    if (this._indent) text = this._indent + text.replace(/\n/g, '\n' + this._indent);
    __consoleWrite(stream, text + '\n', this._ignoreErrors);
  }
  log(...args) { this._write(this._stdout, args); }
  info(...args) { this.log(...args); }
  debug(...args) { this.log(...args); }
  warn(...args) { this._write(this._stderr, args); }
  error(...args) { this.warn(...args); }
  dir(value, options) { this.log(__util.inspect(value, {customInspect:false, ...this._inspectOptions, ...options})); }
  assert(value, ...args) {
    if (value) return;
    if (args.length && typeof args[0] === 'string') args[0] = 'Assertion failed: ' + args[0];
    else args.unshift('Assertion failed');
    this.warn(...args);
  }
  count(label = 'default') { label = `${label}`; const count = (this._counts.get(label) || 0) + 1; this._counts.set(label, count); this.log(label + ': ' + count); }
  countReset(label = 'default') { if (!this._counts.delete(`${label}`)) __consoleMissing('Count for', label); }
  group(...args) { if (args.length) this.log(...args); this._indent += ' '.repeat(this._groupWidth); }
  groupCollapsed(...args) { this.group(...args); }
  groupEnd() { this._indent = this._indent.slice(0, Math.max(0, this._indent.length - this._groupWidth)); }
  time(label = 'default') { label = `${label}`; if (this._times.has(label)) { __consoleWarn("Label '" + label + "' already exists for console.time()"); return; } this._times.set(label, process.hrtime()); }
  timeLog(label = 'default', ...args) { __consoleTimer(this, label, args, false); }
  timeEnd(label = 'default') { __consoleTimer(this, label, [], true); }
  trace(...args) { const error = {name:'Trace', message:__util.format(...args)}; Error.captureStackTrace(error, __ConsoleMethods.prototype.trace); this.warn(error.stack); }
  table(data, properties) { this.log(__consoleTable(data, properties)); }
  clear() { if (this._stdout.isTTY && (globalThis.__ttJestProject ? __consoleHostTerm : process.env.TERM) !== 'dumb') this._stdout.write('\x1b[1;1H\x1b[0J'); }
}
const __consoleDescriptors = Object.getOwnPropertyDescriptors(__ConsoleMethods.prototype);
delete __consoleDescriptors.constructor;
Object.defineProperties(__NodeConsole.prototype, __consoleDescriptors);
const __nodeConsole = globalThis.console;
__nodeConsole.Console = __NodeConsole;
