"""Capture one native suite with separate diagnostic stack/resource collection."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import time

ROOT=Path(__file__).resolve().parents[2]
RECORDED_ENVIRONMENT={
    'CI','NO_COLOR','TZ','NODE_ENV','TURBO_CACHE_DIR','TURBO_CHAI','TURBO_ESBUILD',
    'TURBO_MIME','TURBO_NODE_EXECUTABLE','TURBO_LEGACY_ADDON_BRIDGE',
    'TURBO_LEGACY_ADDON_PACKAGES','TURBO_JOBS','TURBO_V8_FLAGS',
    'TURBO_REUSE_ISOLATE','TURBO_ZERO_DELAY_TIMERS','TURBO_CHROME_MEDIA',
    'TURBO_CSS_TRANSITIONS','TURBO_RASTER',
}


def recorded_environment(environment):
    return {key:value for key,value in environment.items() if key in RECORDED_ENVIRONMENT}


def write(path,value):
    Path(path).write_text(json.dumps(value,indent=2)+'\n')


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def fingerprint(project,source):
    top=subprocess.check_output(['git','rev-parse','--show-toplevel'],cwd=source,text=True).strip()
    if Path(top).resolve()!=source.resolve():raise ValueError('--source-project must be the checkout root')
    names=subprocess.check_output(['git','ls-files','-z'],cwd=source).split(b'\0');value=hashlib.sha256()
    for name in sorted(name for name in names if name):
        path=project/os.fsdecode(name);value.update(name+b'\0');value.update(path.read_bytes() if path.is_file() else b'<missing>')
    return value.hexdigest()


def resources(path):
    result={}
    for line in Path(path).read_text().splitlines():
        words=line.split()
        if len(words)==2 and words[0] in ['real','user','sys']:result[words[0]+'_seconds']=float(words[1])
        elif words and words[0].isdigit():result[' '.join(words[1:])]=int(words[0])
    result['cpu_seconds']=result['user_seconds']+result['sys_seconds']
    return result


def report_path(command,project,directory):
    for index,value in enumerate(command):
        if value in ['--outputFile','--output-file']:
            if index+1>=len(command):raise ValueError('Missing JSON output path')
            path=Path(command[index+1]);return path if path.is_absolute() else project/path
        if value.startswith(('--outputFile=','--output-file=')):
            path=Path(value.split('=',1)[1]);return path if path.is_absolute() else project/path
    return directory/'stdout.json'


def results(report,project,identity='title',declaration_files=()):
    files=[]
    for suite in report.get('testResults',[]):
        path=Path(suite['name']);path=path if path.is_absolute() else project/path;relative=str(path.relative_to(project))
        if identity=='declaration' or relative in declaration_files:
            tests=[(index,tuple(row.get('ancestorTitles',[])),row['status']) for index,row in enumerate(suite.get('assertionResults',[]))]
        else:
            tests=sorted((tuple(row.get('ancestorTitles',[])),row['title'],row['status']) for row in suite.get('assertionResults',[]))
        files.append({'file':relative,'status':suite['status'],'tests':tests})
    return {'counts':{key:report.get(key) for key in ['numTotalTests','numPassedTests','numFailedTests','numPendingTests','numTodoTests','numTotalTestSuites','numPassedTestSuites','numFailedTestSuites','success']},'files':sorted(files,key=lambda row:row['file'])}


def passed(code,report):
    return code==0 and report.get('success') is True and report.get('numPassedTests',0)>0 and report.get('numFailedTests')==0 and report.get('numFailedTestSuites')==0


def process_tree(pid):
    output=subprocess.check_output(['ps','-axo','pid=,ppid=,pcpu=,rss=,comm='],text=True);rows=[]
    for line in output.splitlines():
        identity,parent,cpu,rss,name=line.strip().split(None,4)
        rows.append({'pid':int(identity),'parent':int(parent),'cpu_percent':float(cpu),'rss_kib':int(rss),'name':Path(name).name})
    included={pid}
    while True:
        children={row['pid'] for row in rows if row['parent'] in included}
        if children<=included:break
        included.update(children)
    selected=[row for row in rows if row['pid'] in included]
    return {'monotonic':time.monotonic(),'processes':selected,'sum_rss_kib':sum(row['rss_kib'] for row in selected)}


def start_sample(pid,output,log):
    child=subprocess.run(['pgrep','-P',str(pid)],capture_output=True,text=True).stdout.splitlines()
    if not child:return None
    return subprocess.Popen(['/usr/bin/sample',child[0],'15','1','-file',str(output)],stdout=log,stderr=log)


def supervise(process,directory):
    index=0;sampler=None
    with (directory/'resource-samples.jsonl').open('w') as stream,(directory/'native-sampler.log').open('w') as log:
        while process.poll() is None:
            stream.write(json.dumps(process_tree(process.pid))+'\n');stream.flush()
            if sampler is None or sampler.poll() is not None:
                sampler=start_sample(process.pid,directory/f'native-sample-{index:03}.txt',log);index+=1
            time.sleep(1)
        if sampler is not None:sampler.wait()
    return process.returncode


def execute(command,project,env,directory,sample,identity='title',declaration_files=()):
    directory.mkdir(parents=True,exist_ok=False)
    artifact=report_path(command,project,directory)
    if artifact!=directory/'stdout.json' and artifact.exists():
        shutil.copy2(artifact,directory/'preexisting-report.json');artifact.unlink()
    with (directory/'stdout.json').open('w') as out,(directory/'stderr.log').open('w') as err:
        child=subprocess.Popen(['/usr/bin/time','-lp','-o',str(directory/'resources.txt'),*command],cwd=project,env=env,stdout=out,stderr=err)
        code=supervise(child,directory) if sample else child.wait()
    report=json.loads(artifact.read_text())
    value={'exit':code,'passed':passed(code,report),'metrics':resources(directory/'resources.txt'),'results':results(report,project,identity,declaration_files),'report_path':str(artifact)}
    write(directory/'result.json',value)
    return value


def environment(args):
    env=os.environ.copy();env.pop('TT_CPU_PROFILE_DIR',None)
    for value in args.set_env:
        key,separator,text=value.partition('=')
        if not separator:raise ValueError('--set-env needs KEY=VALUE')
        env[key]=text
    if 'TURBO_UPDATE_SNAPSHOTS' in env:raise ValueError('Unset TURBO_UPDATE_SNAPSHOTS for a profile capture')
    env.update(CI='1',NO_COLOR='1',TURBO_CACHE_DIR=str(args.cache.resolve()))
    env.pop('FORCE_COLOR',None);env.pop('FORCE_TTY',None)
    env.setdefault('TURBO_CHAI',str(ROOT/'node_modules/chai/index.js'))
    env.setdefault('TURBO_ESBUILD',str(ROOT/'node_modules/esbuild/bin/esbuild'))
    env.setdefault('TURBO_MIME',str(ROOT/'node_modules/mime/dist/src/index.js'))
    env.setdefault('TURBO_NODE_EXECUTABLE',shutil.which('node'))
    return env


def capture(args):
    if platform.system()!='Darwin':raise ValueError('Native capture currently requires macOS sample and /usr/bin/time -lp')
    from profile_analyze import native,javascript,resource_samples
    project=args.project.resolve();source=(args.source_project or args.project).resolve();output=args.output.resolve();binary=args.binary.resolve()
    before=fingerprint(source,source)
    if fingerprint(project,source)!=before:raise ValueError('Run copy differs from the source checkout')
    output.mkdir(parents=True,exist_ok=False);env=environment(args)
    command=[str(binary),'--jobs',str(args.jobs),'--reporter','json']
    if args.environment:command+=['--environment',args.environment]
    if args.compat:command+=['--compat',args.compat]
    command+=args.runner_args[1:] if args.runner_args[:1]==['--'] else args.runner_args
    provenance=Path(str(binary)+'.profile-build.json')
    if args.javascript and not provenance.is_file():raise ValueError('JS capture needs the .profile-build.json sidecar from profile.py build')
    build=json.loads(provenance.read_text()) if provenance.is_file() else None
    if build is not None and build['binary_sha256']!=digest(binary):raise ValueError('Diagnostic binary differs from its build manifest')
    metadata={'controller_sources_sha256':{name:digest(Path(__file__).with_name(name)) for name in ['profile_capture.py','profile_analyze.py']},'build':build,'diagnostic_only':True,'project':str(project),'source_project':str(source),'source_sha256':before,'binary_sha256':digest(binary),'command':command,'host':platform.platform(),'identity_policy':{'default':args.identity,'declaration_files':args.declaration_file},'cache_policy':'one full warmup; separate persistent cache','environment':recorded_environment(env)}
    commit=subprocess.run(['git','rev-parse','HEAD'],cwd=source,capture_output=True,text=True)
    metadata['source_commit']=commit.stdout.strip() if commit.returncode==0 else None
    metadata['source_tracked_status']=subprocess.check_output(['git','status','--porcelain','--untracked-files=no'],cwd=source,text=True)
    write(output/'metadata.json',metadata)
    warm=execute(command,project,env,output/'warmup',False,args.identity,args.declaration_file)
    tracked=set(subprocess.check_output(['git','ls-files','-z'],cwd=source).decode().split('\0'))-{''}
    outside={row['file'] for row in warm['results']['files']}-tracked
    if outside:raise ValueError(f'Discovered non-checkout test files; use a clean source copy: {sorted(outside)[:5]}')
    if not warm['passed']:raise ValueError('Warmup tests failed; keep raw results and fix before profiling')
    if before!=fingerprint(source,source) or before!=fingerprint(project,source):raise ValueError('Inputs changed during warmup')
    if args.javascript:
        directory=output/'javascript';directory.mkdir();env['TT_CPU_PROFILE_DIR']=str(directory)
    sampled=execute(command,project,env,output/'capture',True,args.identity,args.declaration_file)
    metadata['inputs_unchanged']=before==fingerprint(source,source)==fingerprint(project,source) and digest(binary)==metadata['binary_sha256']
    metadata['results_unchanged']=sampled['results']==warm['results']
    report={'metadata':metadata,'warmup':warm,'capture':sampled,'native':native(output/'capture'),'resources':resource_samples(output/'capture/resource-samples.jsonl')}
    if args.javascript:
        report['javascript']=javascript(output/'javascript')
        entries={str(Path(row['entry']).relative_to(project)) for row in report['javascript']['files']}
        expected={row['file'] for row in sampled['results']['files']}
        report['javascript']['missing_entries']=sorted(expected-entries)
        report['javascript']['extra_entries']=sorted(entries-expected)
        metadata['javascript_entries_complete']=entries==expected
        if not report['javascript']['profile_count']:raise ValueError('No JS profiles; use the diagnostic build prepared by profile.py')
    write(output/'hotspots.json',report)
    if not sampled['passed'] or not metadata['inputs_unchanged'] or not metadata['results_unchanged'] or not report['native']['valid'] or not metadata.get('javascript_entries_complete',True):
        raise ValueError('Invalid capture; inspect retained tests/input hashes/native sampler results')
    print(output/'hotspots.json')
