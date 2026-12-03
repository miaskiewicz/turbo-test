'use strict';
const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
const source=fs.readFileSync(process.env.TT_RUNTIME_SOURCE||path.join(__dirname,'../src/runtime.js'),'utf8');
const start=source.indexOf('function __ttJestImportStarBinding(');
const end=source.indexOf('// TypeScript\'s explicit esModuleInterop:false',start);
assert.ok(start>=0&&end>start,'load the production import-star helpers');
const realm=vm.createContext({});
vm.runInContext(source.slice(start,end)+';globalThis.star=__ttJestImportStar;',realm);
const star=realm.star;
test('unmarked objects and functions receive independent namespaces with raw defaults',()=>{
 for(const mod of [{answer:42},function mockFunction(){return 42}]){
  const namespace=star(mod);assert.notEqual(namespace,mod);assert.equal(typeof namespace,'object');
  assert.equal(namespace.default,mod);assert.notEqual(star(mod),namespace);
  assert.equal(Object.hasOwn(mod,'default'),false);
 }
});
test('marked exports retain their exact identity and explicit default',()=>{
 const fn=()=>42,mod={__esModule:true,default:fn,named:42};assert.equal(star(mod),mod);assert.equal(star(mod).default,fn);
});
test('an unmarked own default never replaces the namespace whole-module default',()=>{
 const fn=()=>42,mod={default:fn,named:42};const namespace=star(mod);
 assert.equal(namespace.default,mod);assert.equal(mod.default,fn);assert.equal(namespace.named,42);
});
test('named bindings remain live and immutable descriptors stay immutable',()=>{
 const mod={named:1};Object.defineProperty(mod,'constant',{value:7,writable:false,enumerable:false,configurable:false});
 const namespace=star(mod);mod.named=2;assert.equal(namespace.named,2);assert.equal(namespace.constant,7);
 const descriptor=Object.getOwnPropertyDescriptor(namespace,'constant');assert.equal(descriptor.writable,false);assert.equal(descriptor.configurable,false);
 assert.equal(Object.getOwnPropertyDescriptor(namespace,'default').enumerable,true);
 assert.equal(star(null).default,null);assert.equal(star(undefined).default,undefined);
});
