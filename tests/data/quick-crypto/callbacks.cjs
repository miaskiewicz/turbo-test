const testCase=globalThis.test||require('node:test');
const assert=require('node:assert/strict');
const crypto=require('node:crypto');
const {promisify}=require('node:util');
testCase('crypto callbacks defer successful supported native results',async()=>{
 let sync=true;
 const pair=new Promise((resolve,reject)=>crypto.generateKeyPair('ec',{namedCurve:'prime256v1'},(error,publicKey,privateKey)=>{try{assert.equal(sync,false);assert.equal(error,null);assert.equal(publicKey.type,'public');assert.equal(privateKey.type,'private');resolve({publicKey,privateKey});}catch(e){reject(e)}}));
 sync=false;
 const keys=await pair;
 const data=Buffer.from('callback crypto');
 assert.equal(crypto.verify('sha256',data,keys.publicKey,crypto.sign('sha256',data,keys.privateKey)),true);
});
testCase('promisify crypto keypair preserves Node named tuple and PBKDF2 buffer',async()=>{
 const pair=await promisify(crypto.generateKeyPair)('ec',{namedCurve:'prime256v1'});
 assert.deepEqual(Object.keys(pair).sort(),['privateKey','publicKey']);
 assert.equal(pair.publicKey.type,'public');assert.equal(pair.privateKey.type,'private');
 const bytes=await promisify(crypto.pbkdf2)('password','salt',1,20,'sha1');
 assert.equal(Buffer.isBuffer(bytes),true);assert.equal(bytes.toString('hex'),'0c60c80f961f0e71f3a9b524af6012062fe037a6');
});
testCase('callback crypto validates arguments synchronously',()=>{
 assert.throws(()=>crypto.generateKeyPair('ec',{namedCurve:'prime256v1'}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.pbkdf2('p','s',0,8,'sha1',()=>{}),{code:'ERR_OUT_OF_RANGE'});
 assert.throws(()=>crypto.pbkdf2('p','s','1',8,'sha1',()=>{}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.pbkdf2('p','s',1,8,'sha1'),{code:'ERR_INVALID_ARG_TYPE'});
});
testCase('promisify forwards the calling receiver and synchronous errors',async()=>{
 const target={value:42,method:promisify(function(callback){callback(null,this.value)})};
 assert.equal(await target.method(),42);
 const error=new Error('original');await assert.rejects(promisify(()=>{throw error})(),e=>e===error);
});
