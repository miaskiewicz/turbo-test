const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
function runtime() {
 const source=fs.readFileSync(path.join(__dirname,'../src/runtime.js'),'utf8');
 const start=source.indexOf('const __utilPromisifyArgs');
 const end=source.indexOf('const __util =',start);
 assert.ok(start>=0&&end>start,'load production promisify helpers');
 const realm=vm.createContext({__crypto:{generateKeyPair(){}}});
 vm.runInContext(source.slice(start,end)+';globalThis.wrap=__utilPromisify;',realm);
 return realm;
}
test('promisify calls the function despite an own call property',async()=>{
 const realm=runtime();const callback=done=>done(null,42);callback.call=null;
 assert.equal(await realm.wrap(callback)(),42);
});
test('promisify retains its intrinsic when the public Reflect method is replaced',async()=>{
 const realm=runtime();const outcome=vm.runInContext('Reflect.apply=null;wrap(done=>done(null,42))()',realm);
 assert.equal(await outcome,42);
});
