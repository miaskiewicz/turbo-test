const assert = require('node:assert/strict');
const z = require('node:zlib');
const testCase = globalThis.test || require('node:test');
const delay = () => new Promise(resolve=>setTimeout(resolve,20));
testCase('in-flight zlib write callback succeeds after explicit destroy', async()=>{
 const s=z.createGzip(); const events=[];
 s.on('error',e=>events.push(['error',e.code])); s.on('close',()=>events.push(['close']));
 s.write('hello',e=>events.push(['callback',e?.code || null])); s.destroy();
 await delay();
 assert.deepEqual(events,[['close'],['callback',null]]);
 assert.equal(s.bytesWritten,0);
});
testCase('in-flight zlib end callback reports destroyed after explicit destroy', async()=>{
 const s=z.createGzip(); const events=[];
 s.on('error',e=>events.push(['error',e.code])); s.on('close',()=>events.push(['close']));
 s.end('hello',e=>events.push(['callback',e?.code || null])); s.destroy();
 await delay();
 assert.deepEqual(events,[['close'],['callback','ERR_STREAM_DESTROYED']]);
 assert.equal(s.bytesWritten,0);
});
