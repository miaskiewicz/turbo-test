// @vitest-environment jsdom
import {captureDOM} from '@miaskiewicz/turbo-test/raster';
import {test, expect} from 'vitest';
test('refuses parser-repaired live nesting', () => {
 for (const tag of ['p', 'table']) {
  document.body.innerHTML = '';
  const parent = document.createElement(tag), child = document.createElement('div');
  document.body.appendChild(parent); parent.appendChild(child);
  expect(child.parentNode).toBe(parent);
  expect(() => captureDOM(document, {css:'div{background:red}', viewport:{width:20,height:20}})).toThrow(/roundtrip/);
 }
});
