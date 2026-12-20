import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import {fileURLToPath} from 'node:url';

const filename=fileURLToPath(new URL('../src/plugin_mocks_runtime.js',import.meta.url));
const source=fs.readFileSync(filename,'utf8');
function runtime() {
  const context=vm.createContext({});
  new vm.Script(source,{filename}).runInContext(context);
  return context;
}
const namedError=name=>error=>error.name===name;

test('fetch compatibility uses only the captured host boolean',()=>{
  const api=runtime();
  assert.equal(api.__ttFetchMockEnabled(),false);
  api.__TT_FETCH_MOCK=false; assert.equal(api.__ttFetchMockEnabled(),false);
  api.__TT_FETCH_MOCK='true'; assert.equal(api.__ttFetchMockEnabled(),false);
  api.__TT_FETCH_MOCK=true; assert.equal(api.__ttFetchMockEnabled(),true);
  api.process=undefined; assert.equal(api.__ttFetchMockEnabled(),true);
});
test('Response init accepts dictionaries and rejects primitive init',()=>{
  const api=runtime();
  for(const init of [null,undefined,{},()=>{}]) assert.equal(api.__ttMockResponseInit(init),undefined);
  for(const init of [1,'value',true,1n,Symbol('init')]) assert.throws(()=>api.__ttMockResponseInit(init),namedError('TypeError'));
});
test('unsigned status conversion matches current Node coercion',()=>{
  const api=runtime();
  for(const [input,expected] of [[200,200],[200.9,200],['201',201],[200n,200],[65736,200],[-65336,-65336],[NaN,0],[Infinity,0],[-Infinity,0]]) assert.equal(api.__ttMockUnsignedShort(input),expected);
  assert.throws(()=>api.__ttMockUnsignedShort(Symbol('status')),namedError('TypeError'));
});
test('Response status defaults, coercion and single getter read are observed',()=>{
  const api=runtime();
  for(const init of [null,undefined,{},()=>{}]) assert.equal(api.__ttMockResponseStatus(init,null),200);
  assert.equal(api.__ttMockResponseStatus({status:200},'body'),200);
  assert.equal(api.__ttMockResponseStatus({status:'201'},'body'),201);
  assert.equal(api.__ttMockResponseStatus({status:599},null),599);
  assert.equal(api.__ttMockResponseStatus({status:65736},null),200);
  let reads=0;
  assert.equal(api.__ttMockResponseStatus({get status(){reads++;return 201;}},null),201);
  assert.equal(reads,1);
  for(const status of [0,null,NaN,199,600,999,Infinity,-65336]) assert.throws(()=>api.__ttMockResponseStatus({status},null),namedError('RangeError'));
});
test('null-body statuses reject even an empty body but allow omitted or null bodies',()=>{
  const api=runtime();
  assert.equal(api.__ttMockResponseBody(200,'body'),undefined);
  for(const status of [204,205,304]) {
    assert.equal(api.__ttMockResponseStatus({status},null),status);
    assert.equal(api.__ttMockResponseStatus({status},undefined),status);
    assert.throws(()=>api.__ttMockResponseStatus({status},''),namedError('TypeError'));
  }
});
