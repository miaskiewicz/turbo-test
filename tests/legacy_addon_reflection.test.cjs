'use strict';
const {test}=require('node:test');const assert=require('node:assert/strict');
const values=require('../src/legacy_addon_values.cjs');
const reflection=require(process.env.TT_REFLECTION_BASELINE || '../src/legacy_addon_reflection.cjs');
const owners=require('../src/legacy_addon_owners.cjs');
function remote(original,kind='object') {
 const objects=new Map(), ids=new WeakMap(), proxies=new Map(), back=new WeakMap(); let next=1;
 let guest;
 const worker=values({origin:'worker',encodeReference(value){if(value && (typeof value==='object'||typeof value==='function')) {if(!ids.has(value)){ids.set(value,next);objects.set(next++,value);}return {ref:ids.get(value),kind:typeof value==='function'?'function':Array.isArray(value)?'array':'object',constructible:typeof value==='function'?reflection(worker).isConstructible(value):undefined};}},decodeReference:wire=>objects.get(wire.ref)});
 const server=reflection(worker);
 guest=values({origin:'guest',encodeReference:value=>back.get(value),decodeReference(wire){if(!wire.ref)return undefined;if(!proxies.has(wire.ref)){const p=reflection(guest).proxy({kind:wire.kind,constructible:wire.constructible},(method,args)=>server.execute(objects.get(wire.ref),method,args));proxies.set(wire.ref,p);back.set(p,wire);}return proxies.get(wire.ref);}});
 return guest.decode(worker.encode(original));
}
test('remote properties enumerate, preserve descriptors and symbols without proxy invariant errors',()=>{
 const key=Symbol('x'), source={visible:1,[key]:2};Object.defineProperty(source,'fixed',{value:{a:42},enumerable:true});
 const proxy=remote(source);assert.deepEqual(Object.keys(proxy),['visible','fixed']);
 const keys=Reflect.ownKeys(proxy);assert.equal(typeof keys[2],'symbol');assert.equal(proxy[keys[2]],2);
 const desc=Object.getOwnPropertyDescriptor(proxy,'fixed');assert.equal(desc.configurable,false);assert.equal(proxy.fixed,desc.value);
 Object.defineProperty(proxy,'new',{value:3,writable:true,configurable:true});assert.equal(source.new,3);
});
test('remote arrays, functions, sealed and frozen values respect ECMAScript invariants',()=>{
 const array=remote(Object.freeze([1,2]),'array');assert.equal(Array.isArray(array),true);assert.deepEqual(Reflect.ownKeys(array),['0','1','length']);assert.equal(Object.isFrozen(array),true);assert.equal(array[0],1);
 function Example(x){this.x=x;}const fn=remote(Example,'function');assert.equal(Reflect.ownKeys(fn).includes('prototype'),true);assert.equal(new fn(7).x,7);
 const source={a:1};const object=remote(source);assert.equal(Object.preventExtensions(object),object);assert.equal(Object.isExtensible(source),false);delete object.a;assert.deepEqual(Reflect.ownKeys(object),[]);
});
function ownerPair() {
 const callbacks=new Map();let next=1,leftOwner,rightOwner;
 const left=values({origin:'guest',encodeReference:v=>leftOwner?.encodeReference(v),decodeReference:w=>leftOwner?.decodeReference(w)});
 const right=values({origin:'worker',encodeReference:v=>rightOwner?.encodeReference(v),decodeReference:w=>rightOwner?.decodeReference(w)});
 const registry={registerCallback(fn,options){assert.equal(options.wire,true);callbacks.set(next,fn);return next++;},releaseCallback(id){callbacks.delete(id);},invokeCallback(id,arg){const fn=callbacks.get(id);if(!fn)throw Error('released');return fn(arg);}};
 leftOwner=owners(left,reflection(left),registry,{origin:'guest'});rightOwner=owners(right,reflection(right),registry,{origin:'worker'});
 return {left,right,leftOwner,rightOwner};
}
test('local receiver graphs retain original identity, nested aliasing and mutations across calls',()=>{
 const {left,right,leftOwner}=ownerPair();const child={value:1};const original={child,again:child};original.self=original;
 leftOwner.registerGraph(original);const [receiver,arg,deep]=right.decodeMany(left.encodeMany([original,original,child]));
 assert.equal(receiver,arg);assert.equal(receiver.child,deep);assert.equal(receiver.child,receiver.again);assert.equal(receiver.self,receiver);
 receiver.child.value=9;assert.equal(original.child.value,9);Object.defineProperty(receiver,'extra',{value:42,enumerable:false});assert.equal(original.extra,42);
 assert.equal(left.decode(right.encode(receiver)),original);assert.equal(leftOwner.release(original),true);assert.throws(()=>receiver.child,/released/);
 leftOwner.registerGraph(original);assert.notEqual(right.decode(left.encode(original)),receiver);
});
test('released owner references cannot return cached frozen properties',()=>{
 const {left,right,leftOwner,rightOwner}=ownerPair();const value=Object.freeze({x:1});leftOwner.registerGraph(value);
 const wire=leftOwner.encodeReference(value);const proxy=right.decode(left.encode(value));Object.getOwnPropertyDescriptor(proxy,'x');
 leftOwner.release(value);rightOwner.invalidate(wire);assert.throws(()=>proxy.x,/released/);
});
test('failed local receiver registration does not retain partial owner graphs',()=>{
 const {leftOwner}=ownerPair();const value={bad:Buffer.from([1])};assert.throws(()=>leftOwner.registerGraph(value),/ordinary/);
 assert.equal(leftOwner.encodeReference(value),undefined);
});
test('owner session reset invalidates old proxies without aliasing fresh ids',()=>{
 const {left,right,leftOwner,rightOwner}=ownerPair();const value={x:1};leftOwner.registerGraph(value);
 const proxy=right.decode(left.encode(value));rightOwner.clear();leftOwner.clear();
 assert.throws(()=>right.encode(proxy),/released/);assert.throws(()=>proxy.x,/released/);
 leftOwner.registerGraph(value);const fresh=right.decode(left.encode(value));assert.notEqual(fresh,proxy);assert.equal(fresh.x,1);
});
test('real libxmljs2 native objects preserve methods, descriptors and prototype identity', {skip:!process.env.TT_LEGACY_REAL_ADDON},()=>{
 const xml=require(process.env.TT_LEGACY_REAL_ADDON), bridge=remote(xml);
 const doc=bridge.parseXml('<root><item code="a"/><item code="b"/></root>');
 assert.equal(doc.root().name(),'root');assert.equal(doc.root().doc(),doc);
 assert.equal(Object.getPrototypeOf(doc),bridge.Document.prototype);
 assert.equal(doc instanceof bridge.Document,true);
 assert.deepEqual(Object.keys(doc),['errors']);
 const items=doc.find('//item');assert.equal(items.length,2);assert.equal(items[0].attr('code').value(),'a');
 items[0].attr('code','changed');assert.equal(doc.get('//item').attr('code').value(),'changed');
 Object.defineProperty(doc,'receipt',{value:'verified',enumerable:true});
 assert.equal(doc.receipt,'verified');assert.equal(Object.getOwnPropertyDescriptor(doc,'receipt').configurable,false);
});

