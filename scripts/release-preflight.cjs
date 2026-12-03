// Read-only release checks, plus assembly of already-built CI artifacts.
const fs=require('node:fs');
const path=require('node:path');
const BINARIES=['turbo-test-darwin-arm64','turbo-test-linux-x64','turbo-test-linux-arm64','turbo-test-win32-x64.exe'];
function value(text,name) {
 return text.match(new RegExp(`^${name}\\s*=\\s*"([^"]+)"`,'m'))?.[1];
}
function packages(text) {
 return text.split(/^\[\[package\]\]\s*$/m).slice(1).map(block=>({name:value(block,'name'),version:value(block,'version'),source:value(block,'source')}));
}
function cargoVersion(text) {
 const section=text.split(/^\[package\]\s*$/m)[1]?.split(/^\[/m)[0]||'';
 return value(section,'version');
}
function runnerVersion(text) {
 return packages(text).find(x=>x.name==='turbo-test')?.version;
}
function npmRootVersion(lock) {return lock.packages?.['']?.version;}
function checkVersions(root,expected) {
 const read=name=>fs.readFileSync(path.join(root,name),'utf8');
 const lock=JSON.parse(read('package-lock.json'));
 const versions={cargo:cargoVersion(read('Cargo.toml')),cargoLock:runnerVersion(read('Cargo.lock')),npm:JSON.parse(read('package.json')).version,npmLock:lock.version,npmRoot:npmRootVersion(lock)};
 const target=expected||versions.npm;
 if(!target||Object.values(versions).some(v=>v!==target))throw new Error(`release version mismatch: ${JSON.stringify(versions)}; expected ${target}`);
 return target;
}
function checkTag(root,expected) {
 checkVersions(root,expected);
 const heading=fs.readFileSync(path.join(root,'CHANGELOG.md'),'utf8').split(/\r?\n/).find(line=>/^## \[[0-9]/.test(line));
 if(!heading?.startsWith(`## [${expected}] — `)||! /\] — \d{4}-\d{2}-\d{2}(?:\s|$)/.test(heading))throw new Error('tag needs a matching dated changelog entry');
 return expected;
}
function elf(bytes,machine) {
 return bytes.length>=64&&bytes.subarray(0,4).toString('latin1')==='\x7fELF'&&bytes[4]===2&&bytes[5]===1&&bytes.readUInt16LE(18)===machine;
}
function macho(bytes) {
 return bytes.length>=32&&bytes.readUInt32LE(0)===0xfeedfacf&&bytes.readUInt32LE(4)===0x100000c;
}
function pe(bytes) {
 if(bytes.length<64||bytes.toString('ascii',0,2)!=='MZ')return false;
 const offset=bytes.readUInt32LE(60);
 return bytes.length>=offset+26&&bytes.toString('ascii',offset,offset+4)==='PE\0\0'&&bytes.readUInt16LE(offset+4)===0x8664&&bytes.readUInt16LE(offset+24)===0x20b;
}
function checkBinary(name,bytes) {
 const checks={'turbo-test-darwin-arm64':macho,'turbo-test-linux-x64':b=>elf(b,62),'turbo-test-linux-arm64':b=>elf(b,183),'turbo-test-win32-x64.exe':pe};
 if(!checks[name]?.(bytes))throw new Error(`invalid binary architecture/header: ${name}`);
}
function exactTargets(names) {
 if(names.length!==4||new Set(names).size!==4||names.some(name=>!BINARIES.includes(name)))throw new Error('release needs exactly the four supported binaries, without duplicates');
}
function walk(directory) {
 return fs.readdirSync(directory).flatMap(name=>{
  const file=path.join(directory,name);const stat=fs.lstatSync(file);
  if(stat.isSymbolicLink())throw new Error('release artifacts cannot be symlinks');
  return stat.isDirectory()?walk(file):[file];
 });
}
function assemble(source,destination) {
 const files=walk(source);exactTargets(files.map(file=>path.basename(file)));
 for(const file of files)checkBinary(path.basename(file),fs.readFileSync(file));
 if(fs.existsSync(destination))exactTargets([...new Set([...fs.readdirSync(destination),...BINARIES])]);
 fs.mkdirSync(destination,{recursive:true});
 for(const file of files) {
  const name=path.basename(file);const dest=path.join(destination,name);fs.copyFileSync(file,dest);
  if(!name.endsWith('.exe'))fs.chmodSync(dest,0o755);
 }
}
function checkPack(preview,expected) {
 if(preview.length!==1||preview[0].name!=='@miaskiewicz/turbo-test'||preview[0].version!==expected)throw new Error('packed package name/version mismatch');
 const files=preview[0].files.map(file=>file.path);
 exactTargets(files.filter(name=>name.startsWith('bin/')).map(name=>name.slice(4)));
 for(const required of ['cli.js','index.js','index.d.ts','types/globals.d.ts','types/vitest.d.ts','types/jest-globals.d.ts','README.md','LICENSE','raster.js','raster.d.ts','docs/DOM-RASTER.md']) {
  if(!files.includes(required))throw new Error(`packed package missing ${required}`);
 }
}
function main(args) {
 const [command,first='.',second]=args;
 if(command==='versions')return console.log(checkVersions(first,second));
 if(command==='tag')return console.log(checkTag(first,second));
 if(command==='artifacts')return assemble(first,second||'bin');
 if(command==='pack')return checkPack(JSON.parse(fs.readFileSync(first,'utf8')),second);
 throw new Error('usage: release-preflight.cjs versions ROOT [VERSION] | tag ROOT VERSION | artifacts SOURCE DEST | pack PREVIEW VERSION');
}
if(require.main===module) {
 try{main(process.argv.slice(2));}catch(error){console.error(error.message);process.exitCode=1;}
}
module.exports={BINARIES,checkVersions,checkTag,checkBinary,assemble,checkPack};
