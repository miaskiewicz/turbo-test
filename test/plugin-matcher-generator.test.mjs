// Generator fixtures are synthetic package metadata, not upstream semantic oracles.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { entrySource, generate, hash, packageRoot, recordPackage, runCli, wrapBundle } from '../scripts/build-plugin-matchers.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const BUILDER_URL = new URL('../scripts/build-plugin-matchers.mjs', import.meta.url).href;
const BUILDER_PATH = fileURLToPath(BUILDER_URL);
const require = createRequire(import.meta.url);
function temporary(t) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'matcher-generator-unit-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  return directory;
}
function write(root, relative, text) {
  const file = path.join(root, relative);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
  return file;
}
function packageFixture(root, name, extra = {}) {
  const directory = path.join(root, 'node_modules', name);
  write(directory, 'package.json', JSON.stringify({ name, version: '1.0.0', license: 'MIT', type: 'module', main: './index.js', ...extra }));
  write(directory, 'LICENSE-MIT.txt', `Fixture license for ${name}\n`);
  write(directory, 'README.md', 'Not a license entry.');
  return directory;
}
function generatorFixture(t) {
  const root = temporary(t);
  const fixture = path.join(root, 'tests/data/plugin_matchers');
  write(fixture, 'package.json', '{"name":"generator-fixture","private":true}');
  write(fixture, 'package-lock.json', '{"name":"generator-fixture","lockfileVersion":3}');
  packageFixture(fixture, '@testing-library/jest-dom', { exports: { './matchers': './matchers.js' } });
  write(fixture, 'node_modules/@testing-library/jest-dom/matchers.js', 'export const marker = "dom fixture metadata";');
  packageFixture(fixture, 'jest-extended');
  write(fixture, 'node_modules/jest-extended/index.js', 'export const marker = "extended fixture metadata";');
  packageFixture(fixture, '@emotion/jest');
  write(fixture, 'node_modules/@emotion/jest/index.js', 'export const matchers = {marker:"emotion metadata"}; export function createSerializer() {}');
  packageFixture(fixture, 'pretty-format');
  write(fixture, 'node_modules/pretty-format/index.js', 'export const plugins = {DOMElement:"element",DOMCollection:"collection"};');
  const esbuild = path.dirname(require.resolve('esbuild/package.json'));
  fs.symlinkSync(esbuild, path.join(fixture, 'node_modules/esbuild'), 'dir');
  return root;
}

test('hashes bytes and strings with stable SHA-256 values', () => {
  assert.equal(hash('abc'), 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
  assert.equal(hash(Buffer.from('abc')), hash('abc'));
});

test('package roots skip anonymous package metadata and reject missing ancestry', t => {
  const root = temporary(t);
  write(root, 'package.json', '{"name":"named-parent","version":"1"}');
  const input = write(root, 'dist/cjs/index.js', 'export const value = 1;');
  write(root, 'dist/package.json', '{"type":"commonjs"}');
  assert.equal(packageRoot(input, root), root);
  assert.equal(packageRoot('scripts/build-plugin-matchers.mjs'), ROOT);
  assert.throws(() => packageRoot('/__turbo_missing_package__/index.js'), /Missing package root/);
});

test('licenses preserve full text, deduplicate packages and reject omissions', t => {
  const root = temporary(t);
  const directory = packageFixture(root, '@fixture/pkg');
  write(directory, 'NOTICE', 'Additional attribution.');
  const out = path.join(root, 'output');
  fs.mkdirSync(path.join(out, 'licenses'), { recursive: true });
  const packages = new Map();
  recordPackage(directory, packages, out);
  const item = packages.get('@fixture/pkg@1.0.0');
  const copied = fs.readFileSync(path.join(out, item.licenseFile), 'utf8');
  assert.match(copied, /Fixture license for @fixture\/pkg/);
  assert.match(copied, /Additional attribution/);
  assert.doesNotMatch(copied, /Not a license/);
  assert.equal(item.licenseSha256, hash(copied));
  write(directory, 'LICENSE-MIT.txt', 'Changed source after first record.');
  recordPackage(directory, packages, out);
  assert.equal(packages.size, 1);
  assert.equal(fs.readFileSync(path.join(out, item.licenseFile), 'utf8'), copied);
  fs.rmSync(path.join(directory, 'LICENSE-MIT.txt'));
  fs.rmSync(path.join(directory, 'NOTICE'));
  assert.throws(() => recordPackage(directory, new Map(), out), /Missing license file: @fixture\/pkg@1.0.0/);
});

test('entry sources distinguish Emotion imports and wrappers preserve lazy execution', () => {
  assert.match(entrySource('emotion', '@emotion/jest'), /import \{plugins\} from 'pretty-format'/);
  assert.match(entrySource('emotion', '@emotion/jest'), /'emotion', p, plugins/);
  assert.doesNotMatch(entrySource('dom', '@testing-library/jest-dom/matchers'), /from 'pretty-format'/);
  assert.match(entrySource('extended', 'jest-extended'), /'extended', p, undefined/);
  let calls = 0;
  const context = vm.createContext({ __ttLoadPinnedMatcher(name, load) { assert.equal(name, 'dom'); calls++; load(); } });
  new vm.Script(wrapBundle('dom', 'globalThis.loaded = 42;')).runInContext(context);
  assert.equal(calls, 1);
  assert.equal(context.loaded, 42);
});

test('real esbuild emits deterministic inventories and complete licensed outputs', async t => {
  const root = generatorFixture(t);
  const first = await generate(root);
  const second = await generate(root);
  assert.deepEqual(second, first);
  assert.equal(first.bundles.length, 3);
  assert.equal(first.packages.length, 4);
  assert.equal(first.fixtureLockSha256, hash(fs.readFileSync(path.join(root, 'tests/data/plugin_matchers/package-lock.json'))));
  const out = path.join(root, 'vendor/plugin-matchers');
  for (const bundle of first.bundles) {
    const bytes = fs.readFileSync(path.join(out, bundle.file));
    assert.equal(hash(bytes), bundle.sha256);
    assert.equal(bytes.length, bundle.bytes);
    assert.match(bytes.toString(), /__ttLoadPinnedMatcher/);
    assert.match(bytes.toString(), /__ttExtendPinnedMatchers/);
  }
  const notices = fs.readFileSync(path.join(out, 'THIRD_PARTY_LICENSES.txt'), 'utf8');
  for (const pkg of first.packages) assert.ok(notices.includes(fs.readFileSync(path.join(out, pkg.licenseFile), 'utf8')));
});

test('CLI ignores imports and runs explicit and configured default roots', async t => {
  assert.equal(await runCli([], BUILDER_URL), false);
  assert.equal(await runCli(['node', path.join(ROOT, 'other.mjs')], BUILDER_URL), false);
  const root = generatorFixture(t);
  assert.equal(await runCli(['node', BUILDER_PATH, root], BUILDER_URL), true);
  assert.equal(await runCli(['node', BUILDER_PATH], BUILDER_URL, root), true);
});
