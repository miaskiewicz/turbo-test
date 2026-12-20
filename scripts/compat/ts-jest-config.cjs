'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { createRequire } = require('node:module');
const { createHash } = require('node:crypto');

function mapperTargets(target) {
  const targets = Array.isArray(target) ? target : [target];
  if (!targets.length || targets.some(value => typeof value !== 'string')) throw new Error('moduleNameMapper targets must be strings or nonempty string arrays');
}
function checkMapper(mapper) {
  if (mapper === undefined) return {};
  if (!mapper || Array.isArray(mapper) || typeof mapper !== 'object') throw new Error('moduleNameMapper must be an object');
  for (const [pattern, target] of Object.entries(mapper)) {
    new RegExp(pattern);
    mapperTargets(target);
  }
  return mapper;
}
function configPath(directory, forced) {
  if (forced) return path.resolve(forced);
  const names = ['jest.config.js', 'jest.config.cjs', 'jest.config.mjs', 'jest.config.ts', 'jest.config.json'];
  return names.map(name => path.join(directory, name)).find(file => fs.existsSync(file)) || path.join(directory, 'package.json');
}
async function readConfig(filename) {
  if (filename.endsWith('.json')) {
    const value = JSON.parse(fs.readFileSync(filename, 'utf8'));
    return path.basename(filename) === 'package.json' ? value.jest : value;
  }
  const loaded = await import(pathToFileURL(filename).href);
  const value = Object.hasOwn(loaded, 'default') ? loaded.default : loaded;
  return typeof value === 'function' ? await value() : await value;
}
function transformOptions(config) {
  const transforms = Object.values(config.transform || {});
  const entries = transforms.filter(value => Array.isArray(value) && /(?:^|[/\\\\])ts-jest(?:$|[/\\\\])/.test(value[0]));
  if (entries.length > 1) throw new Error('Multiple ts-jest transform entries are unsupported');
  if (entries.length) return entries[0][1] || {};
  if (config.globals) return config.globals['ts-jest'] || {};
  return {};
}
const optionChecks = {
  diagnostics: [false, 'Native transforms do not run the TypeScript checker; diagnostics must be false'],
  isolatedModules: [true, 'Native transforms require isolatedModules true'],
  useESM: [false, 'TURBO_TS_JEST_COMPAT does not implement ts-jest useESM'],
};
function checkTsOption(name, value) {
  if (name === 'tsconfig') return;
  if (!Object.hasOwn(optionChecks, name)) throw new Error('Unsupported ts-jest option: ' + name);
  const [expected, message] = optionChecks[name];
  if (value !== expected) throw new Error(message);
}
function nearestProject(rootDir) {
  let directory = path.resolve(rootDir);
  while (true) {
    const filename = path.join(directory, 'tsconfig.json');
    if (fs.statSync(filename, { throwIfNoEntry: false })?.isFile()) return filename;
    const parent = path.dirname(directory);
    if (parent === directory) return null;
    directory = parent;
  }
}
function tsJestOptions(config, directory, rootDir) {
  const options = transformOptions(config);
  for (const [name, value] of Object.entries(options)) checkTsOption(name, value);
  if (options.tsconfig === undefined) return nearestProject(rootDir);
  if (typeof options.tsconfig !== 'string') throw new Error('ts-jest tsconfig must be a file path');
  const project = options.tsconfig.startsWith('<rootDir>')
    ? path.resolve(path.join(rootDir, options.tsconfig.slice(9)))
    : path.resolve(directory, options.tsconfig);
  if (!fs.statSync(project).isFile()) throw new Error('ts-jest tsconfig is not a file');
  return project;
}
function compilerConfiguration(project) {
  if (project === null) return { project, emitDecoratorMetadata: null, identity: null, typescriptVersion: null, compilerOptions: null, configFiles: [] };
  const ts = createRequire(project)('typescript');
  const diagnostics = [];
  const reads = new Map();
  const host = { ...ts.sys, onUnRecoverableConfigFileDiagnostic: error => diagnostics.push(error), readFile(filename) {
    const source = ts.sys.readFile(filename);
    reads.set(path.resolve(filename), source === undefined ? null : source);
    return source;
  } };
  const parsed = ts.getParsedCommandLineOfConfigFile(project, {}, host);
  if (!parsed) throw new Error(diagnostics.map(error => ts.flattenDiagnosticMessageText(error.messageText, '\n')).join('\n'));
  if (parsed.errors.length) throw new Error(parsed.errors.map(error => ts.flattenDiagnosticMessageText(error.messageText, '\n')).join('\n'));
  const identity = createHash('sha256').update(ts.version).update(JSON.stringify(parsed.options)).update(JSON.stringify([...reads].sort(([left], [right]) => left.localeCompare(right)))).digest('hex');
  return { project, emitDecoratorMetadata: parsed.options.emitDecoratorMetadata === true, identity, typescriptVersion: ts.version, compilerOptions: parsed.options, configFiles: [...reads.keys()].sort() };
}
function compilerMetadata(project) { return compilerConfiguration(project).emitDecoratorMetadata; }
async function evaluateCompilerProject(_directory, project) {
  if (typeof project !== 'string') throw new Error('Compiler project requires an explicit file path');
  return compilerConfiguration(project);
}
function reporterMetadata(config) {
  const nested = config.test && typeof config.test === 'object' && Object.hasOwn(config.test, 'reporters');
  return { hasReporters: Object.hasOwn(config, 'reporters') || Boolean(nested) };
}
async function evaluateReporterMetadata(directory, forced) {
  const config = await readConfig(configPath(directory, forced));
  if (!config || Array.isArray(config) || typeof config !== 'object') throw new Error('Config must export an object or an object-returning function');
  return reporterMetadata(config);
}
function checkJestConfig(config) {
  if (!config || Array.isArray(config) || typeof config !== 'object') throw new Error('Jest config must export an object or an object-returning function');
  if (config.projects) throw new Error('TURBO_TS_JEST_COMPAT does not support Jest projects');
  if (config.rootDir !== undefined && typeof config.rootDir !== 'string') throw new Error('rootDir must be a string');
}
async function evaluate(directory, forced, invocationCwd = directory) {
  const filename = configPath(directory, forced);
  const config = await readConfig(filename);
  checkJestConfig(config);
  const rootDir = path.resolve(path.dirname(filename), config.rootDir || '.');
  const project = tsJestOptions(config, invocationCwd, rootDir);
  const compiler = compilerConfiguration(project);
  return { configDir: path.dirname(filename), rootDir, project, emitDecoratorMetadata: compiler.emitDecoratorMetadata, compilerIdentity: compiler.identity, moduleNameMapper: checkMapper(config.moduleNameMapper), compiler, ...reporterMetadata(config) };
}
module.exports = { checkMapper, evaluate, tsJestOptions, readConfig, evaluateReporterMetadata, compilerMetadata, compilerConfiguration, evaluateCompilerProject, nearestProject };
const mode = process.argv[1];
const readers = { '--turbo-ts-jest-config': evaluate, '--turbo-reporter-config': evaluateReporterMetadata, '--turbo-compiler-project': evaluateCompilerProject };
if (Object.hasOwn(readers, mode)) {
  readers[mode](process.argv[2], process.argv[3], process.env.__TT_CONFIG_INVOKE_CWD).then(value => process.stdout.write(JSON.stringify(value))).catch(error => {
    process.stderr.write('Plugin config compatibility: ' + error.message + '\n');
    process.exitCode = 1;
  });
}
