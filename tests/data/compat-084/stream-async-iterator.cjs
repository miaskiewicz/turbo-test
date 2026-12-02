const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const {Readable, PassThrough} = require('node:stream');

testCase('Readable async iteration retains object values and queued next ordering', async () => {
  const manual = new Readable({objectMode:true,read(){}});
  manual.push(undefined);assert.equal(manual.readableLength,1);
  manual.unshift(undefined);assert.equal(manual.readableLength,2);
  manual.destroy();
  const source = Readable.from([0, false, undefined, Promise.resolve(7)]);
  const iterator = source[Symbol.asyncIterator]();
  assert.equal(iterator.stream, source);
  const results = await Promise.all([iterator.next(), iterator.next(), iterator.next(), iterator.next(), iterator.next()]);
  assert.deepEqual(results, [0,false,undefined,7].map(value=>({done:false,value})).concat({done:true,value:undefined}));
});
testCase('Readable async iteration waits for later binary and encoded chunks', async () => {
  const source = new PassThrough();
  source.setEncoding('utf8');
  setTimeout(()=>{source.write('hello ');setTimeout(()=>source.end('world'),2);},2);
  const chunks=[];
  for await (const chunk of source) chunks.push(chunk);
  assert.equal(chunks.join(''),'hello world');
});
testCase('Readable early break destroys with abort while optional iterator keeps remaining values', async () => {
  const source=Readable.from([1,2]);
  for await (const value of source) { assert.equal(value,1); break; }
  assert.equal(source.destroyed,true);
  assert.equal(source.errored.code,'ABORT_ERR');
  const kept=Readable.from([1,2],{autoDestroy:false});
  for await (const value of kept.iterator({destroyOnReturn:false})) { assert.equal(value,1); break; }
  assert.equal(kept.destroyed,false);
  const rest=[];for await(const value of kept)rest.push(value);
  assert.deepEqual(rest,[2]);
  assert.equal(kept.listenerCount('readable'),0);
});
testCase('Readable async iteration propagates errors and premature close', async () => {
  const failure=new Error('read failed');
  const broken=new Readable({read(){this.destroy(failure);}});
  await assert.rejects(async()=>{for await(const chunk of broken){}},error=>error===failure);
  const closed=new Readable({read(){this.destroy();}});
  await assert.rejects(async()=>{for await(const chunk of closed){}},{code:'ERR_STREAM_PREMATURE_CLOSE'});
});
testCase('Unread iterators do not touch streams and invalid options reject', async () => {
  const source=Readable.from([1]);
  const iter=source.iterator();
  assert.deepEqual(await iter.return('done'),{done:true,value:'done'});
  assert.equal(source.destroyed,false);
  assert.equal(source.listenerCount('readable'),0);
  for(const options of [null,1,'bad',[]])assert.throws(()=>source.iterator(options),{code:'ERR_INVALID_ARG_TYPE'});
  source.destroy();
});
