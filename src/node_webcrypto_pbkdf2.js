// WebCrypto PBKDF2 over the shared bounded native keyed-hash backend.
const __subtleKeyUsages = ['encrypt', 'decrypt', 'sign', 'verify', 'deriveKey', 'deriveBits', 'wrapKey', 'unwrapKey'];
function __subtlePbkdf2Usage(value) {
  if (typeof value === 'symbol') throw new TypeError('Invalid key usage');
  const usage = String(value);
  if (!__subtleKeyUsages.includes(usage)) throw new TypeError('Invalid key usage');
  return usage;
}
function __subtlePbkdf2Usages(usages) {
  if (usages === null || !['object', 'function'].includes(typeof usages)) throw new TypeError('Key usages must be a sequence');
  const iterator = usages[Symbol.iterator];
  if (typeof iterator !== 'function') throw new TypeError('Key usages must be iterable');
  const keys = Array.from({ [Symbol.iterator]: () => iterator.call(usages) }, __subtlePbkdf2Usage);
  return __subtleGenerationUsages(keys, ['deriveKey', 'deriveBits']);
}
function __subtlePbkdf2Key(bytes, extractable, usages) {
  const keys = __subtlePbkdf2Usages(usages);
  if (extractable) throw new DOMException('PBKDF2 keys are not extractable', 'SyntaxError');
  return __subtleSecret({ name: 'PBKDF2' }, false, keys, { bytes, pbkdf2: true });
}
function __subtlePbkdf2Uint32(value, name) {
  const number = +value;
  const integer = Math.trunc(number);
  if (!Number.isFinite(number) || integer < 0 || integer > 0xffffffff) throw new TypeError(name + ' is outside the unsigned 32-bit range');
  return integer;
}
function __subtlePbkdf2Params(algorithm, length) {
  const name = __subtleAlgoName(algorithm.hash);
  const hash = __subtleHmacHashes[name];
  if (!hash) throw new DOMException('Unsupported PBKDF2 hash: ' + name, 'NotSupportedError');
  const salt = __subtleBytes(algorithm.salt);
  const iterations = __subtlePbkdf2Uint32(algorithm.iterations, 'iterations');
  if (iterations === 0) throw new DOMException('iterations cannot be zero', 'OperationError');
  if (length == null) throw new DOMException('length cannot be null', 'OperationError');
  const bits = __subtlePbkdf2Uint32(length, 'length');
  if (bits % 8) throw new DOMException('length must be a multiple of 8', 'OperationError');
  return { hash, salt, iterations, bits };
}
function __subtlePbkdf2Material(key) {
  const material = __subtleKeyMaterial.get(key);
  if (!material) throw new TypeError('key must be a CryptoKey');
  if (!material.pbkdf2) throw new DOMException('Key algorithm is not PBKDF2', 'InvalidAccessError');
  __subtleUsage(material, 'deriveBits');
  return material;
}
async function __subtlePbkdf2Bits(algorithm, key, length) {
  if (__subtleAlgoName(algorithm) !== 'PBKDF2') throw new DOMException('Unsupported derivation algorithm', 'NotSupportedError');
  const material = __subtlePbkdf2Material(key);
  const { hash, salt, iterations, bits } = __subtlePbkdf2Params(algorithm, length);
  if (bits === 0) return new ArrayBuffer(0);
  try { return __subtleCryptoBufferOf(globalThis.__ttCryptoHashes('pbkdf2-' + hash, material.bytes, salt, iterations, bits / 8)); }
  catch (error) { throw new DOMException(error.message || String(error), 'OperationError'); }
}
