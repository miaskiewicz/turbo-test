'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { captureDOM } = require('../raster.js');

test('disabled capture fails without inspecting the document or options', () => {
  const poison = new Proxy({}, { get() { throw new Error('inspected'); } });
  assert.throws(() => captureDOM(poison, poison), /dom-raster.*TURBO_DOM_RASTER=1/);
});

test('freeze happens now, painting later, with copied option primitives', async () => {
  const calls = [];
  const doc = { html: 'before' };
  globalThis.__ttRasterFreeze = (value) => { calls.push('freeze'); return value.html; };
  globalThis.__ttRasterPaint = (html, css, width, height) => {
    calls.push('paint');
    assert.deepEqual([html, css, width, height], ['before', 'div{background:red}', 20, 10]);
    return new Uint8Array([137, 80, 78, 71]);
  };
  try {
    const options = { css: 'div{background:red}', viewport: { width: 20, height: 10 } };
    const pending = captureDOM(doc, options);
    assert.deepEqual(calls, ['freeze']);
    doc.html = 'after';
    options.css = 'changed';
    options.viewport.width = 999;
    assert.deepEqual(Array.from(await pending), [137, 80, 78, 71]);
    assert.deepEqual(calls, ['freeze', 'paint']);
  } finally {
    delete globalThis.__ttRasterFreeze;
    delete globalThis.__ttRasterPaint;
  }
});

test('explicit CSS and bounded integral viewport are required', () => {
  globalThis.__ttRasterFreeze = () => { throw new Error('unexpected freeze'); };
  globalThis.__ttRasterPaint = () => {};
  try {
    for (const options of [{}, { css: '' }, { css: '', viewport: { width: NaN, height: 10 } },
      { css: '', viewport: { width: 1.1, height: 10 } }, { css: '', viewport: { width: 4096, height: 4096 } }]) {
      assert.throws(() => captureDOM({}, options), /CSS|viewport|pixel/);
    }
  } finally {
    delete globalThis.__ttRasterFreeze;
    delete globalThis.__ttRasterPaint;
  }
});

test('unsupported options and CSS refuse synchronously without freezing', () => {
  globalThis.__ttRasterFreeze = () => { throw new Error('unexpected freeze'); };
  globalThis.__ttRasterPaint = () => {};
  try {
    const base = { css: '', viewport: { width: 20, height: 10 } };
    for (const options of [{ ...base, assets: {} }, { ...base, scale: 2 }, { ...base, viewport: {width:20,height:10,scale:2} },
      { ...base, css: '@import "missing.css";' }, { ...base, css: 'div{background:url(x)}' }, { ...base, css: 'div:popover-open{color:red}' }]) {
      assert.throws(() => captureDOM({}, options), /unsupported/);
    }
  } finally {
    delete globalThis.__ttRasterFreeze;
    delete globalThis.__ttRasterPaint;
  }
});

test('each option primitive is read once before synchronous freeze', async () => {
  let cssReads = 0;
  let widthReads = 0;
  globalThis.__ttRasterFreeze = () => 'frozen';
  globalThis.__ttRasterPaint = (html, css, width) => { assert.equal(css, ''); assert.equal(width, 20); return new Uint8Array(); };
  try {
    await captureDOM({}, { get css() { cssReads++; return ''; }, viewport: {
      get width() { widthReads++; return 20; }, height: 10,
    } });
    assert.equal(cssReads, 1);
    assert.equal(widthReads, 1);
  } finally {
    delete globalThis.__ttRasterFreeze;
    delete globalThis.__ttRasterPaint;
  }
});

test('package subpath resolves the public helper without reading native callbacks', () => {
  const { spawnSync } = require('node:child_process');
  const result = spawnSync(process.execPath, ['-e', `
    Object.defineProperty(globalThis, '__ttRasterFreeze', {get(){throw new Error('initialized')}});
    Object.defineProperty(globalThis, '__ttRasterPaint', {get(){throw new Error('initialized')}});
    const helper = require('@miaskiewicz/turbo-test/raster');
    if (typeof helper.captureDOM !== 'function') throw new Error('missing export');
  `], {cwd: require('node:path').join(__dirname, '..'), encoding:'utf8'});
  assert.equal(result.status, 0, result.stderr);
});
