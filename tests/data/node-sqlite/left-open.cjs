// Leaves a write transaction open on a file shared with the other test file of the project.
const { it, expect } = require('vitest');
const path = require('node:path');
const { DatabaseSync } = require('node:sqlite');

it('writes without waiting for a database an earlier file left open', () => {
  const db = new DatabaseSync(path.join(__dirname, 'shared.db'));
  db.exec('CREATE TABLE IF NOT EXISTS shared(a)');
  db.exec('BEGIN IMMEDIATE');
  db.prepare('INSERT INTO shared VALUES (?)').run(1);
  expect(db.isTransaction).toBe(true);
});
