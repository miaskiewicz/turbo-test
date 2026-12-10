// Gate both outcomes of each changed Rust/JS branch. No source path exclusions.
const fs=require('node:fs');const path=require('node:path');
const {createCoverageMap}=require('istanbul-lib-coverage');
const [scopePath,rustPath,jsDirectory,reportPath]=process.argv.slice(2);
const scope=JSON.parse(fs.readFileSync(scopePath,'utf8'));
const coverage=createCoverageMap({});
for(const name of fs.readdirSync(jsDirectory).filter(name=>name.endsWith('.json')))coverage.merge(JSON.parse(fs.readFileSync(path.join(jsDirectory,name),'utf8')));
const changed=(name,start,end)=>scope.files[name]?.some(([a,b])=>start<=b && end>=a);
const report={base:scope.base,sourceHashes:scope.sourceHashes,productionFiles:Object.keys(scope.files),rust:[],javascript:[]};
const rust=JSON.parse(fs.readFileSync(rustPath,'utf8'));
if(!rust.data?.length) throw new Error('Empty Rust coverage export');
const rustBranches=new Map();
for(const data of rust.data)for(const file of data.files) {
 let name=path.relative(scope.overlay,file.filename);if(!scope.files[name])continue;
 for(const branch of file.branches||[]) {
  if(!changed(name,branch[0],branch[2]))continue;
  const key=name+':'+branch.slice(0,4).join(':');
  const item=rustBranches.get(key)||{file:name,line:branch[0],column:branch[1],counts:[0,0]};
  item.counts[0]+=branch[4];item.counts[1]+=branch[5];rustBranches.set(key,item);
 }
}
report.rust=[...rustBranches.values()];
if(!report.rust.length) throw new Error('No changed Rust branches measured');
for(const file of coverage.files()) {
 const name=path.relative(scope.root,file);if(!scope.files[name])continue;
 const data=coverage.fileCoverageFor(file).toJSON();
 for(const [id,branch] of Object.entries(data.branchMap)) {
  if(!changed(name,branch.loc.start.line,branch.loc.end.line))continue;
  report.javascript.push({file:name,line:scope.javascriptLineMaps?.[name]?.[branch.loc.start.line] ?? branch.loc.start.line,parserLine:branch.loc.start.line,column:branch.loc.start.column,type:branch.type,counts:data.b[id]});
 }
}
const summarize=items=>{const counts=items.flatMap(item=>item.counts);return {covered:counts.filter(n=>n>0).length,total:counts.length,percent:counts.length?100*counts.filter(n=>n>0).length/counts.length:100};};
report.summary={rust:summarize(report.rust),javascript:summarize(report.javascript)};
report.missed=[...report.rust,...report.javascript].filter(item=>item.counts.some(n=>n===0));
const missing=Object.keys(scope.files).filter(name=>/\.c?js$/.test(name) && scope.javascriptBranches[name]>0 && !coverage.files().some(file=>path.relative(scope.root,file)===name));
report.unmeasuredJavaScript=missing;
fs.writeFileSync(reportPath,JSON.stringify(report,null,2)+'\n');
console.log(JSON.stringify(report.summary,null,2));
for(const item of report.missed)console.log(item.file+':'+item.line+':'+item.column+' '+(item.type||'Rust branch')+' '+JSON.stringify(item.counts));
if(missing.length)console.error('No JS coverage:',missing.join(', '));
if(report.missed.length||missing.length)process.exitCode=1;
