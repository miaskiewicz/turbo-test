//! `node:stream/web` (Node 16.5, stable 21): the web stream classes as a built-in module.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const TEST: &str = r#"
import * as web from 'node:stream/web';
import bare from 'stream/web';
import { ReadableStream as RS } from 'node:stream/web';
import { test, expect } from 'vitest';
test('exports are the globals', () => {
  for (const n of ['ReadableStream', 'ReadableStreamDefaultReader', 'ReadableStreamDefaultController', 'WritableStream', 'WritableStreamDefaultWriter', 'WritableStreamDefaultController', 'TransformStream', 'TransformStreamDefaultController']) {
    expect(web[n]).toBe(globalThis[n]);
  }
  expect(RS).toBe(globalThis.ReadableStream);
  expect(bare.ReadableStream).toBe(web.ReadableStream);
});
test('dynamic import gives the same classes', async () => {
  const dyn = await import('node:stream/web');
  expect(dyn.WritableStream).toBe(globalThis.WritableStream);
  expect((await import('stream/web')).TransformStream).toBe(web.TransformStream);
});
test('enqueue and read round-trip', async () => {
  const rs = new web.ReadableStream({ start(c) { c.enqueue('a'); c.enqueue('b'); c.close(); } });
  const reader = rs.getReader();
  expect(await reader.read()).toEqual({ done: false, value: 'a' });
  expect(await reader.read()).toEqual({ done: false, value: 'b' });
  expect(await reader.read()).toEqual({ done: true, value: undefined });
});
test('pipeThrough a TransformStream', async () => {
  const up = new web.TransformStream({ transform(chunk, c) { c.enqueue(chunk.toUpperCase()); } });
  const rs = new web.ReadableStream({ start(c) { c.enqueue('x'); c.enqueue('y'); c.close(); } });
  const out = [];
  await rs.pipeThrough(up).pipeTo(new web.WritableStream({ write(chunk) { out.push(chunk); } }));
  expect(out).toEqual(['X', 'Y']);
});
"#;

const REQUIRE: &str = r#"
test('require gives the globals, with and without the node: prefix', () => {
  const req = require('node:stream/web');
  expect(req).toBe(require('stream/web'));
  expect(req.ReadableStream).toBe(globalThis.ReadableStream);
  expect(req.TransformStream).toBe(globalThis.TransformStream);
  expect(typeof req.CountQueuingStrategy).toBe('function');
});
"#;

