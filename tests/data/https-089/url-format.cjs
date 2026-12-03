const testCase=globalThis.test || require('node:test');
const assert=require('node:assert/strict');
const url=require('node:url');
testCase('legacy url.format preserves redirect request fields',()=>{
 const cases=[
  [{protocol:'https:',hostname:'localhost',port:'443',pathname:'/hello',search:'?x=1'},'https://localhost:443/hello?x=1'],
  [{protocol:'https',hostname:'::1',port:8443,pathname:'a?b#c',auth:'u:p:q'},'https://u:p:q@[::1]:8443/a%3Fb%23c'],
  [{protocol:'mailto:',auth:'a',host:'b.com'},'mailto:a@b.com'],
  [{pathname:'a?b#c',query:{x:['a b','c']}},'a%3Fb%23c?x=a%20b&x=c'],
  [{protocol:'https:',host:'x.test',search:'?a=#b',hash:'tail'},'https://x.test?a=%23b#tail'],
  [{protocol:'https:',hostname:'x.test'},'https://x.test'],
  [{protocol:'https:',host:'x.test',path:'/ignored'},'https://x.test'],
  [{hostname:'x',pathname:'y'},'xy'],
  [{protocol:'foo',host:'x',pathname:'y'},'foo:xy'],
  [{slashes:true,pathname:'a'},'///a'],
  [{protocol:'file:',pathname:'/tmp/a'},'file:///tmp/a'],
  [{auth:'u',pathname:'/p'},'/p'],
  ['https://x.test/p?q=1#h','https://x.test/p?q=1#h'],
 ];
 for(const [input,expected] of cases)assert.equal(url.format(input),expected,JSON.stringify(input));
});
testCase('WHATWG formatting honors auth search and fragment controls',()=>{
 const source=new url.URL('https://user:pass@example.com/p?q=1#h');
 assert.equal(url.format(source,{auth:false,search:false,fragment:false}),'https://example.com/p');
 assert.equal(source.href,'https://user:pass@example.com/p?q=1#h');
});
testCase('url.format rejects unsupported input types',()=>{
 for(const value of [null,undefined,42,false])assert.throws(()=>url.format(value),{code:'ERR_INVALID_ARG_TYPE'});
});
