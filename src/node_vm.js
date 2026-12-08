// Node-mode pristine VM context wrappers; window snapshots remain DOM-owned.
const __vmContexts = new WeakMap();
function __vmArgument(message) { return Object.assign(new TypeError(message), { code: 'ERR_INVALID_ARG_TYPE' }); }
function __vmSandbox(sandbox) {
  if (sandbox === null || typeof sandbox !== 'object') throw __vmArgument('The contextObject argument must be an object');
  return sandbox;
}
function __vmCreateContext(sandbox = {}) {
  __vmSandbox(sandbox);
  if (!__vmContexts.has(sandbox)) __vmContexts.set(sandbox, globalThis.__ttVmCreate());
  return sandbox;
}
function __vmIsContext(sandbox) { return __vmContexts.has(__vmSandbox(sandbox)); }
function __vmTimeout(timeout) {
  if (timeout === undefined) return 0;
  if (typeof timeout !== 'number') throw __vmArgument('The timeout option must be a number');
  if (!Number.isInteger(timeout) || timeout < 1 || timeout > 4294967295) throw Object.assign(new RangeError('The timeout option must be a positive uint32'), { code: 'ERR_OUT_OF_RANGE' });
  return timeout;
}
function __vmOptions(options) {
  if (options == null) return {};
  if (typeof options === 'string') return { filename: options };
  if (typeof options !== 'object') return {};
  return options;
}
function __vmEvaluate(code, sandbox, options) {
  options = __vmOptions(options);
  const timeout = __vmTimeout(options.timeout);
  const filename = options.filename ?? 'evalmachine.<anonymous>';
  if (typeof filename !== 'string') throw __vmArgument('The filename option must be a string');
  if (typeof code === 'symbol') throw new TypeError('Cannot convert a Symbol value to a string');
  return globalThis.__ttVmRun(String(code), __vmContexts.get(sandbox), sandbox, filename, timeout);
}
function __vmRunInNewContext(code, sandbox = {}, options) {
  __vmCreateContext(sandbox);
  return __vmEvaluate(code, sandbox, options);
}
function __vmRunInContext(code, sandbox, options) {
  if (!__vmIsContext(sandbox)) throw Object.assign(new TypeError('The contextifiedObject must be a vm.Context'), { code: 'ERR_INVALID_ARG_TYPE' });
  return __vmEvaluate(code, sandbox, options);
}

function __vmScriptOptions(options) {
  if (options === undefined) return {};
  if (typeof options === 'string') return { filename: options };
  if (options === null || typeof options !== 'object') throw __vmArgument('The options argument must be an object');
  return options;
}
function __vmScriptSource(code, options) {
  if (typeof code === 'symbol') throw new TypeError('Cannot convert a Symbol value to a string');
  const source = String(code);
  const optionFilename = __vmScriptOptions(options).filename;
  const filename = optionFilename === undefined ? 'evalmachine.<anonymous>' : optionFilename;
  if (typeof filename !== 'string') throw __vmArgument('The filename option must be a string');
  globalThis.__ttVmCompile(source, filename);
  return { source, filename };
}
function __vmScriptRunOptions(filename, options) {
  return { filename, timeout: __vmOptions(options).timeout };
}
class __VmScript {
  constructor(code, options) {
    const compiled = __vmScriptSource(code, options);
    this._code = compiled.source;
    this._filename = compiled.filename;
  }
  runInThisContext() { return (0, eval)(this._code); }
  runInContext(sandbox, options) { return __vmRunInContext(this._code, sandbox, __vmScriptRunOptions(this._filename, options)); }
  runInNewContext(sandbox, options) { return __vmRunInNewContext(this._code, sandbox, __vmScriptRunOptions(this._filename, options)); }
}