const CLASSES: &str = r#"
import { test, expect } from 'vitest';
import * as web from 'node:stream/web';
import util from 'node:util';
const collect = async (readable) => {
  const reader = readable.getReader();
  const out = [];
  for (;;) { const r = await reader.read(); if (r.done) return out; out.push(r.value); }
};
const concat = (chunks) => { const all = []; for (const c of chunks) all.push(...c); return all; };
test('queuing strategies', () => {
  const count = new web.CountQueuingStrategy({ highWaterMark: '3' });
  expect(count.highWaterMark).toBe(3);
  expect(count.size()).toBe(1);
  expect(count.size).toBe(new web.CountQueuingStrategy({ highWaterMark: 1 }).size);
  expect(Object.prototype.toString.call(count)).toBe('[object CountQueuingStrategy]');
  expect(() => new web.CountQueuingStrategy({})).toThrow(TypeError);
  expect(() => new web.CountQueuingStrategy()).toThrow(TypeError);
  const bytes = new web.ByteLengthQueuingStrategy({ highWaterMark: 16 });
  expect(bytes.highWaterMark).toBe(16);
  expect(bytes.size(new Uint8Array(5))).toBe(5);
  expect(bytes.size({ byteLength: 7 })).toBe(7);
  expect(Object.prototype.toString.call(bytes)).toBe('[object ByteLengthQueuingStrategy]');
  expect(() => new web.ByteLengthQueuingStrategy(null)).toThrow(TypeError);
  expect(globalThis.CountQueuingStrategy).toBe(web.CountQueuingStrategy);
  expect(globalThis.ByteLengthQueuingStrategy).toBe(web.ByteLengthQueuingStrategy);
});
test('TextEncoderStream encodes and joins surrogate pairs across chunks', async () => {
  const enc = new web.TextEncoderStream();
  expect(enc.encoding).toBe('utf-8');
  expect(globalThis.TextEncoderStream).toBe(web.TextEncoderStream);
  const writer = enc.writable.getWriter();
  const read = collect(enc.readable);
  await writer.write('a\u20ac');
  await writer.write('\ud83d');
  await writer.write('\ude00');
  await writer.write('');
  await writer.write('\ud83d');
  await writer.close();
  expect(concat(await read)).toEqual([0x61, 0xe2, 0x82, 0xac, 0xf0, 0x9f, 0x98, 0x80, 0xef, 0xbf, 0xbd]);
});
test('TextDecoderStream decodes split sequences and strips the BOM', async () => {
  const dec = new web.TextDecoderStream();
  expect([dec.encoding, dec.fatal, dec.ignoreBOM]).toEqual(['utf-8', false, false]);
  expect(globalThis.TextDecoderStream).toBe(web.TextDecoderStream);
  const writer = dec.writable.getWriter();
  const read = collect(dec.readable);
  await writer.write(new Uint8Array([0xef, 0xbb, 0xbf, 0x61, 0xe2]));
  await writer.write(new Uint8Array([0x82]).buffer);
  await writer.write(new Uint8Array([0xac]));
  await writer.close();
  expect((await read).join('')).toBe('a\u20ac');
  const keep = new web.TextDecoderStream('utf-8', { fatal: true, ignoreBOM: true });
  expect([keep.fatal, keep.ignoreBOM]).toEqual([true, true]);
  const keepWriter = keep.writable.getWriter();
  const keepRead = collect(keep.readable);
  await keepWriter.write(new Uint8Array([0xef, 0xbb, 0xbf, 0x61]));
  await keepWriter.close();
  expect((await keepRead).join('')).toBe('\ufeffa');
  expect(() => new web.TextDecoderStream('no-such-label')).toThrow(RangeError);
});
test('TextDecoderStream errors both sides on bad input', async () => {
  const fatal = new web.TextDecoderStream('utf-8', { fatal: true });
  const writer = fatal.writable.getWriter();
  writer.write(new Uint8Array([0xff])).catch(() => {});
  await expect(fatal.readable.getReader().read()).rejects.toBeInstanceOf(TypeError);
  const plain = new web.TextDecoderStream();
  const plainWriter = plain.writable.getWriter();
  plainWriter.write('not bytes').catch(() => {});
  await expect(plain.readable.getReader().read()).rejects.toBeInstanceOf(TypeError);
});
test('TextDecoderStream flush reports a truncated sequence when fatal', async () => {
  const dec = new web.TextDecoderStream('utf-8', { fatal: true });
  const writer = dec.writable.getWriter();
  const read = collect(dec.readable).catch((e) => e);
  await writer.write(new Uint8Array([0xe2]));
  writer.close().catch(() => {});
  expect(await read).toBeInstanceOf(TypeError);
});

