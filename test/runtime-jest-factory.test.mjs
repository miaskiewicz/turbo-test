import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import crypto from 'node:crypto';
import {constants as bufferLimits} from 'node:buffer';
import {createRequire} from 'node:module';
import * as chai from 'chai';
const require=createRequire(import.meta.url);
const read=name=>fs.readFileSync(new URL('../src/'+name,import.meta.url),'utf8');
function source() {
 const fragments=new Map([...read('runtime_sources.rs').matchAll(/"(\/\* __TT_[A-Z0-9_]+__ \*\/)",\s*include_str!\("([^"]+)"\)/g)].map(match=>[match[1],read(match[2])]));
 fragments.set('/* __TT_NODE_BUFFER_LIMITS__ */',`MAX_LENGTH:${bufferLimits.MAX_LENGTH},MAX_STRING_LENGTH:${bufferLimits.MAX_STRING_LENGTH}`);
 let result=read('runtime.js');for(const [marker,fragment]of fragments)result=result.replaceAll(marker,()=>fragment);
 assert.equal(result.includes('/* __TT_'),false);return result;
}
function context(jestMode) {
 const realm=vm.createContext({TextEncoder,TextDecoder,__ttLoadChai:()=>chai,log(){},__ttWrite(){},
  __ttRandomBytes:length=>new Uint8Array(crypto.randomBytes(length)),__ttRunMicrotasks(){}});
 vm.runInContext(source(),realm,{timeout:3000});realm.__ttJestProject=jestMode;
 realm.__ttImportActual=(_directory,specifier)=>require(specifier);
 const mocks=new Map();realm.__ttDir='/fixture';realm.__ttEntryDir='/fixture';
 realm.__ttResolveSpec=(_directory,specifier)=>specifier;realm.__ttRequireResolve=(_directory,specifier)=>specifier;
 realm.__ttUnmock=(_directory,specifier)=>mocks.delete(specifier);
 realm.__ttRegisterMock=(_directory,specifier,value)=>mocks.set(specifier,value);
 realm.__nativeRequire=(_directory,specifier)=>{
  const value=mocks.get(specifier),error=realm.__ttMockFactoryError(value);
  if(error!==undefined)throw error;return value;
 };
 realm.require=realm.__mkRequire('/fixture',false,'/fixture/factory.test.cjs');return realm;
}
for(const [name,jestMode,count]of [['factory',true,8],['interop-controls',true,4]]) {
 test(name+' preserves its framework-specific mock semantics',async()=>{
  const realm=context(jestMode),cases=[];realm.test=(name,body)=>cases.push([name,body]);
  vm.runInContext(fs.readFileSync(new URL('../tests/data/jest_factory_review/'+name+'.test.cjs',import.meta.url),'utf8'),realm);
  assert.equal(cases.length,count);
  for(const [name,body]of cases)await assert.doesNotReject(async()=>body(),name);
 });
}
