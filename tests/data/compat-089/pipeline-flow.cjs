const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const assert = require('node:assert/strict');
const { PassThrough, Writable } = require('node:stream');
const { pipeline } = require('node:stream/promises');
const testCase = globalThis.test || require('node:test');
testCase('pipeline wires flowing source before returning', async () => {
  const source = new PassThrough();
  source.on('data', () => {});
  source.resume();
  await new Promise((resolve) => setImmediate(resolve));
  const chunks = [];
  const destination = new Writable({ write(chunk, encoding, callback) { setImmediate(() => { chunks.push(Buffer.from(chunk)); callback(); }); } });
  const done = pipeline(source, destination);
  source.write('abc');
  source.end('def');
  await done;
  assert.equal(Buffer.concat(chunks).toString(), 'abcdef');
});
testCase('pipeline wires flowing source before async file opens', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tt-pipe-flow-'));
  try {
    const source = new PassThrough();
    source.on('data', () => {});
    source.resume();
    await new Promise((resolve) => setImmediate(resolve));
    const file = path.join(dir, 'archive');
    const done = pipeline(source, fs.createWriteStream(file));
    source.write('abc');
    source.end('archive-bytes');
    await done;
    assert.equal(fs.readFileSync(file, 'utf8'), 'abcarchive-bytes');
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});
