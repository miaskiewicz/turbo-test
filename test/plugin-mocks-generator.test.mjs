import {test} from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath} from 'node:url';
import {packages,packageFor,license,generate,runCli} from '../scripts/bundle-plugin-mocks.mjs';

function scratch(t) {
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'mock-generator-unit-'));
  t.after(()=>fs.rmSync(dir,{recursive:true,force:true}));
  return dir;
}
function write(root,rel,text) {
  const file=path.join(root,rel);
  fs.mkdirSync(path.dirname(file),{recursive:true}); fs.writeFileSync(file,text);
  return file;
}
function fixtures(t) {
  const root=scratch(t), fixture=path.join(root,'fixtures/plugin-mocks');
  write(fixture,'package.json','{"private":true}');
  const actual=fileURLToPath(new URL('../node_modules/esbuild',import.meta.url));
  fs.mkdirSync(path.join(fixture,'node_modules'),{recursive:true});
  fs.symlinkSync(actual,path.join(fixture,'node_modules/esbuild'),'junction');
  for(const name of packages) {
    const pkg=path.join(fixture,'node_modules',name);
    write(pkg,'package.json',JSON.stringify({name,version:'1.2.3',main:'index.cjs'}));
    write(pkg,'index.cjs',`module.exports={package:${JSON.stringify(name)}};`);
    if(name==='jest-localstorage-mock') write(pkg,'README.md','## Intro\ntext\n## License\nBSD unit notice\n');
    else write(pkg,'LICENSE','MIT unit notice '+name+'\n');
    if(name==='@fetch-mock/vitest') {
      write(pkg,'dist/package.json','{"type":"module"}');
      write(pkg,'dist/esm/index.js',"import {vi} from 'vitest'; export default vi;\n");
    }
  }
  return root;
}
test('named package lookup skips absent and anonymous package manifests',t=>{
  const root=scratch(t);
  write(root,'package.json','{"name":"owner"}');
  write(root,'dist/package.json','{"type":"module"}');
  const file=write(root,'dist/esm/index.js','export default 1;');
  assert.equal(packageFor(file),root);
  assert.throws(()=>packageFor(path.join(path.parse(root).root,'file-without-package')),/Missing named package/);
});
test('license files, README license and malformed notice errors are preserved',t=>{
  const root=scratch(t);
  write(root,'LICENSE.md','full license text'); assert.equal(license(root),'full license text');
  fs.unlinkSync(path.join(root,'LICENSE.md'));
  write(root,'README.md','## About\nbody\n## License\nREADME license text');
  assert.equal(license(root),'README license text');
  write(root,'README.md','No license heading'); assert.throws(()=>license(root),/Missing license/);
  fs.unlinkSync(path.join(root,'README.md')); assert.throws(()=>license(root),{code:'ENOENT'});
});
test('real esbuild produces deterministic inventory, formats, external API and hashes',async t=>{
  const root=fixtures(t);
  const first=await generate(root);
  assert.equal(first.bundles.length,5);
  assert.deepEqual(first.dependencies.map(dep=>dep.name),[...packages].sort((a,b)=>a.localeCompare(b)));
  const out=path.join(root,'vendor/plugin-mocks');
  for(const bundle of first.bundles) {
    const bytes=fs.readFileSync(path.join(out,bundle.file));
    assert.equal(bundle.sha256,crypto.createHash('sha256').update(bytes).digest('hex'));
  }
  assert.match(fs.readFileSync(path.join(out,'fetch-mock-vitest.mjs'),'utf8'),/from "vitest"/);
  assert.match(fs.readFileSync(path.join(out,'jest-date-mock.cjs'),'utf8'),/module.exports/);
  const notices=fs.readFileSync(path.join(out,'LICENSES.txt'),'utf8');
  assert.match(notices,/BSD unit notice/); assert.match(notices,/@fetch-mock\/vitest@1.2.3/);
  const second=await generate(root); assert.deepEqual(second,first);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(out,'manifest.json'))),first);
});
test('CLI entry ignores imports and accepts an explicit rebuild root',async t=>{
  const root=fixtures(t), script=fileURLToPath(new URL('../scripts/bundle-plugin-mocks.mjs',import.meta.url));
  const url=new URL('../scripts/bundle-plugin-mocks.mjs',import.meta.url).href;
  assert.equal(await runCli(['node'],url),undefined);
  assert.equal(await runCli(['node','other-script.mjs'],url),undefined);
  assert.equal((await runCli(['node',script,root],url)).bundles.length,5);
  assert.equal((await runCli(['node',script],url,root)).bundles.length,5);
});
