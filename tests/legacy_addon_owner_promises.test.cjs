'use strict';
const {test}=require('node:test');const assert=require('node:assert/strict');
const vm=require('node:vm');const path=require('node:path');const {isPromise}=require('node:util').types;
const root=process.env.TT_OWNER_SOURCE || path.join(__dirname,'../src');
const createOwners=require(root+'/legacy_addon_owners.cjs');
const createValues=require(root+'/legacy_addon_values.cjs');
const createReflection=require(root+'/legacy_addon_reflection.cjs');
function owner(origin) {
 let owners;let next=1;const callbacks=new Map();
 const codec=createValues({origin,encodeReference(value){if(isPromise(value))return {type:'guestPromise',id:1};return owners?.encodeReference(value);},decodeReference:wire=>owners?.decodeReference(wire)});
 const api={registerCallback(fn){const id=next++;callbacks.set(id,fn);return id;},releaseCallback(id){callbacks.delete(id);}};
 owners=createOwners(codec,createReflection(codec),api,{origin,isPromise});
 return {get(value){const receiver={get value(){return value}};owners.registerGraph(receiver);const wire=owners.encodeReference(receiver);return callbacks.get(wire.callback)({method:'get',args:codec.encodeMany(['value',receiver])});}};
}
for(const origin of ['guest','worker']) {
 test(origin+' owners use genuine Promise brand across realms and prototype changes',()=>{
  const api=owner(origin),foreign=vm.runInNewContext('Promise.resolve(42)');
  assert.equal(foreign instanceof Promise,false);
  assert.deepEqual(api.get(foreign).roots,[{type:'guestPromise',id:1}]);
  const altered=Promise.resolve(43);Object.setPrototypeOf(altered,Object.prototype);
  assert.equal(altered instanceof Promise,false);
  assert.deepEqual(api.get(altered).roots,[{type:'guestPromise',id:1}]);
 });
 test(origin+' owners do not treat Promise-prototype spoof or arbitrary thenable as Promise',()=>{
  const api=owner(origin),spoof=Object.create(Promise.prototype);assert.equal(spoof instanceof Promise,true);assert.equal(isPromise(spoof),false);
  assert.throws(()=>api.get(spoof),/ordinary|native or class/);
  let called=0;const thenable={then(){called++;}};const encoded=api.get(thenable);
  assert.equal(called,0);assert.equal(encoded.roots[0].type,'localObject');
 });
}