test('every non-BYOB Node 22 class is exported from the start', () => {
  const names = ['ReadableStream', 'ReadableStreamDefaultReader', 'ReadableStreamDefaultController', 'TransformStream', 'TransformStreamDefaultController', 'WritableStream', 'WritableStreamDefaultWriter', 'WritableStreamDefaultController', 'ByteLengthQueuingStrategy', 'CountQueuingStrategy', 'TextEncoderStream', 'TextDecoderStream', 'CompressionStream', 'DecompressionStream'];
  for (const name of names) {
    expect(typeof web[name]).toBe('function');
    expect(web[name]).toBe(globalThis[name]);
  }
});
test('compression streams construct before zlib is touched', () => {
  const compress = new web.CompressionStream('gzip');
  expect(compress.readable).toBeInstanceOf(web.ReadableStream);
  expect(compress.writable).toBeInstanceOf(web.WritableStream);
  expect(Object.prototype.toString.call(new web.DecompressionStream('deflate'))).toBe('[object DecompressionStream]');
});
test('queuing strategy size() sets the desired size of a readable', async () => {
  let controller;
  const make = (strategy) => new web.ReadableStream({ start(c) { controller = c; } }, strategy);
  let rs = make(new web.ByteLengthQueuingStrategy({ highWaterMark: 16 }));
  controller.enqueue(new Uint8Array(10));
  expect(controller.desiredSize).toBe(6);
  await rs.getReader().read();
  expect(controller.desiredSize).toBe(16);
  rs = make(new web.ByteLengthQueuingStrategy({ highWaterMark: 16 }));
  controller.enqueue(new Uint8Array(20));
  expect(controller.desiredSize).toBe(-4);
  rs = make(new web.CountQueuingStrategy({ highWaterMark: 2 }));
  controller.enqueue('a');
  expect(controller.desiredSize).toBe(1);
});
test('a size() that throws or returns a bad number errors the readable', async () => {
  let controller;
  const rs = new web.ReadableStream({ start(c) { controller = c; } }, { highWaterMark: 5, size() { throw new Error('size boom'); } });
  expect(() => controller.enqueue(1)).toThrow('size boom');
  await expect(rs.getReader().read()).rejects.toThrow('size boom');
  const negative = new web.ReadableStream({ start(c) { controller = c; } }, { highWaterMark: 5, size() { return -1; } });
  expect(() => controller.enqueue(1)).toThrow(RangeError);
  await expect(negative.getReader().read()).rejects.toBeInstanceOf(RangeError);
  expect(() => new web.ReadableStream({}, { size: 3 })).toThrow(TypeError);
});
test('queuing strategy size() sets the desired size of a writable', async () => {
  let release;
  const sink = { write() { return new Promise((resolve) => { release = resolve; }); } };
  const writer = new web.WritableStream(sink, new web.ByteLengthQueuingStrategy({ highWaterMark: 10 })).getWriter();
  expect(writer.desiredSize).toBe(10);
  const first = writer.write(new Uint8Array(4));
  writer.write(new Uint8Array(3)).catch(() => {});
  expect(writer.desiredSize).toBe(3);
  await new Promise((resolve) => setTimeout(resolve, 0));
  release();
  await first;
  expect(writer.desiredSize).toBe(7);
  const bad = new web.WritableStream({}, { highWaterMark: 1, size() { throw new Error('write size boom'); } }).getWriter();
  await expect(bad.write('x')).rejects.toThrow('write size boom');
});
test('strategies print and enumerate like Node and check their receiver', () => {
  const count = new web.CountQueuingStrategy({ highWaterMark: '3' });
  expect(util.inspect(count)).toBe('CountQueuingStrategy { highWaterMark: 3 }');
  expect(util.inspect(new web.ByteLengthQueuingStrategy({ highWaterMark: 8 }))).toBe('ByteLengthQueuingStrategy { highWaterMark: 8 }');
  expect(Object.keys(web.CountQueuingStrategy.prototype)).toEqual(['highWaterMark', 'size']);
  expect(Object.keys(web.TextDecoderStream.prototype)).toEqual(['encoding', 'fatal', 'ignoreBOM', 'readable', 'writable']);
  const sizeGetter = Object.getOwnPropertyDescriptor(web.CountQueuingStrategy.prototype, 'size').get;
  expect(() => sizeGetter.call({})).toThrow(TypeError);
  const encodingGetter = Object.getOwnPropertyDescriptor(web.TextEncoderStream.prototype, 'encoding').get;
  expect(() => encodingGetter.call({})).toThrow(TypeError);
});
test('strategy and codec errors carry Node codes', async () => {
  const code = (fn) => { try { fn(); } catch (e) { return [e.code, e.message]; } };
  expect(code(() => new web.CountQueuingStrategy(() => {}))[0]).toBe('ERR_INVALID_ARG_TYPE');
  expect(code(() => new web.CountQueuingStrategy(1))[1]).toBe('The "init" argument must be of type object. Received type number (1)');
  expect(code(() => new web.ByteLengthQueuingStrategy({}))).toEqual(['ERR_MISSING_OPTION', 'init.highWaterMark is required']);
  const fail = async (stream, chunk) => {
    const writer = stream.writable.getWriter();
    writer.write(chunk).catch(() => {});
    try { await stream.readable.getReader().read(); } catch (e) { return [e.code, e.message]; }
  };
  const [missingCode, missingMessage] = await fail(new web.TextDecoderStream(), undefined);
  expect(missingCode).toBe('ERR_INVALID_ARG_TYPE');
  expect(missingMessage).toContain('"chunk"');
  const [stringCode, stringMessage] = await fail(new web.TextDecoderStream(), 'text');
  expect(stringCode).toBe('ERR_INVALID_ARG_TYPE');
  expect(stringMessage).toContain('"input"');
});
test('TextEncoderStream stringifies a symbol chunk as Node does', async () => {
  const enc = new web.TextEncoderStream();
  const writer = enc.writable.getWriter();
  const read = collect(enc.readable);
  await writer.write(Symbol('tag'));
  await writer.close();
  expect(String.fromCharCode(...concat(await read))).toBe('Symbol(tag)');
});
"#;

