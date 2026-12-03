'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const {isNativeError,isPromise} = require('node:util').types;
const values = require('../src/legacy_addon_values.cjs');
const source = fs.readFileSync(require('node:path').join(__dirname,'../src/node_legacy_addon_async.js'),'utf8');
function service(extra = {}) {
  const context = vm.createContext({__ttLegacyIsNativeError:isNativeError,__ttIsPromise:isPromise,setTimeout:()=>1,clearTimeout(){}});
  vm.runInContext(source,context);
  const codec = values({origin:'guest'}), references = new Map(), sent = [];
  const api = context.__ttCreateLegacyAsync({
    request:frame=>{sent.push(frame);return true}, encode:value=>isPromise(value)?{type:'guestPromise',id:1}:codec.encode(value),decode:codec.decode,decodeMany:codec.decodeMany,
    entry(){},reference:id=>references.get(id),remember:(wire,value)=>references.set(wire.ref,value),invalidate:failure=>{throw failure},...extra,
  });
  return {api,codec,sent,context};
}
test('guest callback exceptions preserve primitives and recognize Errors from other realms',()=>{
  const {api,codec}=service();
  const id=api.registerCallback(()=>{throw 42});
  const frame={event:'callback',call:1,callback:id,args:codec.encodeMany([]),receiver:codec.encode(undefined)};
  const response=JSON.parse(api.event(JSON.stringify(frame)));
  assert.equal(response.ok,false);assert.equal(codec.decode(response.thrown),42);
  const foreign=vm.runInNewContext('Object.assign(new TypeError("foreign"),{code:"E_FOREIGN"})');
  frame.callback=api.registerCallback(()=>{throw foreign});
  const rejected=JSON.parse(api.event(JSON.stringify(frame)));
  assert.equal(Object.hasOwn(rejected,'thrown'),false);assert.equal(rejected.error.name,'TypeError');
  assert.equal(rejected.error.code,'E_FOREIGN');assert.match(rejected.error.stack,/foreign/);
});
test('guest Promise rejection preserves symbol identity and reconstructed Error brand',async()=>{
  const {api,codec}=service();
  const pending=api.promiseReference({ref:1,kind:'promise'}), symbol=Symbol.for('guest-rejection');
  const checked=assert.rejects(pending,error=>error===symbol);
  api.event(JSON.stringify({event:'settle',ref:1,ok:false,error:{message:'fallback'},thrown:codec.encode(symbol)}));
  await checked;
  const foreign=vm.runInNewContext('new RangeError("range")');
  const reconstructed=api.failureValue({error:{name:foreign.name,message:foreign.message,stack:foreign.stack}});
  assert.equal(isNativeError(reconstructed),true);assert.equal(reconstructed.name,'RangeError');
});

test('Promise callback result bypasses plain-object owner preparation',()=>{
 let prepared=false;
 const {api,codec}=service({prepareValue:()=>{prepared=true;throw new Error('ordinary owners only')}});
 const id=api.registerCallback(async()=>42);
 const frame={event:'callback',call:1,callback:id,args:codec.encodeMany([]),receiver:codec.encode(undefined)};
 const response=JSON.parse(api.event(JSON.stringify(frame)));
 assert.equal(prepared,false);assert.equal(response.ok,true);
});
