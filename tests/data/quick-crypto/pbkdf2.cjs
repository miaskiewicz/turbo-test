const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const { promisify } = require('node:util');
const subtle = crypto.webcrypto.subtle;
const enc = new TextEncoder();
const expected = '120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b';
const passwordKey = (usages = ['deriveBits']) => subtle.importKey('raw', enc.encode('password'), 'PBKDF2', false, usages);
const params = (iterations = 1, hash = 'SHA-256', salt = enc.encode('salt')) => ({ name: 'PBKDF2', hash, salt, iterations });
const hex = value => Buffer.from(value).toString('hex');

testCase('Postgres SCRAM WebCrypto PBKDF2-SHA256 shape', async () => {
  const key = await passwordKey();
  assert.equal(hex(await subtle.deriveBits(params(), key, 256)), expected);
});
testCase('PBKDF2 WebCrypto SHA1 and SHA256 multi-block known answers', async () => {
  const key = await passwordKey();
  assert.equal(hex(await subtle.deriveBits(params(1, 'SHA-1'), key, 160)), '0c60c80f961f0e71f3a9b524af6012062fe037a6');
  assert.equal(hex(await subtle.deriveBits(params(4096, { name: 'sha-256' }), key, 320)), 'c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134af7ad98c1b458ce3f');
  const empty = await subtle.importKey('raw', new Uint8Array(), 'PBKDF2', false, ['deriveBits']);
  assert.equal(hex(await subtle.deriveBits(params(1, 'SHA-256', new Uint8Array()), empty, 256)), 'f7ce0b653d2d72a4108cf5abe912ffdd777616dbbb27a70e8204f3ae2d0f6fad');
  const long = await subtle.importKey('raw', enc.encode('x'.repeat(80)), 'PBKDF2', false, ['deriveBits']);
  assert.equal(hex(await subtle.deriveBits(params(2), long, 320)), '6e9b06a8e25bb1d0fe2639aca59ae98d7b7a71445e557c5cd72c2daaaffc54c6737f3ccf19e08bda');
});
testCase('PBKDF2 copies imported key views and respects salt offsets', async () => {
  const bytes = enc.encode('!password!');
  const key = await subtle.importKey('raw', new DataView(bytes.buffer, 1, 8), { name: 'pbkdf2' }, false, ['deriveBits']);
  bytes.fill(0);
  const salt = enc.encode('!salt!');
  assert.equal(hex(await subtle.deriveBits(params(1, 'SHA-256', salt.subarray(1, 5)), key, 256)), expected);
});
testCase('PBKDF2 key metadata and private usage authorization', async () => {
  const key = await passwordKey();
  assert.equal(key.type, 'secret'); assert.equal(key.extractable, false);
  assert.deepEqual(key.algorithm, { name: 'PBKDF2' });
  assert.deepEqual(key.usages, ['deriveBits']);
  key.usages.length = 0;
  assert.equal(hex(await subtle.deriveBits(params(), key, 256)), expected);
});
testCase('WebCrypto PBKDF2 zero-length results are valid without derivation work', async () => {
  const key = await passwordKey();
  assert.equal((await subtle.deriveBits(params(), key, 0)).byteLength, 0);
});
testCase('PBKDF2 normalizes WebIDL numeric fields', async () => {
  const key = await passwordKey();
  assert.equal(hex(await subtle.deriveBits(params('1'), key, '256')), expected);
  assert.equal(hex(await subtle.deriveBits(params(1.9), key, 8.9)), '12');
});
testCase('PBKDF2 rejects invalid iteration counts with Node error types', async () => {
  const key = await passwordKey();
  for (const [value, name] of [[0, 'OperationError'], [-1, 'TypeError'], [Infinity, 'TypeError'], [2 ** 32, 'TypeError'], [1n, 'TypeError'], [Object(1n), 'TypeError'], [undefined, 'TypeError']]) {
    await assert.rejects(() => subtle.deriveBits({ ...params(), iterations: value }, key, 256), { name });
  }
});
testCase('PBKDF2 rejects missing or unaligned bit lengths', async () => {
  const key = await passwordKey();
  for (const [value, name] of [[null, 'OperationError'], [undefined, 'OperationError'], [7, 'OperationError'], [-1, 'TypeError'], [Infinity, 'TypeError'], [2 ** 32, 'TypeError'], [1n, 'TypeError'], [Object(8n), 'TypeError']]) {
    await assert.rejects(() => subtle.deriveBits(params(), key, value), { name });
  }
});
testCase('PBKDF2 import rejects invalid extractability and usages', async () => {
  const bytes = enc.encode('password');
  await assert.rejects(() => subtle.importKey('raw', bytes, 'PBKDF2', true, ['deriveBits']), { name: 'SyntaxError' });
  for (const usages of [[], ['sign']]) await assert.rejects(() => passwordKey(usages), { name: 'SyntaxError' });
  for (const usages of [null, 'deriveBits', ['invalid']]) await assert.rejects(() => passwordKey(usages), { name: 'TypeError' });
});
testCase('PBKDF2 rejects forged keys, wrong algorithms and unauthorized usages', async () => {
  await assert.rejects(() => subtle.deriveBits(params(), {}, 256), { name: 'TypeError' });
  await assert.rejects(() => subtle.deriveBits(params(), awaitableKey, 256), { name: 'TypeError' });
  const restricted = await passwordKey(['deriveKey']);
  await assert.rejects(() => subtle.deriveBits(params(), restricted, 256), { name: 'InvalidAccessError' });
  const hmac = await subtle.importKey('raw', enc.encode('password'), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
  await assert.rejects(() => subtle.deriveBits(params(), hmac, 256), { name: 'InvalidAccessError' });
});
const awaitableKey = Promise.resolve({});
testCase('PBKDF2 validates hash and salt and rejects unknown derivation algorithms', async () => {
  const key = await passwordKey();
  await assert.rejects(() => subtle.deriveBits(params(1, 'MD5'), key, 256), { name: 'NotSupportedError' });
  await assert.rejects(() => subtle.deriveBits({ ...params(), hash: undefined }, key, 256), { name: 'TypeError' });
  await assert.rejects(() => subtle.deriveBits({ ...params(), salt: undefined }, key, 256), { name: 'TypeError' });
  await assert.rejects(() => subtle.deriveBits({ ...params(), name: 'HMAC' }, key, 256), { name: 'NotSupportedError' });
});
testCase('Node sync and callback PBKDF2 support SHA256 known answers', async () => {
  assert.equal(crypto.pbkdf2Sync('password', 'salt', 1, 32, 'SHA256').toString('hex'), expected);
  assert.equal((await promisify(crypto.pbkdf2)('password', 'salt', 2, 32, 'sha256')).toString('hex'), 'ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43');
});
if (typeof globalThis.__ttCryptoHashes === 'function') testCase('native PBKDF2 work and output bounds remain enforced', async () => {
  assert.throws(() => crypto.pbkdf2Sync('p', 's', 500001, 33, 'sha256'), /work limit/);
  const key = await passwordKey();
  await assert.rejects(() => subtle.deriveBits(params(500001), key, 264), { name: 'OperationError' });
  await assert.rejects(() => subtle.deriveBits(params(), key, 1048577 * 8), { name: 'OperationError' });
});
