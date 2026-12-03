const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');

testCase('MD5 standard answers and incremental copies', () => {
  assert.equal(crypto.createHash('md5').digest('hex'), 'd41d8cd98f00b204e9800998ecf8427e');
  assert.equal(crypto.createHash('MD5').update('a').update('bc').digest('hex'), '900150983cd24fb0d6963f7d28e17f72');
  const bytes = Buffer.from('!abc!');
  const hash = crypto.createHash('md5').update(bytes.subarray(1, 4));
  bytes.fill(0);
  assert.equal(hash.digest('base64'), 'kAFQmDzST7DWlj99KOF/cg==');
  assert.throws(() => hash.update('late'), { code: 'ERR_CRYPTO_HASH_FINALIZED' });
  assert.throws(() => hash.digest(), { code: 'ERR_CRYPTO_HASH_FINALIZED' });
});
testCase('HMAC MD5 RFC2202 short and oversized keys', () => {
  assert.equal(crypto.createHmac('md5', Buffer.alloc(16, 11)).update('Hi There').digest('hex'), '9294727a3638bb1c13f48ef8158bfc9d');
  assert.equal(crypto.createHmac('MD5', Buffer.alloc(80, 170)).update('Test Using Larger Than Block-Size Key - Hash Key First').digest('hex'), '6b1ab7fe4bd7bf8f0b62e6ce61b9d0cd');
  const key = Buffer.from('!key!');
  const hmac = crypto.createHmac('md5', key.subarray(1, 4));
  key.fill(0);
  hmac.update('The quick brown fox jumps over the lazy dog');
  assert.equal(hmac.digest('hex'), '80070713463e7749b90c2dc24911e275');
  assert.equal(hmac.digest().length, 0);
});
testCase('PBKDF2 MD5 uses digest-specific output blocks', async () => {
  assert.equal(crypto.pbkdf2Sync('password', 'salt', 2, 20, 'md5').toString('hex'), '042407b552be345ad6eee2cf2f7ed01dd9662d8f');
  const derived = await new Promise((resolve, reject) => crypto.pbkdf2('password', 'salt', 2, 20, 'MD5', (error, bytes) => error ? reject(error) : resolve(bytes)));
  assert.equal(derived.toString('hex'), '042407b552be345ad6eee2cf2f7ed01dd9662d8f');
});
