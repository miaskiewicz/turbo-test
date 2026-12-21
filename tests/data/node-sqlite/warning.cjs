// Node prints an ExperimentalWarning when node:sqlite loads.
const seen = [];
process.on('warning', (warning) => seen.push(warning));
require('node:sqlite');
require('node:sqlite');
const { it, expect } = require('vitest');

it('warns once per file with the text Node uses', () => {
  const experimental = seen.filter((warning) => warning.name === 'ExperimentalWarning');
  expect(experimental.length).toBe(1);
  expect(experimental[0].message).toBe('SQLite is an experimental feature and might change at any time');
});
