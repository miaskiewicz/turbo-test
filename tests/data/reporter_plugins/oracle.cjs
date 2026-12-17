'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { spawnSync } = require('node:child_process');
const crypto = require('node:crypto');
const root = __dirname;
const output = process.argv[2] || fs.mkdtempSync(path.join(os.tmpdir(), 'tt-reporter-oracle-'));
fs.mkdirSync(output, { recursive: true });
const runs = [];
function run(label, reporter, files, extraEnv = {}) {
  const report = path.join(output, label + '.json');
  const config = { rootDir: root, testRegex: '\\.spec\\.cjs$', reporters: [reporter], testEnvironment: 'node' };
  const args = [path.join(root, 'node_modules/jest/bin/jest.js'), '--runInBand', '--config', JSON.stringify(config), '--json', '--outputFile', report, '--runTestsByPath', ...files.map(f => path.join(root, f))];
  const env = { ...process.env, NO_COLOR: '1', NODE_ENV: 'test', ...extraEnv };
  for (const key of Object.keys(env)) {
    if (/^(JEST_JUNIT_|JEST_HTML_REPORTERS_|JEST_SILENT_REPORTER_)/.test(key) && !(key in extraEnv)) delete env[key];
  }
  const result = spawnSync(process.execPath, args, { cwd: root, env, encoding: 'utf8' });
  assert.equal(result.error, undefined);
  const data = JSON.parse(fs.readFileSync(report, 'utf8'));
  fs.writeFileSync(path.join(output, label + '.stdout'), result.stdout);
  fs.writeFileSync(path.join(output, label + '.stderr'), result.stderr);
  runs.push({ label, status: result.status, numPassedTests: data.numPassedTests, numFailedTests: data.numFailedTests, numPendingTests: data.numPendingTests, numTodoTests: data.numTodoTests, failedSuites: data.numFailedTestSuites, args, extraEnv });
  return result;
}
const junit = path.join(output, 'custom/junit.xml');
assert.equal(run('junit-mixed', 'jest-junit', ['mixed.spec.cjs'], {
  JEST_JUNIT_OUTPUT_FILE: junit, JEST_SUITE_NAME: 'suite <&>', JEST_JUNIT_TITLE: '{filename}:{classname}:{title}',
  JEST_JUNIT_CLASSNAME: '{suitename}/{title}', JEST_JUNIT_ANCESTOR_SEPARATOR: '/', JEST_JUNIT_ADD_FILE_ATTRIBUTE: 'true',
}).status, 1);
const xml = fs.readFileSync(junit, 'utf8');
assert.match(xml, /tests="3"/);
assert.match(xml, /failures="1"/);
assert.match(xml, /skipped="1"/); // jest-junit deliberately does not tag todo as skipped.
assert.match(xml, /name="mixed.spec.cjs:group &lt;&amp;&gt;:pass &quot;one&quot;"/);
assert.match(xml, /file="mixed.spec.cjs"/);
assert.equal((xml.match(/<skipped/g) || []).length, 1);
const errors = path.join(output, 'errors.xml');
assert.equal(run('junit-load', 'jest-junit', ['broken.spec.cjs'], { JEST_JUNIT_OUTPUT_FILE: errors, JEST_JUNIT_REPORT_TEST_SUITE_ERRORS: 'true' }).status, 1);
assert.match(fs.readFileSync(errors, 'utf8'), /errors="1"/);
assert.equal(run('silent-pass', 'jest-silent-reporter', ['pass.spec.cjs']).status, 0);
const silent = run('silent-mixed', 'jest-silent-reporter', ['mixed.spec.cjs']);
assert.equal(silent.status, 1);
assert.match(silent.stderr, /fail <script>/);
assert.equal(run('silent-load', 'jest-silent-reporter', ['broken.spec.cjs']).status, 1);
const htmlPath = path.join(output, 'html');
assert.equal(run('html-mixed', 'jest-html-reporters', ['mixed.spec.cjs'], {
  JEST_HTML_REPORTERS_PUBLIC_PATH: htmlPath, JEST_HTML_REPORTERS_FILE_NAME: 'custom.html', JEST_HTML_REPORTERS_PAGE_TITLE: 'custom title', JEST_HTML_REPORTERS_OPEN_REPORT: '',
}).status, 1);
assert.ok(fs.statSync(path.join(htmlPath, 'custom.html')).size > 1000);
assert.equal(run('html-load', 'jest-html-reporters', ['broken.spec.cjs'], { JEST_HTML_REPORTERS_PUBLIC_PATH: htmlPath, JEST_HTML_REPORTERS_FILE_NAME: 'load.html', JEST_HTML_REPORTERS_OPEN_REPORT: '' }).status, 1);
const versions = Object.fromEntries(['jest', 'jest-junit', 'jest-html-reporters', 'jest-silent-reporter'].map(name => [name, require(name + '/package.json').version]));
const fixtureHashes = Object.fromEntries(['mixed.spec.cjs', 'pass.spec.cjs', 'broken.spec.cjs', 'package-lock.json'].map(name => [name, crypto.createHash('sha256').update(fs.readFileSync(path.join(root, name))).digest('hex')]));
fs.writeFileSync(path.join(output, 'result.json'), JSON.stringify({ versions, fixtureHashes, runs, limits: ['Native HTML output preserves test semantics, not upstream interactive assets.', 'Explicit native opt-in accepts documented environment options only.'] }, null, 2));
console.log(JSON.stringify({ output, versions, runs: runs.length }));