test('locked copied descriptor values and custom prototypes refuse before remote mutation',()=>{
 const source={}, proxy=remote(source), local={x:1};
 let error;try{Object.defineProperty(proxy,'locked',{value:local,configurable:false,writable:false});}catch(e){error=e;}
 assert.equal(Object.hasOwn(source,'locked'),false);assert.match(error.message,/owner.reference/);
 const proto={marker:1};assert.throws(()=>Object.setPrototypeOf(proxy,proto),/owner.reference/);assert.equal(Object.getPrototypeOf(source),Object.prototype);
});
test('real NAN native fixture metadata remains usable through reflection', {skip:!process.env.TT_LEGACY_NATIVE_FIXTURE},()=>{
 const native=remote(require(process.env.TT_LEGACY_NATIVE_FIXTURE));const object=native.createObject();
 assert.equal(object.value,7);assert.equal(object.self,object);assert.equal(object.receiver(),object);
 assert.equal(Object.getOwnPropertyDescriptor(object,'hidden').enumerable,false);assert.equal(object.hidden,9);
 assert.equal(object.echo(object),object);
});

test('function new-target behavior matches constructibility without executing the function',()=>{
 let calls=0;const arrow=()=>{calls++;};const proxy=remote(arrow,'function');
 assert.throws(()=>Reflect.construct(function(){},[],proxy),TypeError);assert.equal(calls,0);
 const regular=function(){};const constructor=remote(regular,'function');assert.equal(Object.getPrototypeOf(Reflect.construct(function(){},[],constructor)),constructor.prototype);
 const marker=()=>{};Object.defineProperty(marker,'prototype',{get(){throw Error('prototype getter executed')}});
 assert.equal(reflection(values()).isConstructible(marker),false);
});
test('owner getters return live references instead of mutable copies',()=>{
 const {left,right,leftOwner}=ownerPair();const retained={x:1}, original={get value(){return retained;}};
 leftOwner.registerGraph(original);const receiver=right.decode(left.encode(original));receiver.value.x=7;
 assert.equal(retained.x,7);assert.equal(left.decode(right.encode(receiver.value)),retained);
});
test('locked owner-backed descriptors and prototype changes preserve SameValue identity',()=>{
 const local={n:1}, getter=function(){return this.value;}, source={value:42};const originals=new Map([[local,1],[getter,2]]);let proxy;
 const encodeKnown=value=>originals.has(value)?{owner:originals.get(value)}:undefined;
 const decodeKnown=wire=>[...originals].find(([,id])=>id===wire.owner)?.[0];
 const guest=values({origin:'guest',encodeReference:value=>value===proxy?{root:true}:encodeKnown(value),decodeReference:wire=>wire.root?proxy:decodeKnown(wire)});
 const worker=values({origin:'worker',encodeReference:value=>value===source?{root:true}:encodeKnown(value),decodeReference:wire=>wire.root?source:decodeKnown(wire)});
 const server=reflection(worker);proxy=reflection(guest).proxy({kind:'object'},(method,args)=>server.execute(source,method,args));
 Object.defineProperty(proxy,'fixed',{value:local,configurable:false,writable:false});assert.equal(proxy.fixed,local);assert.equal(Object.getOwnPropertyDescriptor(proxy,'fixed').value,local);
 Object.defineProperty(proxy,'accessor',{get:getter,configurable:false});assert.equal(proxy.accessor,42);assert.equal(Object.getOwnPropertyDescriptor(proxy,'accessor').get,getter);
 Object.setPrototypeOf(proxy,local);assert.equal(Object.getPrototypeOf(proxy),local);Object.freeze(proxy);assert.equal(proxy.fixed,local);
});
test('invalidating foreign owners reclaims reference budget while old proxies stay invalid',()=>{
 const callbacks=new Map();let next=1,leftOwner,rightOwner;
 const left=values({origin:'guest',encodeReference:v=>leftOwner?.encodeReference(v),decodeReference:w=>leftOwner?.decodeReference(w)});
 const right=values({origin:'worker',encodeReference:v=>rightOwner?.encodeReference(v),decodeReference:w=>rightOwner?.decodeReference(w)});
 const api={registerCallback(fn){callbacks.set(next,fn);return next++;},releaseCallback(id){callbacks.delete(id);},invokeCallback(id,arg){return callbacks.get(id)(arg);}};
 leftOwner=owners(left,reflection(left),api,{origin:'guest',maxReferences:2});rightOwner=owners(right,reflection(right),api,{origin:'worker',maxReferences:2});
 const stale=[];
 for(let i=0;i<5;i++){const value={i};leftOwner.registerGraph(value);const wire=leftOwner.encodeReference(value);stale.push(right.decode(left.encode(value)));leftOwner.release(value);rightOwner.invalidate(wire);}
 for(const proxy of stale)assert.throws(()=>proxy.i,/released/);
});

test('ordinary receiver prototypes can explicitly retain the Object constructor',()=>{
 const {left,right,leftOwner}=ownerPair();
 const prototype={constructor:Object,marker:7};
 const value=Object.assign(Object.create(prototype),{value:42});
 leftOwner.registerGraph(value);
 const proxy=right.decode(left.encode(value));
 assert.equal(proxy.value,42);assert.equal(Object.getPrototypeOf(proxy).constructor,Object);
 proxy.value=43;assert.equal(value.value,43);
 assert.equal(left.decode(right.encode(proxy)),value);
});
test('owner prototype constructor checks do not invoke getters or admit default class instances',()=>{
 const {leftOwner}=ownerPair();class NativeLike {}
 assert.throws(()=>leftOwner.registerGraph(new NativeLike()),/ordinary/);
 assert.throws(()=>leftOwner.registerGraph(new Date()),/ordinary/);
 let reads=0;const prototype={get constructor(){reads++;return Object}};
 assert.throws(()=>leftOwner.registerGraph(Object.create(prototype)),/ordinary/);assert.equal(reads,0);
});
