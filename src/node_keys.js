// Owned EC/RSA KeyObjects with real native signing and standard PKCS#8/SPKI encodings.
const __keyRecords = new WeakMap();
const __keyToken = {};
function __keyUnsupported(message) { throw new Error('turbo-test: ' + message + ' is not supported'); }
function __keyOptions(options) {
  if (!options || typeof options !== 'object') throw new TypeError('Key options must be an object');
  return options;
}
// Node's ERR_INVALID_ARG_VALUE for an export option
function __keyInvalidOption(name, value, reason) {
  const shown = typeof value === 'string' ? "'" + value + "'" : String(value);
  return Object.assign(new TypeError("The property 'options." + name + "' " + reason + '. Received ' + shown), { code: 'ERR_INVALID_ARG_VALUE' });
}
// the ciphers an encrypted PKCS#8 export takes (OpenSSL names and aliases, any case), as the
// canonical name __ttEncryptPkcs8 knows
const __KEY_EXPORT_CIPHERS = {
  'aes-128-cbc': 'aes-128-cbc', aes128: 'aes-128-cbc',
  'aes-192-cbc': 'aes-192-cbc', aes192: 'aes-192-cbc',
  'aes-256-cbc': 'aes-256-cbc', aes256: 'aes-256-cbc',
  'des-ede3-cbc': 'des-ede3-cbc', des3: 'des-ede3-cbc',
};
function __keyExportCipher(cipher) {
  const name = cipher.toLowerCase();
  if (Object.hasOwn(__KEY_EXPORT_CIPHERS, name)) return __KEY_EXPORT_CIPHERS[name];
  // another OpenSSL cipher family: real in Node, not offered here
  if (/^(aes|aria|bf|blowfish|camellia|cast|chacha20|des|idea|rc2|rc4|seed|sm4)/.test(name)) __keyUnsupported('Encrypted key export with cipher ' + cipher);
  throw Object.assign(new Error('Unknown cipher'), { code: 'ERR_CRYPTO_UNKNOWN_CIPHER' });
}
// a private key export's encryption (Node's parseKeyEncoding): none, or the cipher and the
// passphrase bytes (in `encoding`, utf8 by default)
function __keyExportEncryption(options) {
  const { cipher, passphrase } = options;
  if (cipher == null) {
    if (passphrase !== undefined) throw __keyInvalidOption('cipher', cipher, 'is required when a passphrase is specified');
    return null;
  }
  if (typeof cipher !== 'string') throw __keyInvalidOption('cipher', cipher, 'is invalid');
  if (typeof passphrase !== 'string' && !ArrayBuffer.isView(passphrase)) throw __keyInvalidOption('passphrase', passphrase, 'is invalid');
  return { cipher: __keyExportCipher(cipher), passphrase: __hashBytes(passphrase, options.encoding) };
}
// the encryption of an export (null for a plain one), after checking its options
function __keyExportOptions(type, options) {
  __keyOptions(options);
  const expected = type === 'private' ? 'pkcs8' : 'spki';
  if (options.type !== expected) __keyUnsupported('Key ' + type + ' export type ' + options.type);
  if (options.format !== 'pem' && options.format !== 'der') __keyUnsupported('Key format ' + options.format);
  return type === 'private' ? __keyExportEncryption(options) : __keyPublicExportPlain(options);
}
function __keyPublicExportPlain(options) {
  if (options.cipher !== undefined || options.passphrase !== undefined) __keyUnsupported('Encrypted key export');
  return null;
}
function __keyPem(bytes, label) {
  const body = Buffer.from(bytes).toString('base64').match(/.{1,64}/g).join('\n');
  return '-----BEGIN ' + label + '-----\n' + body + '\n-----END ' + label + '-----\n';
}
class __KeyObject {
  constructor(token, type, der, algorithm = 'ec') {
    if (token !== __keyToken) throw new TypeError('KeyObject cannot be constructed directly');
    __keyRecords.set(this, { type, der: Buffer.from(der), algorithm });
    Object.defineProperties(this, {
      type: { value: type, enumerable: true },
      asymmetricKeyType: { value: algorithm, enumerable: true },
    });
  }
  get asymmetricKeyDetails() {
    const record = __keyRecords.get(this);
    if (__okpIs(record.algorithm)) return {};
    if (record.algorithm === 'ec') return { namedCurve: 'prime256v1' };
    const [modulusLength, exponent] = globalThis.__ttRsa('details-' + record.type, record.der);
    return { modulusLength, publicExponent: BigInt(exponent) };
  }
  equals(other) { return __keyEquals(this, other); }
  export(options) {
    const record = __keyRecords.get(this);
    if (options && options.format === 'jwk') return __keyExportJwk(record, options);
    const encryption = __keyExportOptions(record.type, options);
    const der = encryption ? globalThis.__ttEncryptPkcs8(record.der, encryption.passphrase, encryption.cipher) : record.der;
    if (options.format === 'der') return Buffer.from(der);
    return __keyPem(der, encryption ? 'ENCRYPTED PRIVATE KEY' : record.type === 'private' ? 'PRIVATE KEY' : 'PUBLIC KEY');
  }
}
function __keyDecodePem(input) {
  const text = typeof input === 'string' ? input : new TextDecoder().decode(input);
  const match = /^\s*-----BEGIN (ENCRYPTED PRIVATE KEY|PRIVATE KEY|PUBLIC KEY)-----\s+([A-Za-z0-9+/=\s]+)-----END \1-----\s*$/.exec(text);
  if (!match) throw new Error('Invalid or unsupported PEM key');
  return { type: match[1] === 'PUBLIC KEY' ? 'public' : 'private', encrypted: match[1] === 'ENCRYPTED PRIVATE KEY', der: Buffer.from(match[2].replace(/\s/g, ''), 'base64') };
}
function __keyDecodeDer(descriptor) {
  if (descriptor.format !== 'der') __keyUnsupported('Key format ' + descriptor.format);
  if (descriptor.type !== 'spki' && descriptor.type !== 'pkcs8') __keyUnsupported('Key encoding type ' + descriptor.type);
  if (!ArrayBuffer.isView(descriptor.key)) throw new TypeError('DER key must be a Buffer or TypedArray');
  const der = new Uint8Array(descriptor.key.buffer, descriptor.key.byteOffset, descriptor.key.byteLength);
  return { type: descriptor.type === 'pkcs8' ? 'private' : 'public', der };
}
function __keyDecodeFormat(descriptor, context) {
  if (descriptor.format === undefined || descriptor.format === 'pem') return __keyDecodePem(descriptor.key);
  return descriptor.format === 'jwk' ? __okpDecodeJwk(descriptor.key, context) : __keyDecodeDer(descriptor);
}
function __keyDecode(input, context) {
  const descriptor = __keyDescriptor(input);
  const decoded = __keyDecodeFormat(descriptor, context);
  if (decoded.encrypted && descriptor.passphrase === undefined) throw new Error('Encrypted PKCS8 key requires a passphrase');
  if (descriptor.passphrase !== undefined && decoded.type === 'private') {
    decoded.der = new Uint8Array(globalThis.__ttDecryptPkcs8(decoded.der, __hashBytes(descriptor.passphrase)));
  }
  return decoded;
}
function __keyDescriptor(input) {
  return input && typeof input === 'object' && !ArrayBuffer.isView(input) ? input : { key: input };
}
function __keyBackend(algorithm) {
  if (algorithm === 'rsa') return globalThis.__ttRsa;
  return __okpIs(algorithm) ? __okpBackend(algorithm) : globalThis.__ttEc;
}
function __keyImport(type, der, operation) {
  const okp = __okpImport(type, der, operation);
  if (okp) return okp;
  try { return new __KeyObject(__keyToken, type, globalThis.__ttEc(operation, der), 'ec'); }
  catch { return new __KeyObject(__keyToken, type, globalThis.__ttRsa(operation, der), 'rsa'); }
}
function __createPrivateKey(input) {
  if (__keyRecords.has(input)) throw new TypeError('createPrivateKey requires encoded key material');
  const decoded = __keyDecode(input, 'private');
  if (decoded.type !== 'private') throw new TypeError('A private key is required');
  return __keyImport('private', decoded.der, 'private');
}
function __keyObjectRecord(input) {
  return __keyRecords.get(input) || (input && __keyRecords.get(input.key));
}
function __publicFromRecord(record) {
  if (record.type === 'public') throw Object.assign(new TypeError('Invalid key object type public, expected private'), { code: 'ERR_CRYPTO_INVALID_KEY_OBJECT_TYPE' });
  return new __KeyObject(__keyToken, 'public', __keyBackend(record.algorithm)('derive', record.der), record.algorithm);
}
function __createPublicKey(input) {
  const own = __keyObjectRecord(input);
  if (own) return __publicFromRecord(own);
  const record = __keyDecode(input, 'public');
  return __keyImport('public', record.der, record.type === 'private' ? 'derive' : 'public');
}
function __keyEncoded(key, options) { return options === undefined ? key : key.export(options); }
function __keyGenerationEncodings(options) {
  if (options.publicKeyEncoding !== undefined) __keyExportOptions('public', options.publicKeyEncoding);
  if (options.privateKeyEncoding !== undefined) __keyExportOptions('private', options.privateKeyEncoding);
}
function __keyGenerated(pair, algorithm, options) {
  const [privateDer, publicDer] = pair;
  return {
    privateKey: __keyEncoded(new __KeyObject(__keyToken, 'private', privateDer, algorithm), options.privateKeyEncoding),
    publicKey: __keyEncoded(new __KeyObject(__keyToken, 'public', publicDer, algorithm), options.publicKeyEncoding),
  };
}
function __rsaInteger(value, name, minimum, maximum) {
  if (typeof value !== 'number') throw new TypeError(name + ' must be a number');
  if (!Number.isInteger(value) || value < minimum || value > maximum) throw new RangeError(name + ' must be an integer between ' + minimum + ' and ' + maximum);
  return value;
}
function __generateRsaKeyPair(options) {
  __keyOptions(options);
  const bits = __rsaInteger(options.modulusLength, 'modulusLength', 512, 4096);
  const exponent = __rsaInteger(options.publicExponent === undefined ? 65537 : options.publicExponent, 'publicExponent', 3, 4294967295);
  if (exponent % 2 === 0) throw new RangeError('publicExponent must be odd');
  __keyGenerationEncodings(options);
  return __keyGenerated(globalThis.__ttRsa('generate', undefined, undefined, undefined, bits, exponent), 'rsa', options);
}
function __generateEcKeyPair(options) {
  __keyOptions(options);
  if (options.namedCurve !== 'prime256v1' && options.namedCurve !== 'P-256') __keyUnsupported('EC curve ' + options.namedCurve);
  if (options.paramEncoding !== undefined && options.paramEncoding !== 'named') __keyUnsupported('Explicit EC parameters');
  __keyGenerationEncodings(options);
  return __keyGenerated(globalThis.__ttEc('generate'), 'ec', options);
}
function __generateKeyPairSync(type, options) {
  if (type === 'rsa') return __generateRsaKeyPair(options);
  if (__okpIs(type)) return __okpGenerateKeyPair(type, options);
  if (type !== 'ec') __keyUnsupported('Key generation algorithm ' + type);
  return __generateEcKeyPair(options);
}
// Computation retains the bounded native sync backend; successful callbacks use real jobs.
const __generateKeyPair = function generateKeyPair(type, options, callback) {
  if (typeof options === 'function' && callback === undefined) [options, callback] = [undefined, options];
  __cryptoCheckCallback(callback);
  const pair = __generateKeyPairSync(type, options);
  __cryptoComplete(callback, [null, pair.publicKey, pair.privateKey]);
};
function __keyAlgorithm(algorithm) {
  const name = typeof algorithm === 'string' ? algorithm.toLowerCase().replace(/-/g, '') : '';
  if (name !== 'sha256' && name !== 'rsasha256') __keyUnsupported('Signing digest ' + String(algorithm));
}
// the suffix of the native operation name for an ECDSA key's `dsaEncoding`: '' is DER
function __keyDsaEncoding(input, record) {
  const encoding = input !== null && typeof input === 'object' ? input.dsaEncoding : undefined;
  if (encoding === undefined || encoding === 'der') return '';
  if (encoding === 'ieee-p1363') return record.algorithm === 'ec' ? '-p1363' : '';
  throw __keyInvalidOption('dsaEncoding', encoding, 'is invalid');
}
// Node: an Ed25519 key signs without a digest; the others default to SHA-256
function __keyDigestFor(record, algorithm) {
  if (__okpIs(record.algorithm)) __okpCheckDigest(algorithm);
  else if (algorithm !== null && algorithm !== undefined) __keyAlgorithm(algorithm);
}
function __keySignOptions(input) {
  if (input && input.padding !== undefined) __keyUnsupported('ECDSA padding options');
}
function __privateRecord(input) {
  __keySignOptions(input);
  if (__keyRecords.has(input)) {
    const record = __keyRecords.get(input);
    if (record.type !== 'private') throw new TypeError('A private key is required');
    return record;
  }
  if (input && __keyRecords.has(input.key)) return __privateRecord(input.key);
  return __keyRecords.get(__createPrivateKey(input));
}
function __publicRecord(input) {
  __keySignOptions(input);
  const record = __keyObjectRecord(input);
  if (record && record.type === 'public') return record;
  return __keyRecords.get(__createPublicKey(input));
}
function __keyBufferSource(data) { return data instanceof ArrayBuffer ? new Uint8Array(data) : __hashBytes(data); }
function __sign(algorithm, data, key, callback) {
  if (callback !== undefined) __keyUnsupported('Asynchronous signing');
  const record = __privateRecord(key);
  __keyDigestFor(record, algorithm);
  return Buffer.from(__keyBackend(record.algorithm)('sign' + __keyDsaEncoding(key, record), __keyBufferSource(data), record.der));
}
function __verify(algorithm, data, key, signature, callback) {
  if (callback !== undefined) __keyUnsupported('Asynchronous verification');
  const record = __publicRecord(key);
  __keyDigestFor(record, algorithm);
  return __keyBackend(record.algorithm)('verify' + __keyDsaEncoding(key, record), __keyBufferSource(data), record.der, __keyBufferSource(signature));
}
function __keyEnd(accumulator, data, encoding) {
  if (typeof data === 'function' || typeof encoding === 'function') __keyUnsupported('Asynchronous signer completion');
  if (data !== undefined && data !== null) accumulator.update(data, encoding);
  return accumulator;
}
function __keyAccumulator(algorithm, verifying) {
  __keyAlgorithm(algorithm);
  const chunks = [];
  let finalized = false;
  const check = () => { if (finalized) throw new Error('Sign or verify already called'); };
  const accumulator = {
    update(data, encoding) { check(); chunks.push(__hashBytes(data, encoding)); return this; },
    end(data, encoding) { return __keyEnd(this, data, encoding); },
  };
  const consume = () => { check(); finalized = true; const data = Buffer.concat(chunks); chunks.length = 0; return data; };
  if (verifying) accumulator.verify = (key, signature, encoding) => {
    __okpRejectAccumulated(__publicRecord(key));
    return __verify(algorithm, consume(), key, __hashBytes(signature, encoding));
  };
  else accumulator.sign = (key, encoding) => {
    __okpRejectAccumulated(__privateRecord(key));
    return __hashOutput(__sign(algorithm, consume(), key), encoding);
  };
  return accumulator;
}
const __nodeKeys = {
  KeyObject: __KeyObject, generateKeyPairSync: __generateKeyPairSync, generateKeyPair: __generateKeyPair,
  createPrivateKey: __createPrivateKey, createPublicKey: __createPublicKey,
  sign: __sign, verify: __verify, diffieHellman: __diffieHellman,
  createSign: (algorithm) => __keyAccumulator(algorithm, false),
  createVerify: (algorithm) => __keyAccumulator(algorithm, true),
};
