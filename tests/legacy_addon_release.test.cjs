'use strict';
const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const path=require('node:path');
const util=require('node:util');
function bridge() {
 let serial=0, failRelease=false;
 const context=vm.createContext({__ttIsPromise:util.types.isPromise,__ttLegacyIsNativeError:util.types.isNativeError,
 setTimeout:()=>1,clearTimeout(){},__ttLegacyAddonRequest(json){
  const request=JSON.parse(json);
  if(request.op==='load')return JSON.stringify({ok:true,value:{ref:++serial,kind:request.path==='object'?'object':'promise'}});
  if(request.op==='release'&&failRelease)return JSON.stringify({ok:false,error:{name:'Error',message:'release failed'}});
  return JSON.stringify({ok:true,value:true});
 }});
 for(const source of ['legacy_addon_values.cjs','legacy_addon_reflection.cjs','legacy_addon_owners.cjs','node_legacy_addon_async.js','node_legacy_addon_bridge.js']) {
  vm.runInContext(fs.readFileSync(path.join(__dirname,'../src',source),'utf8'),context);
 }
 return {api:context.__ttLegacyAddonBridge,context,failRelease(value){failRelease=value}};
}
test('releasing a pending remote Promise rejects only its observer and stops polling',{timeout:500},async()=>{
 const {api,context}=bridge(), pending=api.load('promise');
 let rejected;pending.catch(error=>{rejected=error});
 assert.equal(api.release(pending),true);
 await Promise.resolve();
 assert.equal(rejected?.code,'ERR_BRIDGE_RELEASED');assert.match(rejected.message,/released/);
 assert.equal(context.__ttLegacyAddonResume(),false);
});
test('failed release keeps Promise live; successful release does not poison independent work',{timeout:500},async()=>{
 const {api,context,failRelease}=bridge(), pending=api.load('promise'), independent=api.load('promise');
 let state='pending';pending.then(()=>{state='fulfilled'},()=>{state='rejected'});
 failRelease(true);assert.throws(()=>api.release(pending),/release failed/);await Promise.resolve();
 assert.equal(state,'pending');assert.equal(context.__ttLegacyAddonResume(),true);
 failRelease(false);const checked=assert.rejects(pending,/released/);assert.equal(api.release(pending),true);await checked;
 const fulfilled=assert.doesNotReject(independent);
 context.__ttLegacyAddonEvent(JSON.stringify({event:'settle',ref:2,ok:true,value:42}));await fulfilled;
 assert.equal(await independent,42);assert.equal(context.__ttLegacyAddonResume(),false);
});
test('ordinary reference release retains its existing invalidation behavior',()=>{
 const {api}=bridge(), object=api.load('object');
 assert.equal(api.release(object),true);assert.throws(()=>Reflect.ownKeys(object),/released/);
});
