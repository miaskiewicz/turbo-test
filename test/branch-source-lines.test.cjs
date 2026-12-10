const {test}=require('node:test');const assert=require('node:assert/strict');
const {sourceLines}=require('../tests/branch_coverage/source-lines.cjs');
test('coverage maps JavaScript line separators back to Git lines',()=>{
 const mapped=sourceLines('first\nString.raw`a\u2028b\u2029c`;\nlast');
 assert.deepEqual(mapped.starts,[0,1,2,5]);
 assert.deepEqual(mapped.ends,[0,1,4,5]);
 assert.deepEqual(mapped.reverse,[0,1,2,2,2,3]);
});
test('coverage keeps LF and CRLF aligned and handles bare CR',()=>{
 assert.deepEqual(sourceLines('').reverse,[0,1]);
 assert.deepEqual(sourceLines('a\r\nb\n').starts,[0,1,2,3]);
 assert.deepEqual(sourceLines('a\rb\n').starts,[0,1,3]);
});
