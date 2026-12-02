const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const source = fs.readFileSync(path.join(__dirname, '../src/node_jest_global_config.js'), 'utf8');
const build = vm.runInThisContext(`(${source})`);

test('global callback metadata exposes pattern methods and run flags', () => {
  const [global, project] = build('/repo/test', { patterns: ['countries', 'ledger'], maxWorkers: 4, onlyChanged: true }, path.posix);
  assert.equal(global.rootDir, project.rootDir);
  assert.notEqual(global, project);
  assert.equal(global.maxWorkers, 4);
  assert.equal(global.onlyChanged, true);
  assert.equal(global.findRelatedTests, false);
  assert.deepEqual(global.testPathPatterns.toJSON(), { patterns: ['countries', 'ledger'], type: 'TestPathPatterns' });
  assert.equal(global.testPathPatterns.toPretty(), 'countries|ledger');
  const executor = global.testPathPatterns.toExecutor({ rootDir: project.rootDir });
  assert.equal(executor.isSet(), true);
  assert.equal(executor.isValid(), true);
  assert.equal(executor.toPretty(), 'countries|ledger');
  assert.equal(executor.isMatch('/repo/test/countries.e2e.spec.ts'), true);
  assert.equal(executor.isMatch('/repo/test/other.e2e.spec.ts'), false);
});

test('empty and invalid patterns preserve Jest behavior', () => {
  const [empty] = build('/repo', {}, path.posix);
  assert.equal(empty.testPathPatterns.isSet(), false);
  assert.equal(empty.testPathPatterns.toExecutor({}).isMatch('/anywhere/test.js'), true);
  const [invalid] = build('/repo', { patterns: ['['], findRelatedTests: true }, path.posix);
  assert.equal(invalid.findRelatedTests, true);
  assert.equal(invalid.testPathPatterns.isValid(), false);
  assert.throws(() => invalid.testPathPatterns.toExecutor({}).isMatch('/repo/a'), SyntaxError);
});

test('relative, absolute and Windows regex path patterns', () => {
  for (const [platform, root, patterns, file, expected] of [
    [path.posix, '/repo/test', ['./countries\\.e2e\\.spec\\.ts$'], '/repo/test/countries.e2e.spec.ts', true],
    [path.posix, '/repo/test', ['./countries'], '/repo/test/nested/countries.test.ts', false],
    [path.posix, '/repo/test', ['/repo/test/countries'], '/repo/test/countries.test.ts', true],
    [path.posix, '/repo/test', ['COUNTRIES'], '/repo/test/countries.test.ts', true],
    [path.win32, 'C:\\repo\\test', ['.\\countries\\.test\\.ts$'], 'C:\\repo\\test\\countries.test.ts', true],
    [path.win32, 'C:\\repo\\test', ['.\\countries'], 'C:\\repo\\test\\nested\\countries.test.ts', false],
    [path.win32, 'C:\\repo\\test', ['C:\\repo\\test\\countries'], 'C:\\repo\\test\\countries.test.ts', true],
  ]) {
    const [global] = build(root, { patterns }, platform);
    assert.equal(global.testPathPatterns.toExecutor({ rootDir: root }).isMatch(file), expected, JSON.stringify({ root, patterns, file }));
  }
});
