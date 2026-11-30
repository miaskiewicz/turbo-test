'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const { mkdtempSync, writeFileSync, rmSync } = require('node:fs');
const { tmpdir } = require('node:os');
const path = require('node:path');
const readline = require('node:readline');
const { once } = require('node:events');
const codec = require('../src/legacy_addon_values.cjs')({origin:'test',decodeReference:wire=>Object.hasOwn(wire,'ref')?function remoteAccessor(){}:undefined});

function worker() {
  const child = spawn(process.execPath, [path.join(__dirname, '../src/legacy_addon_worker.cjs')], {
    stdio: ['ignore', 'pipe', 'pipe', 'pipe', 'pipe'],
  });
  const lines = readline.createInterface({ input: child.stdio[3] });
  const iterator = lines[Symbol.asyncIterator]();
  return {
    child,
    async send(value) {
      child.stdio[4].write(typeof value === 'string' ? value + '\n' : JSON.stringify(value) + '\n');
      const response = await iterator.next();
      assert.equal(response.done, false, 'worker exited before replying');
      return JSON.parse(response.value);
    },
    async partial(value) {
      child.stdio[4].end(value);
      return JSON.parse((await iterator.next()).value);
    },
    close() { child.stdio[4].end(); },
  };
}
function fixture(t) {
  const dir = mkdtempSync(path.join(tmpdir(), 'tt-legacy-worker-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const file = path.join(dir, 'addon.cjs');
  writeFileSync(file, `console.log('ordinary addon output');
class Box { constructor(value) { this.value = value; } increment() { return ++this.value; } }
module.exports = { value: 7, make(n) { return { n, plus(x) { return this.n + x; } }; },
  Box, tagged: { [Symbol.toStringTag]: 'Special', [Symbol.for('shared.key')]: 'registered' }, data: [1, { label: 'nested' }, Buffer.from([0, 255])],
  cycle() { const x = {}; x.self = x; return x; }, accessor() { return { get x() { return 2; } }; },
  symbols() { return { [Symbol('secret')]: 2 }; }, sparse() { return [, 2]; },
  customIterator() { const x = [1]; x[Symbol.iterator] = function*() { yield 2; }; return x; },
  inheritedIterator() { class Special extends Array { *[Symbol.iterator]() { yield 3; } }; return new Special(1); },
  inheritedMap() { class Special extends Array { get map() { this.reads = (this.reads || 0) + 1; const n = this.reads; return () => n; } }; return new Special(1); },
  inheritedConstructor() { class Special extends Array {} return new Special(1); },
  changeBuiltin() { Array.prototype.map = function () { return 'changed'; }; },
  shared() { const x = {}; return [x, x]; }, nullProto() { return Object.create(null); }, frozen() { return Object.freeze({x: 1}); },
  bytesExtra() { const x = Buffer.from([1]); x.extra = 2; return x; },
  fail() { const e = new TypeError('bad argument'); e.code = 'E_BAD'; throw e; },
  missing() {}, bad() { return Symbol('x'); }, hostile() { throw { get name() { throw 1; }, get message() { throw 1; }, get code() { throw 1; }, toString() { throw 1; } }; }, echo(x) { return x; }, large() { return 'x'.repeat(1024 * 1024); } };`);
  return file;
}
function ok(id, value) { return { id, ok: true, value }; }

test('separate protocol channel preserves stdout, state, receiver and handle lifetime', async t => {
  const file = fixture(t), w = worker();
  t.after(() => w.close());
  const loaded = await w.send({ id: 1, op: 'load', path: file });
  assert.equal(loaded.id, 1);
  assert.equal(loaded.ok, true);
  const root = loaded.value.ref;
  assert.deepEqual(await w.send({ id: 2, op: 'get', ref: root, key: 'value' }), ok(2, 7));
  const object = await w.send({ id: 3, op: 'call', ref: root, key: 'make', args: [10] });
  assert.equal(object.ok, true);
  const ref = object.value.ref;
  assert.deepEqual(await w.send({ id: 4, op: 'call', ref, key: 'plus', args: [5] }), ok(4, 15));
  assert.deepEqual(await w.send({ id: 5, op: 'get', ref, key: 'n' }), ok(5, 10));
  assert.deepEqual(await w.send({ id: 51, op: 'call', ref: root, key: 'echo', args: [{ ref }] }), ok(51, { ref, kind: 'object' }));
  assert.equal((await w.send({ id: 52, op: 'call', ref: root, key: 'echo', args: [{ invalid: 1 }] })).error.code, 'ERR_BRIDGE_VALUE');
  assert.deepEqual(await w.send({ id: 6, op: 'release', ref }), ok(6, true));
  assert.equal((await w.send({ id: 7, op: 'get', ref, key: 'n' })).error.code, 'ERR_BRIDGE_REF');
});

test('errors, malformed input, unsupported values, and protocol limits return errors without killing worker', async t => {
  const file = fixture(t), w = worker();
  t.after(() => w.close());
  assert.equal((await w.send('{bad json')).error.code, 'ERR_BRIDGE_REQUEST');
  assert.equal((await w.send({ id: 1, op: 'load', path: 'relative' })).error.code, 'ERR_BRIDGE_REQUEST');
  assert.equal((await w.send({ id: 2, op: 'bogus' })).error.code, 'ERR_BRIDGE_REQUEST');
  const root = (await w.send({ id: 3, op: 'load', path: file })).value.ref;
  const failed = await w.send({ id: 4, op: 'call', ref: root, key: 'fail', args: [] });
  assert.equal(failed.error.name, 'TypeError');
  assert.equal(failed.error.message, 'bad argument');
  assert.equal(failed.error.code, 'E_BAD');
  assert.match(failed.error.stack, /TypeError: bad argument/);
  const symbol = await w.send({ id: 5, op: 'call', ref: root, key: 'bad', args: [] });
  assert.equal(symbol.ok,true); assert.equal(codec.decode(symbol.value).description,'x');
  assert.deepEqual(await w.send({ id: 6, op: 'call', ref: root, key: 'missing', args: [] }), ok(6, { type: 'undefined' }));
  const large = await w.send({ id: 61, op: 'call', ref: root, key: 'large', args: [] });
  assert.equal(large.id, 61);
  assert.equal(large.error.code, 'ERR_BRIDGE_LIMIT');
  const hostile = await w.send({ id: 62, op: 'call', ref: root, key: 'hostile', args: [] });
  assert.equal(hostile.error.message, 'Non-Error thrown');
  assert.equal((await w.send({ id: 'x'.repeat(129), op: 'get', ref: root, key: 'value' })).error.code, 'ERR_BRIDGE_REQUEST');
  assert.equal((await w.send('x'.repeat(1024 * 1024 + 1))).error.code, 'ERR_BRIDGE_LIMIT');
  assert.deepEqual(await w.send({ id: 7, op: 'get', ref: root, key: 'value' }), ok(7, 7));
});

test('reference limit can be recovered by releasing a reference', async t => {
  const file = fixture(t), w = worker();
  t.after(() => w.close());
  const root = (await w.send({ id: 1, op: 'load', path: file })).value.ref;
  let first;
  for (let i = 0; i < 4095; i++) {
    const response = await w.send({ id: i + 2, op: 'call', ref: root, key: 'make', args: [i] });
    assert.equal(response.ok, true);
    first ??= response.value.ref;
  }
  assert.equal((await w.send({ id: 5000, op: 'call', ref: root, key: 'make', args: [0] })).error.code, 'ERR_BRIDGE_LIMIT');
  assert.equal((await w.send({ id: 5001, op: 'release', ref: first })).ok, true);
  assert.equal((await w.send({ id: 5002, op: 'call', ref: root, key: 'make', args: [0] })).ok, true);
});

test('EOF during a request produces a protocol error', async () => {
  const w = worker();
  const exited = once(w.child, 'exit');
  const result = await w.partial('{\"id\":1');
  assert.equal(result.id, null);
  assert.equal(result.error.code, 'ERR_BRIDGE_REQUEST');
  assert.deepEqual(await exited, [0, null]);
});

test('clean EOF shuts down the worker', async () => {
  const w = worker();
  const exited = once(w.child, 'exit');
  w.close();
  assert.deepEqual(await exited, [0, null]);
});

test('EOF shuts down even when a loaded addon keeps the event loop alive', async t => {
  const dir = mkdtempSync(path.join(tmpdir(), 'tt-legacy-eof-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const file = path.join(dir, 'timer.cjs');
  writeFileSync(file, 'setInterval(() => {}, 1000); module.exports = {};');
  const w = worker();
  t.after(() => w.child.kill());
  assert.equal((await w.send({id:1,op:'load',path:file})).ok, true);
  const exited = once(w.child, 'exit');
  w.close();
  const result = await Promise.race([exited, new Promise(resolve => setTimeout(() => resolve('timeout'), 1000))]);
  assert.deepEqual(result, [0, null]);
});


test('structured values, property operations, functions and constructors preserve semantics', async t => {
  const file = fixture(t), w = worker();
  t.after(() => w.close());
  const root = (await w.send({ id: 1, op: 'load', path: file })).value.ref;
  const boxed = (await w.send({ id: 2, op: 'get', ref: root, key: 'Box' })).value;
  assert.equal(boxed.kind, 'function');
  const box = (await w.send({ id: 3, op: 'construct', ref: boxed.ref, args: [41] })).value;
  assert.equal(box.kind, 'object');
  assert.deepEqual(await w.send({ id: 4, op: 'instanceof', ref: box.ref, constructor: boxed.ref }), ok(4, true));
  assert.deepEqual(await w.send({ id: 5, op: 'has', ref: box.ref, key: 'value' }), ok(5, true));
  assert.deepEqual(await w.send({ id: 50, op: 'hasOwn', ref: box.ref, key: 'value' }), ok(50, true));
  assert.deepEqual(await w.send({ id: 51, op: 'hasOwn', ref: box.ref, key: 'increment' }), ok(51, false));
  assert.deepEqual(await w.send({ id: 6, op: 'set', ref: box.ref, key: 'value', value: 12 }), ok(6, true));
  const increment = (await w.send({ id: 7, op: 'get', ref: box.ref, key: 'increment' })).value;
  assert.deepEqual(await w.send({ id: 8, op: 'apply', ref: increment.ref, receiver: { ref: box.ref }, args: [] }), ok(8, 13));
  assert.deepEqual(await w.send({ id: 9, op: 'delete', ref: box.ref, key: 'value' }), ok(9, true));
  assert.deepEqual(await w.send({ id: 10, op: 'has', ref: box.ref, key: 'value' }), ok(10, false));
  const arr = (await w.send({ id: 11, op: 'get', ref: root, key: 'data' })).value;
  assert.equal(arr.kind, 'array');
  const tagged = (await w.send({id:108,op:'get',ref:root,key:'tagged'})).value;
  assert.deepEqual(await w.send({id:109,op:'getToStringTag',ref:tagged.ref}),ok(109,'Special'));
  assert.deepEqual(await w.send({id:106,op:'getSymbolFor',ref:tagged.ref,key:'shared.key'}),ok(106,'registered'));
  assert.equal((await w.send({id:105,op:'getSymbolFor',ref:tagged.ref,key:42})).error.code,'ERR_BRIDGE_REQUEST');
  assert.deepEqual(await w.send({id:107,op:'getToStringTag',ref:arr.ref}),ok(107,{type:'undefined'}));
  assert.deepEqual(await w.send({id:110,op:'hasIteratorOverride',ref:arr.ref}),ok(110,false));
  for (const [index, key] of ['customIterator','inheritedIterator'].entries()) {
    const custom = (await w.send({id:111+index,op:'call',ref:root,key,args:[]})).value;
    assert.deepEqual(await w.send({id:113+index,op:'hasIteratorOverride',ref:custom.ref}),ok(113+index,true));
  }
  const snapshot = { type:'array', value:[1, {type:'object', value:[['label', 'nested']]}, {type:'bytes',value:'AP8='}] };
  const expected = [1,{label:'nested'},Buffer.from([0,255])];
  assert.deepEqual(codec.decode((await w.send({ id: 12, op: 'snapshot', ref: arr.ref })).value),expected);
  const copied = (await w.send({ id: 13, op:'call', ref:root, key:'echo', args:[snapshot] })).value;
  assert.equal(copied.kind, 'array');
  assert.deepEqual(codec.decode((await w.send({ id: 14, op:'snapshot', ref:copied.ref })).value),expected);
  const proto = {type:'object',value:[['__proto__', 'safe'], ['x', {type:'number',value:'-0'}]]};
  const obj = (await w.send({id:15,op:'call',ref:root,key:'echo',args:[proto]})).value;
  const objectCopy=codec.decode((await w.send({id:16,op:'snapshot',ref:obj.ref})).value);
  assert.equal(Object.getOwnPropertyDescriptor(objectCopy,'__proto__').value,'safe');
  assert.equal(Object.is(objectCopy.x,-0),true);
});

test('special primitives round-trip and snapshots preserve supported object graphs', async t => {
  const file = fixture(t), w = worker();
  t.after(() => w.close());
  const root = (await w.send({ id: 1, op: 'load', path: file })).value.ref;
  for (const [i,value] of [{type:'number',value:'NaN'},{type:'number',value:'Infinity'},
    {type:'number',value:'-Infinity'},{type:'number',value:'-0'}, {type:'bigint',value:'-9007199254740993'}].entries()) {
    assert.deepEqual(await w.send({id:10+i, op:'call', ref:root, key:'echo', args:[value]}), ok(10+i,value));
  }
  for (const [i,key] of ['cycle','accessor','symbols','sparse','shared','nullProto','frozen','bytesExtra'].entries()) {
    const value = (await w.send({id:20+i,op:'call',ref:root,key,args:[]})).value;
    const response=await w.send({id:30+i,op:'snapshot',ref:value.ref});
    assert.equal(response.ok,true,key);
    const copy=codec.decode(response.value);
    if(key==='cycle') assert.equal(copy.self,copy);
    if(key==='accessor') assert.equal(typeof Object.getOwnPropertyDescriptor(copy,'x').get,'function');
    if(key==='symbols') assert.equal(copy[Object.getOwnPropertySymbols(copy)[0]],2);
    if(key==='sparse') assert.equal(Object.hasOwn(copy,0),false);
    if(key==='shared') assert.equal(copy[0],copy[1]);
    if(key==='nullProto') assert.equal(Object.getPrototypeOf(copy),null);
    if(key==='frozen') assert.equal(Object.isFrozen(copy),true);
    if(key==='bytesExtra') assert.equal(copy.extra,2);
  }
  let deep = 1;
  for (let i = 0; i < 66; i++) deep = {type:'array',value:[deep]};
  assert.equal((await w.send({id:39,op:'call',ref:root,key:'echo',args:[deep]})).error.code,'ERR_BRIDGE_LIMIT');
  for (const [i,value] of [{type:'bytes',value:'%%%'},{type:'number',value:'bogus'},
    {type:'bigint',value:'1x'}, {type:'object',value:[['x',1],['x',2]]}].entries()) {
    assert.equal((await w.send({id:40+i,op:'call',ref:root,key:'echo',args:[value]})).error.code,'ERR_BRIDGE_VALUE');
  }
});


test('array method resolution evaluates inherited getters exactly once and observes later mutation', async t => {
  const file = fixture(t), w = worker();
  t.after(() => w.close());
  const root = (await w.send({id:1,op:'load',path:file})).value.ref;
  const array = (await w.send({id:2,op:'get',ref:root,key:'data'})).value.ref;
  assert.deepEqual(await w.send({id:3,op:'getArrayMethod',ref:array,key:'map'}),
    ok(3,{type:'arrayMethod',original:true}));
  const custom = (await w.send({id:4,op:'call',ref:root,key:'inheritedMap',args:[]})).value.ref;
  const first = (await w.send({id:5,op:'getArrayMethod',ref:custom,key:'map'})).value;
  assert.equal(first.type,'arrayMethod');
  assert.equal(first.original,false);
  assert.equal(first.value.kind,'function');
  assert.deepEqual(await w.send({id:6,op:'get',ref:custom,key:'reads'}),ok(6,1));
  assert.deepEqual(await w.send({id:7,op:'apply',ref:first.value.ref,receiver:{ref:custom},args:[]}),ok(7,1));
  const second = (await w.send({id:8,op:'getArrayMethod',ref:custom,key:'map'})).value;
  assert.equal(second.original,false);
  assert.notEqual(second.value.ref,first.value.ref);
  assert.deepEqual(await w.send({id:9,op:'get',ref:custom,key:'reads'}),ok(9,2));
  const subclass = (await w.send({id:10,op:'call',ref:root,key:'inheritedConstructor',args:[]})).value.ref;
  const constructor = (await w.send({id:11,op:'getArrayMethod',ref:subclass,key:'constructor'})).value;
  assert.equal(constructor.original,false);
  assert.equal(constructor.value.kind,'function');
  await w.send({id:12,op:'call',ref:root,key:'changeBuiltin',args:[]});
  const changed = (await w.send({id:13,op:'getArrayMethod',ref:array,key:'map'})).value;
  assert.equal(changed.original,false);
  assert.equal(changed.value.kind,'function');
  assert.deepEqual(await w.send({id:14,op:'apply',ref:changed.value.ref,receiver:{ref:array},args:[]}),ok(14,'changed'));
});
