const {test}=require('node:test');const assert=require('node:assert/strict');
const fs=require('node:fs');const path=require('node:path');const semver=require('semver');
const root=path.resolve(__dirname,'..');
test('published runtime dependencies retain the declared Node 18 floor',()=>{
 const lock=JSON.parse(fs.readFileSync(path.join(root,'package-lock.json'),'utf8'));
 for(const [name,pkg]of Object.entries(lock.packages)) {
  if(pkg.dev || pkg.devOptional || !pkg.engines?.node)continue;
  assert.ok(semver.satisfies('18.0.0',pkg.engines.node),`${name || 'root'} requires Node ${pkg.engines.node}`);
 }
});
test('benchmark types and native engine ship with their license',()=>{
 const pkg=JSON.parse(fs.readFileSync(path.join(root,'package.json'),'utf8'));
 assert.ok(pkg.files.includes('THIRD_PARTY_NOTICES.md'));
 assert.ok(fs.existsSync(path.join(root,'types/tinybench.d.ts')));
 assert.match(fs.readFileSync(path.join(root,'THIRD_PARTY_NOTICES.md'),'utf8'),/Copyright \(c\) 2022 Tinylibs/);
});

test('Rust package embeds the exact pinned Tinybench bundle outside node_modules',()=>{
 const crypto=require('node:crypto');
 const bundle=fs.readFileSync(path.join(root,'vendor/tinybench-6.2.3/index.js'));
 assert.equal(crypto.createHash('sha256').update(bundle).digest('hex'),'4b870d6d20ea10110e7a86564db074a35c9f4dcd6445e47d76fe7ce4e5a0ae8a');
 assert.equal(Buffer.compare(bundle,fs.readFileSync(path.join(root,'node_modules/tinybench/dist/index.js'))),0);
 const source=fs.readFileSync(path.join(root,'src/runner.rs'),'utf8');
 assert.match(source,/include_str!\("\.\.\/vendor\/tinybench-6\.2\.3\/index\.js"\)/);
 assert.doesNotMatch(source,/include_str!\([^\n]*node_modules/);
});

test('changing the embedded vendor module changes the build cache family',()=>{
 const os=require('node:os');const {spawnSync}=require('node:child_process');
 const work=fs.mkdtempSync(path.join(os.tmpdir(),'tt-vendor-build-id-'));
 try {
  for(const name of ['src','scripts','vendor/tinybench-6.2.3'])fs.mkdirSync(path.join(work,name),{recursive:true});
  fs.copyFileSync(path.join(root,'build.rs'),path.join(work,'build.rs'));
  fs.writeFileSync(path.join(work,'Cargo.lock'),'locked');
  fs.writeFileSync(path.join(work,'scripts/vue-transform.cjs'),'vue');
  const vendor=path.join(work,'vendor/tinybench-6.2.3/index.js');
  fs.writeFileSync(vendor,'original module');
  const tool=path.join(work,'build-id');
  const compile=spawnSync('rustc',['--edition=2021',path.join(work,'build.rs'),'-o',tool],{encoding:'utf8'});
  assert.equal(compile.status,0,compile.stderr);
  const readId=()=>{
   const run=spawnSync(tool,[],{cwd:work,encoding:'utf8',env:{...process.env,CARGO_CFG_TARGET_OS:'macos'}});
   assert.equal(run.status,0,run.stderr);
   return run.stdout.match(/cargo:rustc-env=TT_BUILD_ID=(\w+)/)[1];
  };
  const before=readId();fs.writeFileSync(vendor,'changed module');
  assert.notEqual(readId(),before);
 } finally {fs.rmSync(work,{recursive:true,force:true});}
});
