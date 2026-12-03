// Real descriptors; each turn transfers at most 64 KiB.
function __fsStreamOptions(options, writing) {
  const value = typeof options === 'string' ? { encoding: options } : { ...options };
  const allowed = new Set(['encoding', 'flags', 'mode', 'fd', 'autoClose', 'emitClose', 'start', 'highWaterMark']);
  if (!writing) allowed.add('end');
  for (const key of Object.keys(value)) {
    if (!allowed.has(key)) throw __fsArgumentError('ERR_FEATURE_UNAVAILABLE_ON_PLATFORM', `fs stream option ${key} is not supported`);
  }
  return value;
}
function __fsStreamPosition(value, name) {
  if (value === undefined) return null;
  if (name === 'end' && value === Infinity) return value;
  if (!Number.isSafeInteger(value) || value < 0) throw __fsArgumentError('ERR_OUT_OF_RANGE', `${name} must be a non-negative safe integer`, RangeError);
  return value;
}
function __fsStreamValidate(path, options) {
  if (options.fd === undefined) __fsCheckedPath(path, 'path');
  else __fdChecked(options.fd);
  const start = __fsStreamPosition(options.start, 'start');
  const end = __fsStreamPosition(options.end, 'end');
  if (end !== null && end < (start || 0)) throw __fsArgumentError('ERR_OUT_OF_RANGE', 'start must not exceed end', RangeError);
}
function __fsStreamInit(stream, path, options, writing) {
  stream.fd = options.fd === undefined ? null : __fdChecked(options.fd);
  stream.path = stream.fd === null ? __fsCheckedPath(path, 'path') : path;
  stream.flags = options.flags === undefined ? (writing ? 'w' : 'r') : options.flags;
  stream.mode = options.mode === undefined ? 0o666 : options.mode;
  stream.pos = __fsStreamPosition(options.start, 'start');
  stream.start = options.start;
  stream.bytesRead = 0;
  stream.bytesWritten = 0;
}
function __fsStreamConstruct(callback) {
  __realTimers.setImmediate(() => __fsStreamOpen(this, callback));
}
function __fsStreamOpen(stream, callback) {
  if (stream.fd !== null) { callback(); return; }
  try { stream.fd = __fs.openSync(stream.path, stream.flags, stream.mode); }
  catch (error) { callback(error); return; }
  stream.emit('open', stream.fd);
  stream.emit('ready');
  callback();
}
function __fsStreamDestroy(error, callback) {
  const fd = this.fd;
  this.fd = null;
  if (fd !== null) {
    try { __fs.closeSync(fd); }
    catch (failure) { error = error || failure; }
  }
  callback(error);
}
function __fsStreamClose(callback) {
  if (callback) {
    if (this.closed) __realTimers.setImmediate(callback);
    else this.once('close', callback);
  }
  this.destroy();
}
function __fsStreamBaseOptions(options, writing) {
  const base = { highWaterMark: 65536, ...options, autoDestroy: options.autoClose !== false, construct: __fsStreamConstruct };
  if (writing && options.encoding !== undefined) base.defaultEncoding = options.encoding;
  return base;
}
class __FsReadStream extends __Readable {
  constructor(path, options) {
    const value = __fsStreamOptions(options, false);
    __fsStreamValidate(path, value);
    super(__fsStreamBaseOptions(value, false));
    __fsStreamInit(this, path, value, false);
    this.end = value.end === undefined ? Infinity : __fsStreamPosition(value.end, 'end');
    if (this.end < (this.pos || 0)) throw __fsArgumentError('ERR_OUT_OF_RANGE', 'start must not exceed end', RangeError);
  }
  get pending() { return this.fd === null; }
  get autoClose() { return this._autoDestroy; }
  set autoClose(value) { this._autoDestroy = Boolean(value); }
  _read(size) { __realTimers.setImmediate(() => __fsStreamRead(this, size)); }
  _destroy(error, callback) { __fsStreamDestroy.call(this, error, callback); }
  close(callback) { __fsStreamClose.call(this, callback); }
}
function __fsStreamRead(stream, size) {
  if (stream.destroyed) return;
  const position = stream.pos === null ? stream.bytesRead : stream.pos;
  const length = Math.min(Math.max(1, size), 65536, stream.end - position + 1);
  if (length <= 0) { stream.push(null); return; }
  const buffer = Buffer.allocUnsafe(length);
  let count;
  try { count = __fs.readSync(stream.fd, buffer, 0, length, stream.pos); }
  catch (error) { stream.destroy(error); return; }
  stream.bytesRead += count;
  if (stream.pos !== null) stream.pos += count;
  stream.push(count ? buffer.subarray(0, count) : null);
}
class __FsWriteStream extends __Writable {
  constructor(path, options) {
    const value = __fsStreamOptions(options, true);
    __fsStreamValidate(path, value);
    super(__fsStreamBaseOptions(value, true));
    __fsStreamInit(this, path, value, true);
  }
  get pending() { return this.fd === null; }
  get autoClose() { return this._autoDestroy; }
  set autoClose(value) { this._autoDestroy = Boolean(value); }
  _write(chunk, encoding, callback) { __fsStreamWrite(this, chunk, 0, callback); }
  _destroy(error, callback) { __fsStreamDestroy.call(this, error, callback); }
  close(callback) { __fsWriteStreamClose(this, callback); }
}
function __fsWriteStreamClose(stream, callback) {
  if (stream.closed) { if (callback) __realTimers.setImmediate(callback); return; }
  if (callback) stream.once('close', callback);
  if (stream.writableFinished) { stream.destroy(); return; }
  stream.once('finish', () => stream.destroy());
  stream.end();
}
function __fsStreamWrite(stream, chunk, offset, callback) {
  __realTimers.setImmediate(() => __fsStreamWriteTurn(stream, chunk, offset, callback));
}
function __fsStreamWriteTurn(stream, chunk, offset, callback) {
  if (stream.destroyed) { callback(__streamError('ERR_STREAM_DESTROYED', 'Cannot write after destroy')); return; }
  if (offset === chunk.length) { callback(); return; }
  let count;
  try { count = __fs.writeSync(stream.fd, chunk, offset, Math.min(65536, chunk.length - offset), stream.pos); }
  catch (error) { callback(error); return; }
  if (!count) { callback(__streamError('EIO', 'File write made no progress')); return; }
  stream.bytesWritten += count;
  if (stream.pos !== null) stream.pos += count;
  __fsStreamWrite(stream, chunk, offset + count, callback);
}
Object.assign(__fs, {
  ReadStream: __FsReadStream,
  WriteStream: __FsWriteStream,
  createReadStream: (path, options) => new __FsReadStream(path, options),
  createWriteStream: (path, options) => new __FsWriteStream(path, options),
});
