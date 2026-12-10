"""Saved report and source/build entrypoints preserve provenance and failures."""
from contextlib import redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import profile_analyze as analyze
import profile_overlay as overlay

spec=importlib.util.spec_from_file_location('profile_cli',Path(__file__).with_name('profile.py'))
cli=importlib.util.module_from_spec(spec);spec.loader.exec_module(cli)


class SavedCommands(unittest.TestCase):
    def test_javascript_cycles_fail_and_negative_deltas_remain_explicit(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory);node={'id':1,'callFrame':{'functionName':'work'},'children':[]}
            profile={'nodes':[node],'samples':[1],'timeDeltas':[-1]}
            source=path/'cpu.json';source.write_text(json.dumps({'entry':'own.test.js','response':{'result':{'profile':profile}}}))
            value=analyze.javascript(path);self.assertEqual(value['negative_deltas'],1)
            node['children']=[1];source.write_text(json.dumps({'entry':'own.test.js','response':{'result':{'profile':profile}}}))
            with self.assertRaisesRegex(ValueError,'cycle'):analyze.javascript(path)

    def test_summary_retains_provenance_without_turning_profile_times_into_speed_claims(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory);report={'metadata':{'binary_sha256':'frozen'},'warmup':{'results':{'counts':{'numPassedTests':1}}},'capture':{'results':{'counts':{'numPassedTests':1}},'passed':True,'metrics':{'real_seconds':1}},'native':{'valid':True},'resources':{'valid':True}}
            for javascript in [None,{'files':[{'entry':'short','sampled_microseconds':2},{'entry':'long','sampled_microseconds':10}],'profile_count':2}]:
                if javascript:report['javascript']=javascript
                (path/'hotspots.json').write_text(json.dumps(report))
                value=analyze.compact_capture(path)
                self.assertEqual(value['metadata']['binary_sha256'],'frozen')
                self.assertTrue(value['correctness']['passed']);self.assertIn('never use',value['limits'])
                if javascript:self.assertEqual(value['javascript']['largest_sampled_files'][0]['entry'],'long')

    def test_summary_command_supports_capture_and_raw_reanalysis(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory);output=path/'nested/summary.json'
            for args in [['--capture',str(path)],['--native',str(path),'--javascript',str(path),'--resources',str(path/'resources.jsonl')]]:
                with patch('sys.argv',['profile',*args,'--output',str(output)]), patch.object(analyze,'compact_capture',return_value={'metadata':{}}), patch.object(analyze,'native',return_value={'valid':True}), patch.object(analyze,'javascript',return_value={'profile_count':1}), patch.object(analyze,'resource_samples',return_value={'valid':True}), redirect_stdout(io.StringIO()):
                    analyze.main()
                self.assertTrue(output.exists())
                value=json.loads(output.read_text())
                self.assertIn('metadata' if '--capture' in args else 'native',value)

    def test_missing_current_dependency_manifest_rejects_archived_inputs(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);live=root/'live';saved=root/'saved';live.mkdir();saved.mkdir()
            (saved/'Cargo.toml').write_text('must not silently adopt stale input')
            with self.assertRaisesRegex(ValueError,'Current dependency input is missing'):overlay.verify_inputs(live,saved)

    def test_prepare_keeps_source_outside_checkout_and_preserves_local_config(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory).resolve();current=root/'current';current.mkdir();(current/'node_modules').mkdir();(current/'.cargo').mkdir();(current/'.cargo/config.toml').write_text('local SDK graph')
            (current/'Cargo.toml').write_text('manifest');dest=root/'diagnostic'
            def archive(command,cwd,stdout,check):
                with tarfile.open(fileobj=stdout,mode='w') as stream:stream.add(current/'Cargo.toml',arcname='Cargo.toml')
            with patch.object(overlay,'ROOT',current), patch.object(overlay.subprocess,'run',side_effect=archive), patch.object(overlay.subprocess,'check_output',return_value='frozen-source\n'), patch.object(overlay,'instrument') as instrument, patch('sys.argv',['prepare','--base','frozen','--destination',str(dest)]), redirect_stdout(io.StringIO()):
                overlay.main()
                instrument.assert_called_once_with(dest)
            self.assertEqual((dest/'.cargo/config.toml').read_text(),'local SDK graph')
            self.assertTrue((dest/'node_modules').is_symlink())
            metadata=json.loads((dest/'profile-source.json').read_text());self.assertEqual(metadata['base_commit'],'frozen-source');self.assertTrue(metadata['diagnostic_only'])
            for blocked in [current,current/'nested']:
                with patch.object(overlay,'ROOT',current), patch('sys.argv',['prepare','--base','frozen','--destination',str(blocked)]):
                    with self.assertRaisesRegex(ValueError,'outside'):overlay.main()

    def test_sdk_checksum_is_verified_before_build(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/'sdk';path.write_bytes(b'archive')
            environment={'RUSTY_V8_ARCHIVE':str(path)}
            actual=cli.sdk_inputs(environment)['RUSTY_V8_ARCHIVE_SHA256']
            environment['RUSTY_V8_ARCHIVE_SHA256']=actual
            self.assertEqual(cli.sdk_inputs(environment)['RUSTY_V8_ARCHIVE_SHA256'],actual)
            environment['RUSTY_V8_ARCHIVE_SHA256']='wrong'
            with self.assertRaisesRegex(ValueError,'checksum mismatch'):cli.sdk_inputs(environment)

    def test_build_freezes_cargos_reported_executable_and_records_sdk(self):
        for debug in [False,True]:
            with tempfile.TemporaryDirectory() as directory:
                root=Path(directory);source=root/'source';source.mkdir();binary=root/'cargo-executable';binary.write_bytes(b'actual cargo output')
                (source/'profile-source.json').write_text(json.dumps({'diagnostic_only':True,'base_commit':'head'}))
                args=SimpleNamespace(source=source,binary_output=root/'frozen',target_dir=root/'target',debug=debug)
                artifact={'reason':'compiler-artifact','target':{'name':'turbo-test'},'executable':str(binary)}
                process=SimpleNamespace(stdout=['cargo progress\n',json.dumps({'reason':'build-finished'})+'\n',json.dumps(artifact)+'\n'],wait=lambda:0)
                with patch.object(cli.subprocess,'Popen',return_value=process), patch.object(cli,'sdk_inputs',return_value={'sdk':'checked'}), redirect_stdout(io.StringIO()):cli.build(args)
                self.assertEqual(args.binary_output.read_bytes(),binary.read_bytes())
                metadata=json.loads(Path(str(args.binary_output)+'.profile-build.json').read_text())
                self.assertEqual(metadata['sdk_inputs'],{'sdk':'checked'})
                self.assertEqual('--release' in metadata['build_command'],not debug)

    def test_build_rejects_overwrite_non_diagnostic_failure_missing_binary_and_sdk_drift(self):
        for failure in ['exists','ordinary','cargo','missing-executable','sdk-drift']:
            with tempfile.TemporaryDirectory() as directory:
                root=Path(directory);source=root/'source';source.mkdir();binary=root/'cargo-executable';binary.write_bytes(b'compiled')
                (source/'profile-source.json').write_text(json.dumps({'diagnostic_only':failure!='ordinary','base_commit':'head'}))
                args=SimpleNamespace(source=source,binary_output=root/'frozen',target_dir=root/'target',debug=False)
                if failure=='exists':args.binary_output.write_bytes(b'keep')
                artifact={'reason':'compiler-artifact','target':{'name':'turbo-test'},'executable':str(binary)}
                process=SimpleNamespace(stdout=[] if failure=='missing-executable' else [json.dumps(artifact)],wait=lambda:1 if failure=='cargo' else 0)
                checks=[{}, {'changed':'SDK'}] if failure=='sdk-drift' else [{},{}]
                with patch.object(cli.subprocess,'Popen',return_value=process), patch.object(cli,'sdk_inputs',side_effect=checks):
                    with self.assertRaises(ValueError):cli.build(args)
                self.assertFalse(Path(str(args.binary_output)+'.profile-build.json').exists())
                if failure=='exists':self.assertEqual(args.binary_output.read_bytes(),b'keep')

    def test_build_uses_source_specific_default_and_reuses_only_that_owner(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);source=root/'source';source.mkdir();binary=root/'compiled';binary.write_bytes(b'code')
            (source/'profile-source.json').write_text(json.dumps({'diagnostic_only':True,'base_commit':'head'}))
            process=SimpleNamespace(stdout=[json.dumps({'reason':'compiler-artifact','target':{'name':'turbo-test'},'executable':str(binary)})],wait=lambda:0)
            with patch.object(cli.subprocess,'Popen',return_value=process) as start,patch.object(cli,'sdk_inputs',return_value={}),redirect_stdout(io.StringIO()):
                for name in ['first','second']:
                    cli.build(SimpleNamespace(source=source,binary_output=root/name,target_dir=None,debug=False))
                    command=start.call_args.args[0]
                    self.assertEqual(command[command.index('--target-dir')+1],str(source.resolve()/'target'))
                    self.assertEqual(start.call_args.kwargs['cwd'],source.resolve())
            owner=json.loads((source/'target/.turbo-test-profile-source.json').read_text())
            self.assertEqual(owner,{'source':str(source.resolve())})

    def test_build_rejects_foreign_and_unowned_populated_targets_before_cargo(self):
        for owner in [None,{'source':'/some/other/source'}]:
            with tempfile.TemporaryDirectory() as directory:
                root=Path(directory);source=root/'source';source.mkdir();target=root/'target';target.mkdir()
                (source/'profile-source.json').write_text(json.dumps({'diagnostic_only':True,'base_commit':'head'}))
                if owner is None:(target/'old-artifact').write_bytes(b'stale')
                else:(target/'.turbo-test-profile-source.json').write_text(json.dumps(owner))
                args=SimpleNamespace(source=source,binary_output=root/'frozen',target_dir=target,debug=False)
                with patch.object(cli.subprocess,'Popen') as start,patch.object(cli,'sdk_inputs',return_value={}):
                    with self.assertRaisesRegex(ValueError,'target'):cli.build(args)
                    start.assert_not_called()
                self.assertFalse(args.binary_output.exists())

    def test_build_target_claim_handles_a_concurrent_owner_without_overwrite(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);source=root/'source';source.mkdir();target=root/'target'
            original=Path.open;claimed=False
            def race(path,mode='r',*args,**kwargs):
                nonlocal claimed
                if path.name=='.turbo-test-profile-source.json' and mode=='x' and not claimed:
                    claimed=True
                    path.write_text(json.dumps({'source':str(source)}))
                    raise FileExistsError(path)
                return original(path,mode,*args,**kwargs)
            with patch.object(Path,'open',race):cli.claim_target(source,target)
            self.assertTrue(claimed)
            self.assertEqual(json.loads((target/'.turbo-test-profile-source.json').read_text()),{'source':str(source)})

    def test_command_routes_keep_explicit_paths_and_options(self):
        from unittest.mock import Mock
        cases=[(['prepare','--base','head','--destination','/source'],'prepare'),
               (['build','--source','/source','--binary-output','/binary'],'build'),
               (['capture','--project','/app','--binary','/binary','--output','/out','--cache','/cache'],'capture'),
               (['summarize','--output','/out'],'summarize'),
               (['summarize','--output','/out','--capture','/capture','--native','/native','--javascript','/js','--resources','/resources'],'summarize')]
        for arguments,target in cases:
            handlers={name:Mock() for name in ['prepare','build','capture','summarize']}
            with patch('sys.argv',['profile',*arguments]), patch.multiple(cli,**handlers):cli.main()
            handlers[target].assert_called_once()
            if target=='build':self.assertIsNone(handlers[target].call_args.args[0].target_dir)
            for name in handlers:
                if name!=target:handlers[name].assert_not_called()


if __name__=='__main__':unittest.main()
