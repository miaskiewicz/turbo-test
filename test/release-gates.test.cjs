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
