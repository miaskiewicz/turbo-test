// Build a temporary source overlay. Production files stay untouched.
const fs=require('node:fs');
const path=require('node:path');
const {createHash}=require('node:crypto');
const {execFileSync}=require('node:child_process');
const {createInstrumenter}=require('istanbul-lib-instrument');
const {sourceLines}=require('./source-lines.cjs');
const root=path.resolve(__dirname,'../..');
const out=path.resolve(process.argv[2]);
const base=process.argv[3] || 'release/0.8.10';
const localWork=path.join(root,'.local-work')+path.sep;
if(out===root || out.startsWith(root+path.sep) && !out.startsWith(localWork)) throw new Error('Use a separate overlay or the ignored .local-work directory');
fs.mkdirSync(out,{recursive:true});
const git=(...args)=>execFileSync('git',args,{cwd:root,encoding:'utf8'});
const tracked=git('ls-files','-z').split('\0').filter(Boolean);
const added=git('ls-files','--others','--exclude-standard','-z').split('\0').filter(name=>/^(src\/|tests\/(?:jest_node_audit|vitest_v5_parity).rs$|tests\/data\/(?:jest-node-audit|vitest-512-audit)\/|tests\/data\/(?:expect_surface|vi_surface|microtask-order|vitest-gaps)\/[^/]+\.(?:vitest-5\.1\.2\.(?:json|txt)|v5\.test\.js)$|tests\/branch_coverage\/|scripts\/agent\/jest-node-audit.py$)/.test(name));
for(const name of new Set([...tracked,...added])) {
 const source=path.join(root,name),target=path.join(out,name);
 if(!fs.existsSync(source) || !fs.statSync(source).isFile()) continue;
 fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(source,target);
}
const modules=path.join(out,'node_modules');if(!fs.existsSync(modules))fs.symlinkSync(path.join(root,'node_modules'),modules,'dir');
fs.mkdirSync(path.join(out,'.cargo'),{recursive:true});
for(const name of ['config','config.toml']) {
 const source=path.join(root,'.cargo',name),target=path.join(out,'.cargo',name);
 if(fs.existsSync(source))fs.copyFileSync(source,target);
 else fs.rmSync(target,{force:true});
}
const productionPaths=['src','cli.js','index.js','raster.js','scripts/vue-transform.cjs','scripts/npm-build.cjs','scripts/release-preflight.cjs'];
const changed=new Set([...git('diff','--name-only',base,'--',...productionPaths).trim().split('\n'),...added.filter(name=>name.startsWith('src/'))]);
const scope={root,overlay:out,base,files:{},javascriptBranches:{},javascriptLineMaps:{},sourceHashes:{}};
for(const name of changed) {
 if(!/\.(?:c?js|rs)$/.test(name) || /_tests(?:_[a-z])?\.rs$/.test(name))continue;
 const source=path.join(root,name);if(!fs.existsSync(source))continue;
 scope.sourceHashes[name]=createHash('sha256').update(fs.readFileSync(source)).digest('hex');
 const original=path.join(out,'branch-original',name);fs.mkdirSync(path.dirname(original),{recursive:true});fs.copyFileSync(source,original);
 let intervals=[];
 const old=git('ls-tree','--name-only',base,'--',name).trim();
 if(!old)intervals=[[1,fs.readFileSync(source,'utf8').split('\n').length]];
 else {
  const patch=git('diff','--unified=0',base,'--',name);
  for(const match of patch.matchAll(/^@@ .*?\+(\d+)(?:,(\d+))? @@/gm)) {
   const start=Number(match[1]),count=Number(match[2]??1);if(count)intervals.push([start,start+count-1]);
  }
 }
 scope.files[name]=intervals;
 if(/\.c?js$/.test(name)) {
  const lines=sourceLines(fs.readFileSync(source,'utf8'));
  intervals=intervals.map(([start,end])=>[lines.starts[start],lines.ends[end]]);
  scope.files[name]=intervals;scope.javascriptLineMaps[name]=lines.reverse;
  // Standard branch counters suffice. Truthiness counters enumerate getters and change behavior.
  const instrumenter=createInstrumenter({compact:false,preserveComments:true,produceSourceMap:true,reportLogic:false});
  // Keep the native limits marker inside its object through Istanbul's printer.
  const marker='/* __TT_NODE_BUFFER_LIMITS__ */';
  const raw=fs.readFileSync(source,'utf8').replace(marker,'__tt_native_limits_placeholder__: 0');
  const output=instrumenter.instrumentSync(raw,source).replace(/__tt_native_limits_placeholder__:\s*0/,marker);
  const branches=Object.values(instrumenter.lastFileCoverage().branchMap).filter(branch=>intervals.some(([start,end])=>branch.loc.start.line<=end && branch.loc.end.line>=start));
  scope.javascriptBranches[name]=branches.length;
  if(branches.length)fs.writeFileSync(path.join(out,name),output);
 }
}
// Export counters from real runtime contexts, without adding product instrumentation.
const runner=path.join(out,'src/runner.rs');
let runnerText=fs.readFileSync(runner,'utf8');
runnerText=runnerText.replace('    drop(collector); // drop the inspector','    __tt_dump_branch(scope, global); drop(collector); // drop the inspector');
runnerText=runnerText.replaceAll('        export_process_env(scope, &env_before);','        { let global = scope.get_current_context().global(scope); __tt_dump_branch(scope,global); }\n        export_process_env(scope, &env_before);');
runnerText=runnerText.replace('    caught_message(tc, "Worker fixture teardown failed")','    __tt_dump_branch(tc, global);\n    caught_message(tc, "Worker fixture teardown failed")');
runnerText+=`
fn __tt_dump_branch(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
 if let Ok(directory) = std::env::var("TT_BRANCH_COVERAGE_DIR") {
  let key = v8::String::new(scope, "__coverage__").unwrap();
  if let Some(value) = global.get(scope, key.into()).filter(|value| value.is_object()) {
   if let Some(json) = v8::json::stringify(scope, value) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let name = format!("{}-{}.json", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    std::fs::write(std::path::Path::new(&directory).join(name), json.to_rust_string_lossy(scope)).unwrap();
   }
  }
 }
}
`;
fs.writeFileSync(runner,runnerText);
const unit=path.join(out,'src/runner_tests_b.rs');
fs.writeFileSync(unit,fs.readFileSync(unit,'utf8').replace('    clear_registry();','    __tt_dump_branch(scope, global); clear_registry();'));
fs.writeFileSync(path.join(out,'branch-scope.json'),JSON.stringify(scope,null,2)+'\n');
console.log(JSON.stringify({overlay:out,productionFiles:Object.keys(scope.files)},null,2));
