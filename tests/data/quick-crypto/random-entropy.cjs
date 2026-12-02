const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');

testCase('randomUUID does not repeat across a database-sized batch', () => {
  const seen = new Set();
  for (let i = 0; i < 16384; i++) {
    const uuid = crypto.randomUUID();
    assert.match(uuid, /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    assert.equal(seen.has(uuid), false, `UUID repeated at draw ${i}`);
    seen.add(uuid);
  }
});
