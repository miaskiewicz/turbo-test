const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const workflow=fs.readFileSync(path.join(__dirname,'../.github/workflows/ci.yml'),'utf8').replaceAll('\r\n','\n');
const gates=['build','release-guard','coverage','lint','complexity-rust','complexity-js','npm-lockfile'];
for(const job of ['publish','publish-crate']) {
 test(`${job} waits for every release quality gate`,()=>{
  const section=workflow.split(`\n  ${job}:\n`)[1]?.split(/\n  [a-z][\w-]*:/)[0];
  assert.ok(section,`missing ${job} job`);
  const match=section.match(/^    needs:\s*\[([^\]]*)\]/m);
  assert.ok(match,`${job} needs an explicit quality-gate list`);
  const needs=match[1].split(',').map(value=>value.trim());
  for(const gate of gates) assert.ok(needs.includes(gate),`${job} can publish before ${gate}`);
 });
}
test('tag guard checks all five root versions through the shared verifier',()=>{
 const section=workflow.split('\n  release-guard:\n')[1].split('\n  publish:\n')[0];
 assert.match(section,/node scripts\/release-preflight\.cjs tag \. "\$tag"/);
});
test('npm publication validates native artifacts and packed contents first',()=>{
 const section=workflow.split('\n  publish:\n')[1].split('\n  publish-crate:\n')[0];
 assert.match(section,/release-preflight\.cjs artifacts artifacts bin/);
 assert.match(section,/npm pack --dry-run --ignore-scripts --json/);
 assert.match(section,/release-preflight\.cjs pack pack-preview\.json/);
 assert.ok(section.indexOf('release-preflight.cjs pack')<section.indexOf('npm publish'));
 assert.doesNotMatch(section,/npm pkg set version/);
});
test('crate publication keeps lock enforcement enabled',()=>{
 assert.match(workflow,/cargo publish --locked -p turbo-test --allow-dirty/);
});

test('release binary build keeps the committed Cargo lock',()=>{
 assert.match(workflow,/cargo build --release --locked --bin turbo-test --target/);
});
