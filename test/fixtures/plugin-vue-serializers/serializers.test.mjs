import { test, expect } from 'vitest';
import html from 'jest-serializer-html';
import vue from 'vue3-snapshot-serializer';
import React from 'react';
test('html real serializer', () => {
  expect.addSnapshotSerializer(html);
  expect('<div title="a&amp;b"><span>inner &lt; text</span></div>').toMatchSnapshot();
});
test('vue real serializer', () => {
  expect.addSnapshotSerializer(vue);
  expect('<section data-v-abc123 data-testid="x"><p class="b a">nested &amp; text</p></section>').toMatchSnapshot();
});
test('react real serializer', async () => {
  const { default: react } = await import('vitest-react-serializer');
  expect.addSnapshotSerializer(react);
  expect(React.createElement('section', {title:'a&b'}, React.createElement('p',null,'nested < text'))).toMatchSnapshot();
});
test('real serializers reject unrelated input', async () => {
  const { default: react } = await import('vitest-react-serializer');
  expect(html.test({ markup: '<p>text</p>' })).toBe(false);
  expect(vue.test(123)).toBe(false);
  expect(react.test('<p>text</p>')).toBe(false);
});
test('real React serializer preserves unsupported async rendering errors', async () => {
  const { default: react } = await import('vitest-react-serializer');
  expect(() => react.serialize(React.createElement(async () => null), { indent: '  ' })).toThrow(/Async components/);
});
test('last manual serializer wins and bad serializer output fails', () => {
  expect.addSnapshotSerializer({ test: value => value === 'ordered', serialize: () => 'first' });
  expect.addSnapshotSerializer({ test: value => value === 'ordered', serialize: () => 'last' });
  expect('ordered').toMatchInlineSnapshot('last');
  expect.addSnapshotSerializer({ test: value => value === 'invalid-print', serialize: () => 1 });
  expect(() => expect('invalid-print').toMatchSnapshot()).toThrow(/Plugin must return type/);
});
