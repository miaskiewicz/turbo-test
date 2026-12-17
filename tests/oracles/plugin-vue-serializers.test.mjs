import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { createRequire } from 'node:module';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../../test/fixtures/plugin-vue-serializers/', import.meta.url));
const require = createRequire(root + 'package.json');
const { buildSync } = require('esbuild');
const { createSSRApp } = require('vue');
const { renderToString } = require('@vue/server-renderer');
const helper = fileURLToPath(new URL('../../scripts/vue-transform.cjs', import.meta.url));
const filename = root + 'Compat.vue';
function compile(source, compat = true) {
  const child = spawnSync(process.execPath, [helper], { input: JSON.stringify({ filename, source, compat }), encoding: 'utf8' });
  return { ...child, compiled: child.status === 0 ? JSON.parse(child.stdout) : undefined };
}
function component(code) {
  const built = buildSync({ stdin: { contents: code, resolveDir: dirname(filename), loader: 'ts' }, bundle: true, packages: 'external', format: 'cjs', write: false }).outputFiles[0].text;
  const module = { exports: {} };
  new Function('require', 'module', 'exports', built)(require, module, module.exports);
  return module.exports.default;
}
test('external script/template, Pug and Sass CSS modules preserve real content', async () => {
  const source = readFileSync(filename, 'utf8');
  const off = compile(source, false);
  assert.equal(off.status, 1);
  assert.match(off.stderr, /External Vue SFC blocks are not supported/);
  const on = compile(source);
  assert.equal(on.status, 0, on.stderr);
  const comp = component(on.compiled.code);
  const html = await renderToString(createSSRApp(comp));
  assert.match(html, /<section[^>]*><p[^>]*>works &amp; real<\/p><\/section>/);
  assert.match(comp.__cssModules.$style.red, /^_red_/);
  const inline = compile(readFileSync(root + 'Module.vue', 'utf8'));
  assert.equal(inline.status, 0, inline.stderr);
  const moduleComp = component(inline.compiled.code);
  const moduleHtml = await renderToString(createSSRApp(moduleComp));
  assert.ok(moduleHtml.includes('class="' + moduleComp.__cssModules.$style.red + '"'), moduleHtml);
  assert.match(on.compiled.code, /color: red/);
});
test('named CSS modules and unsupported script languages stay explicit', () => {
  const named = compile('<template><p :class="theme.red">named</p></template><style module="theme">.red{color:red}</style>');
  assert.equal(named.status, 0, named.stderr);
  assert.match(component(named.compiled.code).__cssModules.theme.red, /^_red_/);
  const invalid = compile('<script lang="coffee">broken</script>');
  assert.equal(invalid.status, 1);
  assert.match(invalid.stderr, /Unsupported Vue script language: coffee/);
});
test('missing external blocks and invalid CSS fail without fabricated output', () => {
  const missing = compile('<template src="./missing-502.html"></template>');
  assert.equal(missing.status, 1);
  assert.match(missing.stderr, /ENOENT.*missing-502/);
  assert.equal(missing.stdout, '');
  const invalid = compile('<template><p>bad</p></template><style lang="scss">$x: ; {</style>');
  assert.equal(invalid.status, 1);
  assert.ok(invalid.stderr.length);
});
test('external template asset paths keep the external file directory', () => {
  const result = compile('<template src="./blocks/assets.html"></template>');
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.compiled.code, /from "\.\/blocks\/icon\.png"/);
});
const pluginCode = readFileSync(new URL('../../src/plugin_snapshot_serializers.js', import.meta.url), 'utf8');
function installer(flag, resolve = (_, name) => require.resolve(name)) {
  const plugins = [];
  const host = { process: { env: { TURBO_SERIALIZER_COMPAT: flag } }, __ttEntryDir: root, __ttResolveSpec: resolve };
  const install = new Function('globalThis', '__snapSerializers', pluginCode + '; return globalThis.__ttInstallSnapshotCompat;')(host, plugins);
  return { plugins, host, install };
}
test('off path never probes installed packages', async () => {
  const state = installer(undefined, () => { throw new Error('must not resolve'); });
  await state.install();
  assert.deepEqual(state.plugins, []);
});
test('explicit selection loads actual serializers; manual order and duplicates stay sound', async () => {
  const state = installer('html,react,vue,html');
  const manual = { test: () => false, print: () => 'manual' };
  state.plugins.push(manual);
  await state.install();
  assert.equal(state.plugins.length, 4);
  assert.equal(state.plugins[0], manual);
  assert.equal(state.plugins[1], (await import(require.resolve('vue3-snapshot-serializer'))).default);
  assert.equal(state.plugins[3], require('jest-serializer-html'));
  await state.install();
  assert.equal(state.plugins.length, 4);
  state.host.process.env.TURBO_SERIALIZER_COMPAT = '';
  await state.install();
  assert.deepEqual(state.plugins, [manual]);
});
test('bad values and missing packages fail clearly', async () => {
  await assert.rejects(installer('html,bad').install(), /Unsupported TURBO_SERIALIZER_COMPAT value: "bad"/);
  await assert.rejects(installer('html,,vue').install(), /Unsupported TURBO_SERIALIZER_COMPAT value: ""/);
  await assert.rejects(installer('vue', () => undefined).install(), /requires installed package vue3-snapshot-serializer/);
});
test('invalid real serializer exports fail before partial registration', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'turbo-invalid-serializer-'));
  try {
    const path = join(dir, 'invalid.mjs');
    writeFileSync(path, 'export default { test: () => true };');
    const state = installer('html,vue', (_, name) => name === 'jest-serializer-html' ? require.resolve(name) : path);
    await assert.rejects(state.install(), /Invalid snapshot serializer from vue3-snapshot-serializer/);
    assert.deepEqual(state.plugins, []);
  } finally { rmSync(dir, { recursive: true }); }
});
