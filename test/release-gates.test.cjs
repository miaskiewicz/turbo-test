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

test('all registry Cargo jobs restore the permanent patched SDK',()=>{
 for(const job of ['build','coverage','lint','publish-crate']) {
  const section=workflow.split(`\n  ${job}:\n`)[1].split(/\n  [a-z][a-z-]*:\n/)[0];
  assert.match(section,/uses: \.\/\.github\/actions\/release-sdk/,`${job} lacks verified SDK restore`);
 }
 const build=workflow.split('\n  build:\n')[1].split('\n  coverage:\n')[0];
 assert.match(build,/cargo package --locked -p turbo-test --allow-dirty/);
});

test('auxiliary registry native jobs restore exactly one permanent SDK',()=>{
 const auxiliary=fs.readFileSync(path.join(__dirname,'../.github/workflows/windows-experimental.yml'),'utf8').replaceAll('\r\n','\n');
 for(const job of ['windows-test','legacy-addon-consumer','review-linux-tests','review-linux-coverage']) {
  const section=auxiliary.split(`\n  ${job}:\n`)[1].split(/\n  [a-z][a-z-]*:\n/)[0];
  assert.equal((section.match(/uses: \.\/\.github\/actions\/release-sdk/g)||[]).length,1,job);
 }
 const action=fs.readFileSync(path.join(__dirname,'../.github/actions/release-sdk/action.yml'),'utf8');
 assert.match(action,/82d00da4e3a320aa9a18325f610c13a4fc233db2/);
 assert.match(action,/release_sdk_158\.py/);
 assert.match(action,/python-version: '3\.13'/);
 assert.match(action,/--variant default >> "\$GITHUB_ENV"/);
 assert.doesNotMatch(action,/prepare-generated|V8_FROM_SOURCE|prepare-local-dom/);
});

test('Linux x64 release builds its SDK from pinned sources on the 2.35 baseline',()=>{
 const action=fs.readFileSync(path.join(__dirname,'../.github/actions/release-sdk/action.yml'),'utf8');
 const build=workflow.split('\n  build:\n')[1].split('\n  coverage:\n')[0];
 assert.match(build,/build-linux-x64-from-source: \$\{\{ matrix\.target == 'x86_64-unknown-linux-gnu' \}\}/);
 assert.match(action,/046cc17982980d90725e3c844f2c0c26af2b5022/);
 assert.match(action,/verify-v8-source-identity\.py/);
 assert.match(action,/install_linux_x64_bindgen_158\.sh/);
 assert.match(action,/GN_ARGS: use_sysroot=false/);
 assert.match(action,/build_158_sdk\.sh/);
 assert.match(workflow,/SDK build diagnostics/);
 assert.match(build,/GLIBC_2\.35/);
});

test('verified SDK link paths survive cached build outputs and keep coverage flags',()=>{
 const action=fs.readFileSync(path.join(__dirname,'../.github/actions/release-sdk/action.yml'),'utf8');
 assert.match(action,/python scripts\/v8-native-flags\.py >> "\$GITHUB_ENV"/);
 assert.match(workflow,/python3 scripts\/test_v8_native_flags\.py/);
 assert.match(workflow,/coverage-compressed-debug-verified-sdk-link-v2/);
 assert.match(workflow,/npm_config_fetch_retries: '5'/);
 assert.match(workflow,/npm_config_fetch_retry_maxtimeout: '10000'/);
});

test('source SDK prepares the pinned generated crate before the costly native build',()=>{
 const action=fs.readFileSync(path.join(__dirname,'../.github/actions/release-sdk/action.yml'),'utf8');
 const prepare='python .release-sdk-source/crates/turbo-dom-v8/scripts/generate_158.py --download --write';
 assert.ok(action.includes(prepare));
 assert.ok(action.indexOf(prepare)<action.indexOf('bash .release-sdk-source/crates/turbo-dom-v8/scripts/build_158_sdk.sh'));
});

test('Linux source SDK disk is reclaimed without dropping debug maps or test gates',()=>{
 const action=fs.readFileSync(path.join(__dirname,'../.github/actions/release-sdk/action.yml'),'utf8');
 const compact=action.indexOf('python scripts/compact-v8-sdk.py');
 assert.ok(compact>action.indexOf('bash .release-sdk-source/crates/turbo-dom-v8/scripts/build_158_sdk.sh'));
 assert.ok(compact<action.indexOf('python scripts/v8-native-flags.py'));
 assert.match(workflow,/python3 scripts\/test_compact_v8_sdk\.py/);
 const build=workflow.split('\n  build:\n')[1].split('\n  coverage:\n')[0];
 assert.match(build,/Free Linux x64 build disk/);
 assert.match(build,/--compress-debug-sections=zlib/);
 assert.match(build,/turbo-test-release-sdk\/x86_64-unknown-linux-gnu\/librusty_v8\.a/);
 assert.match(build,/cargo test --locked --no-fail-fast/);
});

test('each platform build has the requested two-hour job limit',()=>{
 const build=workflow.split('\n  build:\n')[1].split('\n  coverage:\n')[0];
 assert.match(build,/timeout-minutes: 120/);
});

test('Linux baseline SDK restores only an exact verified input key before source fallback',()=>{
 const action=fs.readFileSync(path.join(__dirname,'../.github/actions/release-sdk/action.yml'),'utf8');
 assert.match(action,/actions\/cache\/restore@v4/);
 assert.match(action,/actions\/cache\/save@v4/);
 assert.match(action,/hashFiles\('scripts\/v8-linux-sdk\.json'\)/);
 assert.doesNotMatch(action,/restore-keys:/);
 assert.match(action,/reuse-v8-sdk\.py restore/);
 assert.match(action,/reuse-v8-sdk\.py seal/);
 assert.match(action,/steps\.linux-sdk\.outputs\.ready != 'true'/);
 assert.match(workflow,/python3 scripts\/test_reuse_v8_sdk\.py/);
 const build=workflow.split('\n  build:\n')[1].split('\n  coverage:\n')[0];
 assert.match(build,/actions: read/);
 assert.match(build,/cargo test --locked --no-fail-fast/);
 assert.match(build,/GLIBC_2\.35/);
});

test('release PR runs all four platforms without a second manual workflow',()=>{
 const expression=workflow.match(/^        include: \$\{\{ (.+) \}\}$/m)[1];
 const matrix=new Function('github','fromJSON','startsWith','return '+expression);
 for(const [event,branch,count] of [['pull_request','release/0.8.8',4],['pull_request','release/0.8.10',4],['pull_request','release/0.9.0',4],['pull_request','release-notes',3],['pull_request','feature',3],['workflow_dispatch','',4],['push','',4]]){
  const targets=matrix({event_name:event,head_ref:branch},JSON.parse,(value,prefix)=>value.startsWith(prefix));
  assert.equal(targets.length,count,event+':'+branch);
  if(count===4)assert.ok(targets.some(target=>target.target==='aarch64-apple-darwin'));
 }
});
