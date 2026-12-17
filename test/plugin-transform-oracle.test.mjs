import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync, spawn } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { validateElement, validateAlias, inspectServer, saveResults } from '../scripts/compat/transform-oracle.mjs';

const element = () => ({ type: 'main', props: { 'data-kind': 'oracle', children: { type: 'span', props: { children: 'hello' } } } });
const root = path.resolve(import.meta.dirname, '..');
const fixture = path.join(root, 'tests/data/plugin-transforms-oracle');
const script = path.join(root, 'scripts/compat/transform-oracle.mjs');

test('oracle checks actual element fields and aliases instead of unconditional success', () => {
  assert.deepEqual(validateElement(element()), { type: 'main', props: { 'data-kind': 'oracle', child: 'span', text: 'hello' } });
  for (const change of [value => { value.type = 'wrong'; }, value => { value.props['data-kind'] = 'wrong'; }, value => { value.props.children.type = 'wrong'; }, value => { value.props.children.props.children = 'wrong'; }]) {
    const value = element();
    change(value);
    assert.throws(() => validateElement(value), /React content mismatch/);
  }
  assert.equal(validateAlias({ id: '/project/src/value.ts' }), '/project/src/value.ts');
  for (const value of [null, {}, { id: 1 }, { id: '/project/wrong.ts' }]) assert.throws(() => validateAlias(value), /tsconfig path did not resolve/);
});

test('oracle closes Vite server on success, bad content, missing alias and transform errors', async () => {
  for (const mode of ['success', 'content', 'alias', 'transform']) {
    let closed = 0;
    const server = {
      async ssrLoadModule(filename) {
        assert.equal(filename, '/react-source.tsx');
        if (mode === 'transform') throw new Error('real transform failure');
        const value = element();
        if (mode === 'content') value.type = 'wrong';
        return { element: value };
      },
      pluginContainer: { async resolveId(specifier, importer) {
        assert.equal(specifier, '@lib/value');
        assert.equal(importer, '/project/react-source.tsx');
        return mode === 'alias' ? null : { id: '/project/src/value.ts' };
      } },
      async close() { closed++; },
    };
    if (mode === 'success') assert.equal((await inspectServer(server, '/project')).alias, '/project/src/value.ts');
    else await assert.rejects(inspectServer(server, '/project'), /mismatch|did not resolve|real transform failure/);
    assert.equal(closed, 1);
  }
});

test('oracle output has stable JSON, optional file and visible write failures', () => {
  const directory = fs.mkdtempSync(path.join(tmpdir(), 'tt-oracle-output-'));
  try {
    const values = [{ name: 'oracle', ...validateElement(element()), alias: '/project/src/value.ts' }];
    assert.deepEqual(JSON.parse(saveResults(values)), { results: values });
    const output = path.join(directory, 'result.json');
    const text = saveResults(values, output);
    assert.equal(fs.readFileSync(output, 'utf8'), text);
    assert.throws(() => saveResults(values, path.join(directory, 'missing/result.json')), /ENOENT/);
  } finally { fs.rmSync(directory, { recursive: true, force: true }); }
});

test('oracle module imports in eval without starting CLI work', () => {
  const result = spawnSync(process.execPath, ['-e', `import(${JSON.stringify(pathToFileURL(script).href)})`], { encoding: 'utf8', cwd: root });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '');
});

test('real pinned Vite React/SWC oracle CLI checks default and explicit roots', { skip: !fs.existsSync(path.join(fixture, 'node_modules/vite')) && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, () => {
  const directory = fs.mkdtempSync(path.join(tmpdir(), 'tt-oracle-cli-'));
  try {
    const output = path.join(directory, 'result.json');
    for (const args of [[], [fixture, output]]) {
      const result = spawnSync(process.execPath, [script, ...args], { encoding: 'utf8', cwd: root });
      assert.equal(result.status, 0, result.stderr);
      const report = JSON.parse(result.stdout);
      assert.deepEqual(report.results.map(value => value.name), ['react-automatic', 'react-classic', 'react-swc']);
      assert.ok(report.results.every(value => value.type === 'main' && value.props.text === 'hello' && value.alias.endsWith('/src/value.ts')));
    }
    assert.equal(JSON.parse(fs.readFileSync(output, 'utf8')).results.length, 3);
  } finally { fs.rmSync(directory, { recursive: true, force: true }); }
});

test('oracle CLI package load failures have nonzero exit and no success output', () => {
  const directory = fs.mkdtempSync(path.join(tmpdir(), 'tt-oracle-missing-'));
  try {
    const result = spawnSync(process.execPath, [script, directory], { encoding: 'utf8', cwd: root });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Cannot find module/);
    assert.equal(result.stdout, '');
  } finally { fs.rmSync(directory, { recursive: true, force: true }); }
});

test('oracle JSON stays parseable during concurrent project config activity', { skip: !fs.existsSync(path.join(fixture, 'node_modules/vite')) && 'npm ci --prefix tests/data/plugin-transforms-oracle' }, async () => {
  const directory = fs.mkdtempSync(path.join(tmpdir(), 'tt-oracle-watcher-'));
  let timer;
  try {
    fs.mkdirSync(path.join(directory, 'node_modules/@vitejs'), { recursive: true });
    for (const name of ['vite', 'vite-tsconfig-paths', 'react', 'react-dom', 'typescript', '@vitejs/plugin-react', '@vitejs/plugin-react-swc']) {
      fs.symlinkSync(path.join(fixture, 'node_modules', name), path.join(directory, 'node_modules', name));
    }
    for (const name of ['package.json', 'tsconfig.json', 'tsconfig.base.json']) fs.copyFileSync(path.join(fixture, name), path.join(directory, name));
    fs.mkdirSync(path.join(directory, 'src'));
    fs.copyFileSync(path.join(fixture, 'src/value.ts'), path.join(directory, 'src/value.ts'));
    fs.writeFileSync(path.join(directory, 'react-source.tsx'), fs.readFileSync(path.join(fixture, 'react-source.tsx'), 'utf8') + '\nawait new Promise(resolve=>setTimeout(resolve,150));\n');
    const child = spawn(process.execPath, [script, directory], { cwd: root });
    let stdout = '', stderr = '', edits = 0;
    child.stdout.on('data', value => { stdout += value; });
    child.stderr.on('data', value => { stderr += value; });
    timer = setInterval(() => fs.writeFileSync(path.join(directory, 'tsconfig.json'), JSON.stringify({ extends: './tsconfig.base.json', compilerOptions: { isolatedModules: true, target: edits++ % 2 ? 'ES2021' : 'ES2022' } })), 40);
    const exit = await new Promise((resolve, reject) => { child.once('close', resolve); child.once('error', reject); });
    assert.equal(exit, 0, stderr);
    const report = JSON.parse(stdout);
    assert.equal(report.results.length, 3);
    assert.ok(report.results.every(value => value.props.text === 'hello' && value.alias.endsWith('/src/value.ts')));
    assert.ok(edits > 0);
  } finally { clearInterval(timer); fs.rmSync(directory, { recursive: true, force: true }); }
});
