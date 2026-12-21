const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const hex = (text) => Buffer.from(text, 'hex');
const edPrefix = hex('302e020100300506032b657004220420');
const xPrefix = hex('302e020100300506032b656e04220420');
const edPrivate = (seed) => crypto.createPrivateKey({ key: Buffer.concat([edPrefix, hex(seed)]), format: 'der', type: 'pkcs8' });
const xPrivate = (seed) => crypto.createPrivateKey({ key: Buffer.concat([xPrefix, hex(seed)]), format: 'der', type: 'pkcs8' });
const rawPublic = (key) => key.export({ format: 'der', type: 'spki' }).subarray(12).toString('hex');
const code = (fn) => { try { fn(); } catch (error) { return error.code; } return 'no error'; };

testCase('Ed25519 signatures match the RFC 8032 vectors', () => {
  const first = edPrivate('9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60');
  assert.equal(rawPublic(crypto.createPublicKey(first)), 'd75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a');
  const signature = crypto.sign(null, Buffer.alloc(0), first);
  assert.equal(signature.toString('hex'), 'e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b');
  assert.equal(crypto.verify(null, Buffer.alloc(0), crypto.createPublicKey(first), signature), true);
  assert.equal(crypto.verify(null, Buffer.from('x'), first, signature), false);
  const second = edPrivate('4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb');
  assert.equal(crypto.sign(null, hex('72'), second).toString('hex'), '92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00');
});

testCase('Ed25519 key pairs generate, round trip through PEM, DER and JWK, and sign', () => {
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ed25519');
  assert.equal(publicKey.asymmetricKeyType, 'ed25519');
  assert.deepEqual(privateKey.asymmetricKeyDetails, {});
  const pem = privateKey.export({ format: 'pem', type: 'pkcs8' });
  assert.match(pem, /^-----BEGIN PRIVATE KEY-----\n/);
  const der = publicKey.export({ format: 'der', type: 'spki' });
  assert.equal(der.length, 44);
  const again = crypto.createPublicKey({ key: der, format: 'der', type: 'spki' });
  const message = Buffer.from('message');
  const signature = crypto.sign(undefined, message, crypto.createPrivateKey(pem));
  assert.equal(crypto.verify(null, message, again, signature), true);
  const jwk = privateKey.export({ format: 'jwk' });
  assert.deepEqual(Object.keys(jwk).sort(), ['crv', 'd', 'kty', 'x']);
  assert.equal(jwk.kty, 'OKP'); assert.equal(jwk.crv, 'Ed25519');
  assert.equal(jwk.x, publicKey.export({ format: 'jwk' }).x);
  const imported = crypto.createPrivateKey({ key: jwk, format: 'jwk' });
  assert.equal(imported.export({ format: 'pem', type: 'pkcs8' }), pem);
  assert.equal(crypto.createPublicKey({ key: jwk, format: 'jwk' }).export({ format: 'der', type: 'spki' }).equals(der), true);
  assert.equal(Object.hasOwn(publicKey.export({ format: 'jwk' }), 'd'), false);
});

testCase('Ed25519 callbacks and encodings follow generateKeyPair', async () => {
  const sync = crypto.generateKeyPairSync('ed25519', { publicKeyEncoding: { type: 'spki', format: 'pem' }, privateKeyEncoding: { type: 'pkcs8', format: 'pem' } });
  assert.match(sync.publicKey, /^-----BEGIN PUBLIC KEY-----\n/);
  const pair = await new Promise((resolve, reject) => crypto.generateKeyPair('ed25519', (error, publicKey, privateKey) => (error ? reject(error) : resolve({ publicKey, privateKey }))));
  assert.equal(pair.privateKey.type, 'private');
  const x = await new Promise((resolve, reject) => crypto.generateKeyPair('x25519', {}, (error, publicKey) => (error ? reject(error) : resolve(publicKey))));
  assert.equal(x.asymmetricKeyType, 'x25519');
});

testCase('X25519 agrees with the RFC 7748 vectors', () => {
  const alice = xPrivate('77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a');
  const bob = xPrivate('5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb');
  assert.equal(rawPublic(crypto.createPublicKey(alice)), '8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a');
  assert.equal(rawPublic(crypto.createPublicKey(bob)), 'de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f');
  const shared = '4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742';
  assert.equal(crypto.diffieHellman({ privateKey: alice, publicKey: crypto.createPublicKey(bob) }).toString('hex'), shared);
  assert.equal(crypto.diffieHellman({ privateKey: bob, publicKey: crypto.createPublicKey(alice) }).toString('hex'), shared);
});

