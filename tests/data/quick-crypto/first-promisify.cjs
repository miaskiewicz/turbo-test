const testCase=globalThis.test||require('node:test');
const assert=require('node:assert/strict');
testCase('first crypto capability use through promisify keeps keypair tuple',async()=>{
 const crypto=require('node:crypto');
 const {promisify}=require('node:util');
 const pair=await promisify(crypto.generateKeyPair)('ec',{namedCurve:'prime256v1'});
 assert.equal(pair.publicKey.type,'public');
 assert.equal(pair.privateKey.type,'private');
});
