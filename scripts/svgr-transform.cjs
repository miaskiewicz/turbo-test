// Real SVGR, loaded only after explicit TURBO_SVGR=1.
const fs = require('node:fs');
const path = require('node:path');
const { createRequire } = require('node:module');

const isBoolean = value => typeof value === 'boolean';
const isString = value => typeof value === 'string';
const CHECKS = {
  dimensions: isBoolean, ref: isBoolean, memo: isBoolean,
  titleProp: isBoolean, descProp: isBoolean,
  expandProps: value => [true, false, 'start', 'end'].includes(value),
  icon: value => isBoolean(value) || isString(value) || (typeof value === 'number' && Number.isFinite(value)),
  svgProps: stringMap, replaceAttrValues: stringMap,
  exportType: value => ['named', 'default'].includes(value),
  namedExport: value => isString(value) && /^[A-Za-z_$][\w$]*$/.test(value),
};
function stringMap(value) {
  if (!value || Array.isArray(value) || typeof value !== 'object') return false;
  return Object.values(value).every(isString);
}
function objectOptions(value) {
  const options = value === undefined || value === '' ? {} : JSON.parse(value);
  if (!options || Array.isArray(options) || typeof options !== 'object') throw new Error('TURBO_SVGR_OPTIONS must be a JSON object');
  return options;
}
function optionsFor(value) {
  const options = objectOptions(value);
  for (const key of Object.keys(options)) {
    if (!Object.hasOwn(CHECKS, key)) throw new Error(`Unsupported TURBO_SVGR_OPTIONS key: ${key}`);
    if (!CHECKS[key](options[key])) throw new Error(`Invalid TURBO_SVGR_OPTIONS value: ${key}`);
  }
  return options;
}
function projectRequire(filename) {
  return createRequire(path.resolve(filename));
}
function dependencyRequire(req, name) {
  try { req.resolve(name); return req; } catch (original) {
    let plugin;
    try { plugin = req.resolve('vite-plugin-svgr'); } catch { throw original; }
    return createRequire(plugin);
  }
}
function dependency(req, name) {
  return dependencyRequire(req, name)(name);
}
function reactImport(code, filename, resolved, babel) {
  const react = resolved || projectRequire(filename).resolve('react');
  const ast = babel.parseSync(code, { configFile: false, babelrc: false, parserOpts: { plugins: ['jsx'] } });
  let output = code;
  for (const node of ast.program.body.slice().reverse()) {
    if (node.type !== 'ImportDeclaration' || node.source.value !== 'react') continue;
    output = output.slice(0, node.source.start) + JSON.stringify(react) + output.slice(node.source.end);
  }
  return output;
}
async function compile(input) {
  const req = projectRequire(input.filename);
  const { transform } = dependency(req, '@svgr/core');
  const jsx = dependency(req, '@svgr/plugin-jsx');
  const esbuild = dependency(req, 'esbuild');
  const jsxPath = dependencyRequire(req, '@svgr/plugin-jsx').resolve('@svgr/plugin-jsx');
  const babel = createRequire(jsxPath)('@babel/core');
  const options = optionsFor(input.options);
  const code = await transform(input.source, { ...options, plugins: [jsx], runtimeConfig: false }, {
    filePath: input.filename, caller: { name: 'turbo-test' },
  });
  return esbuild.transformSync(reactImport(code, input.filename, input.react, babel), {
    loader: 'jsx', format: 'esm', jsx: 'transform', sourcefile: input.filename,
  }).code;
}
async function main() {
  const input = JSON.parse(fs.readFileSync(0, 'utf8'));
  const code = await compile(input);
  process.stdout.write(JSON.stringify({ code, inputs: Object.keys(require.cache) }));
}
if (require.main === module || !process.argv[1]) {
  main().catch(error => {
    process.stderr.write(`SVGR compile failed: ${error.message}\n`);
    process.exitCode = 1;
  });
}
module.exports = { compile, optionsFor, reactImport };
