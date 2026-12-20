import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, symlinkSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const require = createRequire(import.meta.url);
const helperPath = fileURLToPath(new URL('../../scripts/vue-transform.cjs', import.meta.url));
const helper = require(helperPath);
const fixture = fileURLToPath(new URL('../../test/fixtures/plugin-vue-serializers/', import.meta.url));
const projectRequire = createRequire(fixture + 'package.json');
const filename = fixture + 'Unit.vue';
function temporary(run) {
  const dir = mkdtempSync(join(tmpdir(), 'turbo-vue-helper-unit-'));
  try { return run(dir); } finally { rmSync(dir, { recursive: true }); }
}
test('compiler discovery falls back to actual compiler-sfc and rejects unsupported Vue versions', () => {
  assert.equal(helper.compilerFor(filename).version, '3.5.45');
  temporary(dir => {
    mkdirSync(join(dir, 'node_modules/@vue'), { recursive: true });
    symlinkSync(dirname(projectRequire.resolve('@vue/compiler-sfc/package.json')), join(dir, 'node_modules/@vue/compiler-sfc'));
    assert.equal(helper.compilerFor(join(dir, 'Fallback.vue')).version, '3.5.45');
  });
  temporary(dir => {
    mkdirSync(join(dir, 'node_modules/vue'), { recursive: true });
    writeFileSync(join(dir, 'node_modules/vue/package.json'), '{"name":"vue","exports":{"./compiler-sfc":"./compiler.cjs"}}');
    writeFileSync(join(dir, 'node_modules/vue/compiler.cjs'), 'module.exports = { version: "2.7.0" };');
    assert.throws(() => helper.compilerFor(join(dir, 'Old.vue')), /Vue 3 is required/);
  });
});
test('compiler error and script-language checks preserve real diagnostics', () => {
  assert.equal(helper.check([]), undefined);
  assert.throws(() => helper.check([{ message: 'object error' }, 'string error']), /object error\nstring error/);
  assert.equal(helper.blockSupported(undefined), undefined);
  assert.equal(helper.blockSupported({}), undefined);
  assert.equal(helper.blockSupported({ lang: 'ts' }), undefined);
  assert.equal(helper.blockSupported({ lang: 'js' }), undefined);
  assert.throws(() => helper.blockSupported({ src: './source.js' }), /External Vue SFC blocks/);
  assert.throws(() => helper.blockSupported({ lang: 'coffee' }), /Unsupported Vue script language: coffee/);
});
test('script lowering preserves inline bindings and delegates external imports unchanged', () => {
  let compiled;
  let rewritten;
  const compiler = {
    compileScript(descriptor, options) { compiled = { descriptor, options }; return { content: 'export default {}', bindings: { count: 'setup-let' } }; },
    rewriteDefault(content, binding, parsers) { rewritten = { content, binding, parsers }; return 'const __sfc__ = {}'; },
  };
  assert.deepEqual(helper.scriptPart(compiler, {}, 'scope', false), { code: 'const __sfc__ = {};', bindings: {} });
  assert.deepEqual(helper.scriptPart(compiler, {}, 'scope', true), { code: 'const __sfc__ = {};', bindings: {} });
  const descriptor = { script: { content: 'export default {}' } };
  assert.deepEqual(helper.scriptPart(compiler, descriptor, 'scope', true), { code: 'const __sfc__ = {}', bindings: { count: 'setup-let' }, map: undefined });
  assert.equal(compiled.descriptor, descriptor);
  assert.deepEqual(compiled.options, { id: 'scope', inlineTemplate: false, isProd: false });
  assert.deepEqual(rewritten, { content: 'export default {}', binding: '__sfc__', parsers: ['typescript'] });
  helper.scriptPart(compiler, { scriptSetup: { content: 'const count = 1' } }, 'setup', false);
  assert.equal(compiled.options.id, 'setup');
  const external = helper.scriptPart(compiler, { script: { src: './nested/file.ts', lang: 'ts' } }, 'scope', true);
  assert.match(external.code, /import __sfc__ from "\.\/nested\/file.ts"/);
  assert.match(external.code, /export \* from "\.\/nested\/file.ts"/);
  assert.throws(() => helper.externalScript({ src: 'pkg/file.js' }), /src must be relative/);
  assert.throws(() => helper.externalScript({ src: './file.js', lang: 'coffee' }), /Unsupported Vue script language/);
});
test('external blocks require local paths and preserve inline object identity', () => {
  const inline = { content: 'inline' };
  assert.equal(helper.externalBlock(inline, filename), inline);
  assert.throws(() => helper.externalBlock({ src: '/absolute/template.html' }, filename), /src must be relative/);
  const external = helper.externalBlock({ src: './blocks/assets.html', lang: 'html' }, filename);
  assert.match(external.content, /img src="\.\/icon.png"/);
  assert.equal(external.filename, fixture + 'blocks/assets.html');
  assert.equal(external.src, undefined);
  assert.equal(external.lang, 'html');
});
test('asset rebasing preserves aliases and computes sibling and parent paths', () => {
  assert.equal(helper.relativeImport('@icons/logo', filename, fixture + 'blocks/source.html'), '@icons/logo');
  assert.equal(helper.relativeImport('./icon.png', filename, filename), './icon.png');
  assert.equal(helper.relativeImport('./icon.png', filename, fixture + 'blocks/source.html'), './blocks/icon.png');
  assert.equal(helper.relativeImport('../../icon.png', filename, fixture + 'blocks/source.html'), '../icon.png');
  const assets = helper.templateAssets({ ast: { imports: [{ path: './icon.png', exp: { content: '_imports_0' } }] } }, 'scope-a', filename, fixture + 'blocks/source.html');
  assert.match(assets.imports, /import __ttAsset_scope_a_0 from "\.\/blocks\/icon.png"/);
  assert.match(assets.bindings, /const _imports_0 = __ttAsset_scope_a_0/);
});
test('template options preserve scopes, HTML/pug modes, origins, errors and empty templates', () => {
  assert.equal(helper.templatePart({}, {}, filename, 'id', {}, true), '');
  assert.throws(() => helper.templateBlock({ src: './part.html' }, filename, false), /External or preprocessed/);
  assert.throws(() => helper.templateBlock({ lang: 'pug' }, filename, false), /External or preprocessed/);
  assert.equal(helper.templateBlock({ content: '<p/>' }, filename, false).filename, filename);
  assert.equal(helper.templateBlock({ filename: '/preserved/source.vue' }, filename, true).filename, '/preserved/source.vue');
  let options;
  const compiler = { compileTemplate(input) { options = input; return { errors: [], ast: { imports: [] }, code: 'return function render() {}' }; } };
  const descriptor = { template: { content: '<p/>', lang: 'html' }, styles: [{ scoped: true }] };
  const result = helper.templatePart(compiler, descriptor, filename, 'id', { msg: 'data' }, true);
  assert.equal(options.preprocessLang, undefined);
  assert.equal(options.scoped, true);
  assert.equal(options.source, '<p/>');
  assert.equal(options.filename, filename);
  assert.deepEqual(options.compilerOptions.bindingMetadata, { msg: 'data' });
  assert.equal(typeof options.preprocessCustomRequire, 'function');
  assert.match(result, /__sfc__\.render = /);
  helper.templatePart(compiler, { template: { content: 'p msg', lang: 'pug' }, styles: [] }, filename, 'id', {}, true);
  assert.equal(options.preprocessLang, 'pug');
  assert.equal(options.scoped, false);
  assert.throws(() => helper.templatePart({ compileTemplate: () => ({ errors: ['bad template'] }) }, { template: {}, styles: [] }, filename, 'id', {}, true), /bad template/);
});
test('ordinary styles retain strict default forms and forward real style errors', () => {
  assert.throws(() => helper.stylePart({}, { src: './style.css' }, filename, 'id'), /External or module Vue styles/);
  assert.throws(() => helper.stylePart({}, { module: true }, filename, 'id'), /External or module Vue styles/);
  assert.throws(() => helper.stylePart({}, { lang: 'scss' }, filename, 'id'), /Unsupported Vue style language: scss/);
  let options;
  const compiler = { compileStyle(input) { options = input; return { code: 'p { color: red }', errors: [] }; } };
  assert.equal(helper.stylePart(compiler, { content: 'p{color:red}' }, filename, 'id'), 'p { color: red }');
  assert.equal(options.scoped, false);
  helper.stylePart(compiler, { content: 'p{color:red}', scoped: true, lang: 'css' }, filename, 'id');
  assert.equal(options.scoped, true);
  assert.throws(() => helper.stylePart({ compileStyle: () => ({ errors: [new Error('bad CSS')] }) }, {}, filename, 'id'), /bad CSS/);
});
test('style injection appends once, preserves CSS, and is safe without a document', () => {
  const code = helper.injectStyle('p { color: red }', 'scope-id');
  const inject = new Function('document', code);
  inject(undefined);
  let added;
  let creates = 0;
  const document = {
    querySelector(selector) { assert.equal(selector, 'style[data-turbo-vue="scope-id"]'); return added; },
    createElement(tag) { assert.equal(tag, 'style'); creates++; return { setAttribute(key, value) { this[key] = value; } }; },
    head: { appendChild(style) { added = style; } },
  };
  inject(document);
  assert.equal(added.textContent, 'p { color: red }');
  assert.equal(added['data-turbo-vue'], 'scope-id');
  inject(document);
  assert.equal(creates, 1);
});
test('compat styles forward file origins, preprocessing, scopes, module values and errors', async () => {
  const calls = [];
  const compiler = { async compileStyleAsync(options) { calls.push(options); return { code: options.source, modules: options.modules ? { red: 'hashed-red' } : undefined, errors: [] }; } };
  assert.deepEqual(await helper.compatibleStyle(compiler, { content: 'plain', lang: 'css' }, filename, 'id'), { css: 'plain', modules: {} });
  assert.equal(calls[0].filename, filename);
  assert.equal(calls[0].preprocessLang, undefined);
  assert.equal(calls[0].scoped, false);
  const external = await helper.compatibleStyle(compiler, { src: './module.scss', lang: 'scss', scoped: true, module: true }, filename, 'id');
  assert.equal(calls[1].filename, fixture + 'module.scss');
  assert.equal(calls[1].preprocessLang, 'scss');
  assert.equal(calls[1].scoped, true);
  assert.deepEqual(external.modules, { red: 'hashed-red' });
  await assert.rejects(helper.compatibleStyle({ compileStyleAsync: async () => ({ errors: ['preprocessor rejected CSS'] }) }, {}, filename, 'id'), /preprocessor rejected CSS/);
});
test('style groups preserve cascade and merge default and named module maps', async () => {
  const compiler = { compileStyleAsync: async options => ({ code: options.source, modules: { [options.source]: 'hash-' + options.source }, errors: [] }) };
  assert.deepEqual(await helper.compatibleStyles(compiler, [], filename, 'id'), { css: '', modules: {} });
  const result = await helper.compatibleStyles(compiler, [
    { content: 'plain' }, { content: 'first', module: true },
    { content: 'second', module: 'theme' }, { content: 'third', module: 'theme' },
  ], filename, 'id');
  assert.equal(result.css, 'plain\nfirst\nsecond\nthird');
  assert.deepEqual(result.modules, { $style: { first: 'hash-first' }, theme: { second: 'hash-second', third: 'hash-third' } });
});
test('real complete compilation covers scoped and script/template-only forms without coercing flags', async () => {
  const source = '<script>export default { data: () => ({ msg: "script" }) }</script><template><p>{{ msg }}</p></template><style scoped>p{color:red}</style>';
  const ordinary = await helper.compile({ filename, source, compat: '1' });
  assert.match(ordinary.code, /__sfc__.__scopeId = "data-v-/);
  assert.match(ordinary.code, /style.textContent/);
  assert.ok(!ordinary.code.includes('__sfc__.__cssModules'));
  const compat = await helper.compile({ filename, source, compat: true });
  assert.match(compat.code, /__sfc__.__cssModules = \{\}/);
  const scriptOnly = await helper.compile({ filename, source: '<script>export default { ok: true }</script>', compat: true });
  assert.ok(!scriptOnly.code.includes('__sfc__.render'));
  assert.ok(!scriptOnly.code.includes('style.textContent'));
  await assert.rejects(helper.compile({ filename, source: '<template><p></template>', compat: true }), /missing end tag/);
});
test('direct and embedded CLI entrypoints keep JSON protocol and concise invalid-input failures', () => {
  const input = JSON.stringify({ filename, source: '<template><p>embedded</p></template>', compat: true });
  const embedded = spawnSync(process.execPath, ['--eval', readFileSync(helperPath, 'utf8')], { input, encoding: 'utf8' });
  assert.equal(embedded.status, 0, embedded.stderr);
  assert.match(JSON.parse(embedded.stdout).code, /embedded/);
  const malformed = spawnSync(process.execPath, [helperPath], { input: '{ malformed', encoding: 'utf8' });
  assert.equal(malformed.status, 1);
  assert.equal(malformed.stdout, '');
  assert.match(malformed.stderr, /JSON|property name/);
});
