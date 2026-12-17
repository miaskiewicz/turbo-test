import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFile, writeFile, mkdtemp, rm } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import path from 'node:path';
import os from 'node:os';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import svgr from 'vite-plugin-svgr';
const require = createRequire(import.meta.url);
const { compile, optionsFor } = require('../../../scripts/svgr-transform.cjs');
const filename = fileURLToPath(new URL('./icon.svg', import.meta.url));
const source = await readFile(filename, 'utf8');
const react = require.resolve('react');
async function component(code, named = 'default') {
  const ast = require('@babel/core').parseSync(code, { configFile: false, babelrc: false });
  let concrete = code;
  for (const node of ast.program.body.slice().reverse()) {
    if (node.type !== 'ImportDeclaration') continue;
    if (node.source.value !== 'react' && node.source.value !== react) continue;
    concrete = concrete.slice(0, node.source.start) + JSON.stringify(pathToFileURL(react).href) + concrete.slice(node.source.end);
  }
  return (await import(`data:text/javascript;base64,${Buffer.from(concrete).toString('base64')}`))[named];
}
async function compare(options, props = {}, named = 'default') {
  const plugin = svgr({ svgrOptions: { runtimeConfig: false, ...options } });
  const oracle = await plugin.load.call({}, `${filename}?react`);
  const code = await compile({ filename, source, options: JSON.stringify(options) });
  const actual = await component(code, named);
  const expected = await component(oracle.code, named);
  assert.equal(renderToStaticMarkup(React.createElement(actual, props)), renderToStaticMarkup(React.createElement(expected, props)));
  return actual;
}
test('real SVG children, attributes, props and escaping match upstream', async () => {
  const Comp = await compare({}, { id: 'real', className: 'a', 'aria-label': 'A & B' });
  const html = renderToStaticMarkup(React.createElement(Comp));
  assert.match(html, /stroke-width="2"/);
  assert.match(html, /<path fill="#123456"/);
  assert.match(html, /<circle/);
});
test('supported options match upstream rendering', async () => {
  await compare({ dimensions: false, svgProps: { role: 'img' }, replaceAttrValues: { '#123456': 'currentColor' } });
  await compare({ icon: true, expandProps: 'start' }, { width: '99', title: 'pass through' });
  await compare({ titleProp: true, descProp: true }, { title: '<title>', desc: 'A & B' });
});
test('forwarded ref and named export match upstream', async () => {
  const Comp = await compare({ ref: true, exportType: 'named', namedExport: 'Icon' }, {}, 'Icon');
  const ref = {};
  assert.equal(Comp.render({}, ref).props.ref, ref);
});
test('memo output matches upstream', async () => { await compare({ memo: true }); });
test('upstream plugin ignores URL/plain imports', async () => {
  const plugin = svgr();
  assert.equal(await plugin.load.call({}, filename), undefined);
  assert.equal(await plugin.load.call({}, `${filename}?url`), undefined);
});
test('invalid SVG rejects instead of returning a stub', async () => {
  await assert.rejects(compile({ filename, source: '<svg><g></svg>' }));
});
test('unsupported/invalid options fail explicitly', () => {
  assert.throws(() => optionsFor('{'), /JSON/);
  assert.throws(() => optionsFor('[]'), /JSON object/);
  assert.throws(() => optionsFor('{"plugins":[]}'), /Unsupported.*plugins/);
});
test('compile isolates options and changed sources', async () => {
  const a = await compile({ filename, source });
  const b = await compile({ filename, source: source.replace('#123456', '#abcdef'), options: '{"ref":true}' });
  const c = await compile({ filename, source });
  assert.equal(a, c);
  assert.notEqual(a, b);
  assert.match(b, /#abcdef/);
});
test('missing dependencies name failure, real package remains installed', async () => {
  const dir = await mkdtemp(path.join(os.tmpdir(), 'svgr-missing-'));
  try {
    await writeFile(path.join(dir, 'package.json'), '{}');
    await assert.rejects(compile({ filename: path.join(dir, 'icon.svg'), source }), /@svgr\/core/);
  } finally { await rm(dir, { recursive: true, force: true }); }
  assert.equal(JSON.parse(await readFile(path.resolve(path.dirname(require.resolve('vite-plugin-svgr')), '../package.json'), 'utf8')).version, '5.2.0');
});

test('invalid option values are rejected even when upstream coerces them', async () => {
  const invalid = [
    { expandProps: 'garbage' }, { ref: 'yes' }, { exportType: 'wrong' },
    { svgProps: [] }, { svgProps: { role: 1 } }, { replaceAttrValues: null },
    { namedExport: 'not-valid' }, { icon: {} }, { memo: 1 },
  ];
  for (const options of invalid) {
    assert.throws(() => optionsFor(JSON.stringify(options)), /Invalid TURBO_SVGR_OPTIONS value/);
    await assert.rejects(compile({ filename, source, options: JSON.stringify(options) }), /Invalid TURBO_SVGR_OPTIONS value/);
  }
  const upstreamRef = await svgr({ svgrOptions: { runtimeConfig: false, ref: 'yes' } }).load.call({}, `${filename}?react`);
  assert.match(upstreamRef.code, /forwardRef/);
  const upstreamExport = await svgr({ svgrOptions: { runtimeConfig: false, exportType: 'wrong' } }).load.call({}, `${filename}?react`);
  assert.match(upstreamExport.code, /default/);
  const upstreamExpand = await svgr({ svgrOptions: { runtimeConfig: false, expandProps: 'garbage' } }).load.call({}, `${filename}?react`);
  assert.match(upstreamExpand.code, /\.\.\.props/);
});
test('host-resolved React path wins over Node package resolution', async () => {
  const code = await compile({ filename, source, react: '/virtual/project/react-alias.js' });
  assert.match(code, /from "\/virtual\/project\/react-alias.js"/);
  assert.doesNotMatch(code, /node_modules\/react/);
});
test('React import binding never rewrites SVG text or attributes', async () => {
  const samples = [
    "<svg><text>from 'react'</text></svg>",
    "<svg><path data-note=\"from 'react'\" /></svg>",
    "<svg><text>import X from 'react'</text><path data-note=\"import X from 'react'\" /></svg>",
  ];
  for (const content of samples) {
    const code = await compile({ filename, source: content });
    const Comp = await component(code);
    const html = renderToStaticMarkup(React.createElement(Comp));
    assert.match(html, /from (?:&#x27;|')react(?:&#x27;|')/);
    assert.doesNotMatch(html, /node_modules|Users|file:\/\//);
  }
});
