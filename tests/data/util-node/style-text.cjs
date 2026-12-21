const testCase=globalThis.test||require('node:test');
const assert=require('node:assert/strict');
const util=require('node:util');
const colored={validateStream:false};
testCase('styleText returns a string and leaves text alone when stdout is not a terminal',()=>{
 assert.equal(typeof util.styleText('red','x'),'string');
 assert.equal(util.styleText('red','x'),'x');
 assert.equal(util.styleText('red','x',{stream:{on(){},write(){},isTTY:false}}),'x');
 assert.equal(util.styleText('red','x',{stream:{on(){},write(){},isTTY:true,getColorDepth:()=>8}}),'\u001b[31mx\u001b[39m');
 assert.equal(util.styleText('red','x',{stream:{on(){},write(){},isTTY:true,getColorDepth:()=>1}}),'x');
 assert.equal(util.styleText('red','x',{stream:{on(){},pipe(){}}}),'x');
});
testCase('styleText formats, arrays, none and aliases with validateStream false',()=>{
 assert.equal(util.styleText('red','x',colored),'\u001b[31mx\u001b[39m');
 assert.equal(util.styleText(['bold','underline'],'x',colored),'\u001b[1m\u001b[4mx\u001b[24m\u001b[22m');
 assert.equal(util.styleText(['none','blue'],'x',colored),'\u001b[34mx\u001b[39m');
 assert.equal(util.styleText('grey','x',colored),util.styleText('gray','x',colored));
 assert.equal(util.styleText('bgGreen','x',colored),'\u001b[42mx\u001b[49m');
 assert.equal(util.inspect.colors.red[0],31);
 assert.ok(!Object.keys(util.inspect.colors).includes('grey'));
});
testCase('styleText keeps nested styles when an inner close code appears',()=>{
 assert.equal(util.styleText('red','a\u001b[39mb',colored),'\u001b[31ma\u001b[31mb\u001b[39m');
 assert.equal(util.styleText('bold','a\u001b[22mb',colored),'\u001b[1ma\u001b[22m\u001b[1mb\u001b[22m');
 assert.equal(util.styleText('red','a\u001b[39m',colored),'\u001b[31ma\u001b[39m\u001b[39m');
});
testCase('styleText honours FORCE_COLOR and rejects bad arguments',()=>{
 const saved=process.env.FORCE_COLOR;
 try{
  process.env.FORCE_COLOR='1';
  assert.equal(util.styleText('red','x'),'\u001b[31mx\u001b[39m');
  process.env.FORCE_COLOR='0';
  assert.equal(util.styleText('red','x',{stream:{on(){},write(){},isTTY:true}}),'x');
 }finally{
  if(saved===undefined)delete process.env.FORCE_COLOR;else process.env.FORCE_COLOR=saved;
 }
 assert.throws(()=>util.styleText('nope','x'),{code:'ERR_INVALID_ARG_VALUE'});
 assert.throws(()=>util.styleText('red',5),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.styleText('red','x',null),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.styleText('red','x',{validateStream:1}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.styleText('red','x',{stream:{isTTY:true}}),{code:'ERR_INVALID_ARG_TYPE'});
 assert.throws(()=>util.styleText('red','x',{stream:'tty'}),{code:'ERR_INVALID_ARG_TYPE'});
});
testCase('styleText hex colours need Node 24 features and fail as unknown formats on 22',()=>{
 const features=globalThis.__ttNodeFeatures??26;
 if(features>=24){
  assert.equal(util.styleText('#f80','x',colored),'\u001b[38;2;255;136;0mx\u001b[39m');
  assert.equal(util.styleText('#00ff7f','x',colored),'\u001b[38;2;0;255;127mx\u001b[39m');
  assert.throws(()=>util.styleText('#12','x',colored),{code:'ERR_INVALID_ARG_VALUE'});
 }else{
  assert.throws(()=>util.styleText('#f80','x',colored),{code:'ERR_INVALID_ARG_VALUE'});
 }
});