const __vmDefaultLoader = Symbol('vm_dynamic_import_main_context_default');
function __vmFunctionParameters(params) {
  if (!Array.isArray(params)) throw __vmArgument('Expected parameter array');
  for (const value of params) if (typeof value !== 'string') throw __vmArgument('Function parameters must be strings');
  return params;
}
const __vmImportFunctions = new Map();
const __vmImportCallbacks = new WeakMap();
let __vmImportNextId = 2;
let __vmImportFinalizer;
function __vmImportId(callback) {
  if (callback === undefined) return 0;
  if (callback === __vmDefaultLoader) return 1;
  if (typeof callback !== 'function') throw __vmArgument('importModuleDynamically must be a function or the default loader constant');
  return __vmImportNextId++;
}
function __vmRegisterImport(id, fn, callback) {
  if (id < 2) return;
  __vmImportFunctions.set(id, new WeakRef(fn));
  __vmImportCallbacks.set(fn, callback);
  __vmImportFinalizer ||= new FinalizationRegistry(id => __vmImportFunctions.delete(id));
  __vmImportFinalizer.register(fn, id);
}
globalThis.__ttVmImport = async (id, specifier, attributes) => {
  const fn = __vmImportFunctions.get(id)?.deref();
  const callback = fn && __vmImportCallbacks.get(fn);
  if (!callback) throw Object.assign(new TypeError('A dynamic import callback was not specified.'), {code:'ERR_VM_DYNAMIC_IMPORT_CALLBACK_MISSING'});
  const namespace = await callback(specifier, fn, attributes);
  if (!globalThis.__ttVmNamespace(namespace)) throw Object.assign(new Error('Provided module is not an instance of Module'), {code:'ERR_VM_MODULE_NOT_MODULE'});
  return namespace;
};
function __vmFunctionOptions(options) {
  if (options === null || typeof options !== 'object' || Array.isArray(options)) throw __vmArgument('Expected options object');
  return options;
}
function __vmFunctionSettings(options) {
  const {filename = '', columnOffset = 0, lineOffset = 0, cachedData,
    produceCachedData = false, parsingContext, contextExtensions = [], importModuleDynamically} = options;
  return {filename, columnOffset, lineOffset, cachedData, produceCachedData, parsingContext, contextExtensions, importModuleDynamically};
}
function __vmValidateFunctionSettings(options) {
  if (typeof options.filename !== 'string') throw __vmArgument('The filename option must be a string');
  __vmFunctionOffset(options.columnOffset);
  __vmFunctionOffset(options.lineOffset);
  __vmCacheOptions(options);
}

function __vmFunctionOffset(value) {
  if (typeof value !== 'number') throw __vmArgument('Function source offset must be a number');
  if (!Number.isInteger(value) || value < -2147483648 || value > 2147483647) throw Object.assign(new RangeError('Function source offset must be an int32'), {code:'ERR_OUT_OF_RANGE'});
}
function __vmCacheOptions(options) {
  if (options.cachedData !== undefined && !ArrayBuffer.isView(options.cachedData)) throw __vmArgument('cachedData must be an ArrayBufferView');
  if (typeof options.produceCachedData !== 'boolean') throw __vmArgument('produceCachedData must be a boolean');
}
function __vmContextExtensions(extensions) {
  if (!Array.isArray(extensions)) throw __vmArgument('contextExtensions must be an array');
  if (extensions.some(value => value === null || typeof value !== 'object')) throw __vmArgument('contextExtensions entries must be objects');
}
function __vmFunctionContext(sandbox) {
  if (sandbox === undefined) return undefined;
  if (!__vmIsContext(sandbox)) throw __vmArgument('parsingContext must be a vm.Context');
  return __vmContexts.get(sandbox);
}
const __vmReflectConstruct = Reflect.construct;
function __vmContextFunction(compiled, anchor, sandbox) {
  if (!anchor) return compiled;
  return new Proxy(compiled, {apply(target, receiver, args) {
    return globalThis.__ttVmCall(target, receiver, args, undefined, undefined, anchor, sandbox);
  }, construct(target, args, newTarget) {
    return globalThis.__ttVmCall(__vmReflectConstruct, undefined, [target, args, newTarget], undefined, undefined, anchor, sandbox);
  }});
}
function __vmCompileFunction(code, params = [], options = {}) {
  if (typeof code !== 'string') throw __vmArgument('Expected code string');
  __vmFunctionOptions(options);
  params = __vmFunctionParameters(params);
  options = __vmFunctionSettings(options);
  __vmValidateFunctionSettings(options);
  const anchor = __vmFunctionContext(options.parsingContext);
  __vmContextExtensions(options.contextExtensions);
  const id = __vmImportId(options.importModuleDynamically);
  const compiled = globalThis.__ttVmFunction(code, params, options.filename, options, id, anchor, options.parsingContext, globalThis.__ttVmImport);
  return __vmFinishFunction(compiled, anchor, options, id);
}
function __vmFinishFunction(compiled, anchor, options, id) {
  if (typeof compiled !== 'function') throw new SyntaxError('Invalid function parameters');
  if (compiled.cachedData) compiled.cachedData = Buffer.from(compiled.cachedData);
  const fn = __vmContextFunction(compiled, anchor, options.parsingContext);
  __vmRegisterImport(id, fn, options.importModuleDynamically);
  return fn;
}
