'use strict';
// Real project Vue compiler, isolated from the runner's own package dependencies.
const fs = require('node:fs');
const { createRequire } = require('node:module');
const { createHash } = require('node:crypto');
const path = require('node:path');

function compilerFor(filename) {
  const project = createRequire(filename);
  let entry;
  try { entry = project.resolve('vue/compiler-sfc'); }
  catch { entry = project.resolve('@vue/compiler-sfc'); }
  const compiler = project(entry);
  if (!compiler.version.startsWith('3.')) throw new Error('Vue 3 is required');
  return compiler;
}
function check(errors) {
  if (errors.length) throw new Error(errors.map((error) => error.message || String(error)).join('\n'));
}
function blockSupported(block) {
  if (!block) return;
  if (block.src) throw new Error('External Vue SFC blocks are not supported');
  if (block.lang && !['js', 'ts'].includes(block.lang)) throw new Error('Unsupported Vue script language: ' + block.lang);
}
function scriptPart(compiler, descriptor, id, compat) {
  if (compat && descriptor.script && descriptor.script.src) return externalScript(descriptor.script);
  blockSupported(descriptor.script);
  blockSupported(descriptor.scriptSetup);
  if (!descriptor.script && !descriptor.scriptSetup) return { code: 'const __sfc__ = {};', bindings: {} };
  const script = compiler.compileScript(descriptor, { id, inlineTemplate: false, isProd: false });
  return { code: compiler.rewriteDefault(script.content, '__sfc__', ['typescript']), bindings: script.bindings };
}
function templateAssets(template, id, filename, origin) {
  const imports = [];
  const bindings = [];
  for (const [index, asset] of template.ast.imports.entries()) {
    const name = '__ttAsset_' + id.replaceAll('-', '_') + '_' + index;
    imports.push('import ' + name + ' from ' + JSON.stringify(relativeImport(asset.path, filename, origin)) + ';');
    bindings.push('const ' + asset.exp.content + ' = ' + name + ';');
  }
  return { imports: imports.join('\n'), bindings: bindings.join('\n') };
}
function templateBlock(block, filename, compat) {
  if (!compat && (block.src || block.lang)) throw new Error('External or preprocessed Vue templates are not supported');
  const result = compat ? externalBlock(block, filename) : block;
  return { ...result, filename: result.filename || filename };
}
function templatePart(compiler, descriptor, filename, id, bindings, compat) {
  if (!descriptor.template) return '';
  const block = templateBlock(descriptor.template, filename, compat);
  const template = compiler.compileTemplate({
    source: block.content, filename: block.filename, id,
    preprocessLang: block.lang === 'html' ? undefined : block.lang,
    preprocessCustomRequire: createRequire(filename),
    scoped: descriptor.styles.some((style) => style.scoped), isProd: false,
    compilerOptions: { mode: 'function', prefixIdentifiers: true, scopeId: null, hoistStatic: false,
      runtimeGlobalName: '__ttVue', bindingMetadata: bindings },
  });
  check(template.errors);
  const assets = templateAssets(template, id, filename, block.filename);
  return assets.imports + "\nimport * as __ttVue from 'vue';\n__sfc__.render = (() => {\n"
    + assets.bindings + '\n' + template.code + '\n})();';
}
function stylePart(compiler, style, filename, id) {
  if (style.src || style.module) throw new Error('External or module Vue styles are not supported');
  if (style.lang && style.lang !== 'css') throw new Error('Unsupported Vue style language: ' + style.lang);
  const result = compiler.compileStyle({ source: style.content, filename, id, scoped: Boolean(style.scoped), isProd: false });
  check(result.errors);
  return result.code;
}
function injectStyle(css, id) {
  return `if (typeof document !== 'undefined' && !document.querySelector('style[data-turbo-vue="${id}"]')) {
    const style = document.createElement('style');
    style.setAttribute('data-turbo-vue', '${id}');
    style.textContent = ${JSON.stringify(css)};
    document.head.appendChild(style);
  }`;
}
function externalScript(block) {
  if (!block.src.startsWith('.')) throw new Error('Vue external block src must be relative: ' + block.src);
  blockSupported({ lang: block.lang });
  const spec = JSON.stringify(block.src);
  return { code: 'import __sfc__ from ' + spec + ';\nexport * from ' + spec + ';', bindings: {} };
}
function externalBlock(block, filename) {
  if (!block.src) return block;
  if (!block.src.startsWith('.')) throw new Error('Vue external block src must be relative: ' + block.src);
  const origin = path.resolve(path.dirname(filename), block.src);
  return { ...block, src: undefined, content: fs.readFileSync(origin, 'utf8'), filename: origin };
}
function relativeImport(spec, filename, origin) {
  if (!spec.startsWith('.') || filename === origin) return spec;
  const target = path.resolve(path.dirname(origin), spec);
  const relative = path.relative(path.dirname(filename), target).split(path.sep).join('/');
  return relative.startsWith('.') ? relative : './' + relative;
}
async function compatibleStyle(compiler, style, filename, id) {
  const block = externalBlock(style, filename);
  const result = await compiler.compileStyleAsync({
    source: block.content, filename: block.filename || filename, id,
    scoped: Boolean(block.scoped), isProd: false, modules: Boolean(block.module),
    preprocessLang: block.lang === 'css' ? undefined : block.lang,
    preprocessCustomRequire: createRequire(filename),
  });
  check(result.errors);
  return { css: result.code, modules: result.modules || {} };
}
async function compatibleStyles(compiler, styles, filename, id) {
  const css = [];
  const modules = {};
  for (const style of styles) {
    const result = await compatibleStyle(compiler, style, filename, id);
    css.push(result.css);
    if (style.module) {
      const name = typeof style.module === 'string' ? style.module : '$style';
      modules[name] = { ...modules[name], ...result.modules };
    }
  }
  return { css: css.join('\n'), modules };
}
async function compile(input) {
  const compiler = compilerFor(input.filename);
  const parsed = compiler.parse(input.source, { filename: input.filename });
  check(parsed.errors);
  const descriptor = parsed.descriptor;
  const id = 'data-v-' + createHash('sha256').update(input.filename + '\0' + input.source).digest('hex').slice(0, 10);
  const compat = input.compat === true;
  const script = scriptPart(compiler, descriptor, id, compat);
  const template = templatePart(compiler, descriptor, input.filename, id, script.bindings, compat);
  const styles = compat ? await compatibleStyles(compiler, descriptor.styles, input.filename, id)
    : { css: descriptor.styles.map((style) => stylePart(compiler, style, input.filename, id)).join('\n'), modules: {} };
  const css = styles.css;
  const scope = descriptor.styles.some((style) => style.scoped) ? '__sfc__.__scopeId = ' + JSON.stringify(id) + ';' : '';
  const code = [script.code, template, scope, compat ? '__sfc__.__cssModules = ' + JSON.stringify(styles.modules) + ';' : '', '__sfc__.__file = ' + JSON.stringify(input.filename) + ';',
    css ? injectStyle(css, id) : '', 'export default __sfc__;'].join('\n');
  return { code: '// Vue compiler ' + compiler.version + '\n' + code, version: compiler.version };
}
async function main() {
  const input = JSON.parse(fs.readFileSync(0, 'utf8'));
  process.stdout.write(JSON.stringify(await compile(input)));
}
module.exports = {
  compilerFor, check, blockSupported, scriptPart, templateAssets, templateBlock,
  templatePart, stylePart, injectStyle, externalScript, externalBlock, relativeImport,
  compatibleStyle, compatibleStyles, compile,
};
// Native embedding uses --eval; Node's require() loads only the pure helpers.
if (require.main === module || process.argv[1] === undefined) {
  main().catch((error) => { process.stderr.write(error.message + '\n'); process.exitCode = 1; });
}
