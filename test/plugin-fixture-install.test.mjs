import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { fixturePaths, installFixtures, runCli } from '../scripts/install-plugin-fixtures.mjs';
const script = fileURLToPath(new URL('../scripts/install-plugin-fixtures.mjs', import.meta.url));
test('required and complete fixture lists are fixed and reject unknown options', () => {
  assert.equal(fixturePaths([]).length, 3);
  assert.equal(fixturePaths(['--all']).length, 8);
  assert.equal(new Set(fixturePaths(['--all'])).size, 8);
  assert.throws(() => fixturePaths(['--skip']), /Use npm run/);
});
test('installer uses the current Node and selected npm with pinned ci arguments', () => {
  const calls = [];
  installFixtures('/npm-cli.cjs', [], (...args) => { calls.push(args); return { status: 0 }; });
  assert.equal(calls.length, 3);
  assert.equal(calls[0][0], process.execPath);
  assert.deepEqual(calls[0][1], ['/npm-cli.cjs', 'ci', '--prefix', 'tests/data/svgr_503', '--no-audit', '--no-fund']);
  assert.deepEqual(calls[0][2], { stdio: 'inherit' });
  assert.throws(() => installFixtures('', []), /through npm run/);
});
test('installer stops on spawn errors and nonzero or signaled exits', () => {
  const failure = new Error('spawn failed');
  assert.throws(() => installFixtures('/npm', [], () => ({ error: failure })), error => error === failure);
  assert.throws(() => installFixtures('/npm', [], () => ({ status: 7 })), error => error.exitCode === 7);
  assert.throws(() => installFixtures('/npm', [], () => ({ status: null })), error => error.exitCode === 1);
});
test('CLI returns a failing exit for missing npm and preserves real child failure codes', () => {
  const dir = mkdtempSync(join(tmpdir(), 'turbo-fixture-installer-'));
  try {
    const env = { ...process.env };
    delete env.npm_execpath;
    const missing = spawnSync(process.execPath, [script], { env, encoding: 'utf8' });
    assert.equal(missing.status, 1);
    assert.match(missing.stderr, /through npm run/);
    const npm = join(dir, 'npm.cjs');
    writeFileSync(npm, 'process.exitCode = 7;');
    const failed = spawnSync(process.execPath, [script], { env: { ...env, npm_execpath: npm }, encoding: 'utf8' });
    assert.equal(failed.status, 7);
    assert.match(failed.stderr, /Pinned fixture install failed/);
    writeFileSync(npm, 'process.exitCode = 0;');
    const passed = spawnSync(process.execPath, [script], { env: { ...env, npm_execpath: npm }, encoding: 'utf8' });
    assert.equal(passed.status, 0, passed.stderr);
  } finally { rmSync(dir, { recursive: true }); }
});
