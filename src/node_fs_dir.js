// ---- fs.opendir (Node 12.12) ----
// fs.opendirSync / fs.opendir / fs.promises.opendir and fs.Dir: a directory read once, when it is
// opened, then handed out entry by entry as Dirents (in readdir's order). Dir has readSync /
// read([cb]) / closeSync / close([cb]) / path / [Symbol.asyncIterator] / [Symbol.dispose] /
// [Symbol.asyncDispose]; a closed Dir throws ERR_DIR_CLOSED. (dir.entries() is newer than Node 22.)
const __dirClosed = () => Object.assign(new Error('Directory handle was closed'), { code: 'ERR_DIR_CLOSED' });
// call `operation` as a promise, or as a callback form (callback after the current tick)
const __dirCall = (operation, callback, shape) => {
  if (callback === undefined) return __promised(operation)();
  __fsLater(__fsCallbackArg([callback]), __fsSettle(operation, shape));
};
class Dir {
  #path;
  #entries;
  #next = 0;
  #closed = false;
  constructor(path, entries) { this.#path = path; this.#entries = entries; }
  get path() { return this.#path; }
  readSync() {
    if (this.#closed) throw __dirClosed();
    return this.#next < this.#entries.length ? this.#entries[this.#next++] : null;
  }
  read(callback) { return __dirCall(() => this.readSync(), callback, __cbValue); }
  closeSync() {
    if (this.#closed) throw __dirClosed();
    this.#closed = true;
  }
  close(callback) { return __dirCall(() => this.closeSync(), callback, __cbNone); }
  // `using` (Node 22.17): closeSync / close
  [Symbol.dispose]() { this.closeSync(); }
  [Symbol.asyncDispose]() { return this.close(); }
  async *[Symbol.asyncIterator]() {
    try {
      for (let entry = await this.read(); entry !== null; entry = await this.read()) yield entry;
    } finally {
      if (!this.#closed) this.closeSync();
    }
  }
}
const __dirBufferSize = (size) => {
  if (size === undefined) return;
  if (typeof size !== 'number') throw __fsArgumentError('ERR_INVALID_ARG_TYPE', 'The "options.bufferSize" property must be of type number.' + __usageReceived(size));
  if (!Number.isInteger(size) || size < 1 || size > 4294967295) throw __fsArgumentError('ERR_OUT_OF_RANGE', `The value of "options.bufferSize" is out of range. It must be >= 1 && <= 4294967295. Received ${size}`, RangeError);
};
const __dirEntries = (path, recursive) => {
  const names = globalThis.__fs_readdir(path, 'opendir');
  if (recursive) return __readdir(path, { withFileTypes: true, recursive: true });
  return names.map(([name, type]) => new Dirent(name, type, path));
};
const __opendirSync = (p, options) => {
  const path = __fsCheckedPath(p, 'path');
  const opts = typeof options === 'object' && options !== null ? options : {};
  __dirBufferSize(opts.bufferSize);
  return new Dir(path, __dirEntries(path, opts.recursive === true));
};
Object.assign(__fs, { Dir, opendirSync: __opendirSync });
__fs.promises.opendir = __promised(__opendirSync);
