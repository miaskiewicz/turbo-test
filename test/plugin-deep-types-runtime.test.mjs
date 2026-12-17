import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const source = path.join(ROOT, 'tests/plugin-deep-ws/types-only');
function execute(command, args, dir, env) {
  return spawnSync(command, args, { cwd: dir, env, encoding: 'utf8' });
}
function report(run) {
  const line = run.stdout.split('\n').find(value => value.startsWith('{') && value.includes('numTotalTests'));
  assert.ok(line, `${run.stdout}\n${run.stderr}`);
  return JSON.parse(line);
}
function runtime(dir, env, filename = 'runtime.test.ts') {
  if (process.env.TURBO_PLUGIN_TEST_BIN) return execute(process.env.TURBO_PLUGIN_TEST_BIN, ['run', filename, '--reporter', 'json'], dir, env);
  return execute(process.execPath, [path.join(ROOT, 'cli.js'), 'run', filename, '--reporter', 'json'], dir, env);
}

test('deep mock ambient types and actual runtime agree without installed mock package', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'turbo-deep-types-runtime-'));
  try {
    const modules = path.join(dir, 'node_modules');
    fs.mkdirSync(path.join(modules, '@miaskiewicz'), { recursive: true });
    fs.symlinkSync(ROOT, path.join(modules, '@miaskiewicz/turbo-test'), 'junction');
    fs.writeFileSync(path.join(dir, 'package.json'), '{"type":"module"}');
    fs.writeFileSync(path.join(dir, 'vitest.config.js'), 'export default {test:{environment:"node"}};');
    for (const name of ['check.ts', 'runtime.test.ts']) fs.copyFileSync(path.join(source, name), path.join(dir, name));
    const config = JSON.parse(fs.readFileSync(path.join(source, 'tsconfig.json'), 'utf8'));
    config.compilerOptions.types = ['@miaskiewicz/turbo-test/types/vitest-mock-extended.d.ts'];
    assert.equal(config.compilerOptions.paths, undefined);
    assert.equal(config.compilerOptions.skipLibCheck, false);
    fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify(config));
    const localRequire = createRequire(path.join(dir, 'package.json'));
    assert.throws(() => localRequire.resolve('vitest-mock-extended'), { code: 'MODULE_NOT_FOUND' });
    const typed = execute(process.execPath, [require.resolve('typescript/bin/tsc'), '-p', 'tsconfig.json'], dir, process.env);
    assert.equal(typed.status, 0, `${typed.stdout}\n${typed.stderr}`);
    const cache = path.join(dir, 'cache');
    const env = { ...process.env, TURBO_MOCK_EXTENDED: '1', TURBO_CACHE_DIR: cache, TURBO_TEST_COMPAT: 'vitest', TMPDIR: dir,
      TURBO_CHAI: require.resolve('chai'), TURBO_ESBUILD: require.resolve('esbuild/bin/esbuild') };
    const enabled = runtime(dir, env);
    assert.equal(enabled.status, 0, `${enabled.stdout}\n${enabled.stderr}`);
    assert.equal(report(enabled).numPassedTests, 1);
    assert.ok(fs.readdirSync(cache, { recursive: true }).some(name => String(name).endsWith('deep.mjs')), 'real fallback module generated');
    const disabled = runtime(dir, { ...env, TURBO_MOCK_EXTENDED: '0' });
    assert.notEqual(disabled.status, 0);
    assert.equal(report(disabled).numPassedTests, 0);
    const installed = path.join(modules, 'vitest-mock-extended');
    fs.mkdirSync(installed);
    fs.writeFileSync(path.join(installed, 'package.json'), '{"type":"module","exports":"./index.js"}');
    fs.writeFileSync(path.join(installed, 'index.js'), 'export const sentinel="installed-first";');
    fs.writeFileSync(path.join(dir, 'sentinel.test.ts'), 'import {sentinel} from "vitest-mock-extended";test("installed wins",()=>{if(sentinel!=="installed-first")throw new Error("fallback won");});');
    const preferred = runtime(dir, env, 'sentinel.test.ts');
    assert.equal(preferred.status, 0, `${preferred.stdout}\n${preferred.stderr}`);
    assert.equal(report(preferred).numPassedTests, 1);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
