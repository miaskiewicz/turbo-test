const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const os=require('node:os');
const path=require('node:path');
const {artifactPath,stageBinary,build}=require('../scripts/npm-build.cjs');
function fixture(t) {
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'tt-build-stage-'));
 t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
 return root;
}
function metadata(file) {
 return JSON.stringify({reason:'compiler-artifact',target:{name:'turbo-test',kind:['bin']},executable:file});
}
test('Cargo artifact selects the executable, not an assumed target directory',()=>{
 const noise=JSON.stringify({reason:'compiler-artifact',target:{name:'turbo_test',kind:['lib']},executable:null});
 assert.equal(artifactPath(noise+'\n'+metadata('/custom/release/turbo-test')+'\n'),'/custom/release/turbo-test');
});
test('missing or ambiguous native artifacts fail instead of staging a stale binary',()=>{
 assert.throws(()=>artifactPath(''),/exactly one/);
 assert.throws(()=>artifactPath(metadata('/one')+'\n'+metadata('/two')),/exactly one/);
});
test('native staging uses the actual artifact and makes Unix binaries executable',t=>{
 const root=fixture(t),file=path.join(root,'fresh');fs.writeFileSync(file,'new');
 const dest=stageBinary(root,file,'linux','x64');
 assert.equal(path.basename(dest),'turbo-test-linux-x64');assert.equal(fs.readFileSync(dest,'utf8'),'new');
 if(process.platform!=='win32')assert.equal(fs.statSync(dest).mode&0o777,0o755);
});
test('Windows staging uses the exe suffix expected by the launcher',t=>{
 const root=fixture(t),file=path.join(root,'fresh.exe');fs.writeFileSync(file,'new');
 const dest=stageBinary(root,file,'win32','x64');
 assert.equal(path.basename(dest),'turbo-test-win32-x64.exe');assert.equal(fs.readFileSync(dest,'utf8'),'new');
});
test('successful build stages Cargo metadata output from a custom target',t=>{
 const root=fixture(t),file=path.join(root,'custom','fresh');fs.mkdirSync(path.dirname(file));fs.writeFileSync(file,'new');
 const dest=build(root,(command,args,options)=>{
  assert.equal(command,'cargo');assert(args.includes('--locked'));assert(args.includes('--message-format=json-render-diagnostics'));assert.equal(options.cwd,root);
  return {status:0,stdout:metadata(file)};
 });
 assert.equal(fs.readFileSync(dest,'utf8'),'new');
});
test('failed Cargo leaves the previously staged binary untouched',t=>{
 const root=fixture(t),file=path.join(root,'old');fs.writeFileSync(file,'old');const dest=stageBinary(root,file);
 assert.throws(()=>build(root,()=>({status:17,stdout:''})),error=>error.exitCode===17);
 assert.equal(fs.readFileSync(dest,'utf8'),'old');
});
test('Cargo spawn errors are preserved',t=>{
 const root=fixture(t),error=new Error('cargo unavailable');
 assert.throws(()=>build(root,()=>({error})),error);
});
