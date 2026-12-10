"""Capture acceptance must reject stale or mismatched correctness evidence."""
from contextlib import ExitStack, redirect_stdout
import io
import json
from pathlib import Path
from types import SimpleNamespace
import tempfile
import unittest
from unittest.mock import patch

import profile_capture as capture
import profile_analyze as analyze


class CaptureAcceptance(unittest.TestCase):
    def run_capture(self,change=None,javascript=False):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory).resolve();project=root/'project';project.mkdir();binary=root/'native';binary.write_bytes(b'frozen')
            args=SimpleNamespace(project=project,source_project=None,output=root/'output',binary=binary,
                                 javascript=javascript,jobs=4,environment='node',compat='jest',runner_args=['--'],
                                 identity='title',declaration_file=[],cache=root/'cache',set_env=[])
            if javascript:Path(str(binary)+'.profile-build.json').write_text(json.dumps({'binary_sha256':capture.digest(binary)}))
            result={'exit':0,'passed':True,'metrics':{},'results':{'counts':{'numPassedTests':1},'files':[{'file':'a.test.js','status':'passed','tests':[('case','passed')]}]}}
            state={'warm':json.loads(json.dumps(result)),'sample':json.loads(json.dumps(result)),
                   'native':{'valid':True},'fingerprints':['same']*6,
                   'javascript':{'profile_count':1,'files':[{'entry':str(project/'a.test.js')}]},'tracked':b'a.test.js\0'}
            if change:change(args,state)
            calls=[]
            def execute(*values):
                calls.append(values)
                return state['sample'] if values[4] else state['warm']
            def output(command,**kwargs):
                return state['tracked'] if 'ls-files' in command else ''
            with ExitStack() as stack:
                stack.enter_context(patch.object(capture.platform,'system',return_value='Darwin'))
                stack.enter_context(patch.object(capture,'fingerprint',side_effect=state['fingerprints']))
                stack.enter_context(patch.object(capture,'environment',return_value={}))
                stack.enter_context(patch.object(capture,'execute',side_effect=execute))
                stack.enter_context(patch.object(capture.subprocess,'check_output',side_effect=output))
                stack.enter_context(patch.object(capture.subprocess,'run',return_value=SimpleNamespace(stdout='source-sha',returncode=0)))
                stack.enter_context(patch.object(analyze,'native',return_value=state['native']))
                stack.enter_context(patch.object(analyze,'javascript',return_value=state['javascript']))
                stack.enter_context(patch.object(analyze,'resource_samples',return_value={'valid':True}))
                error=None
                with redirect_stdout(io.StringIO()):
                    try:capture.capture(args)
                    except ValueError as caught:error=str(caught)
            report=args.output/'hotspots.json'
            return error,len(calls),json.loads(report.read_text()) if report.exists() else None

    def test_complete_native_and_javascript_capture_records_all_guards(self):
        for javascript in [False,True]:
            error,count,report=self.run_capture(javascript=javascript)
            self.assertIsNone(error);self.assertEqual(count,2)
            self.assertTrue(report['metadata']['inputs_unchanged'])
            self.assertTrue(report['metadata']['results_unchanged'])
            self.assertTrue(report['capture']['passed'])

    def test_failed_warmup_never_starts_sampled_run(self):
        error,count,_=self.run_capture(lambda args,state:state['warm'].update(passed=False))
        self.assertIn('Warmup tests failed',error);self.assertEqual(count,1)

    def test_non_checkout_discovery_never_starts_sampled_run(self):
        error,count,_=self.run_capture(lambda args,state:state.update(tracked=b'other.test.js\0'))
        self.assertIn('non-checkout',error);self.assertEqual(count,1)

    def test_source_copy_and_mid_warmup_changes_are_rejected(self):
        for fingerprints,expected in [(['same','different'],'Run copy differs'),(['same','same','different'],'Inputs changed during warmup')]:
            error,_,_=self.run_capture(lambda args,state:state.update(fingerprints=fingerprints))
            self.assertIn(expected,error)

    def test_capture_failure_identity_drift_and_missing_native_data_are_retained(self):
        changes=[lambda args,state:state['sample'].update(passed=False),
                 lambda args,state:state['sample']['results']['counts'].update(numPassedTests=2),
                 lambda args,state:state['native'].update(valid=False)]
        for change in changes:
            error,count,report=self.run_capture(change)
            self.assertIn('Invalid capture',error);self.assertEqual(count,2)
            self.assertIsNotNone(report)

    def test_missing_and_mismatched_javascript_entries_are_rejected(self):
        for change,expected in [(lambda args,state:state['javascript'].update(profile_count=0),'No JS profiles'),
                                (lambda args,state:state['javascript'].update(files=[]),'Invalid capture')]:
            error,_,_=self.run_capture(change,javascript=True)
            self.assertIn(expected,error)

    def test_javascript_build_provenance_is_required_and_checked(self):
        def missing(args,state):Path(str(args.binary)+'.profile-build.json').unlink()
        def mismatch(args,state):args.binary.write_bytes(b'replaced')
        for change,expected in [(missing,'sidecar'),(mismatch,'differs from its build manifest')]:
            error,count,_=self.run_capture(change,javascript=True)
            self.assertIn(expected,error);self.assertEqual(count,0)

    def test_snapshot_updates_and_malformed_env_are_rejected(self):
        args=SimpleNamespace(set_env=[],cache=Path('/cache'))
        with patch.dict(capture.os.environ,{'TURBO_UPDATE_SNAPSHOTS':'1'},clear=True):
            with self.assertRaisesRegex(ValueError,'Unset TURBO_UPDATE_SNAPSHOTS'):capture.environment(args)
        args.set_env=['missing-equals']
        with patch.dict(capture.os.environ,{},clear=True):
            with self.assertRaisesRegex(ValueError,'KEY=VALUE'):capture.environment(args)

    def test_fingerprint_detects_bytes_missing_files_and_wrong_checkout_root(self):
        with tempfile.TemporaryDirectory() as directory:
            source=Path(directory).resolve();(source/'own.js').write_text('before')
            def output(command,**kwargs):
                return b'own.js\0missing.js\0' if 'ls-files' in command else str(source)
            with patch.object(capture.subprocess,'check_output',side_effect=output):
                before=capture.fingerprint(source,source)
                (source/'own.js').write_text('after')
                self.assertNotEqual(before,capture.fingerprint(source,source))
            with patch.object(capture.subprocess,'check_output',return_value='/other'):
                with self.assertRaisesRegex(ValueError,'checkout root'):capture.fingerprint(source,source)

    def test_process_tree_counts_descendants_but_excludes_unrelated_processes(self):
        rows='10 1 1.0 20 /bin/native\n11 10 2.0 30 /bin/node\n12 11 3.0 40 /bin/esbuild\n99 1 5.0 100 /bin/unrelated\n'
        with patch.object(capture.subprocess,'check_output',return_value=rows):
            report=capture.process_tree(10)
        self.assertEqual([row['pid'] for row in report['processes']],[10,11,12])
        self.assertEqual(report['sum_rss_kib'],90)

    def test_sampler_attaches_to_native_child_and_handles_already_exited_runner(self):
        with patch.object(capture.subprocess,'run',return_value=SimpleNamespace(stdout='')):
            self.assertIsNone(capture.start_sample(10,Path('/out'),None))
        with patch.object(capture.subprocess,'run',return_value=SimpleNamespace(stdout='11\n12\n')):
            with patch.object(capture.subprocess,'Popen',return_value='sampler') as spawn:
                self.assertEqual(capture.start_sample(10,Path('/out'),None),'sampler')
                self.assertEqual(spawn.call_args.args[0][:3],['/usr/bin/sample','11','15'])

    def test_supervisor_keeps_samples_until_runner_exits_and_waits_for_last_chunk(self):
        from unittest.mock import Mock
        for final_chunk in [None,Mock()]:
            with tempfile.TemporaryDirectory() as directory:
                first=Mock();first.poll.side_effect=[None,0]
                process=Mock(pid=10,returncode=0);process.poll.side_effect=[None,None,None,0]
                with patch.object(capture,'start_sample',side_effect=[first,final_chunk]) as sample, patch.object(capture,'process_tree',return_value={'processes':[]}), patch.object(capture.time,'sleep'):
                    self.assertEqual(capture.supervise(process,Path(directory)),0)
                self.assertEqual(sample.call_count,2)
                self.assertEqual(len((Path(directory)/'resource-samples.jsonl').read_text().splitlines()),3)
                if final_chunk is not None:final_chunk.wait.assert_called_once()

    def test_environment_records_explicit_settings_and_removes_profile_and_color_leaks(self):
        args=SimpleNamespace(set_env=['TZ=UTC','TURBO_NODE_EXECUTABLE=/chosen/node'],cache=Path('/cache'))
        with patch.dict(capture.os.environ,{'TT_CPU_PROFILE_DIR':'stale','FORCE_COLOR':'1','FORCE_TTY':'1'},clear=True):
            with patch.object(capture.shutil,'which',return_value='/default/node'):
                env=capture.environment(args)
        self.assertEqual(env['TURBO_NODE_EXECUTABLE'],'/chosen/node')
        self.assertEqual(env['TZ'],'UTC');self.assertEqual(env['CI'],'1')
        for key in ['TT_CPU_PROFILE_DIR','FORCE_COLOR','FORCE_TTY']:self.assertNotIn(key,env)

    def test_unsupported_host_and_missing_report_path_fail_clearly(self):
        with patch.object(capture.platform,'system',return_value='Linux'):
            with self.assertRaisesRegex(ValueError,'requires macOS'):capture.capture(None)
        with self.assertRaisesRegex(ValueError,'Missing JSON output path'):
            capture.report_path(['native','--outputFile'],Path('/app'),Path('/out'))

    def test_saved_environment_never_copies_unrelated_application_credentials(self):
        value=capture.recorded_environment({'TURBO_TOKEN':'private-token','AWS_SECRET_ACCESS_KEY':'private-key',
                                            'TURBO_NODE_EXECUTABLE':'/chosen/node','TURBO_CACHE_DIR':'/cache',
                                            'CI':'1','TZ':'UTC'})
        self.assertEqual(value,{'TURBO_NODE_EXECUTABLE':'/chosen/node','TURBO_CACHE_DIR':'/cache','CI':'1','TZ':'UTC'})
        self.assertNotIn('private',json.dumps(value))


if __name__=='__main__':unittest.main()
