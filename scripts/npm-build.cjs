// Build and stage the native executable Cargo actually produced.
const fs=require('node:fs');
const path=require('node:path');
const {spawnSync}=require('node:child_process');

function isRunner(message) {
 return message.reason==='compiler-artifact' && message.target?.name==='turbo-test'
  && message.target.kind?.includes('bin') && typeof message.executable==='string';
}
function artifactPath(output) {
 const artifacts=output.split(/\r?\n/).filter(Boolean).map(line=>JSON.parse(line)).filter(isRunner);
 if(artifacts.length!==1)throw new Error('Cargo must report exactly one turbo-test executable');
 return artifacts[0].executable;
}
function stageBinary(root,file,platform=process.platform,arch=process.arch) {
 const suffix=platform==='win32'?'.exe':'';
 const dest=path.join(root,'bin',`turbo-test-${platform}-${arch}${suffix}`);
 fs.mkdirSync(path.dirname(dest),{recursive:true});
 fs.copyFileSync(file,dest);
 if(platform!=='win32')fs.chmodSync(dest,0o755);
 return dest;
}
function build(root,runner=spawnSync) {
 const result=runner('cargo',['build','--release','--locked','--bin','turbo-test','--message-format=json-render-diagnostics'],{
  cwd:root,encoding:'utf8',stdio:['inherit','pipe','inherit'],maxBuffer:64*1024*1024,
 });
 if(result.error)throw result.error;
 if(result.status!==0)throw Object.assign(new Error(`Cargo build failed (${result.status})`),{exitCode:result.status||1});
 return stageBinary(root,artifactPath(result.stdout));
}
if(require.main===module) {
 try {console.log(`placed ${build(path.resolve(__dirname,'..'))}`);}
 catch(error){console.error(error.message);process.exitCode=error.exitCode||1;}
}
module.exports={artifactPath,stageBinary,build};
