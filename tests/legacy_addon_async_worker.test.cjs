'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const {spawn} = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const readline = require('node:readline');
const values = require('../src/legacy_addon_values.cjs')({origin:'test'});
function callbackArgs(frame) { return Array.isArray(frame.args) ? frame.args : values.decodeMany(frame.args); }

function client(t) {
  const child = spawn(process.execPath, [path.join(__dirname, '../src/legacy_addon_worker.cjs')], {stdio:['ignore','pipe','pipe','pipe','pipe']});
  const exited = new Promise(resolve=>child.once('exit',resolve));
  const closed = new Promise(resolve=>child.once('close',resolve));
  let closing = false;
  for (const stream of child.stdio.filter(Boolean)) {
    stream.on('error', error => { if (!closing) throw error; });
  }
  const pending = new Map(), callbacks = new Map(), settled = new Map(), waiting = new Map();
  let serial = 0;
  const send = frame => { if (!closing) child.stdio[4].write(JSON.stringify(frame)+'\n'); };
  const lines = readline.createInterface({input:child.stdio[3]}).on('line', line => {
    const frame = JSON.parse(line);
    if (frame.event === 'callback') {
      Promise.resolve().then(()=>callbacks.get(frame.callback)(frame)).then(
        value=>send({event:'callbackResult',call:frame.call,ok:true,value}),
        error=>send({event:'callbackResult',call:frame.call,ok:false,error:{name:error?.name,message:error?.message},...(require('node:util').types.isNativeError(error)?{}:{thrown:values.encode(error)})}));
    } else if (frame.event === 'settle') {
      settled.set(frame.ref,frame); waiting.get(frame.ref)?.(frame);
    } else { const resolve = pending.get(frame.id); pending.delete(frame.id); resolve?.(frame); }
  });
  const close = async () => {
    if (!closing) {
      closing = true;
      lines.close();
      for (const stream of child.stdio.filter(Boolean)) stream.destroy();
      child.kill();
    }
    await closed;
  };
  t.after(close);
  return {
    callbacks,exited,close,protocol:child.stdio[4],
    request(message) { const id=++serial; return new Promise(resolve=>{pending.set(id,resolve);send({id,...message});}); },
    settlement(ref) { return settled.has(ref) ? Promise.resolve(settled.get(ref)) : new Promise(resolve=>waiting.set(ref,resolve)); },
  };
}
function fixture(t) {
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'tt-addon-async-'));
  t.after(()=>fs.rmSync(dir,{recursive:true,force:true}));
  const file=path.join(dir,'addon.cjs');
  fs.writeFileSync(file, `exports.sync=(cb,n)=>cb(n)+1;
exports.later=cb=>{setTimeout(()=>cb(null,42),5);return 'started'};
exports.promise=n=>new Promise(resolve=>setTimeout(()=>resolve(n),5));
exports.reject=()=>Promise.reject(new TypeError('promise failed'));
exports.never=()=>new Promise(()=>{});exports.crash=()=>process.exit(3);
exports.throwNumber=()=>{throw 42}; exports.rejectSymbol=()=>Promise.reject(Symbol.for('native-rejection'));
exports.catchesValue=cb=>{try{cb()}catch(e){return e===42}};
exports.add=(a,b)=>a+b;
exports.callbackPromise=cb=>Promise.resolve(cb(5)).then(value=>value+2);
exports.twice=cb=>{cb(1);return cb(2)};
exports.catches=cb=>{try{cb();return 'missed'}catch(e){return e.name+': '+e.message}};`);
  return file;
}
async function loaded(t) {
  const c=client(t), result=await c.request({op:'load',path:fixture(t)});
  assert.equal(result.ok,true); return {c,ref:result.value.ref};
}

