import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { mkdtempSync, writeFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
const require = createRequire(import.meta.url);
const { evaluate, checkMapper, tsJestOptions, evaluateReporterMetadata, compilerMetadata, compilerConfiguration, evaluateCompilerProject } = require('../scripts/compat/ts-jest-config.cjs');
const fixture = path.resolve(import.meta.dirname, '../tests/data/plugin-transforms-oracle');
const installed = existsSync(path.join(fixture, 'node_modules/ts-jest'));

test('mapper rejects unsupported targets and invalid regex', () => {
  for (const value of [null, [], { '^x': 1 }, { '^x': [] }, { '[': 'x' }]) assert.throws(() => checkMapper(value));
  assert.deepEqual(checkMapper({ '^x$': ['a', 'b'] }), { '^x$': ['a', 'b'] });
});
test('real ts-jest helper spread, prefix and ESM maps', { skip: !installed && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, async () => {
  const value = await evaluate(fixture);
  assert.equal(value.rootDir, fixture);
  assert.deepEqual(value.moduleNameMapper, { '^@lib/(.*)$': '<rootDir>/src/$1' });
  const project = createRequire(path.join(fixture, 'package.json'));
  const { pathsToModuleNameMapper } = project('ts-jest');
  const maps = pathsToModuleNameMapper({ '@a.b/*': ['src/*', 'fallback/*'] }, { prefix: '<rootDir>/', useESM: true });
  assert.deepEqual(checkMapper(maps), maps);
  assert.deepEqual(maps['^@a\\.b/(.*)\\.js$'], ['<rootDir>/src/$1', '<rootDir>/fallback/$1']);
});
test('config errors, async exports and package config stay explicit', async () => {
  const directory = mkdtempSync(path.join(tmpdir(), 'tt-config-'));
  try {
    writeFileSync(path.join(directory, 'jest.config.cjs'), "module.exports = async () => ({ rootDir: 'src', moduleNameMapper: { ['^dynamic$']: ['one','two'] } });");
    const value = await evaluate(directory);
    assert.equal(value.rootDir, path.join(directory, 'src'));
    assert.deepEqual(value.moduleNameMapper, { '^dynamic$': ['one', 'two'] });
    writeFileSync(path.join(directory, 'bad.cjs'), "module.exports = {moduleNameMapper: {'x': () => 'bad'}};");
    await assert.rejects(evaluate(directory, path.join(directory, 'bad.cjs')), /targets/);
    writeFileSync(path.join(directory, 'projects.cjs'), "module.exports = {projects: ['one']};");
    await assert.rejects(evaluate(directory, path.join(directory, 'projects.cjs')), /does not support Jest projects/);
    writeFileSync(path.join(directory, 'array.cjs'), 'module.exports = [];');
    await assert.rejects(evaluate(directory, path.join(directory, 'array.cjs')), /must export an object/);
    writeFileSync(path.join(directory, 'package.json'), JSON.stringify({ jest: { moduleNameMapper: { '^pkg$': 'target' } } }));
    assert.deepEqual((await evaluate(directory, path.join(directory, 'package.json'))).moduleNameMapper, { '^pkg$': 'target' });
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('supported project and explicit compiler option limits', () => {
  assert.equal(tsJestOptions({ transform: { ts: ['ts-jest', { tsconfig: './tsconfig.json', diagnostics: false, isolatedModules: true }] } }, fixture, fixture), path.join(fixture, 'tsconfig.json'));
  for (const options of [{ diagnostics: true }, { diagnostics: {} }, { babelConfig: true }, { astTransformers: {} }, { isolatedModules: false }, { useESM: true }, { tsconfig: {} }]) {
    assert.throws(() => tsJestOptions({ transform: { ts: ['ts-jest', options] } }, fixture, fixture));
  }
});
test('overlapping mapper insertion order stays unchanged', async () => {
  const directory = mkdtempSync(path.join(tmpdir(), 'tt-map-order-'));
  try {
    writeFileSync(path.join(directory, 'jest.config.cjs'), "module.exports = {moduleNameMapper: {'^pick/.+$':'first', '^pick/(.*)$':'second'}};");
    const value = await evaluate(directory);
    assert.deepEqual(Object.keys(value.moduleNameMapper), ['^pick/.+$', '^pick/(.*)$']);
    const selected = Object.entries(value.moduleNameMapper).find(([pattern]) => new RegExp(pattern).test('pick/name'));
    assert.equal(selected[1], 'first');
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('shared evaluated metadata sees reporter declarations once', async () => {
  const directory = mkdtempSync(path.join(tmpdir(), 'tt-reporter-config-'));
  try {
    writeFileSync(path.join(directory, 'jest.config.cjs'), "require('node:fs').appendFileSync(__dirname+'/count','1'); module.exports={moduleNameMapper:{},reporters:[]};");
    const value = await evaluate(directory);
    assert.equal(value.hasReporters, true);
    const { readFileSync } = await import('node:fs');
    assert.equal(readFileSync(path.join(directory, 'count'), 'utf8'), '1');
    writeFileSync(path.join(directory, 'vitest.config.mjs'), 'export default {test:{reporters:null}};');
    const metadata = await evaluateReporterMetadata(directory, path.join(directory, 'vitest.config.mjs'));
    assert.deepEqual(metadata, { hasReporters: true });
    writeFileSync(path.join(directory, 'none.mjs'), 'export default {test:{}};');
    assert.deepEqual(await evaluateReporterMetadata(directory, path.join(directory, 'none.mjs')), { hasReporters: false });
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('ts-jest project path uses invocation cwd or rootDir prefix', { skip: !installed && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, async () => {
  const directory = mkdtempSync(path.join(tmpdir(), 'tt-project-cwd-'));
  try {
    const { mkdirSync } = await import('node:fs');
    mkdirSync(path.join(directory, 'config'));
    const { symlinkSync } = await import('node:fs');
    mkdirSync(path.join(directory, 'node_modules'));
    symlinkSync(path.join(fixture, 'node_modules/typescript'), path.join(directory, 'node_modules/typescript'));
    writeFileSync(path.join(directory, 'input.ts'), 'export const value = 1;');
    writeFileSync(path.join(directory, 'tsconfig.json'), '{}');
    writeFileSync(path.join(directory, 'config', 'jest.config.cjs'), "module.exports={transform:{ts:['ts-jest',{tsconfig:'./tsconfig.json',diagnostics:false}]}};");
    const filename = path.join(directory, 'config', 'jest.config.cjs');
    assert.equal((await evaluate(path.dirname(filename), filename, directory)).project, path.join(directory, 'tsconfig.json'));
    const rootConfig = { transform: { ts: ['ts-jest', { tsconfig: '<rootDir>/tsconfig.json' }] } };
    assert.equal(tsJestOptions(rootConfig, path.join(directory, 'config'), directory), path.join(directory, 'tsconfig.json'));
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('all supported config forms and malformed forms get distinct results', async () => {
  const directory = mkdtempSync(path.join(tmpdir(), 'tt-config-forms-'));
  try {
    assert.deepEqual(checkMapper(undefined), {});
    for (const [name, source, expected] of [
      ['plain.json', '{"moduleNameMapper":{"^json$":"one"}}', '^json$'],
      ['named.mjs', 'export const moduleNameMapper = {"^named$":"two"};', '^named$'],
      ['promise.cjs', 'module.exports = Promise.resolve({moduleNameMapper:{"^promise$":"three"}});', '^promise$'],
    ]) {
      writeFileSync(path.join(directory, name), source);
      assert.deepEqual(Object.keys((await evaluate(directory, path.join(directory, name))).moduleNameMapper), [expected]);
    }
    for (const [name, source, error] of [
      ['null.cjs', 'module.exports=null;', /must export an object/],
      ['number.cjs', 'module.exports=1;', /must export an object/],
      ['root.cjs', 'module.exports={rootDir:1};', /rootDir must be a string/],
    ]) {
      writeFileSync(path.join(directory, name), source);
      await assert.rejects(evaluate(directory, path.join(directory, name)), error);
    }
    for (const name of ['null.cjs', 'number.cjs']) await assert.rejects(evaluateReporterMetadata(directory, path.join(directory, name)), /must export an object/);
    writeFileSync(path.join(directory, 'array.cjs'), 'module.exports=[];');
    await assert.rejects(evaluateReporterMetadata(directory, path.join(directory, 'array.cjs')), /must export an object/);
    writeFileSync(path.join(directory, 'package.json'), '{"jest":{"moduleNameMapper":{}}}');
    assert.deepEqual((await evaluate(directory)).moduleNameMapper, {});
    assert.equal(tsJestOptions({ transform: { a: ['ts-jest'] } }, directory, directory), null);
    assert.equal(tsJestOptions({ globals: {} }, directory, directory), null);
    assert.equal(tsJestOptions({ globals: { 'ts-jest': { diagnostics: false, useESM: false } } }, directory, directory), null);
    assert.equal(tsJestOptions({ transform: { js: 'babel-jest' } }, directory, directory), null);
    assert.throws(() => tsJestOptions({ transform: { a: ['ts-jest'], b: ['ts-jest'] } }, directory, directory), /Multiple ts-jest/);
    assert.throws(() => tsJestOptions({ transform: { a: ['ts-jest', { tsconfig: '.' }] } }, directory, directory), /not a file/);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('embedded helper command protocol has success and failing exits', () => {
  const { spawnSync } = require('node:child_process');
  const directory = mkdtempSync(path.join(tmpdir(), 'tt-config-protocol-'));
  const helper = path.resolve(import.meta.dirname, '../scripts/compat/ts-jest-config.cjs');
  const run = (mode, filename) => spawnSync(process.execPath, ['-e', `require(${JSON.stringify(helper)})`, '--', mode, directory, filename], { encoding: 'utf8' });
  try {
    const good = path.join(directory, 'jest.config.cjs');
    writeFileSync(good, 'module.exports={moduleNameMapper:{"^value$":"first"},reporters:[]};');
    const mapper = run('--turbo-ts-jest-config', good);
    assert.equal(mapper.status, 0, mapper.stderr);
    assert.deepEqual(JSON.parse(mapper.stdout).moduleNameMapper, { '^value$': 'first' });
    assert.equal(JSON.parse(mapper.stdout).hasReporters, true);
    const reporter = run('--turbo-reporter-config', good);
    assert.equal(reporter.status, 0, reporter.stderr);
    assert.deepEqual(JSON.parse(reporter.stdout), { hasReporters: true });
    const bad = path.join(directory, 'bad.cjs');
    writeFileSync(bad, 'module.exports={moduleNameMapper:{bad:123}};');
    const failure = run('--turbo-ts-jest-config', bad);
    assert.equal(failure.status, 1);
    assert.match(failure.stderr, /Plugin config compatibility:.*targets/);
    assert.equal(failure.stdout, '');
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('real TypeScript project metadata respects inheritance, overrides and errors', { skip: !installed && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, () => {
  assert.equal(compilerMetadata(null), null);
  assert.equal(compilerMetadata(path.join(fixture, 'tsconfig.json')), true);
  const directory = mkdtempSync(path.join(fixture, 'compiler-unit-'));
  try {
    writeFileSync(path.join(directory, 'input.ts'), 'export const value = 1;');
    const project = path.join(directory, 'tsconfig.json');
    writeFileSync(project, JSON.stringify({ extends: '../tsconfig.base.json', compilerOptions: { emitDecoratorMetadata: false } }));
    assert.equal(compilerMetadata(project), false);
    writeFileSync(project, '{"compilerOptions":{"target":"not-a-target"}}');
    assert.throws(() => compilerMetadata(project), /target/);
    writeFileSync(project, '{not json');
    assert.throws(() => compilerMetadata(project), /expected|Property/);
    assert.throws(() => compilerMetadata(path.join(directory, 'missing.json')), /Cannot read file/);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('compiler identity changes for inherited target, metadata and JSX options at the same path', { skip: !installed && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, async () => {
  const directory = mkdtempSync(path.join(fixture, 'compiler-identity-'));
  try {
    writeFileSync(path.join(directory, 'input.tsx'), 'export const value = <main/>;');
    const project = path.join(directory, 'tsconfig.json');
    const parent = path.join(directory, 'parent.json');
    writeFileSync(project, '{"extends":"./parent.json"}');
    const snapshots = [];
    for (const compilerOptions of [
      { target: 'ES2021', experimentalDecorators: true, emitDecoratorMetadata: true, jsx: 'react', jsxFactory: 'h1' },
      { target: 'ES2022', experimentalDecorators: true, emitDecoratorMetadata: true, jsx: 'react', jsxFactory: 'h1' },
      { target: 'ES2022', experimentalDecorators: true, emitDecoratorMetadata: false, jsx: 'react', jsxFactory: 'h1' },
      { target: 'ES2022', experimentalDecorators: true, emitDecoratorMetadata: false, jsx: 'react', jsxFactory: 'h2' },
    ]) {
      writeFileSync(parent, JSON.stringify({ compilerOptions }));
      const value = compilerConfiguration(project);
      assert.match(value.identity, /^[a-f0-9]{64}$/);
      assert.equal(value.typescriptVersion, '5.9.3');
      assert.ok(Number.isInteger(value.compilerOptions.target));
      assert.deepEqual(value.configFiles, [parent, project].sort());
      snapshots.push(value);
    }
    assert.equal(new Set(snapshots.map(value => value.identity)).size, 4);
    assert.equal(snapshots[0].emitDecoratorMetadata, true);
    assert.equal(snapshots[2].emitDecoratorMetadata, false);
    assert.deepEqual(await evaluateCompilerProject(directory, project), snapshots[3]);
    await assert.rejects(evaluateCompilerProject(directory), /requires an explicit file path/);
    const { spawnSync } = require('node:child_process');
    const helper = path.resolve(import.meta.dirname, '../scripts/compat/ts-jest-config.cjs');
    const result = spawnSync(process.execPath, ['-e', `require(${JSON.stringify(helper)})`, '--', '--turbo-compiler-project', directory, project], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(JSON.parse(result.stdout), snapshots[3]);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('default tsconfig lookup matches real ts-jest rootDir rather than cwd or config directory', { skip: !installed && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, async () => {
  const directory = mkdtempSync(path.join(fixture, 'default-project-'));
  try {
    const { mkdirSync } = await import('node:fs');
    const project = createRequire(path.join(fixture, 'package.json'));
    const { ConfigSet } = project('ts-jest');
    const ts = project('typescript');
    for (const name of ['app/nested', 'invocation', 'config']) mkdirSync(path.join(directory, name), { recursive: true });
    for (const [name, target] of [['app', 'ES2021'], ['invocation', 'ES5'], ['config', 'ES2018']]) {
      writeFileSync(path.join(directory, name, 'tsconfig.json'), JSON.stringify({ compilerOptions: { target, module: 'CommonJS', esModuleInterop: true } }));
      writeFileSync(path.join(directory, name, 'input.ts'), 'export const value = 1;');
    }
    const rootDir = path.join(directory, 'app/nested');
    const cwd = path.join(directory, 'invocation');
    mkdirSync(path.join(rootDir, 'tsconfig.json'));
    const upstream = new ConfigSet({ cwd, rootDir, globals: { 'ts-jest': { diagnostics: false } } });
    assert.equal(upstream.tsconfigFilePath, path.join(directory, 'app/tsconfig.json'));
    assert.equal(upstream.parsedTsConfig.options.target, ts.ScriptTarget.ES2021);
    const config = path.join(directory, 'config/jest.config.cjs');
    writeFileSync(config, "module.exports={rootDir:'../app/nested',preset:'ts-jest'};");
    const native = await evaluate(path.dirname(config), config, cwd);
    assert.equal(native.project, upstream.tsconfigFilePath);
    assert.equal(native.compiler.compilerOptions.target, upstream.parsedTsConfig.options.target);
    assert.equal(tsJestOptions({}, cwd, rootDir), upstream.tsconfigFilePath);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test('compiler identity tracks real package-extends configs and package entry changes', { skip: !installed && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, () => {
  const directory = mkdtempSync(path.join(fixture, 'package-project-'));
  try {
    const { mkdirSync } = require('node:fs');
    const packageDir = path.join(directory, 'node_modules/@config/base');
    mkdirSync(packageDir, { recursive: true });
    writeFileSync(path.join(directory, 'input.ts'), 'export const value = 1;');
    const project = path.join(directory, 'tsconfig.json');
    writeFileSync(project, '{"extends":"@config/base"}');
    const packageFile = path.join(packageDir, 'package.json');
    const first = path.join(packageDir, 'first.json');
    const second = path.join(packageDir, 'second.json');
    writeFileSync(first, '{"compilerOptions":{"target":"ES2021"}}');
    writeFileSync(second, '{"compilerOptions":{"target":"ES2022"}}');
    writeFileSync(packageFile, '{"name":"@config/base","tsconfig":"first.json"}');
    const before = compilerConfiguration(project);
    assert.ok(before.configFiles.includes(packageFile), JSON.stringify(before.configFiles));
    assert.ok(before.configFiles.includes(first));
    writeFileSync(packageFile, '{"name":"@config/base","tsconfig":"second.json"}');
    const after = compilerConfiguration(project);
    assert.ok(after.configFiles.includes(second));
    assert.notEqual(after.identity, before.identity);
    assert.notEqual(after.compilerOptions.target, before.compilerOptions.target);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});
