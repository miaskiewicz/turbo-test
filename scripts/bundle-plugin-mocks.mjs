// Rebuild pinned third-party adapters after `npm ci --prefix fixtures/plugin-mocks`.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {createRequire} from 'node:module';
const root = path.resolve(import.meta.dirname, '..');
const req = createRequire(path.join(root, 'fixtures/plugin-mocks/package.json'));
const {build, version} = req('esbuild');
const out = path.join(root, 'vendor/plugin-mocks');
fs.mkdirSync(out, {recursive:true});
const packages = ['jest-date-mock','jest-localstorage-mock','jest-fetch-mock','vitest-fetch-mock','@fetch-mock/vitest'];
const names = ['jest-date-mock','jest-localstorage-mock','jest-fetch-mock','vitest-fetch-mock','fetch-mock-vitest'];
const dependencies = new Map();
const bundles = [];
function packageFor(file) {
  let dir=path.dirname(file);
  while (!fs.existsSync(path.join(dir,'package.json')) || !JSON.parse(fs.readFileSync(path.join(dir,'package.json'))).name) dir=path.dirname(dir);
  return dir;
}
function license(dir) {
  const name=fs.readdirSync(dir).find(file=>/^licen[cs]e(?:\..*)?$/i.test(file));
  if (name) return fs.readFileSync(path.join(dir,name),'utf8');
  const readme=fs.readFileSync(path.join(dir,'README.md'),'utf8');
  const section=readme.match(/## License\s+([\s\S]*)$/i);
  if (!section) throw new Error('Missing license: '+dir);
  return section[1];
}
for (const [index,pkg] of packages.entries()) {
  const esm=pkg.includes('vitest');
  const outfile=path.join(out,names[index]+(esm?'.mjs':'.cjs'));
  const entry=pkg==='@fetch-mock/vitest'?path.join(packageFor(req.resolve(pkg)),'dist/esm/index.js'):req.resolve(pkg);
  const result=await build({entryPoints:[entry],bundle:true,platform:'node',format:esm?'esm':'cjs',target:'es2022',external:['vitest','@jest/globals','cross-fetch'],legalComments:'inline',outfile,metafile:true,absWorkingDir:root});
  for(const input of Object.keys(result.metafile.inputs)) {
    const dir=packageFor(path.resolve(root,input));
    const json=JSON.parse(fs.readFileSync(path.join(dir,'package.json')));
    dependencies.set(json.name,{name:json.name,version:json.version,license:license(dir)});
  }
  bundles.push({package:pkg,file:path.basename(outfile),sha256:crypto.createHash('sha256').update(fs.readFileSync(outfile)).digest('hex')});
}
const deps=[...dependencies.values()].sort((a,b)=>a.name.localeCompare(b.name));
fs.writeFileSync(path.join(out,'LICENSES.txt'),deps.map(dep=>dep.name+'@'+dep.version+'\n'+dep.license).join('\n\n---\n\n'));
fs.writeFileSync(path.join(out,'manifest.json'),JSON.stringify({esbuild:version,bundles,dependencies:deps.map(({name,version})=>({name,version}))},null,2)+'\n');