test('Promise results settle asynchronously and retain rejection details', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t);
  const result=await c.request({op:'call',ref,key:'promise',args:[42]});
  assert.equal(result.ok,true); assert.equal(result.value.kind,'promise');
  const event=await c.settlement(result.value.ref); assert.equal(event.ok,true); assert.equal(event.value,42);
  const rejected=await c.request({op:'call',ref,key:'reject',args:[]});
  const error=await c.settlement(rejected.value.ref); assert.equal(error.ok,false);
  assert.equal(error.error.name,'TypeError'); assert.equal(error.error.message,'promise failed');
});
test('synchronous callbacks preserve returns, throws and repeated invocation', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t); const seen=[];
  c.callbacks.set(1,frame=>{seen.push(callbackArgs(frame)[0]);return callbackArgs(frame)[0]*2});
  assert.equal((await c.request({op:'call',ref,key:'sync',args:[{type:'callback',id:1},4]})).value,9);
  assert.equal((await c.request({op:'call',ref,key:'twice',args:[{type:'callback',id:1}]})).value,4);
  assert.deepEqual(seen,[4,1,2]);
  c.callbacks.set(2,()=>{throw new RangeError('guest failed')});
  assert.equal((await c.request({op:'call',ref,key:'catches',args:[{type:'callback',id:2}]})).value,'RangeError: guest failed');
});
test('asynchronous addon callback runs while worker event loop is idle', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t); let resolve;
  const called=new Promise(r=>resolve=r); c.callbacks.set(1,frame=>{resolve(callbackArgs(frame));return null});
  assert.equal((await c.request({op:'call',ref,key:'later',args:[{type:'callback',id:1}]})).value,'started');
  assert.deepEqual(await called,[null,42]);
});

test('nested requests complete during synchronous callback wait', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t);
  c.callbacks.set(1,async frame=>(await c.request({op:'call',ref,key:'add',args:[callbackArgs(frame)[0],4]})).value);
  assert.equal((await c.request({op:'call',ref,key:'sync',args:[{type:'callback',id:1},4]})).value,9);
});
test('guest callback Promise returns unblock Node and settle later', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t);
  c.callbacks.set(1,()=>({type:'guestPromise',id:7}));
  const result=await c.request({op:'call',ref,key:'callbackPromise',args:[{type:'callback',id:1}]});
  assert.equal(result.ok,true); assert.equal(result.value.kind,'promise');
  assert.equal((await c.request({op:'settleGuest',promise:7,ok:true,value:40})).ok,true);
  assert.equal((await c.settlement(result.value.ref)).value,42);
});

test('non-Error throws and rejections retain their actual values', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t);
  const thrown=await c.request({op:'call',ref,key:'throwNumber',args:[]});
  assert.equal(thrown.ok,false); assert.equal(values.decode(thrown.thrown),42);
  const result=await c.request({op:'call',ref,key:'rejectSymbol',args:[]});
  const rejected=await c.settlement(result.value.ref);
  assert.equal(values.decode(rejected.thrown),Symbol.for('native-rejection'));
  c.callbacks.set(9,()=>{throw 42});
  assert.equal((await c.request({op:'call',ref,key:'catchesValue',args:[{type:'callback',id:9}]})).value,true);
});

test('Node worker can exit while the Unix protocol peer stays open', {timeout:3000}, async t=>{
 const {c,ref}=await loaded(t);
 void c.request({op:'call',ref,key:'crash',args:[]});
 let timer;
 const deadline=new Promise((_,reject)=>{timer=setTimeout(()=>reject(new Error('worker exit blocked by protocol reader')),750)});
 try { assert.equal(await Promise.race([c.exited,deadline]),3); }
 finally {clearTimeout(timer)}
});

test('client teardown owns late callback replies until protocol pipes close', {timeout:3000}, async t=>{
  const {c,ref}=await loaded(t); let started, finish;
  const reset=Object.assign(new Error('read ECONNRESET'),{code:'ECONNRESET'});
  assert.throws(()=>c.protocol.emit('error',reset), error=>error===reset);
  const invoked=new Promise(resolve=>{started=resolve});
  const pending=new Promise(resolve=>{finish=resolve});
  c.callbacks.set(1,()=>{started();return pending});
  assert.equal((await c.request({op:'call',ref,key:'later',args:[{type:'callback',id:1}]})).value,'started');
  await invoked;
  await c.close();
  await c.exited;
  assert.doesNotThrow(()=>c.protocol.emit('error',reset));
  finish(null);
  await new Promise(resolve=>setImmediate(resolve));
});
