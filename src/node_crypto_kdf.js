function __cryptoPositiveInteger(value, maximum, name) {
  if (typeof value !== 'number') throw Object.assign(new TypeError(name + ' must be a number'), { code: 'ERR_INVALID_ARG_TYPE' });
  if (!Number.isInteger(value) || value < 1 || value > maximum) throw Object.assign(new RangeError(name + ' must be 1 through ' + maximum), { code: 'ERR_OUT_OF_RANGE' });
}
function __cryptoPbkdf2Options(iterations, keyLength, digest) {
  __cryptoPositiveInteger(iterations, 2147483647, 'iterations');
  __cryptoPositiveInteger(keyLength, 1048576, 'PBKDF2 keyLength');
  const algorithm = __cryptoHashAlgorithm(digest);
  if (algorithm !== 'sha1') throw new Error('PBKDF2 currently supports SHA1 only');
}
function __cryptoPbkdf2(password, salt, iterations, keyLength, digest) {
  __cryptoPbkdf2Options(iterations, keyLength, digest);
  return Buffer.from(globalThis.__ttCryptoHashes('pbkdf2-sha1', __cryptoHashBytes(password), __cryptoHashBytes(salt), iterations, keyLength));
}

const __cryptoPbkdf2Async = function pbkdf2(password, salt, iterations, keyLength, digest, callback) {
  __cryptoPbkdf2Options(iterations, keyLength, digest);
  __cryptoCheckCallback(callback);
  const derived = __cryptoPbkdf2(password, salt, iterations, keyLength, digest);
  __cryptoComplete(callback, [null, derived]);
};
