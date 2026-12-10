// Fixed Node-byte + assertion workload for the Fast API A/B control.
test('integer accessors', () => {
  const bytes = Buffer.from(new ArrayBuffer(16));
  let result = 0;
  for (let i = 0; i < 400000; i++) {
    bytes.writeUInt32LE(i, 1);
    result += bytes.readUInt32LE(1);
  }
  expect(result).toBe(79999800000);
});
test('byte compare and ASCII encoding', () => {
  const left = Buffer.from(new ArrayBuffer(4096));
  const right = Buffer.from(new ArrayBuffer(4096));
  left.fill(7); right.fill(7);
  const encoder = new TextEncoder();
  const output = new Uint8Array(new ArrayBuffer(256));
  const source = 'abcdef0123456789'.repeat(16);
  let equal = 0, written = 0;
  for (let i = 0; i < 80000; i++) {
    equal += Number(left.equals(right));
    written += encoder.encodeInto(source, output).written;
  }
  expect(equal).toBe(80000);
  expect(written).toBe(20480000);
  expect(output[255]).toBe(57);
});
test('byte assertions', () => {
  const assert = require('node:assert/strict');
  const left = Buffer.alloc(128, 9), right = Buffer.alloc(128, 9);
  for (let i = 0; i < 10000; i++) assert.deepStrictEqual(left, right);
  for (let i = 0; i < 1000; i++) expect(left).toEqual(right);
});
