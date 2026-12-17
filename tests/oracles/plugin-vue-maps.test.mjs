import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { writeFileSync, mkdtempSync, symlinkSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
const require = createRequire(import.meta.url);
const helper = require('../../scripts/vue-transform.cjs');
const fixture = fileURLToPath(new URL('../../test/fixtures/plugin-vue-serializers/', import.meta.url));
const filename = fixture + 'Coverage.vue';
const tools = helper.sourceMapTools(filename);
const source = '<script setup lang="ts">\nfunction pick(value: boolean) { return value ? "yes" : "no"; }\nconst flag = true;\n</script>\n<template>\n<p v-if="flag">{{pick(flag)}}</p>\n<span v-else>else</span>\n</template>\n<style scoped>p{color:red}</style>';
function position(code, token) {
  const offset = code.indexOf(token);
  assert.notEqual(offset, -1, token);
  const lines = code.slice(0, offset).split('\n');
  return { line: lines.length, column: lines.at(-1).length };
}
function inlineMap(code) {
  const token = code.match(/sourceMappingURL=data:application\/json;base64,([A-Za-z0-9+/=]+)/)[1];
  return JSON.parse(Buffer.from(token, 'base64').toString('utf8'));
}
test('real inline TS setup and v-if maps retain original source and leave helpers unmapped', async () => {
  const compiled = await helper.compile({ filename, source, compat: true, coverage: true, asCjs: true });
  assert.match(compiled.code, /module.exports/);
  const original = new tools.SourceMapConsumer(compiled.coverage.map);
  const script = original.originalPositionFor(position(compiled.coverage.source, 'function pick'));
  assert.equal(script.source, filename);
  assert.equal(script.line, 2);
  assert.equal(script.column, 0);
  const condition = original.originalPositionFor(position(compiled.coverage.source, '$setup.flag'));
  assert.equal(condition.source, filename);
  assert.equal(condition.line, 6);
  assert.equal(source.split('\n')[condition.line - 1].slice(condition.column, condition.column + 4), 'flag');
  for (const token of ['__sfc__.__file', '__sfc__.__cssModules', '__expose();', 'Object.defineProperty(__returned__']) {
    assert.equal(original.originalPositionFor(position(compiled.coverage.source, token)).source, null, token);
  }
  assert.deepEqual(compiled.coverage.map.sourcesContent, [source]);
  const generated = new tools.SourceMapConsumer(compiled.coverage.generatedMap);
  const finalMap = inlineMap(compiled.code);
  const finalConsumer = new tools.SourceMapConsumer(finalMap);
  const finalPosition = position(compiled.code, 'function pick');
  const intermediate = generated.originalPositionFor(finalPosition);
  const expected = original.originalPositionFor({ line: intermediate.line, column: intermediate.column });
  assert.deepEqual(finalConsumer.originalPositionFor(finalPosition), expected);
  assert.deepEqual(finalMap.sources, [filename]);
  assert.deepEqual(finalMap.sourcesContent, [source]);
});
test('real ESM output and same-line Unicode template columns compose without ghost sources', async () => {
  const content = '<script setup>const msg = "text";</script><template><p title="é">☃ {{ msg }}</p></template>';
  const compiled = await helper.compile({ filename, source: content, compat: true, coverage: true, asCjs: false });
  assert.match(compiled.code, /export \{/);
  assert.doesNotMatch(compiled.code, /module.exports/);
  const map = new tools.SourceMapConsumer(compiled.coverage.map);
  const mapped = map.originalPositionFor(position(compiled.coverage.source, '$setup.msg'));
  assert.equal(mapped.source, filename);
  assert.equal(mapped.line, 1);
  assert.equal(content.slice(mapped.column, mapped.column + 3), 'msg');
});
test('external plain HTML template gets its own absolute source and actual contents', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'turbo-vue-map-ext-'));
  try {
    symlinkSync(join(fixture, 'node_modules'), join(dir, 'node_modules'));
    const external = join(dir, 'part.html');
    const html = '<p v-if="msg">{{ msg }}</p><span v-else>fallback</span>';
    writeFileSync(external, html);
    const ownSource = '<script setup>const msg = "yes";</script><template src="./part.html"></template>';
    const ownFile = join(dir, 'External.vue');
    const compiled = await helper.compile({ filename: ownFile, source: ownSource, compat: true, coverage: true });
    const consumer = new tools.SourceMapConsumer(compiled.coverage.map);
    const at = consumer.originalPositionFor(position(compiled.coverage.source, '$setup.msg'));
    assert.equal(at.source, external);
    assert.equal(at.line, 1);
    assert.equal(html.slice(at.column, at.column + 3), 'msg');
    assert.equal(consumer.sourceContentFor(external), html);
    assert.equal(consumer.sourceContentFor(ownFile), ownSource);
  } finally { rmSync(dir, { recursive: true }); }
});
test('template preprocessing coverage fails honestly when upstream supplies no original map', async () => {
  helper.coverageTemplateSupported({ coverage: false }, { template: { lang: 'pug' } });
  helper.coverageTemplateSupported({ coverage: true, compat: true }, {});
  helper.coverageTemplateSupported({ coverage: true, compat: true }, { template: { lang: 'html' } });
  assert.throws(() => helper.coverageTemplateSupported({ coverage: true }, {}), /requires TURBO_VUE_COMPAT=1/);
  await assert.rejects(helper.compile({ filename, source: '<template lang="pug">p {{ msg }}</template>', compat: true, coverage: true }), /cannot map preprocessed pug templates/);
});
test('map positions and named/unmapped fragments keep offsets and original names', () => {
  assert.deepEqual(helper.mapPosition(1, 3, 'head'), { line: 1, column: 7 });
  assert.deepEqual(helper.mapPosition(2, 3, 'head'), { line: 2, column: 3 });
  assert.deepEqual(helper.mapPosition(1, 3, 'head\n  '), { line: 2, column: 5 });
  const generator = new tools.SourceMapGenerator({ file: 'generated.js' });
  generator.addMapping({ generated: { line: 1, column: 0 }, original: { line: 1, column: 2 }, source: '/original.js', name: 'first' });
  generator.addMapping({ generated: { line: 2, column: 0 }, original: { line: 2, column: 1 }, source: '/original.js' });
  generator.addMapping({ generated: { line: 3, column: 0 } });
  const positions = new Map();
  helper.addMappedFragment(positions, {}, '', tools);
  assert.equal(positions.size, 0);
  helper.addMappedFragment(positions, { map: generator.toJSON(), source: '/overridden.vue', prefix: '\n', originalLine: 3, originalColumn: 4 }, 'header\n', tools);
  assert.deepEqual(positions.get('3:0'), { generated: { line: 3, column: 0 }, source: '/overridden.vue', original: { line: 4, column: 6 }, name: 'first' });
  assert.deepEqual(positions.get('4:0'), { generated: { line: 4, column: 0 }, source: '/overridden.vue', original: { line: 5, column: 1 } });
  assert.deepEqual(positions.get('5:0'), { generated: { line: 5, column: 0 } });
  const plain = new Map();
  helper.addMappedFragment(plain, { map: generator.toJSON() }, '', tools);
  assert.equal(plain.get('1:0').source, '/original.js');
  assert.equal(plain.get('1:0').original.column, 2);
});
test('raw-map composition drops generated helpers while preserving mapped names', () => {
  const vue = new tools.SourceMapGenerator({ file: filename + '.ts' });
  vue.addMapping({ generated: { line: 1, column: 0 }, original: { line: 4, column: 2 }, source: filename, name: 'realName' });
  vue.addMapping({ generated: { line: 2, column: 0 } });
  vue.setSourceContent(filename, 'one\ntwo\nthree\n  name');
  const esbuild = new tools.SourceMapGenerator({ file: 'lowered.js' });
  esbuild.addMapping({ generated: { line: 1, column: 0 }, original: { line: 1, column: 0 }, source: filename + '.ts' });
  esbuild.addMapping({ generated: { line: 2, column: 0 }, original: { line: 2, column: 0 }, source: filename + '.ts' });
  esbuild.addMapping({ generated: { line: 3, column: 0 } });
  const result = helper.composeCoverageMap(filename, esbuild.toJSON(), vue.toJSON());
  const consumer = new tools.SourceMapConsumer(result);
  assert.deepEqual(consumer.originalPositionFor({ line: 1, column: 0 }), { source: filename, line: 4, column: 2, name: 'realName' });
  assert.equal(consumer.originalPositionFor({ line: 2, column: 0 }).source, null);
  assert.equal(consumer.originalPositionFor({ line: 3, column: 0 }).source, null);
  assert.deepEqual(result.sources, [filename]);
});
test('esbuild failures never manufacture usable source maps', () => {
  const input = { filename, asCjs: true };
  assert.throws(() => helper.lowerCoverage(input, 'source', () => ({ error: new Error('spawn denied') })), /Cannot start Vue coverage esbuild: spawn denied/);
  assert.throws(() => helper.lowerCoverage(input, 'source', () => ({ status: 1, stderr: 'bad transform\n' })), /bad transform/);
  assert.throws(() => helper.lowerCoverage(input, 'source', () => ({ status: 1, stderr: '' })), /Vue coverage esbuild failed/);
  assert.throws(() => helper.lowerCoverage(input, 'source', () => ({ status: 0, stdout: 'no map' })), /returned no inline source map/);
  const before = process.env.TURBO_ESBUILD;
  try {
    process.env.TURBO_ESBUILD = '/explicit/esbuild';
    assert.equal(helper.esbuildBinary(filename), '/explicit/esbuild');
    const raw = { version: 3, sources: [], names: [], mappings: '' };
    const encoded = Buffer.from(JSON.stringify(raw)).toString('base64');
    const result = helper.lowerCoverage({ filename, asCjs: false }, 'const value: number = 1;', (bin, args, options) => {
      assert.equal(bin, '/explicit/esbuild');
      assert.ok(args.includes('--format=esm'));
      assert.equal(options.input, 'const value: number = 1;');
      return { status: 0, stdout: 'const value = 1;\n//# sourceMappingURL=data:application/json;base64,' + encoded };
    });
    assert.deepEqual(result.map, raw);
    delete process.env.TURBO_ESBUILD;
    assert.match(helper.esbuildBinary(filename), /esbuild/);
  } finally { if (before === undefined) delete process.env.TURBO_ESBUILD; else process.env.TURBO_ESBUILD = before; }
});
test('script-only options components and external-script components keep genuine maps', async () => {
  const scriptSource = '<script>export default { data: () => ({ flag: true }) }</script>';
  const script = await helper.compile({ filename, source: scriptSource, compat: true, coverage: true });
  assert.ok(script.coverage.map.sources.includes(filename));
  assert.match(script.coverage.source, /const __sfc__/);
  assert.ok(!script.coverage.source.includes('__sfc__.render'));
  const externalSource = '<script src="./External.js"></script><template><p>{{ msg }}</p></template>';
  const external = await helper.compile({ filename, source: externalSource, compat: true, coverage: true });
  assert.match(external.coverage.source, /import __sfc__ from "\.\/External.js"/);
  assert.ok(external.coverage.map.sources.includes(filename));
});
