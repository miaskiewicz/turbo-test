const test = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const {promisify}=require('node:util');
test('promisify uses internal call, not own call property', async()=>{
 const fn = function(callback) { callback(null, 42); };
 fn.call = null;
 assert.equal(await Reflect.apply(promisify(fn), {answer:42}, []), 42);
});
test('promisify keeps its intrinsic call when public Reflect.apply is replaced', async()=>{
 const apply=Reflect.apply;
 let outcome;
 try {
  Reflect.apply=null;
  outcome=promisify(callback=>callback(null,42))();
 } finally {Reflect.apply=apply;}
 assert.equal(await outcome,42);
});
