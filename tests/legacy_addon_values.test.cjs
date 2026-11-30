'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const create = require('../src/legacy_addon_values.cjs');
function pair() { return [create({origin:'guest'}), create({origin:'worker'})]; }
test('one argument graph preserves aliases, cycles and null prototypes', () => {
 const [a,b]=pair(); const item=Object.create(null); item.value=1; item.self=item;
 const [left,right]=b.decodeMany(a.encodeMany([item,item]));
 assert.equal(left,right); assert.equal(left.self,left); assert.equal(Object.getPrototypeOf(left),null);
});
test('copies sparse arrays and exact data descriptors without reading getters', () => {
 const [a,b]=pair(); const value=[]; value[3]=value;
 Object.defineProperty(value,'hidden',{value:42,writable:false,enumerable:false,configurable:false});
 const result=b.decode(a.encode(value)); assert.equal(result.length,4); assert.equal(0 in result,false); assert.equal(result[3],result);
 assert.deepEqual(Object.getOwnPropertyDescriptor(result,'hidden'),Object.getOwnPropertyDescriptor(value,'hidden'));
});
test('unique, global and well-known symbols retain identity across messages and round trips', () => {
 const [a,b]=pair(); const unique=Symbol('x'), other=Symbol('x');
 const one=b.decode(a.encode(unique)); assert.equal(b.decode(a.encode(unique)),one); assert.notEqual(b.decode(a.encode(other)),one);
 assert.equal(a.decode(b.encode(one)),unique); assert.equal(b.decode(a.encode(Symbol.for('k'))),Symbol.for('k'));
 assert.equal(b.decode(a.encode(Symbol.iterator)),Symbol.iterator);
 const obj={[unique]:unique}; const copy=b.decode(a.encode(obj)); assert.equal(copy[one],one);
});
test('graph budgets and malformed references fail rather than changing identity', () => {
 const a=create({origin:'a',maxObjects:2}); assert.throws(()=>a.encode({a:{b:{}}}),/limit/);
 const [,b]=pair(); assert.throws(()=>b.decode({type:'graph',roots:[{node:3}],nodes:[]}),/node/);
 assert.throws(()=>b.decode({type:'number',value:'not-number'}),/number/);
});
test('binary copies share graph identity and preserve bytes', () => {
 const [a,b]=pair(); const bytes=Buffer.from([0,255,42]); const [x,y]=b.decodeMany(a.encodeMany([bytes,bytes]));
 assert.equal(x,y); assert.deepEqual([...x],[0,255,42]); assert.notEqual(x,bytes);
});
test('accessor functions use reference hooks without invoking the getter', () => {
 let reads=0; const getter=()=>{reads++;return 7;}; const funcs=new Map([[getter,1]]);
 const a=create({origin:'a',encodeReference:v=>typeof v==='function'?{fn:funcs.get(v)}:undefined});
 const b=create({origin:'b',decodeReference:w=>Object.hasOwn(w,'fn')?getter:undefined});
 const x={}; Object.defineProperty(x,'x',{get:getter,enumerable:true}); const copy=b.decode(a.encode(x));
 assert.equal(reads,0); assert.equal(Object.getOwnPropertyDescriptor(copy,'x').get,getter); assert.equal(copy.x,7);assert.equal(reads,1);
});
test('oversized and forged array lengths cannot bypass copy bounds',()=>{
 const [a,b]=pair();const sparse=[];sparse.length=10001;assert.throws(()=>a.encode(sparse),/limit/);
 const wire=a.encode([]);wire.nodes[0].properties.push(['99999',{value:1,writable:true,enumerable:true,configurable:true}]);assert.throws(()=>b.decode(wire),/array/);
});
test('graphcopy never executes getters and refuses opaque class copies',()=>{
 const [a]=pair();let reads=0;const object={get value(){reads++;return 1;}};
 assert.throws(()=>a.encode(object),/callback reference/);assert.equal(reads,0);
 class NativeLike {}assert.throws(()=>a.encode(new NativeLike()),/remote reference/);
});
test('deep snapshots preserve cycles even when normal results use remote references',()=>{
 const original={};original.self=original;const getter=()=>42;original.getter=getter;
 const ids=new Map();let next=1;
 const sender=create({origin:'worker',encodeReference(value,context){
  if(context.copy && typeof value!=='function')return undefined;
  if(!ids.has(value))ids.set(value,next++);return{remote:ids.get(value)};
 }});
 const receiver=create({origin:'guest',decodeReference:wire=>[...ids].find(([,id])=>id===wire.remote)?.[0]});
 const result=receiver.decode(sender.encodeCopyDeep(original));assert.notEqual(result,original);assert.equal(result.self,result);assert.equal(result.getter,getter);
});
test('incoming graph depth and field budgets are enforced without confusing cycles for nesting',()=>{
 const [,b]=pair();const nodes=Array.from({length:66},(_,i)=>({kind:'object',prototype:null,extensible:true,properties:i===65?[]:[['next',{value:{node:i+1},writable:true,enumerable:true,configurable:true}]]}));
 assert.throws(()=>b.decode({type:'graph',roots:[{node:0}],nodes}),/nesting/);
 const [a]=pair();const self={};self.self=self;assert.equal(b.decode(a.encode(self)).self.self.self!==undefined,true);
});
test('session reset cannot alias an old remote unique symbol with a fresh worker symbol',()=>{
 const [guest,worker]=pair();const old=guest.decode(worker.encode(Symbol('same')));guest.clear();worker.clear();
 const native=Symbol('same'), fresh=guest.decode(worker.encode(native));assert.notEqual(old,fresh);
 assert.notEqual(worker.decode(guest.encode(old)),native);
});

test('later Array.prototype.map overrides do not corrupt the captured wire codec',()=>{
 const [a,b]=pair();const original=Array.prototype.map;
 try{Array.prototype.map=()=>{throw Error('addon override');};const result=b.decode(a.encode({value:[1,2]}));assert.equal(result.value[1],2);}
 finally{Array.prototype.map=original;}
});
