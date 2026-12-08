// Build a temporary source overlay. Production files stay untouched.
const fs=require('node:fs');
const path=require('node:path');
const {execFileSync}=require('node:child_process');
const {createInstrumenter}=require('istanbul-lib-instrument');
const root=path.resolve(__dirname,'../..');
const out=path.resolve(process.argv[2]);
const base=process.argv[3] || 'release/0.8.10';
if(out===root || out.startsWith(root+path.sep)) throw new Error('Use a separate temporary overlay');
fs.mkdirSync(out,{recursive:true});
const git=(...args)=>execFileSync('git',args,{cwd:root,encoding:'utf8'});
const tracked=git('ls-files','-z').split('\0').filter(Boolean);
const added=git('ls-files','--others','--exclude-standard','-z').split('\0').filter(name=>/^(src\/|tests\/jest_node_audit.rs$|tests\/data\/jest-node-audit\/|tests\/branch_coverage\/|scripts\/agent\/jest-node-audit.py$)/.test(name));
for(const name of new Set([...tracked,...added])) {
 const source=path.join(root,name),target=path.join(out,name);
 if(!fs.existsSync(source) || !fs.statSync(source).isFile()) continue;
 fs.mkdirSync(path.dirname(target),{recursive:true});fs.copyFileSync(source,target);
}
const modules=path.join(out,'node_modules');if(!fs.existsSync(modules))fs.symlinkSync(path.join(root,'node_modules'),modules,'dir');
fs.mkdirSync(path.join(out,'.cargo'),{recursive:true});fs.copyFileSync(path.join(root,'.cargo/config.toml'),path.join(out,'.cargo/config.toml'));
const changed=new Set([...git('diff','--name-only',base,'--','src').trim().split('\n'),...added.filter(name=>name.startsWith('src/'))]);
const scope={root,overlay:out,base,files:{},javascriptBranches:{}};
for(const name of changed) {
 if(!/\.(js|rs)$/.test(name) || /_tests(?:_[a-z])?\.rs$/.test(name))continue;
 const source=path.join(root,name);if(!fs.existsSync(source))continue;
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
 if(name.endsWith('.js')) {
  const instrumenter=createInstrumenter({compact:false,preserveComments:true,produceSourceMap:true,reportLogic:true});
  const output=instrumenter.instrumentSync(fs.readFileSync(source,'utf8'),source);
  const branches=Object.values(instrumenter.lastFileCoverage().branchMap).filter(branch=>intervals.some(([start,end])=>branch.loc.start.line<=end && branch.loc.end.line>=start));
  scope.javascriptBranches[name]=branches.length;
  if(branches.length)fs.writeFileSync(path.join(out,name),output);
 }
}
// Export counters from real runtime contexts, without adding product instrumentation.
const runner=path.join(out,'src/runner.rs');
let runnerText=fs.readFileSync(runner,'utf8');
runnerText=runnerText.replace('    drop(collector); // drop the inspector','    __tt_dump_branch(scope, global); drop(collector); // drop the inspector');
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
