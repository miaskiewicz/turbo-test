const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const assert = require('node:assert/strict');
const { Readable } = require('node:stream');
const { pipeline, finished } = require('node:stream/promises');
const testCase = globalThis.test || require('node:test');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'tt-fd-stream-'));
const file = (name) => path.join(root, name);

testCase('FD streams pipeline bytes and close before rename', async () => {
  const data = Buffer.alloc(200003, 73);
  const out = fs.createWriteStream(file('large'));
  await pipeline(Readable.from([data]), out);
  assert.equal(out.bytesWritten, data.length);
  assert.equal(out.fd, null);
  fs.renameSync(file('large'), file('renamed'));
  const input = fs.createReadStream(file('renamed'), { highWaterMark: 3071 });
  const chunks = [];
  for await (const chunk of input) chunks.push(chunk);
  assert.deepEqual(Buffer.concat(chunks), data);
  assert.equal(input.bytesRead, data.length);
});
testCase('FD streams append and inclusive read range', async () => {
  fs.writeFileSync(file('range'), 'abcdef');
  await pipeline(Readable.from(['gh']), fs.createWriteStream(file('range'), { flags: 'a' }));
  const chunks = [];
  for await (const chunk of fs.createReadStream(file('range'), { start: 2, end: 5 })) chunks.push(chunk);
  assert.equal(Buffer.concat(chunks).toString(), 'cdef');
});
testCase('FD streams preserve supplied descriptors until explicit destroy', async () => {
  const fd = fs.openSync(file('owned'), 'w');
  const out = fs.createWriteStream(null, { fd, autoClose: false });
  let opened = false;
  out.on('open', () => { opened = true; });
  out.end('x');
  await finished(out);
  assert.equal(opened, false);
  assert.equal(fs.fstatSync(fd).size, 1);
  const closed = new Promise((resolve) => out.once('close', resolve));
  out.destroy();
  await closed;
  assert.throws(() => fs.fstatSync(fd), { code: 'EBADF' });
});
testCase('FD streams report open failure and destroy closes pending open', async () => {
  await assert.rejects(pipeline(Readable.from(['x']), fs.createWriteStream(file('absent/child'))), { code: 'ENOENT' });
  const out = fs.createWriteStream(file('destroyed'));
  const closed = new Promise((resolve) => out.once('close', resolve));
  out.destroy();
  await closed;
  assert.equal(out.fd, null);
  assert.equal(out.bytesWritten, 0);
});
testCase('FD write stream close flushes queued bytes', async () => {
  const out = fs.createWriteStream(file('close-flush'), { autoClose: false });
  out.write('saved');
  await new Promise((resolve) => out.close(resolve));
  assert.equal(fs.readFileSync(file('close-flush'), 'utf8'), 'saved');
  assert.equal(out.fd, null);
});
testCase('FD streams accept an explicit infinite end and reject invalid ranges', async () => {
  fs.writeFileSync(file('infinite'), 'abcdef');
  const chunks = [];
  for await (const chunk of fs.createReadStream(file('infinite'), { start: 2, end: Infinity })) chunks.push(chunk);
  assert.equal(Buffer.concat(chunks).toString(), 'cdef');
  for (const end of [-1, NaN, -Infinity, 1.5]) {
    assert.throws(() => fs.createReadStream(file('infinite'), { end }), { code: 'ERR_OUT_OF_RANGE' });
  }
});
const afterSuite = globalThis.afterAll || require('node:test').after;
afterSuite(() => fs.rmSync(root, { recursive: true, force: true }));
