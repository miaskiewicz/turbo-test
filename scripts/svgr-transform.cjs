// Real SVGR, loaded only after explicit TURBO_SVGR=1.
const fs = require('node:fs');
const path = require('node:path');
const { createRequire } = require('node:module');

const ALLOWED = new Set([
  'dimensions', 'expandProps', 'icon', 'ref', 'memo', 'titleProp', 'descProp',
  'svgProps', 'replaceAttrValues', 'exportType', 'namedExport',
]);
function objectOptions(value) {
  const options = value === undefined || value === '' ? {} : JSON.parse(value);
  if (!options || Array.isArray(options) || typeof options !== 'object') throw new Error('TURBO_SVGR_OPTIONS must be a JSON object');
  return options;
}
function optionsFor(value) {
  const options = objectOptions(value);
  for (const key of Object.keys(options)) {
    if (!ALLOWED.has(key)) throw new Error(`Unsupported TURBO_SVGR_OPTIONS key: ${key}`);
  }
  return options;
}
function projectRequire(filename) {
  return createRequire(path.resolve(filename));
}
function dependency(req, name) {
  try { return req(name); } catch (original) {
    let plugin;
    try { plugin = req.resolve('vite-plugin-svgr'); } catch { throw original; }
    return createRequire(plugin)(name);
  }
}
function reactImport(code, filename) {
  const react = projectRequire(filename).resolve('react');
  return code.replace(/from (["'])react\1/g, `from ${JSON.stringify(react)}`);
}
async function compile(input) {
  const req = projectRequire(input.filename);
  const { transform } = dependency(req, '@svgr/core');
  const jsx = dependency(req, '@svgr/plugin-jsx');
  const esbuild = dependency(req, 'esbuild');
  const options = optionsFor(input.options);
  const code = await transform(input.source, { ...options, plugins: [jsx], runtimeConfig: false }, {
    filePath: input.filename, caller: { name: 'turbo-test' },
  });
  return esbuild.transformSync(reactImport(code, input.filename), {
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
module.exports = { compile, optionsFor };
