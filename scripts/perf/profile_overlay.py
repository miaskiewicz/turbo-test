#!/usr/bin/env python3
"""Make an isolated diagnostic overlay. Never use this build for timing decisions."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tarfile

ROOT=Path(__file__).resolve().parents[2]


def replace(text,old,new):
    if text.count(old)!=1:
        raise ValueError(f'Expected one profile hook, found {text.count(old)}: {old[:90]}')
    return text.replace(old,new)


def verify_inputs(current,archived):
    import hashlib
    hashes={}
    for name in ['Cargo.toml','Cargo.lock','package.json','package-lock.json']:
        live=current/name;saved=archived/name
        if not live.exists():
            if saved.exists():raise ValueError(f'Current dependency input is missing: {name}')
            continue
        if saved.exists() and saved.read_bytes()!=live.read_bytes():
            raise ValueError(f'Dependency input differs from --base: {name}; use the matching checkout')
        if not saved.exists():shutil.copy2(live,saved)
        hashes[name]=hashlib.sha256(saved.read_bytes()).hexdigest()
    return hashes


def instrument(dest):
    path=dest/'src/coverage.rs';text=path.read_text()
    old='dispatch(&session, br#"{"id":2,"method":"Profiler.startPreciseCoverage","params":{"callCount":true,"detailed":true}}"#);'
    new='''if std::env::var_os("TT_CPU_PROFILE_DIR").is_some() {
            dispatch(&session, br#"{"id":2,"method":"Profiler.setSamplingInterval","params":{"interval":1000}}"#);
            dispatch(&session, br#"{"id":4,"method":"Profiler.start"}"#);
        } else {
            '''+old+'''
        }'''
    text=replace(text,old,new)
    old='''        dispatch(
            session,
            br#"{"id":3,"method":"Profiler.takePreciseCoverage"}"#,
        );'''
    new='''        let message: &[u8] = if std::env::var_os("TT_CPU_PROFILE_DIR").is_some() {
            br#"{"id":3,"method":"Profiler.stop"}"#
        } else {
            br#"{"id":3,"method":"Profiler.takePreciseCoverage"}"#
        };
        dispatch(session,message);'''
    text=replace(text,old,new);path.write_text(text)
    path=dest/'src/runner.rs';text=path.read_text()
    text=replace(text,'crate::coverage::enabled().then(|| crate::coverage::Collector::new(isolate));','(crate::coverage::enabled() || std::env::var_os("TT_CPU_PROFILE_DIR").is_some()).then(|| crate::coverage::Collector::new(isolate));')
    text=replace(text,'            coverage_accumulate(&json);','''            if std::env::var_os("TT_CPU_PROFILE_DIR").is_some() { dump_cpu_profile(entry_abs,&json); }
            else { coverage_accumulate(&json); }''')
    begin=text.index('fn run_test_file_reused(');end=text.index('/// Await worker fixture cleanup',begin);part=text[begin:end]
    part=replace(part,'        v8::scope!(let scope, isolate);','''        let mut cpu_collector=std::env::var_os("TT_CPU_PROFILE_DIR").is_some().then(||crate::coverage::Collector::new(isolate));
        v8::scope!(let scope, isolate);''')
    part=replace(part,'        let global = context.global(scope);','''        let global = context.global(scope);
        if let Some(c)=cpu_collector.as_mut(){c.start(context);}''')
    part=replace(part,'        drop_pending_code_caches();','''        drop_pending_code_caches();
        if let Some(c)=cpu_collector.as_mut(){
            if let Some(json)=c.take(){dump_cpu_profile(entry_abs,&json);}
            c.stop(context);
        }
        drop(cpu_collector);''')
    text=text[:begin]+part+text[end:]
    text+='''
fn dump_cpu_profile(entry: &std::path::Path, json: &str) {
    if let Some(directory)=std::env::var_os("TT_CPU_PROFILE_DIR") {
        static NEXT: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
        let sequence=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let value:serde_json::Value=serde_json::from_str(json).expect("CPU profile response");
        assert!(value.get("error").is_none(),"CPU profile error: {json}");
        let output=serde_json::json!({"entry":entry,"response":value});
        std::fs::create_dir_all(&directory).unwrap();
        let name=format!("{}-{}.json",std::process::id(),sequence);
        std::fs::write(std::path::Path::new(&directory).join(name),serde_json::to_vec(&output).unwrap()).unwrap();
    }
}
'''
    path.write_text(text)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--base',required=True)
    parser.add_argument('--destination',type=Path,required=True)
    args=parser.parse_args()
    dest=args.destination.resolve()
    if dest==ROOT or ROOT in dest.parents:
        raise ValueError('Keep diagnostic source overlays outside the repository')
    dest.mkdir(parents=True,exist_ok=False)
    archive=dest.parent/(dest.name+'.source.tar')
    with archive.open('wb') as stream:subprocess.run(['git','archive',args.base],cwd=ROOT,stdout=stream,check=True)
    with tarfile.open(archive) as tar:tar.extractall(dest,filter='data')
    dependency_inputs=verify_inputs(ROOT,dest)
    (dest/'node_modules').symlink_to(ROOT/'node_modules',target_is_directory=True)
    (dest/'.cargo').mkdir(exist_ok=True)
    for name in ['config','config.toml']:
        if (ROOT/'.cargo'/name).exists():shutil.copy2(ROOT/'.cargo'/name,dest/'.cargo'/name)
    instrument(dest)
    import hashlib,json
    (dest/'profile-source.json').write_text(json.dumps({'base_commit':subprocess.check_output(['git','rev-parse',args.base],cwd=ROOT,text=True).strip(),'archive_sha256':hashlib.sha256(archive.read_bytes()).hexdigest(),'recipe_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'diagnostic_only':True,'dependency_input_sha256':dependency_inputs,'note':'Inspector CPU sampling overlay; never use for A/B timing decisions'},indent=2)+'\n')
    print(dest)


if __name__=='__main__':main()
