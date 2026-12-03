const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const os=require('node:os');
const path=require('node:path');
const release=require('../scripts/release-preflight.cjs');
function fixture(t) {
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'tt-release-check-'));
 t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
 fs.writeFileSync(path.join(root,'Cargo.toml'),'[package]\nname="turbo-test"\nversion="0.8.8"\n');
 fs.writeFileSync(path.join(root,'Cargo.lock'),'[[package]]\nname="turbo-test"\nversion="0.8.8"\n');
 fs.writeFileSync(path.join(root,'package.json'),JSON.stringify({name:'@miaskiewicz/turbo-test',version:'0.8.8'}));
 fs.writeFileSync(path.join(root,'package-lock.json'),JSON.stringify({version:'0.8.8',packages:{'':{version:'0.8.8'}}}));
 return root;
}
function header(name) {
 const bytes=Buffer.alloc(512);
 if(name.includes('darwin')) {bytes.writeUInt32LE(0xfeedfacf);bytes.writeUInt32LE(0x100000c,4);}
 else if(name.includes('win32')) {bytes.write('MZ');bytes.writeUInt32LE(128,60);bytes.write('PE\0\0',128);bytes.writeUInt16LE(0x8664,132);bytes.writeUInt16LE(0x20b,152);}
 else {bytes.write('\x7fELF');bytes[4]=2;bytes[5]=1;bytes.writeUInt16LE(name.includes('arm64')?183:62,18);}
 return bytes;
}
test('all five version locations must equal the tag',t=>{
 const root=fixture(t);
 assert.equal(release.checkVersions(root,'0.8.8'),'0.8.8');
 for(const field of ['version','root']) {
  const lock=field==='version'?{version:'0.8.7',packages:{'':{version:'0.8.8'}}}:{version:'0.8.8',packages:{'':{version:'0.8.7'}}};
  fs.writeFileSync(path.join(root,'package-lock.json'),JSON.stringify(lock));
  assert.throws(()=>release.checkVersions(root,'0.8.8'),/version/);
 }
 assert.throws(()=>release.checkVersions(root,'0.8.9'),/version/);
});
test('Cargo lock drift fails without rewriting source',t=>{
 const root=fixture(t);const file=path.join(root,'Cargo.lock');
 fs.writeFileSync(file,'[[package]]\nname="turbo-test"\nversion="0.8.7"\n');
 assert.throws(()=>release.checkVersions(root,'0.8.8'),/version/);
 assert.match(fs.readFileSync(file,'utf8'),/0\.8\.7/);
});
test('binary headers must match all four supported targets',()=>{
 for(const name of release.BINARIES) assert.doesNotThrow(()=>release.checkBinary(name,header(name)));
 assert.throws(()=>release.checkBinary('turbo-test-linux-arm64',header('turbo-test-linux-x64')),/architecture/);
 assert.throws(()=>release.checkBinary('turbo-test-win32-x64.exe',Buffer.from('MZ')),/architecture/);
 assert.throws(()=>release.checkBinary('turbo-test-darwin-arm64',header('turbo-test-linux-arm64')),/architecture/);
});
test('artifact assembly rejects missing and duplicate binaries before copying',t=>{
 const root=fixture(t);const source=path.join(root,'artifacts');const dest=path.join(root,'bin');
 fs.mkdirSync(source);
 for(const name of release.BINARIES)fs.writeFileSync(path.join(source,name),header(name));
 fs.mkdirSync(path.join(source,'duplicate'));
 fs.writeFileSync(path.join(source,'duplicate',release.BINARIES[0]),header(release.BINARIES[0]));
 assert.throws(()=>release.assemble(source,dest),/exactly/);assert.equal(fs.existsSync(dest),false);
 fs.rmSync(path.join(source,'duplicate'),{recursive:true});
 fs.unlinkSync(path.join(source,release.BINARIES[0]));
 assert.throws(()=>release.assemble(source,dest),/exactly/);
});
test('artifact assembly stages verified bytes and executable Unix files',t=>{
 const root=fixture(t);const source=path.join(root,'artifacts');const dest=path.join(root,'bin');fs.mkdirSync(source);
 for(const name of release.BINARIES)fs.writeFileSync(path.join(source,name),header(name));
 release.assemble(source,dest);
 assert.deepEqual(fs.readdirSync(dest).sort(),[...release.BINARIES].sort());
 for(const name of release.BINARIES)assert.deepEqual(fs.readFileSync(path.join(dest,name)),header(name));
 if(process.platform!=='win32')assert.ok(fs.statSync(path.join(dest,'turbo-test-linux-x64')).mode&0o111);
});
test('pack checks reject missing native payloads and private unexpected binary targets',()=>{
 const required=['cli.js','index.js','index.d.ts','types/globals.d.ts','types/vitest.d.ts','types/jest-globals.d.ts','README.md','LICENSE','raster.js','raster.d.ts','docs/DOM-RASTER.md'];
 const entry={name:'@miaskiewicz/turbo-test',version:'0.8.8',files:[...required,...release.BINARIES.map(x=>`bin/${x}`)].map(path=>({path}))};
 assert.doesNotThrow(()=>release.checkPack([entry],'0.8.8'));
 assert.throws(()=>release.checkPack([{...entry,version:'0.8.7'}],'0.8.8'),/version/);
 assert.throws(()=>release.checkPack([{...entry,files:entry.files.slice(1)}],'0.8.8'),/missing/);
 assert.throws(()=>release.checkPack([{...entry,files:[...entry.files,{path:'bin/turbo-test-unknown'}]}],'0.8.8'),/exactly/);
});

test('tag preflight requires the newest changelog entry to be dated',t=>{
 const root=fixture(t);const file=path.join(root,'CHANGELOG.md');
 fs.writeFileSync(file,'## [Unreleased]\n## [0.8.8] — Release candidate\n## [0.8.7] — 2026-11-27\n');
 assert.throws(()=>release.checkTag(root,'0.8.8'),/dated changelog/);
 fs.writeFileSync(file,'## [Unreleased]\n## [0.8.8] — 2026-12-02\n');
 assert.equal(release.checkTag(root,'0.8.8'),'0.8.8');
});

test('artifact architecture failure leaves the destination untouched',t=>{
 const root=fixture(t);const source=path.join(root,'artifacts');const dest=path.join(root,'bin');fs.mkdirSync(source);
 for(const name of release.BINARIES)fs.writeFileSync(path.join(source,name),header(name));
 fs.writeFileSync(path.join(source,'turbo-test-linux-arm64'),header('turbo-test-linux-x64'));
 assert.throws(()=>release.assemble(source,dest),/architecture/);
 assert.equal(fs.existsSync(dest),false);
});
test('artifact source symlinks are rejected rather than followed',t=>{
 if(process.platform==='win32')return t.skip('Windows symlink privilege varies');
 const root=fixture(t);const source=path.join(root,'artifacts');fs.mkdirSync(source);
 fs.symlinkSync(path.join(root,'package.json'),path.join(source,'linked'));
 assert.throws(()=>release.assemble(source,path.join(root,'bin')),/symlinks/);
});
