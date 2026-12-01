const assert=require('node:assert/strict');
test('real crypto completion is not swallowed by fake nextTick or timers',async()=>{
 jest.useFakeTimers({doNotFake:[]});
 try {
  const crypto=require('node:crypto');
  const {promisify}=require('node:util');
  const pair=await promisify(crypto.generateKeyPair)('ec',{namedCurve:'prime256v1'});
  assert.equal(pair.publicKey.type,'public');
  const bytes=await promisify(crypto.pbkdf2)('password','salt',1,20,'sha1');
  assert.equal(bytes.toString('hex'),'0c60c80f961f0e71f3a9b524af6012062fe037a6');
 } finally {jest.useRealTimers()}
});