const COMPRESSION: &str = r#"
const web = require('node:stream/web');
const { Buffer } = require('node:buffer');
const zlib = require('node:zlib');
const collect = async (readable) => {
  const reader = readable.getReader();
  const out = [];
  for (;;) { const r = await reader.read(); if (r.done) return Buffer.concat(out); out.push(Buffer.from(r.value)); }
};
const run = async (stream, chunks) => {
  const writer = stream.writable.getWriter();
  const read = collect(stream.readable);
  for (const c of chunks) await writer.write(c);
  await writer.close();
  return read;
};
const input = Buffer.from('compress me, compress me, compress me');
const inflate = { gzip: zlib.gunzipSync, deflate: zlib.inflateSync, 'deflate-raw': zlib.inflateRawSync };
const deflate = { gzip: zlib.gzipSync, deflate: zlib.deflateSync, 'deflate-raw': zlib.deflateRawSync };
test('CompressionStream output is read by zlib', async () => {
  expect(globalThis.CompressionStream).toBe(web.CompressionStream);
  for (const format of ['gzip', 'deflate', 'deflate-raw']) {
    const out = await run(new web.CompressionStream(format), [input.subarray(0, 10), input.subarray(10)]);
    expect(inflate[format](out).toString()).toBe(input.toString());
  }
  expect(Object.prototype.toString.call(new web.CompressionStream('gzip'))).toBe('[object CompressionStream]');
});
test('DecompressionStream reads zlib output', async () => {
  expect(globalThis.DecompressionStream).toBe(web.DecompressionStream);
  for (const format of ['gzip', 'deflate', 'deflate-raw']) {
    const packed = deflate[format](input);
    const out = await run(new web.DecompressionStream(format), [packed.subarray(0, 5), packed.subarray(5)]);
    expect(out.toString()).toBe(input.toString());
  }
});
test('rejects bad formats, chunks and corrupt data with TypeError', async () => {
  expect(() => new web.CompressionStream('brotli')).toThrow(TypeError);
  expect(() => new web.DecompressionStream('zip')).toThrow(TypeError);
  const bad = new web.CompressionStream('gzip');
  const writer = bad.writable.getWriter();
  await expect(writer.write('text')).rejects.toBeInstanceOf(TypeError);
  const corrupt = new web.DecompressionStream('gzip');
  const w = corrupt.writable.getWriter();
  w.write(Buffer.from('this is not gzip data')).catch(() => {});
  w.close().catch(() => {});
  await expect(collect(corrupt.readable)).rejects.toBeInstanceOf(TypeError);
});
test('error codes and messages follow Node', () => {
  const fail = (make) => { try { make(); } catch (e) { return [e.constructor, e.code, e.message]; } };
  expect(fail(() => new web.CompressionStream())).toEqual([TypeError, 'ERR_INVALID_ARG_VALUE', "Failed to construct 'CompressionStream': 1st argument 'undefined' is not a valid enum value of type CompressionFormat."]);
  expect(fail(() => new web.DecompressionStream('zip'))).toEqual([TypeError, 'ERR_INVALID_ARG_VALUE', "Failed to construct 'DecompressionStream': 1st argument 'zip' is not a valid enum value of type CompressionFormat."]);
  expect(fail(() => new web.CompressionStream(Symbol('s')))).toEqual([TypeError, 'ERR_INVALID_ARG_TYPE', "Failed to construct 'CompressionStream': 1st argument is a Symbol and cannot be converted to a string."]);
});
test('abort() errors a pending read with the reason', async () => {
  const stream = new web.CompressionStream('gzip');
  const writer = stream.writable.getWriter();
  const pending = stream.readable.getReader().read();
  await writer.abort(new Error('abort reason'));
  await expect(pending).rejects.toThrow('abort reason');
});
test('close() after the readable was cancelled rejects with the reason', async () => {
  const stream = new web.CompressionStream('gzip');
  const writer = stream.writable.getWriter();
  await stream.readable.getReader().cancel(new Error('cancel reason'));
  await expect(writer.close()).rejects.toThrow('cancel reason');
  const closing = new web.CompressionStream('gzip');
  const closingWriter = closing.writable.getWriter();
  const closingReader = closing.readable.getReader();
  const pendingClose = closingWriter.close();
  await closingReader.cancel(new Error('late reason'));
  await expect(pendingClose).rejects.toThrow('late reason');
});
const attempt = async (format, chunks) => {
  const stream = new web.DecompressionStream(format);
  const writer = stream.writable.getWriter();
  const read = collect(stream.readable).then((out) => out.toString(), (error) => error);
  (async () => {
    try {
      for (const chunk of chunks) { await writer.write(chunk); await new Promise((resolve) => setTimeout(resolve, 0)); }
      await writer.close();
    } catch (_) { /* the read reports the failure */ }
  })();
  return read;
};
test('corrupt data fails as a TypeError that carries the zlib error', async () => {
  const garbage = await attempt('gzip', [Buffer.from('not gzip data')]);
  expect(garbage).toBeInstanceOf(TypeError);
  expect(garbage.code).toBe('Z_DATA_ERROR');
  expect(garbage.message).toBe('');
  expect(garbage.cause.message).toBe('incorrect header check');
  const cut = await attempt('deflate', [deflate.deflate(input).subarray(0, 6)]);
  expect(cut).toBeInstanceOf(TypeError);
  expect(cut.code).toBe('Z_BUF_ERROR');
  expect(cut.cause.message).toBe('unexpected end of file');
});
test('bytes after the end of the stream are rejected as in Node', async () => {
  const junk = 'Trailing junk found after the end of the compressed stream';
  const zlibMember = deflate.deflate(input);
  const gzipMember = deflate.gzip(input);
  for (const chunks of [[Buffer.concat([zlibMember, Buffer.from('x')])], [zlibMember, Buffer.from('x')]]) {
    const error = await attempt('deflate', chunks);
    expect([error.constructor, error.code, error.message]).toEqual([TypeError, 'ERR_TRAILING_JUNK_AFTER_STREAM_END', junk]);
  }
  const zeros = await attempt('gzip', [Buffer.concat([gzipMember, Buffer.alloc(2)])]);
  expect([zeros.constructor, zeros.code, zeros.message]).toEqual([TypeError, 'ERR_TRAILING_JUNK_AFTER_STREAM_END', junk]);
  const notMember = await attempt('gzip', [gzipMember, Buffer.from('junk')]);
  expect([notMember.constructor, notMember.code]).toEqual([TypeError, 'Z_DATA_ERROR']);
  expect(await attempt('gzip', [gzipMember, gzipMember])).toBe(input.toString() + input.toString());
  expect(await attempt('deflate', [zlibMember, Buffer.alloc(0)])).toBe(input.toString());
  expect(await attempt('deflate-raw', [deflate['deflate-raw'](input), Buffer.from('junk')])).toBe(input.toString());
});
"#;

