const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const Stream = require('node:stream');
const EventEmitter = require('node:events');
const { inherits } = require('node:util');
function collectChunks(stream) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    stream.once('error', reject); stream.once('end', () => resolve(chunks));
    stream.on('data', chunk => chunks.push(chunk));
  });
}

testCase('stream module is the callable Stream constructor under both aliases', () => {
  assert.equal(typeof Stream, 'function');
  assert.equal(require('stream'), Stream);
  assert.equal(Stream.Stream, Stream);
  assert.equal(Stream.prototype.constructor, Stream);
});
testCase('modern class extends the imported stream module and delivers real events', () => {
  class Request extends Stream { constructor() { super(); this.method = 'GET'; } }
  const request = new Request(); const seen = [];
  assert.equal(request instanceof Stream, true);
  assert.equal(request instanceof EventEmitter, true);
  request.once('response', function(value) { assert.equal(this, request); seen.push(value); });
  assert.equal(request.emit('response', 42), true);
  assert.equal(request.emit('response', 43), false);
  assert.deepEqual(seen, [42]);
});
testCase('legacy Stream.call and util.inherits initialize independent emitter state', () => {
  function Request(method) { Stream.call(this); this.method = method; }
  inherits(Request, Stream);
  const first = new Request('GET'); const second = new Request('POST'); const seen = [];
  assert.equal(first instanceof Stream, true);
  assert.equal(first instanceof EventEmitter, true);
  first.on('data', (value) => seen.push(value));
  assert.equal(second.emit('data', 'wrong'), false);
  assert.equal(first.emit('data', 'bytes'), true);
  assert.deepEqual(seen, ['bytes']);
  assert.equal(second.method, 'POST');
});
testCase('Readable Writable Duplex Transform and PassThrough inherit the exported Stream', () => {
  const types = [Stream.Readable, Stream.Writable, Stream.Duplex, Stream.Transform, Stream.PassThrough];
  for (const Type of types) {
    const stream = new Type();
    assert.equal(stream instanceof Stream, true);
    assert.equal(stream instanceof EventEmitter, true);
    stream.destroy();
  }
});
testCase('legacy stream pipe forwards bytes and completes the destination', () => {
  const source = new Stream(); const destination = new Stream(); const seen = [];
  source.readable = true; destination.writable = true;
  destination.write = (chunk) => { seen.push(chunk); return true; };
  destination.end = () => { seen.push('finished'); };
  assert.equal(source.pipe(destination), destination);
  source.emit('data', 'one'); source.emit('data', 'two'); source.emit('end');
  assert.deepEqual(seen, ['one', 'two', 'finished']);
  source.emit('end'); source.emit('data', 'late');
  assert.deepEqual(seen, ['one', 'two', 'finished']);
  assert.equal(source.listenerCount('data'), 0);
  assert.equal(destination.listenerCount('drain'), 0);
  const unpausable = new Stream(); const blocked = new Stream();
  unpausable.readable = true; unpausable.pause = false; unpausable.resume = false;
  blocked.writable = true; blocked.write = () => false; blocked.end = () => {};
  unpausable.pipe(blocked);
  assert.doesNotThrow(() => { unpausable.emit('data', 'bytes'); blocked.emit('drain'); });
  const closing = new Stream(); const target = new Stream(); const terminal = [];
  closing.readable = true; target.writable = true;
  target.write = (chunk) => { terminal.push(chunk); return true; };
  target.end = () => terminal.push('end'); target.destroy = () => terminal.push('destroy');
  closing.pipe(target); closing.emit('data', 'before'); closing.emit('close');
  closing.emit('close'); closing.emit('end'); closing.emit('data', 'after');
  assert.deepEqual(terminal, ['before', 'destroy']);
  assert.equal(closing.listenerCount('data'), 0); assert.equal(target.listenerCount('drain'), 0);
  const retained = new Stream(); const open = new Stream(); let ended = false;
  retained.readable = true; open.writable = true; open.write = () => true;
  open.end = () => { ended = true; }; open.destroy = () => { ended = true; };
  retained.pipe(open, { end: false }); retained.emit('close');
  assert.equal(ended, false); assert.equal(retained.listenerCount('data'), 0);
  const broken = new Stream(); const sink = new Stream(); const failure = new Error('pipe failure');
  broken.readable = true; sink.writable = true; sink.write = () => true; sink.end = () => {};
  const errors = []; broken.on('error', (error) => errors.push(error)); broken.pipe(sink);
  broken.emit('error', failure); broken.emit('data', 'late');
  assert.deepEqual(errors, [failure]); assert.equal(broken.listenerCount('data'), 0);

});
testCase('default and named stream imports retain constructor and implementation identity', async () => {
  const plain = await import('stream'); const prefixed = await import('node:stream');
  assert.equal(plain.default, Stream);
  assert.equal(prefixed.default, Stream);
  assert.equal(plain.Stream, Stream);
  assert.equal(prefixed.Readable, Stream.Readable);
  assert.equal(prefixed.Writable, Stream.Writable);
});