testCase('X25519 generated pairs agree and export a JWK', () => {
  const a = crypto.generateKeyPairSync('x25519'); const b = crypto.generateKeyPairSync('x25519');
  const left = crypto.diffieHellman({ privateKey: a.privateKey, publicKey: b.publicKey });
  assert.equal(left.length, 32);
  assert.equal(left.equals(crypto.diffieHellman({ privateKey: b.privateKey, publicKey: a.publicKey })), true);
  assert.equal(a.publicKey.export({ format: 'jwk' }).crv, 'X25519');
  const jwk = a.privateKey.export({ format: 'jwk' });
  assert.equal(crypto.createPrivateKey({ key: jwk, format: 'jwk' }).asymmetricKeyType, 'x25519');
});

testCase('Diffie-Hellman on P-256 returns the shared x coordinate', () => {
  const a = crypto.generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
  const b = crypto.generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
  const left = crypto.diffieHellman({ privateKey: a.privateKey, publicKey: b.publicKey });
  assert.equal(left.length, 32);
  assert.equal(left.equals(crypto.diffieHellman({ privateKey: b.privateKey, publicKey: a.publicKey })), true);
});

testCase('ECDSA supports ieee-p1363 and der encodings', () => {
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
  const message = Buffer.from('ecdsa');
  const raw = crypto.sign('sha256', message, { key: privateKey, dsaEncoding: 'ieee-p1363' });
  assert.equal(raw.length, 64);
  assert.equal(crypto.verify('sha256', message, { key: publicKey, dsaEncoding: 'ieee-p1363' }, raw), true);
  assert.equal(crypto.verify('sha256', message, { key: publicKey, dsaEncoding: 'ieee-p1363' }, Buffer.alloc(10)), false);
  assert.equal(crypto.verify('sha256', message, publicKey, raw), false);
  const der = crypto.sign(null, message, { key: privateKey, dsaEncoding: 'der' });
  assert.equal(crypto.verify('sha256', message, publicKey, der), true);
  assert.equal(code(() => crypto.sign('sha256', message, { key: privateKey, dsaEncoding: 'bogus' })), 'ERR_INVALID_ARG_VALUE');
});

