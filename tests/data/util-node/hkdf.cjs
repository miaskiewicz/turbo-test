const testCase=globalThis.test||require('node:test');
const assert=require('node:assert/strict');
const crypto=require('node:crypto');
const hex=(bytes)=>Buffer.from(bytes).toString('hex');
testCase('hkdfSync matches the RFC 5869 vectors and returns an ArrayBuffer',()=>{
 const okm=crypto.hkdfSync('sha256',Buffer.alloc(22,11),Buffer.from('000102030405060708090a0b0c','hex'),Buffer.from('f0f1f2f3f4f5f6f7f8f9','hex'),42);
 assert.ok(okm instanceof ArrayBuffer);
 assert.equal(hex(okm),'3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865');
 assert.equal(hex(crypto.hkdfSync('sha256',Buffer.alloc(22,11),'','',42)),'8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8');
 assert.equal(Buffer.from(crypto.hkdfSync('sha256','key','salt','info',8)).length,8);
});
testCase('hkdfSync digests, input types and chaining over several blocks',()=>{
 assert.equal(hex(crypto.hkdfSync('sha1',Buffer.alloc(11,11),Buffer.from('000102030405060708090a0b0c','hex'),Buffer.from('f0f1f2f3f4f5f6f7f8f9','hex'),42)),'085a01ea1b10f36933068b56efa5ad81a4f14b822f5b091568a9cdd4f155fda2c22e422478d305f3f896');
 assert.equal(hex(crypto.hkdfSync('MD5','k','s','i',40)),'d50502fda155ff8fae67b5bd3cb6823b6c599054a1861f5bb39e948c378a5bf22e71c8e4f41a8d41');
 const text=hex(crypto.hkdfSync('sha256','ikm','salt','info',70));
 assert.equal(hex(crypto.hkdfSync('sha256',new Uint8Array(Buffer.from('ikm')).buffer,new DataView(new Uint8Array(Buffer.from('salt')).buffer),Buffer.from('info'),70)),text);
 assert.equal(crypto.hkdfSync('sha256','k','s','i',255*32).byteLength,255*32);
});
testCase('hkdfSync throws the errors Node does',()=>{
 assert.throws(()=>crypto.hkdfSync('sha256','k','s','i',255*32+1),{code:'ERR_CRYPTO_INVALID_KEYLEN',name:'RangeError'});
 assert.throws(()=>crypto.hkdfSync('sha1','k','s','i',255*20+1),{code:'ERR_CRYPTO_INVALID_KEYLEN'});
 assert.throws(()=>crypto.hkdfSync('sha256','k','s','i',-1),{code:'ERR_OUT_OF_RANGE'});
 assert.throws(()=>crypto.hkdfSync('sha256','k','s','i',1.5),{code:'ERR_OUT_OF_RANGE'});
 assert.throws(()=>crypto.hkdfSync('sha256','k','s','i','8'),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.hkdfSync('sha256','k','s','i',0),{message:'HKDF derivation failed'});
 assert.throws(()=>crypto.hkdfSync('sha256',5,'s','i',8),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.hkdfSync('sha256','k',5,'i',8),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.hkdfSync('sha256','k','s',{},8),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.hkdfSync('sha256','k','s','i'.repeat(1025),8),{code:'ERR_OUT_OF_RANGE'});
 assert.equal(crypto.hkdfSync('sha256','k','s','i'.repeat(1024),8).byteLength,8);
 assert.throws(()=>crypto.hkdfSync(5,'k','s','i',8),{name:'TypeError',code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.hkdfSync('nope','k','s','i',8),{name:'TypeError',code:'ERR_CRYPTO_INVALID_DIGEST',message:'Invalid digest: nope'});
 assert.throws(()=>crypto.hkdfSync('sha512','k','s','i',8),{code:'ERR_FEATURE_UNAVAILABLE_ON_PLATFORM'});
});
testCase('hkdf callback form delivers the ArrayBuffer asynchronously',async()=>{
 const expected=hex(crypto.hkdfSync('sha256','key','salt','info',16));
 let sync=true;
 const derived=await new Promise((resolve,reject)=>{
  crypto.hkdf('sha256','key','salt','info',16,(error,bytes)=>error?reject(error):resolve(bytes));
  sync=false;
 });
 assert.equal(sync,false);
 assert.ok(derived instanceof ArrayBuffer);
 assert.equal(hex(derived),expected);
 assert.throws(()=>crypto.hkdf('sha256','k','s','i',8),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>crypto.hkdf('sha256','k','s','i',-1,()=>{}),{code:'ERR_OUT_OF_RANGE'});
});