testCase('stream constructors work without new and retain modern subclass identity', async () => {
  for (const Type of [Stream.Readable, Stream.Writable, Stream.Duplex]) {
    const stream = Type({ objectMode: true, read() {}, write(chunk, encoding, callback) { callback(); } });
    assert.equal(stream instanceof Type, true);
    assert.equal(stream.constructor, Type);
    class Modern extends Type {}
    const modern = new Modern({ read() {}, write(chunk, encoding, callback) { callback(); } });
    assert.equal(modern instanceof Modern, true);
    assert.equal(modern instanceof Type, true);
    assert.equal(modern.constructor, Modern);
    stream.destroy(); modern.destroy();
  }
  assert.deepEqual(await collectChunks(Stream.Readable.from([1, 2])), [1, 2]);
});
testCase('legacy Readable.call initializes the cursor itself and independent buffers', async () => {
  function Cursor(value) {
    Stream.Readable.call(this, { objectMode: true, read() { assert.equal(this, cursor); this.push(value); this.push(null); } });
  }
  inherits(Cursor, Stream.Readable);
  const cursor = new Cursor(42);
  const other = new Cursor(99);
  assert.equal(cursor instanceof Stream.Readable, true);
  assert.deepEqual(await collectChunks(cursor), [42]);
  assert.equal(other.readableLength, 0);
  other.destroy();
});
testCase('legacy Writable.apply preserves write and final callback owners', async () => {
  const chunks = []; const owners = []; let finalized = false;
  function Sink() {
    Stream.Writable.apply(this, [{ objectMode: true,
      write(value, encoding, callback) { owners.push(this); chunks.push(value); callback(); },
      final(callback) { owners.push(this); finalized = true; callback(); },
    }]);
  }
  inherits(Sink, Stream.Writable);
  const sink = new Sink(); const done = require('node:stream/promises').finished(sink);
  sink.write(7); sink.end(8); await done;
  assert.deepEqual(chunks, [7, 8]); assert.equal(finalized, true);
  assert.equal(owners.every(owner => owner === sink), true);
});
testCase('legacy Duplex.call initializes both readable and writable lifecycle', async () => {
  const writes = [];
  function Channel() { Stream.Duplex.call(this, { objectMode: true,
    read() { this.push('reply'); this.push(null); },
    write(value, encoding, callback) { writes.push(value); callback(); },
  }); }
  inherits(Channel, Stream.Duplex);
  const channel = new Channel();
  const done = require('node:stream/promises').finished(channel);
  channel.end('request');
  assert.deepEqual(await collectChunks(channel), ['reply']); await done;
  assert.deepEqual(writes, ['request']);
  assert.equal(channel instanceof Stream.Readable, true);
  assert.equal(channel instanceof Stream.Duplex, true);
});

testCase('Writable.call returns a new writable for a Duplex-prototype receiver', () => {
  const receiver = Object.create(Stream.Duplex.prototype);
  const result = Stream.Writable.call(receiver, { write(chunk, encoding, callback) { callback(); } });
  assert.notEqual(result, receiver);
  assert.equal(result instanceof Stream.Writable, true);
  assert.deepEqual(Reflect.ownKeys(receiver), []);
  result.destroy();
});