testCase('invalid uses fail with Node error codes', () => {
  const ed = crypto.generateKeyPairSync('ed25519'); const x = crypto.generateKeyPairSync('x25519');
  const ec = crypto.generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
  const data = Buffer.from('a');
  const edJwk = ed.privateKey.export({ format: 'jwk' });
  assert.equal(code(() => crypto.sign('sha256', data, ed.privateKey)), 'ERR_OSSL_INVALID_DIGEST');
  assert.equal(code(() => crypto.sign(null, data, x.privateKey)), 'ERR_OSSL_EVP_OPERATION_NOT_SUPPORTED_FOR_THIS_KEYTYPE');
  assert.equal(code(() => crypto.diffieHellman({ privateKey: ed.privateKey, publicKey: x.publicKey })), 'ERR_CRYPTO_INCOMPATIBLE_KEY');
  assert.equal(code(() => crypto.diffieHellman({ privateKey: x.privateKey, publicKey: ec.publicKey })), 'ERR_CRYPTO_INCOMPATIBLE_KEY');
  assert.equal(code(() => crypto.diffieHellman({ privateKey: x.publicKey, publicKey: x.publicKey })), 'ERR_CRYPTO_INVALID_KEY_OBJECT_TYPE');
  assert.equal(code(() => crypto.diffieHellman({ privateKey: x.privateKey })), 'ERR_INVALID_ARG_VALUE');
  assert.equal(code(() => crypto.diffieHellman({ privateKey: 'x', publicKey: x.publicKey })), 'ERR_INVALID_ARG_VALUE');
  assert.equal(code(() => crypto.sign(null, data, { key: ed.privateKey, dsaEncoding: 'bogus' })), 'ERR_INVALID_ARG_VALUE');
  assert.equal(code(() => ed.privateKey.export({ format: 'jwk', passphrase: 'a' })), 'ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS');
  assert.equal(code(() => ed.publicKey.equals(1)), 'ERR_INVALID_ARG_TYPE');
  assert.equal(code(() => crypto.diffieHellman(1)), 'ERR_INVALID_ARG_TYPE');
  assert.equal(code(() => crypto.diffieHellman({ privateKey: ed.privateKey, publicKey: ed.publicKey })), 'ERR_CRYPTO_INCOMPATIBLE_KEY');
  assert.equal(code(() => crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: 'zzzz' }, format: 'jwk' })), 'ERR_CRYPTO_INVALID_JWK');
  assert.equal(code(() => crypto.createPublicKey({ key: { kty: 'zz', crv: 'Ed25519', x: 'zzzz' }, format: 'jwk' })), 'ERR_INVALID_ARG_VALUE');
  assert.equal(code(() => crypto.createPublicKey({ key: { kty: 'OKP', crv: 'nope', x: 'zzzz' }, format: 'jwk' })), 'ERR_INVALID_ARG_VALUE');
  assert.equal(code(() => crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: 5 }, format: 'jwk' })), 'ERR_INVALID_ARG_TYPE');
  assert.equal(code(() => crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519' }, format: 'jwk' })), 'ERR_INVALID_ARG_TYPE');
  assert.equal(code(() => crypto.createPrivateKey({ key: { kty: 'OKP', crv: 'Ed25519', x: edJwk.x }, format: 'jwk' })), 'ERR_INVALID_ARG_TYPE');
  assert.equal(code(() => crypto.createPrivateKey({ key: { kty: 'OKP', crv: 'Ed25519', x: edJwk.x, d: 'zz' }, format: 'jwk' })), 'ERR_CRYPTO_INVALID_JWK');
  assert.equal(code(() => crypto.createPublicKey({ key: 'x', format: 'jwk' })), 'ERR_INVALID_ARG_TYPE');
  assert.equal(code(() => crypto.createSign('sha256').update('a').sign(ed.privateKey)), 'ERR_CRYPTO_UNSUPPORTED_OPERATION');
  assert.equal(code(() => crypto.createVerify('sha256').update('a').verify(ed.publicKey, Buffer.alloc(64))), 'ERR_CRYPTO_UNSUPPORTED_OPERATION');
  assert.equal(code(() => crypto.createSign('sha256').update('a').sign(x.privateKey)), 'ERR_OSSL_EVP_OPERATION_NOT_SUPPORTED_FOR_THIS_KEYTYPE');
  assert.equal(code(() => crypto.createVerify('sha256').update('a').verify(x.publicKey, Buffer.alloc(64))), 'ERR_OSSL_EVP_OPERATION_NOT_SUPPORTED_FOR_THIS_KEYTYPE');
});

testCase('a private key stands in for the public key and equals compares key bytes', () => {
  const a = crypto.generateKeyPairSync('x25519'); const b = crypto.generateKeyPairSync('x25519');
  const viaPublic = crypto.diffieHellman({ privateKey: a.privateKey, publicKey: b.publicKey });
  assert.equal(crypto.diffieHellman({ privateKey: a.privateKey, publicKey: b.privateKey }).equals(viaPublic), true);
  assert.equal(crypto.diffieHellman({ privateKey: a.privateKey, publicKey: b.publicKey }, () => {}).equals(viaPublic), true);
  assert.equal(a.publicKey.equals(crypto.createPublicKey(a.privateKey)), true);
  assert.equal(a.publicKey.equals(b.publicKey), false);
  assert.equal(a.publicKey.equals(a.privateKey), false);
  const ec = crypto.generateKeyPairSync('ec', { namedCurve: 'prime256v1' });
  const ecShared = crypto.diffieHellman({ privateKey: ec.privateKey, publicKey: ec.privateKey });
  assert.equal(ecShared.equals(crypto.diffieHellman({ privateKey: ec.privateKey, publicKey: ec.publicKey })), true);
});

testCase('X25519 rejects low-order points like OpenSSL', () => {
  const { privateKey } = crypto.generateKeyPairSync('x25519');
  const one = Buffer.alloc(32); one[0] = 1;
  for (const point of [Buffer.alloc(32), one]) {
    const publicKey = crypto.createPublicKey({ key: Buffer.concat([hex('302a300506032b656e032100'), point]), format: 'der', type: 'spki' });
    assert.equal(code(() => crypto.diffieHellman({ privateKey, publicKey })), 'ERR_OSSL_FAILED_DURING_DERIVATION');
  }
});
