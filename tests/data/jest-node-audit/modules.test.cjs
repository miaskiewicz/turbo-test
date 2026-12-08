const probe = require('./probe.cjs');
const vm = require('node:vm');
for (const name of ['fs','fs/promises','path','util','assert/strict','buffer','stream','stream/promises','stream/consumers','console','http','https','net','crypto','vm']) {
  probe('builtin identity: '+name, () => require(name) === require('node:'+name));
}
probe('stream constructor and promises identity', () => {
 const stream=require('node:stream'); return [require('node:stream/promises')===stream.promises, require('node:buffer').Buffer===Buffer];
});
for (const name of ['array','object','null','string','number','boolean','bom','proto']) {
 probe('nested JSON: '+name, () => {
  const direct=require('./json/'+name+'.json');
  const nested=require('./json/'+name+'.cjs');
  return {same:direct===nested, value:nested, protoOwn:direct!==null && typeof direct==='object' && Object.hasOwn(direct,'__proto__')};
 });
}
probe('JSON resetModules reloads dependency values', () => {
 const first=require('./json/object.json');first.changed=true;
 jest.resetModules();const second=require('./json/object.json');
 return {same:first===second, changed:Object.hasOwn(second,'changed')};
});
probe('VM compileFunction contextExtensions', () => vm.compileFunction('return injected',[],{contextExtensions:[{injected:17}]})());
probe('VM compileFunction parsingContext', () => vm.compileFunction('return seed',[],{parsingContext:vm.createContext({seed:29})})());
probe('VM compileFunction cached data', () => {
 const fn=vm.compileFunction('return 42',[],{produceCachedData:true});
 return {value:fn(),produced:fn.cachedDataProduced,bytes:fn.cachedData instanceof Uint8Array && fn.cachedData.length>0};
});
probe('VM import without hook rejects', () => probe.error(()=>vm.compileFunction('return import("node:path")')()));
probe('VM custom import callback', async () => {
 const ns=await import('node:path');let calls=0;
 const fn=vm.compileFunction('return import("audit:virtual")',[],{importModuleDynamically:async()=>{calls++;return ns;}});
 const result=await fn();return {calls,basename:result.basename('/a/b')};
});
for(const [name,options] of [
 ['null',null],['array',[]],['extensions array',{contextExtensions:42}],
 ['cachedData type',{cachedData:42}],['produceCachedData type',{produceCachedData:'yes'}],['parsingContext type',{parsingContext:{}}],
 ['import callback type',{importModuleDynamically:42}],['filename type',{filename:42}]
])probe('VM validates '+name,()=>probe.error(()=>vm.compileFunction('return 42',[],options)));
probe('VM cache round trip and rejection',()=>{
 const first=vm.compileFunction('return x+1',['x'],{produceCachedData:true});
 const second=vm.compileFunction('return x+1',['x'],{cachedData:first.cachedData});
 const invalid=vm.compileFunction('return 42',[],{cachedData:Buffer.from('bad cache')});
 return {value:second(3),buffer:Buffer.isBuffer(first.cachedData),rejected:second.cachedDataRejected,invalidRejected:invalid.cachedDataRejected,invalidValue:invalid()};
});
probe('VM parsing context stays live across calls',()=>{
 const sandbox=vm.createContext({seed:1});const fn=vm.compileFunction('seed += step; return seed',['step'],{parsingContext:sandbox});
 const first=fn(2);sandbox.seed=10;const second=fn(3);return {first,second,seed:sandbox.seed,length:fn.length};
});
probe('VM extensions update their objects',()=>{const extension={value:1};const fn=vm.compileFunction('value += 2; return value',[],{contextExtensions:[extension]});return {value:fn(),stored:extension.value};});
probe('VM import callback receives its referrer and attributes',async()=>{
 const ns=await import('node:path');let seen;
 const fn=vm.compileFunction('return import("audit:attrs", {with:{type:"json"}})',[],{importModuleDynamically:async(specifier,referrer,attributes)=>{seen={specifier,same:referrer===fn,attributes};return ns;}});
 await fn();return seen;
});
probe('VM import rejects a spoofed namespace',()=>probe.error(()=>vm.compileFunction('return import("audit:spoof")',[],{importModuleDynamically:async()=>({[Symbol.toStringTag]:'Module'})})()));
probe('VM custom imports inside parsingContext',async()=>{
 const ns=await import('node:path');const fn=vm.compileFunction('return import("audit:child")',[],{parsingContext:vm.createContext({}),importModuleDynamically:async()=>ns});return (await fn()).basename('/a/b');
});
probe('VM multiple import hooks keep identity',async()=>{
 const ns=await import('node:path');const calls=[];
 const a=vm.compileFunction('return import("audit:a")',[],{importModuleDynamically:async(specifier)=>{calls.push(specifier);return ns;}});
 const b=vm.compileFunction('return import("audit:b")',[],{importModuleDynamically:async(specifier)=>{calls.push(specifier);return ns;}});
 await b();await a();return calls;
});
probe('Jest JSON parsing respects a global spy',async()=>{
 jest.resetModules();const spy=jest.spyOn(JSON,'parse').mockImplementation(()=>{throw new Error('guest parser');});
 try{return {error:await probe.error(()=>require('./json/proto.json')),calls:spy.mock.calls.length};}finally{spy.mockRestore();}
});
probe('JSON isolated registry restores outside identity',()=>{
 const outside=require('./json/object.json');let inside;
 jest.isolateModules(()=>{inside=require('./json/object.json');});
 return {isolated:inside!==outside,restored:require('./json/object.json')===outside};
});
probe('VM contextual constructor syncs sandbox state',()=>{
 const sandbox=vm.createContext({seed:1});const Fn=vm.compileFunction('seed++; this.value=seed',[],{parsingContext:sandbox});
 sandbox.seed=10;const instance=new Fn();class Child extends Fn {} const child=new Child();return {seed:sandbox.seed,value:instance.value,instance:instance instanceof Fn,childValue:child.value,child:child instanceof Child};
});
for(const option of ['lineOffset','columnOffset'])probe('VM validates '+option,async()=>{
 const results=[];for(const value of [undefined,0,-1,'1',1.5,NaN,-2147483649,2147483648])results.push(await probe.error(()=>vm.compileFunction('return 42',[],{[option]:value})));
 return results;
});
probe('VM compile options are read once in Node order',()=>{
 const seen=[],options=new Proxy({filename:'order.js',produceCachedData:true},{get(target,key){seen.push(key);return Reflect.get(target,key);}});
 const fn=vm.compileFunction('return 42',[],options);return {value:fn(),seen};
});
probe('VM rejects bad parameters before option getters',async()=>{
 const seen=[],options=new Proxy({},{get(target,key){seen.push(key);return Reflect.get(target,key);}});
 return {error:await probe.error(()=>vm.compileFunction('return 42',null,options)),seen};
});
probe('VM rejects sparse parameter arrays',()=>probe.error(()=>vm.compileFunction('return 42',new Array(1))));
probe('VM rejects a null filename',()=>probe.error(()=>vm.compileFunction('return 42',[],{filename:null})));
probe('VM default filename uses an anonymous frame',()=>{
 try{vm.compileFunction('throw Error("audit")')();}catch(error){return error.stack.includes('evalmachine.<anonymous>');}
});
probe('Jest isolation keeps virtual registration and outer cached mock',()=>{
 let runs=0;jest.doMock('audit-virtual-sync',()=>({n:++runs}),{virtual:true});let inner,inherited;
 jest.isolateModules(()=>{inner=require('audit-virtual-sync');});const outer=require('audit-virtual-sync');
 jest.isolateModules(()=>{inherited=require('audit-virtual-sync');});
 return {inner:inner.n,outer:outer.n,distinct:inner!==outer,inherited:inherited===outer,runs};
});
probe('Jest async isolation keeps virtual registration and outer cached mock',async()=>{
 let runs=0;jest.doMock('audit-virtual-async',()=>({n:++runs}),{virtual:true});let inner,inherited;
 await jest.isolateModulesAsync(async()=>{await Promise.resolve();inner=require('audit-virtual-async');});const outer=require('audit-virtual-async');
 await jest.isolateModulesAsync(async()=>{await Promise.resolve();inherited=require('audit-virtual-async');});
 return {inner:inner.n,outer:outer.n,distinct:inner!==outer,inherited:inherited===outer,runs};
});
