// Ed25519 and X25519 KeyObjects (Node 22 baseline: crypto.generateKeyPair, sign, verify,
// diffieHellman, JWK). Keys are the fixed 48-byte PKCS#8 and 44-byte SPKI layouts around a
// 32-byte value; Ed25519 (ring) and X25519 (x25519-dalek) run natively.
const __OKP_PREFIX = {
  ed25519: { private: '302e020100300506032b657004220420', public: '302a300506032b6570032100' },
  x25519: { private: '302e020100300506032b656e04220420', public: '302a300506032b656e032100' },
};
const __OKP_CRV = { ed25519: 'Ed25519', x25519: 'X25519' };
const __JWK_CRVS = ['Ed25519', 'Ed448', 'X25519', 'X448'];
function __okpIs(algorithm) { return Object.hasOwn(__OKP_PREFIX, algorithm); }
function __okpWrap(algorithm, type, raw) {
  return Buffer.concat([Buffer.from(__OKP_PREFIX[algorithm][type], 'hex'), Buffer.from(raw)]);
}
function __okpRaw(der) { return Buffer.from(der).subarray(Buffer.from(der).length - 32); }
// the algorithm whose `type` ('private' or 'public') encoding `der` is, if it is one
function __okpMatch(der, type) {
  const bytes = Buffer.from(der);
  return Object.keys(__OKP_PREFIX).find((algorithm) => {
    const prefix = Buffer.from(__OKP_PREFIX[algorithm][type], 'hex');
    return bytes.length === prefix.length + 32 && bytes.subarray(0, prefix.length).equals(prefix);
  });
}
function __okpUnsupportedKeyType() {
  throw Object.assign(new Error('error:03000096:digital envelope routines::operation not supported for this keytype'), { code: 'ERR_OSSL_EVP_OPERATION_NOT_SUPPORTED_FOR_THIS_KEYTYPE' });
}
function __okpChecked(algorithm, type, der) {
  if (__okpMatch(der, type) !== algorithm) throw new Error('Invalid ' + algorithm + ' ' + type + ' key');
  return Buffer.from(der);
}
function __okpDerive(algorithm, der) {
  const seed = __okpRaw(der);
  const raw = globalThis.__ttEc(algorithm === 'ed25519' ? 'ed-public' : 'x-public', seed);
  return __okpWrap(algorithm, 'public', raw);
}
function __okpSign(algorithm, data, der) {
  if (algorithm !== 'ed25519') __okpUnsupportedKeyType();
  return globalThis.__ttEc('ed-sign', data, __okpRaw(der));
}
function __okpVerify(algorithm, data, der, signature) {
  if (algorithm !== 'ed25519') __okpUnsupportedKeyType();
  return globalThis.__ttEc('ed-verify', data, __okpRaw(der), signature);
}
const __OKP_OPERATIONS = {
  private: (algorithm, der) => __okpChecked(algorithm, 'private', der),
  public: (algorithm, der) => __okpChecked(algorithm, 'public', der),
  derive: __okpDerive, sign: __okpSign, verify: __okpVerify,
};
function __okpBackend(algorithm) {
  return (operation, first, second, third) => __OKP_OPERATIONS[operation](algorithm, first, second, third);
}
function __okpImport(type, der, operation) {
  const algorithm = __okpMatch(der, operation === 'derive' ? 'private' : type);
  if (!algorithm) return undefined;
  const bytes = operation === 'derive' ? __okpDerive(algorithm, der) : Buffer.from(der);
  return new __KeyObject(__keyToken, type, bytes, algorithm);
}
function __okpGenerateKeyPair(type, options = {}) {
  __keyOptions(options);
  __keyGenerationEncodings(options);
  const privateDer = __okpWrap(type, 'private', globalThis.__ttRandomBytes(32));
  return __keyGenerated([privateDer, __okpDerive(type, privateDer)], type, options);
}
// a signing digest must be absent: Ed25519 hashes internally
function __okpCheckDigest(algorithm) {
  if (algorithm === null || algorithm === undefined) return;
  throw Object.assign(new Error('error:1C80007A:Provider routines::invalid digest'), { code: 'ERR_OSSL_INVALID_DIGEST' });
}
function __okpJwk(record) {
  const crv = __OKP_CRV[record.algorithm];
  const encode = (der) => __okpRaw(der).toString('base64url');
  if (record.type === 'public') return { kty: 'OKP', crv, x: encode(record.der) };
  return { kty: 'OKP', crv, x: encode(__okpDerive(record.algorithm, record.der)), d: encode(record.der) };
}
function __keyExportJwk(record, options) {
  if (record.type === 'private' && options.passphrase !== undefined) throw Object.assign(new Error('The selected key encoding jwk does not support encryption.'), { code: 'ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS' });
  if (!__okpIs(record.algorithm)) __keyUnsupported('JWK export of ' + record.algorithm + ' keys');
  return __okpJwk(record);
}
// Node's "Received ..." tail of an argument error
function __keyReceivedObject(value) {
  return 'an instance of ' + ((value.constructor && value.constructor.name) || 'Object');
}
function __keyReceived(value) {
  if (value === undefined || value === null) return String(value);
  if (typeof value === 'function') return 'function ' + value.name;
  if (typeof value === 'object') return __keyReceivedObject(value);
  return 'type ' + typeof value + ' (' + (typeof value === 'string' ? "'" + value + "'" : String(value)) + ')';
}
function __keyArgType(name, expected, value) {
  return Object.assign(new TypeError('The "' + name + '" ' + (name.includes('.') ? 'property' : 'argument') + ' must be ' + expected + '. Received ' + __keyReceived(value)), { code: 'ERR_INVALID_ARG_TYPE' });
}
function __jwkString(value, name) {
  if (typeof value !== 'string') throw __keyArgType(name, 'of type string', value);
}
function __jwkOneOf(value, name, allowed) {
  if (allowed.includes(value)) return;
  const list = allowed.map((entry) => "'" + entry + "'").join(', ');
  throw Object.assign(new TypeError("The property '" + name + "' must be one of: " + list + '. Received ' + (typeof value === 'string' ? "'" + value + "'" : String(value))), { code: 'ERR_INVALID_ARG_VALUE' });
}
function __okpUnsupported(what) {
  return Object.assign(new Error('turbo-test: ' + what + ' is not supported'), { code: 'ERR_CRYPTO_UNSUPPORTED_OPERATION' });
}
function __okpValidateJwk(jwk, context) {
  if (jwk === null || typeof jwk !== 'object') throw __keyArgType('key', 'of type object', jwk);
  __jwkOneOf(jwk.kty, 'key.kty', ['RSA', 'EC', 'OKP']);
  if (jwk.kty !== 'OKP') __keyUnsupported('JWK import of ' + jwk.kty + ' keys');
  __jwkString(jwk.crv, 'key.crv');
  __jwkOneOf(jwk.crv, 'key.crv', __JWK_CRVS);
  __jwkString(jwk.x, 'key.x');
  if (context !== 'public') __jwkString(jwk.d, 'key.d');
}
// Node 22 getKeyObjectHandleFromJwk for OKP: createPublicKey reads x, createPrivateKey reads d
function __okpDecodeJwk(jwk, context) {
  __okpValidateJwk(jwk, context);
  const algorithm = Object.keys(__OKP_CRV).find((name) => __OKP_CRV[name] === jwk.crv);
  if (!algorithm) throw __okpUnsupported('JWK curve ' + jwk.crv);
  const raw = Buffer.from(context === 'public' ? jwk.x : jwk.d, 'base64');
  if (raw.length !== 32) throw Object.assign(new TypeError('Invalid JWK data'), { code: 'ERR_CRYPTO_INVALID_JWK' });
  return { type: context, der: __okpWrap(algorithm, context, raw) };
}
// createSign/createVerify with an OKP key (Node: Ed25519 has no streaming signature, others no signing)
function __okpRejectAccumulated(record) {
  if (record.algorithm === 'ed25519') throw Object.assign(new Error('Unsupported crypto operation'), { code: 'ERR_CRYPTO_UNSUPPORTED_OPERATION' });
  if (__okpIs(record.algorithm)) __okpUnsupportedKeyType();
}
function __dhKey(value, name) {
  if (!__keyRecords.has(value)) throw Object.assign(new TypeError("The property 'options." + name + "' is invalid. Received " + (typeof value === 'string' ? "'" + value + "'" : String(value))), { code: 'ERR_INVALID_ARG_VALUE' });
  return __keyRecords.get(value);
}
function __dhOptions(options) {
  if (options !== null && typeof options === 'object') return options;
  throw __keyArgType('options', 'of type object', options);
}
function __dhShared(mine, publicDer) {
  if (mine.algorithm === 'ec') return globalThis.__ttEc('ecdh', mine.der, publicDer);
  const shared = Buffer.from(globalThis.__ttEc('x-agree', __okpRaw(mine.der), __okpRaw(publicDer)));
  if (shared.some((byte) => byte !== 0)) return shared;
  throw Object.assign(new Error('error:1C8000A4:Provider routines::failed during derivation'), { code: 'ERR_OSSL_FAILED_DURING_DERIVATION' });
}
// Node 22 crypto.diffieHellman(options): KeyObjects only, a private key may stand in for the
// public one, and a callback argument is ignored
function __diffieHellman(options) {
  const { privateKey, publicKey } = __dhOptions(options);
  const mine = __dhKey(privateKey, 'privateKey'); const theirs = __dhKey(publicKey, 'publicKey');
  if (mine.type !== 'private') throw Object.assign(new TypeError('Invalid key object type ' + mine.type + ', expected private.'), { code: 'ERR_CRYPTO_INVALID_KEY_OBJECT_TYPE' });
  const compatible = mine.algorithm === theirs.algorithm && (mine.algorithm === 'ec' || mine.algorithm === 'x25519');
  if (!compatible) throw Object.assign(new Error('Incompatible key types for Diffie-Hellman: ' + mine.algorithm + ' and ' + theirs.algorithm), { code: 'ERR_CRYPTO_INCOMPATIBLE_KEY' });
  const publicDer = theirs.type === 'private' ? __keyBackend(theirs.algorithm)('derive', theirs.der) : theirs.der;
  return Buffer.from(__dhShared(mine, publicDer));
}
function __keyEquals(self, other) {
  const mine = __keyRecords.get(self); const theirs = __keyRecords.get(other);
  if (!theirs) throw __keyArgType('otherKeyObject', 'an instance of KeyObject', other);
  return mine.type === theirs.type && mine.algorithm === theirs.algorithm && Buffer.from(mine.der).equals(Buffer.from(theirs.der));
}
