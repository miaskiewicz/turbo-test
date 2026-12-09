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
