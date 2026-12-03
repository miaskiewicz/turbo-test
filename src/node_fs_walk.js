// Filesystem copy and glob use the native fs seam, retaining per-isolate cwd.
function __cpOptions(options) {
  if (options == null) return {};
  if (typeof options !== 'object') throw __fsArgumentError('ERR_INVALID_ARG_TYPE', 'options must be an object');
  if (options.filter !== undefined && typeof options.filter !== 'function') throw __fsArgumentError('ERR_INVALID_ARG_TYPE', 'The filter option must be a function');
  if (options.preserveTimestamps) throw __fsArgumentError('ERR_TURBO_UNSUPPORTED_FS_CP', 'Requested fs.cpSync option is not supported', Error);
  return options;
}
function __cpSameFile(source, destination) {
  const target = __fs.statSync(destination, { throwIfNoEntry: false });
  if (!target) return false;
  const from = __fs.statSync(source);
  return from.dev === target.dev && from.ino === target.ino;
}
function __cpSkipExisting(target, destination, options) {
  if (!target || options.force !== false) return false;
  if (options.errorOnExist) throw __fsArgumentError('ERR_FS_CP_EEXIST', 'Destination already exists: ' + destination, Error);
  return true;
}
function __cpValidateFileTarget(target, destination) {
  if (target && target.isDirectory()) throw __fsArgumentError('ERR_FS_CP_NON_DIR_TO_DIR', 'Cannot copy a file over a directory: ' + destination, Error);
}
function __cpFile(source, destination, options) {
  const target = __fs.lstatSync(destination, { throwIfNoEntry: false });
  __cpValidateFileTarget(target, destination);
  if (target && __cpSameFile(source, destination)) {
    throw __fsArgumentError('ERR_FS_CP_EINVAL', 'Source and destination must not be the same', Error);
  }
  if (__cpSkipExisting(target, destination, options)) return;
  if (target && target.isSymbolicLink()) __fs.unlinkSync(destination);
  __mkdir(__path.dirname(destination), { recursive: true });
  __copyFileSync(source, destination, options.mode);
}
function __cpDirectory(source, destination, options, ancestors) {
  if (!options.recursive) throw __fsArgumentError('ERR_FS_EISDIR', 'Cannot copy a directory without recursive: true', Error);
  __mkdir(destination, { recursive: true });
  for (const name of __readdir(source)) __cpEntry(__path.join(source, name), __path.join(destination, name), options, ancestors);
}
function __cpPrepareLink(source, destination) {
  const existing = __fs.lstatSync(destination, { throwIfNoEntry: false });
  if (!existing) return;
  if (!existing.isSymbolicLink()) throw __fsArgumentError('EEXIST', 'Destination already exists: ' + destination, Error);
  if (__cpSameFile(source, destination)) throw __fsArgumentError('ERR_FS_CP_EINVAL', 'Source and destination must not be the same', Error);
  __fs.unlinkSync(destination);
}
function __cpLink(source, destination, options) {
  __cpPrepareLink(source, destination);
  const target = globalThis.__fs_readlink(__fsPath(source));
  __mkdir(__path.dirname(destination), { recursive: true });
  __fs.symlinkSync(options.verbatimSymlinks ? target : __path.resolve(__path.dirname(__path.resolve(source)), target), destination);
}
function __cpResolvedDestination(destination) {
  let parent = __path.resolve(destination);
  const missing = [];
  while (!__fs.existsSync(parent)) {
    missing.unshift(__path.basename(parent));
    const next = __path.dirname(parent);
    if (next === parent) break;
    parent = next;
  }
  return __path.join(__fs.realpathSync(parent), ...missing);
}
function __cpValidateDirectoryDestination(real, destination) {
  const relative = __path.relative(real, __cpResolvedDestination(destination));
  if (!relative || (!__path.isAbsolute(relative) && relative.split(/[\\/]/)[0] !== '..')) {
    throw __fsArgumentError('ERR_FS_CP_EINVAL', 'Cannot copy a directory into itself', Error);
  }
}
function __cpCheckedDirectory(source, destination, options, ancestors) {
  const real = globalThis.__fs_realpath(__fsPath(source));
  if (ancestors.has(real)) throw __fsArgumentError('ERR_FS_CP_EINVAL', 'Cannot copy a cyclic directory', Error);
  __cpValidateDirectoryDestination(real, destination);
  ancestors.add(real);
  try { __cpDirectory(source, destination, options, ancestors); } finally { ancestors.delete(real); }
}
function __cpFilterAllowed(source, destination, options) {
  if (options.filter === undefined) return true;
  const result = options.filter(source, destination);
  if (globalThis.__ttIsPromise(result)) throw __fsArgumentError('ERR_INVALID_RETURN_VALUE', 'The filter function must not return a Promise');
  return !!result;
}
function __cpEntry(source, destination, options, ancestors) {
  if (!__cpFilterAllowed(source, destination, options)) return;
  let stat = __fs.lstatSync(source);
  if (stat.isSymbolicLink()) {
    if (!options.dereference) { __cpLink(source, destination, options); return; }
    stat = __fs.statSync(source);
  }
  if (stat.isDirectory()) __cpCheckedDirectory(source, destination, options, ancestors);
  else if (stat.isFile()) __cpFile(source, destination, options);
  else throw __fsArgumentError('ERR_TURBO_UNSUPPORTED_FS_CP', 'Copying this file type is not supported', Error);
}
function __cpSync(source, destination, options) {
  const src = __fsCheckedPath(source, 'src'), dest = __fsCheckedPath(destination, 'dest');
  const from = __path.resolve(src), to = __path.resolve(dest);
  if (to === from || to.startsWith(from + '/')) throw __fsArgumentError('ERR_FS_CP_EINVAL', 'Cannot copy a directory into itself', Error);
  __cpEntry(src, dest, __cpOptions(options), new Set());
}
function __globPrefix(pattern) {
  const index = pattern.search(/[?*{[]/);
  if (index < 0) return __path.dirname(pattern);
  const head = pattern.slice(0, index), slash = head.lastIndexOf('/');
  return slash < 0 ? '.' : head.slice(0, slash) || '/';
}
function __globMatch(pattern, relative) {
  return globalThis.__ttFsGlobMatch(pattern.replaceAll('[.]', '.'), relative);
}
function __globVisible(pattern, relative) {
  const parts = pattern.split('/');
  // Brace alternatives spanning separators need the full matcher, not prefix pruning.
  if (parts.some(part => part.split('{').length !== part.split('}').length)) return true;
  return !relative.split('/').some(part => part.startsWith('.') && !parts.some(pattern => __globMatch(pattern, part)));
}
function __globExcluded(relative, entry, options) {
  const excluded = options.exclude;
  if (typeof excluded === 'function') return !!excluded(options.withFileTypes ? entry : relative);
  return Array.isArray(excluded) && excluded.some(glob => __globMatch(String(glob), relative));
}
function __globReadDirectory(dir) {
  try { return __readdir(dir, { withFileTypes: true }); }
  catch (error) { if (error.code === 'ENOENT' || error.code === 'ENOTDIR') return []; throw error; }
}
function __globCanDescend(pattern, path) {
  if (pattern.includes('**') || pattern.includes('{')) return true;
  return path.split('/').filter(Boolean).length < pattern.split('/').filter(Boolean).length;
}
function __globRelative(pattern, base, full) {
  return pattern.startsWith('/') ? full : __path.relative(base, full);
}
function __globSkipEntry(pattern, relative, entry, options) {
  return !__globVisible(pattern, relative) || __globExcluded(relative, entry, options);
}
function __globDirectory(base, dir, pattern, options, out) {
  for (const entry of __globReadDirectory(dir)) {
    const full = __path.join(dir, entry.name), relative = __globRelative(pattern, base, full);
    if (__globSkipEntry(pattern, relative, entry, options)) continue;
    if (__globMatch(pattern, relative)) out.set(relative, options.withFileTypes ? entry : relative);
    if (entry.isDirectory() && __globCanDescend(pattern, relative)) __globDirectory(base, full, pattern, options, out);
  }
}
function __globPrefixDirectories(base, start) {
  const directories = [];
  while (start !== base) {
    directories.unshift(start);
    const parent = __path.dirname(start);
    if (parent === start) break;
    start = parent;
  }
  return directories;
}
function __globPrefixExcluded(base, start, pattern, options) {
  if (typeof options.exclude !== 'function' && !Array.isArray(options.exclude)) return false;
  for (const full of __globPrefixDirectories(base, start)) {
    const entry = __globReadDirectory(__path.dirname(full)).find(item => item.name === __path.basename(full));
    const relative = __globRelative(pattern, base, full);
    if (entry && __globExcluded(relative, entry, options)) return true;
  }
  return false;
}
function __globAddPattern(value, base, options, out) {
  if (typeof value !== 'string') throw __fsArgumentError('ERR_INVALID_ARG_TYPE', 'pattern must be a string');
  if (/[!+@?*]\(/.test(value)) throw __fsArgumentError('ERR_TURBO_UNSUPPORTED_FS_GLOB', 'Extglobs are not supported', Error);
  const start = __path.resolve(base, __globPrefix(value));
  if (!__globPrefixExcluded(base, start, value, options)) __globDirectory(base, start, value, options, out);
}
function __globSync(pattern, options = {}) {
  if (options == null || typeof options !== 'object') throw __fsArgumentError('ERR_INVALID_ARG_TYPE', 'options must be an object');
  const patterns = Array.isArray(pattern) ? pattern : [pattern], out = new Map(), base = __path.resolve(options.cwd || '.');
  for (const value of patterns) __globAddPattern(value, base, options, out);
  return [...out.values()];
}
Object.assign(__fs, { cpSync: __cpSync, globSync: __globSync });