fn run_in(name: &str, env: &str, file: (&str, &str), passed: u64) {
    let p = Project::new(name);
    p.file(file.0, file.1);
    if file.0.ends_with(".cjs") {
        let config = format!("module.exports = {{ testEnvironment: '{env}' }};");
        p.file("jest.config.cjs", &config);
    }
    let env_arg = format!("--environment={env}");
    let args = ["--jobs", "1", "--reporter", "json", &env_arg];
    let run = turbo_test(&p.dir, &args, &[]);
    assert_eq!(run.code, Some(0), "{env}: {}", run.all());
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], passed, "{env}: {}", run.all());
}

#[test]
fn stream_web_classes_in_node_and_jsdom() {
    for env in ["node", "jsdom"] {
        run_in("stream-web-classes", env, ("classes.test.ts", CLASSES), 13);
    }
}

#[test]
fn compression_streams_in_node_and_jsdom() {
    for env in ["node", "jsdom"] {
        let file = ("compression.test.cjs", COMPRESSION);
        run_in("stream-web-compression", env, file, 8);
    }
}

#[test]
fn stream_web_module_in_node_and_jsdom() {
    for env in ["node", "jsdom"] {
        run_in("stream-web-module", env, ("module.test.ts", TEST), 4);
        run_in("stream-web-require", env, ("require.test.cjs", REQUIRE), 1);
    }
}
