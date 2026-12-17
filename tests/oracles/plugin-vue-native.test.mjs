import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, symlinkSync, mkdirSync, rmSync, copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const binary = process.env.TURBO_TEST_BIN;
assert.ok(binary, 'Set TURBO_TEST_BIN to the freshly built native runner');
const fixtures = fileURLToPath(new URL('../../test/fixtures/plugin-vue-serializers/', import.meta.url));
function project(deps = true) {
  const dir = mkdtempSync(join(tmpdir(), 'turbo-vue-native-'));
  writeFileSync(join(dir, 'package.json'), '{"type":"module"}');
  writeFileSync(join(dir, 'vitest.config.mjs'), "export default { test: { environment: 'node' } };\n");
  if (deps) symlinkSync(join(fixtures, 'node_modules'), join(dir, 'node_modules'));
  return dir;
}
function run(dir, flags = {}) {
  const env = { ...process.env, TURBO_VUE: '', TURBO_VUE_COMPAT: '', TURBO_SERIALIZER_COMPAT: '', ...flags,
    TURBO_CACHE_DIR: join(dir, '.cache'), TMPDIR: dir };
  const result = spawnSync(binary, ['--root', dir, '--reporter', 'json', '--jobs', '1'], { env, encoding: 'utf8', timeout: 60_000 });
  return { ...result, all: result.stdout + result.stderr };
}
function passed(result, count) {
  assert.equal(result.status, 0, result.all);
  assert.equal(JSON.parse(result.stdout).numPassedTests, count, result.all);
  assert.equal(JSON.parse(result.stdout).numFailedTests, 0, result.all);
}
test('native Vue compile gates external/Pug/Sass/modules behind both flags', () => {
  const dir = project();
  try {
    for (const name of ['Compat.vue', 'Module.vue', 'External.js', 'external.pug', 'module.scss', 'compat.test.mjs']) copyFileSync(join(fixtures, name), join(dir, name));
    const off = run(dir, { TURBO_VUE: '1' });
    assert.notEqual(off.status, 0, off.all);
    assert.match(off.all, /External Vue SFC blocks are not supported/);
    passed(run(dir, { TURBO_VUE: '1', TURBO_VUE_COMPAT: '1' }), 1);
    const invalid = run(dir, { TURBO_VUE: '1', TURBO_VUE_COMPAT: 'yes' });
    assert.notEqual(invalid.status, 0, invalid.all);
    assert.match(invalid.all, /Unsupported TURBO_VUE_COMPAT/);
  } finally { rmSync(dir, { recursive: true }); }
});
const snapshots = {};
new Function('exports', readFileSync(join(fixtures, '__snapshots__/serializers.test.mjs.snap'), 'utf8'))(snapshots);
const cases = {
  html: { name: 'html real serializer', expression: `'<div title="a&amp;b"><span>inner &lt; text</span></div>'` },
  vue: { name: 'vue real serializer', expression: `'<section data-v-abc123 data-testid="x"><p class="b a">nested &amp; text</p></section>'` },
  react: { name: 'react real serializer', expression: `React.createElement('section', {title:'a&b'}, React.createElement('p',null,'nested < text'))` },
};
for (const [flag, sample] of Object.entries(cases)) test('native automatic real ' + flag + ' serializer equals pinned Vitest snapshot', () => {
  const dir = project();
  try {
    const source = `import { test, expect } from 'vitest'; import React from 'react'; test(${JSON.stringify(sample.name)}, () => expect(${sample.expression}).toMatchSnapshot());`;
    writeFileSync(join(dir, 'case.test.mjs'), source);
    mkdirSync(join(dir, '__snapshots__'));
    const key = sample.name + ' 1';
    writeFileSync(join(dir, '__snapshots__/case.test.mjs.snap'), 'exports[' + JSON.stringify(key) + '] = ' + JSON.stringify(snapshots[key]) + ';');
    passed(run(dir, { TURBO_SERIALIZER_COMPAT: flag }), 1);
    const off = run(dir);
    assert.notEqual(off.status, 0, off.all);
  } finally { rmSync(dir, { recursive: true }); }
});
test('manual serializer keeps priority over automatic selection', () => {
  const dir = project();
  try {
    writeFileSync(join(dir, 'manual.test.mjs'), `test('manual wins', () => { expect.addSnapshotSerializer({ test: () => true, serialize: () => 'MANUAL' }); expect('<p>text</p>').toMatchInlineSnapshot('MANUAL'); });`);
    passed(run(dir, { TURBO_SERIALIZER_COMPAT: 'html,html' }), 1);
  } finally { rmSync(dir, { recursive: true }); }
});
test('native missing dependency and unsupported values fail clearly', () => {
  const dir = project(false);
  try {
    writeFileSync(join(dir, 'plain.test.mjs'), "test('plain', () => expect(1).toBe(1));");
    passed(run(dir), 1);
    for (const [flag, message] of [['vue', /requires installed package vue3-snapshot-serializer/], ['bad', /Unsupported TURBO_SERIALIZER_COMPAT/]]) {
      const failed = run(dir, { TURBO_SERIALIZER_COMPAT: flag });
      assert.notEqual(failed.status, 0, failed.all);
      assert.match(failed.all, message);
    }
  } finally { rmSync(dir, { recursive: true }); }
});
