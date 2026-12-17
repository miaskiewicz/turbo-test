'use strict';
// Real project Vue compiler, isolated from the runner's own package dependencies.
const fs = require('node:fs');
const { createRequire } = require('node:module');
const { createHash } = require('node:crypto');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

function compilerEntry(filename) {
  const project = createRequire(filename);
  let entry;
  try { entry = project.resolve('vue/compiler-sfc'); }
  catch { entry = project.resolve('@vue/compiler-sfc'); }
  return entry;
}
function compilerFor(filename) {
  const compiler = createRequire(filename)(compilerEntry(filename));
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
function scriptPart(compiler, descriptor, id, compat, coverage = false) {
  if (compat && descriptor.script && descriptor.script.src) return externalScript(descriptor.script);
  blockSupported(descriptor.script);
  blockSupported(descriptor.scriptSetup);
  if (!descriptor.script && !descriptor.scriptSetup) return { code: 'const __sfc__ = {};', bindings: {} };
  return lowerScript(compiler, descriptor, id, coverage);
}
function lowerScript(compiler, descriptor, id, coverage) {
  const options = { id, inlineTemplate: false, isProd: false };
  if (coverage) options.genDefaultAs = '__sfc__';
  const script = compiler.compileScript(descriptor, options);
  return { code: coverage ? script.content : compiler.rewriteDefault(script.content, '__sfc__', ['typescript']), bindings: script.bindings, map: script.map };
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
function templatePart(...args) {
  return templateResult(...args).code;
}
function templateResult(compiler, descriptor, filename, id, bindings, compat) {
  if (!descriptor.template) return { code: '', map: null }; 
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
  const prefix = assets.imports + "\nimport * as __ttVue from 'vue';\n__sfc__.render = (() => {\n" + assets.bindings + '\n';
  return { code: prefix + template.code + '\n})();', map: template.map, prefix, block };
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
function coverageTemplateSupported(input, descriptor) {
  if (input.coverage !== true) return;
  if (input.compat !== true) throw new Error('Vue SFC coverage requires TURBO_VUE_COMPAT=1');
  const lang = descriptor.template && descriptor.template.lang;
  if (lang && lang !== 'html') throw new Error('Vue SFC coverage cannot map preprocessed ' + lang + ' templates: Vue supplies generated HTML positions without an original preprocessor source map');
}
function sourceMapTools(filename) {
  return createRequire(compilerEntry(filename))('source-map-js');
}
function mapPosition(line, column, prefix) {
  const parts = prefix.split('\n');
  return { line: line + parts.length - 1, column: column + (line === 1 ? parts.at(-1).length : 0) };
}
function addMappedFragment(positions, fragment, prefix, tools) {
  if (!fragment.map) return;
  const consumer = new tools.SourceMapConsumer(fragment.map);
  consumer.eachMapping((mapping) => {
    const generated = mapPosition(mapping.generatedLine, mapping.generatedColumn, prefix + (fragment.prefix || ''));
    const entry = { generated };
    attachOriginal(entry, mapping, fragment);
    positions.set(generated.line + ':' + generated.column, entry);
  });
}
function attachOriginal(entry, mapping, fragment) {
  if (mapping.originalLine === null) return;
  entry.source = fragment.source || mapping.source;
  entry.original = { line: mapping.originalLine + (fragment.originalLine || 0), column: mapping.originalColumn + (mapping.originalLine === 1 ? (fragment.originalColumn || 0) : 0) };
  if (mapping.name !== null) entry.name = mapping.name;
}
function stitchVueMap(filename, source, fragments) {
  const tools = sourceMapTools(filename);
  const code = fragments.map((fragment) => fragment.code).join('\n');
  const positions = new Map(code.split('\n').map((_, index) => [(index + 1) + ':0', { generated: { line: index + 1, column: 0 } }]));
  let prefix = '';
  for (const fragment of fragments) {
    addMappedFragment(positions, fragment, prefix, tools);
    prefix += fragment.code + '\n';
  }
  const map = new tools.SourceMapGenerator({ file: filename + '.ts' });
  const entries = [...positions.values()].sort((a, b) => a.generated.line - b.generated.line || a.generated.column - b.generated.column);
  for (const entry of entries) map.addMapping(entry);
  map.setSourceContent(filename, source);
  for (const fragment of fragments) if (fragment.source) map.setSourceContent(fragment.source, fragment.content);
  return { code, map: map.toJSON() };
}
function templateMapFragment(input, descriptor, result) {
  if (!descriptor.template) return result;
  const external = Boolean(descriptor.template.src);
  return { ...result, source: external ? result.block.filename : input.filename, content: external ? result.block.content : input.source,
    originalLine: external ? 0 : descriptor.template.loc.start.line - 1,
    originalColumn: external ? 0 : descriptor.template.loc.start.column - 1 };
}
function esbuildBinary(filename) {
  if (process.env.TURBO_ESBUILD) return process.env.TURBO_ESBUILD;
  return createRequire(filename).resolve('esbuild/bin/esbuild');
}
function lowerCoverage(input, source, run = spawnSync) {
  const result = run(esbuildBinary(input.filename), ['--loader=ts', '--format=' + (input.asCjs ? 'cjs' : 'esm'), '--sourcemap=inline', '--sourcefile=' + input.filename + '.ts'], { input: source, encoding: 'utf8' });
  if (result.error) throw new Error('Cannot start Vue coverage esbuild: ' + result.error.message);
  if (result.status !== 0) throw new Error(result.stderr.trim() || 'Vue coverage esbuild failed');
  const match = result.stdout.match(/\/\/# sourceMappingURL=data:application\/json;base64,([A-Za-z0-9+/=]+)/);
  if (!match) throw new Error('Vue coverage esbuild returned no inline source map');
  return { code: result.stdout, map: JSON.parse(Buffer.from(match[1], 'base64').toString('utf8')), token: match[1] };
}
function composeCoverageMap(filename, generatedMap, vueMap) {
  const tools = sourceMapTools(filename);
  const generated = new tools.SourceMapConsumer(generatedMap);
  const original = new tools.SourceMapConsumer(vueMap);
  const output = new tools.SourceMapGenerator({ file: filename });
  generated.eachMapping((mapping) => {
    const entry = { generated: { line: mapping.generatedLine, column: mapping.generatedColumn } };
    const mapped = mapping.originalLine === null ? null : original.originalPositionFor({ line: mapping.originalLine, column: mapping.originalColumn });
    if (mapped && mapped.source !== null) { entry.original = { line: mapped.line, column: mapped.column }; entry.source = mapped.source; if (mapped.name !== null) entry.name = mapped.name; }
    output.addMapping(entry);
  });
  for (const source of vueMap.sources) output.setSourceContent(source, original.sourceContentFor(source));
  return output.toJSON();
}
function compilationResult(input, descriptor, script, template, tail, version) {
  const header = '// Vue compiler ' + version;
  if (input.coverage !== true) return { code: [header, script.code, template.code, tail].join('\n'), version };
  const fragments = [{ code: header }, { ...script, source: input.filename, content: input.source }, templateMapFragment(input, descriptor, template), { code: tail }];
  const intermediate = stitchVueMap(input.filename, input.source, fragments);
  const generated = lowerCoverage(input, intermediate.code);
  const composed = composeCoverageMap(input.filename, generated.map, intermediate.map);
  const token = Buffer.from(JSON.stringify(composed)).toString('base64');
  return { code: generated.code.replace(generated.token, token), version, coverage: { source: intermediate.code, map: intermediate.map, generatedMap: generated.map } };
}
async function compile(input) {
  const compiler = compilerFor(input.filename);
  const parsed = compiler.parse(input.source, { filename: input.filename });
  check(parsed.errors);
  const descriptor = parsed.descriptor;
  const id = 'data-v-' + createHash('sha256').update(input.filename + '\0' + input.source).digest('hex').slice(0, 10);
  const compat = input.compat === true;
  coverageTemplateSupported(input, descriptor);
  const script = scriptPart(compiler, descriptor, id, compat, input.coverage === true);
  const template = templateResult(compiler, descriptor, input.filename, id, script.bindings, compat);
  const styles = compat ? await compatibleStyles(compiler, descriptor.styles, input.filename, id)
    : { css: descriptor.styles.map((style) => stylePart(compiler, style, input.filename, id)).join('\n'), modules: {} };
  const css = styles.css;
  const scope = descriptor.styles.some((style) => style.scoped) ? '__sfc__.__scopeId = ' + JSON.stringify(id) + ';' : '';
  const tail = [scope, compat ? '__sfc__.__cssModules = ' + JSON.stringify(styles.modules) + ';' : '', '__sfc__.__file = ' + JSON.stringify(input.filename) + ';', css ? injectStyle(css, id) : '', 'export default __sfc__;'].join('\n');
  return compilationResult(input, descriptor, script, template, tail, compiler.version);
}
async function main() {
  const input = JSON.parse(fs.readFileSync(0, 'utf8'));
  process.stdout.write(JSON.stringify(await compile(input)));
}
module.exports = {
  compilerFor, check, blockSupported, scriptPart, templateAssets, templateBlock,
  templatePart, stylePart, injectStyle, externalScript, externalBlock, relativeImport,
  compatibleStyle, compatibleStyles, compile, lowerScript, attachOriginal, templateResult, coverageTemplateSupported, sourceMapTools,
  mapPosition, addMappedFragment, stitchVueMap, templateMapFragment, esbuildBinary, lowerCoverage, composeCoverageMap, compilationResult,
};
// Native embedding uses --eval; Node's require() loads only the pure helpers.
if (require.main === module || process.argv[1] === undefined) {
  main().catch((error) => { process.stderr.write(error.message + '\n'); process.exitCode = 1; });
}
