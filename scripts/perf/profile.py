#!/usr/bin/env python3
"""Prepare, build, capture and summarize reusable diagnostic hotspot profiles."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

sys.dont_write_bytecode=True
from profile_capture import capture
from profile_analyze import main as summarize
from profile_overlay import main as prepare

ROOT=Path(__file__).resolve().parents[2]


def sdk_inputs(environment):
    value={}
    for key,expected in [('RUSTY_V8_ARCHIVE','RUSTY_V8_ARCHIVE_SHA256'),('RUSTY_V8_SRC_BINDING_PATH','RUSTY_V8_SRC_BINDING_SHA256')]:
        if key not in environment:continue
        actual=hashlib.sha256(Path(environment[key]).read_bytes()).hexdigest()
        if expected in environment and actual!=environment[expected]:raise ValueError(f'SDK checksum mismatch: {key}')
        value[expected]=actual
    return value


def claim_target(source,target):
    target.mkdir(parents=True,exist_ok=True)
    owner=target/'.turbo-test-profile-source.json';expected={'source':str(source)}
    if owner.exists():
        if json.loads(owner.read_text())!=expected:raise ValueError('Cargo target belongs to another source; choose a fresh --target-dir')
        return
    if any(target.iterdir()):raise ValueError('Existing unowned Cargo target; choose a fresh source-specific --target-dir')
    try:
        with owner.open('x') as stream:json.dump(expected,stream)
    except FileExistsError:
        claim_target(source,target)


def build(args):
    source=args.source.resolve();output=args.binary_output.resolve()
    if output.exists():raise ValueError('Choose a new frozen --binary-output path')
    metadata=json.loads((source/'profile-source.json').read_text())
    if not metadata['diagnostic_only']:raise ValueError('Not a diagnostic source overlay')
    log=source.parent/(source.name+'.build.log');environment=__import__('os').environ.copy()
    environment['TT_PARITY_SOURCE_COMMIT']=metadata['base_commit']
    sdk=sdk_inputs(environment)
    target=args.target_dir.resolve() if args.target_dir is not None else source/'target'
    claim_target(source,target)
    command=['cargo','build','--locked','--manifest-path',str(source/'Cargo.toml'),'--target-dir',str(target),'--message-format=json']
    if not args.debug:command.append('--release')
    executable=None
    with log.open('w') as stream:
        child=subprocess.Popen(command,cwd=source,env=environment,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        for line in child.stdout:
            stream.write(line);stream.flush()
            try:value=json.loads(line)
            except ValueError:continue
            if value.get('reason')=='compiler-artifact' and value.get('target',{}).get('name')=='turbo-test' and value.get('executable'):
                executable=Path(value['executable'])
        code=child.wait()
    if code or executable is None:raise ValueError(f'Diagnostic build failed; see {log}')
    output.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(executable,output)
    metadata.update(binary=str(output),binary_sha256=hashlib.sha256(output.read_bytes()).hexdigest(),build_command=command,build_log=str(log))
    if sdk_inputs(environment)!=sdk:raise ValueError('SDK inputs changed during build')
    metadata['sdk_inputs']=sdk
    Path(str(output)+'.profile-build.json').write_text(json.dumps(metadata,indent=2)+'\n')
    print(output)


def main():
    parser=argparse.ArgumentParser(description=__doc__);commands=parser.add_subparsers(dest='mode',required=True)
    make=commands.add_parser('prepare',help='create an isolated source overlay from an exact commit')
    make.add_argument('--base',required=True);make.add_argument('--destination',type=Path,required=True)
    compile=commands.add_parser('build',help='build and freeze the diagnostic binary; retain matching SDK inputs')
    compile.add_argument('--source',type=Path,required=True);compile.add_argument('--binary-output',type=Path,required=True)
    compile.add_argument('--target-dir',type=Path,help='fresh target owned by this source; defaults to SOURCE/target');compile.add_argument('--debug',action='store_true')
    take=commands.add_parser('capture',help='macOS full-suite native/JS stacks and process-tree resources')
    take.add_argument('--project',type=Path,required=True);take.add_argument('--source-project',type=Path)
    take.add_argument('--binary',type=Path,required=True);take.add_argument('--output',type=Path,required=True)
    take.add_argument('--cache',type=Path,required=True);take.add_argument('--jobs',type=int,default=4)
    take.add_argument('--environment',choices=['node','jsdom','turbo-dom','happy-dom']);take.add_argument('--compat',choices=['jest','vitest'])
    take.add_argument('--identity',choices=['title','declaration'],default='title');take.add_argument('--declaration-file',action='append',default=[])
    take.add_argument('--javascript',action='store_true');take.add_argument('--set-env',action='append',default=[])
    take.add_argument('runner_args',nargs=argparse.REMAINDER)
    analyze=commands.add_parser('summarize',help='analyze saved native and Inspector CPU profiles without rerunning tests')
    analyze.add_argument('--capture',type=Path);analyze.add_argument('--native',type=Path);analyze.add_argument('--javascript',type=Path);analyze.add_argument('--resources',type=Path);analyze.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    if args.mode=='prepare':
        sys.argv=[sys.argv[0],'--base',args.base,'--destination',str(args.destination)];prepare()
    elif args.mode=='build':build(args)
    elif args.mode=='capture':capture(args)
    else:
        sys.argv=[sys.argv[0],'--output',str(args.output)]
        for key in ['capture','native','javascript','resources']:
            if getattr(args,key):sys.argv+=['--'+key,str(getattr(args,key))]
        summarize()


if __name__=='__main__':main()
