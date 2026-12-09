"""Behavior checks for saved profile analysis and isolated source preparation."""
import json
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import profile_analyze as analyze
import profile_overlay as overlay
import profile_capture as capture


class SavedProfiles(unittest.TestCase):
    def test_native_samples_are_exclusive_and_keep_unknown_symbols(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/'native-sample-000.txt'
            path.write_text('Sort by top of stack, same collapsed (when >= 5):\n  v8::internal::Scavenger 20\n  turbo_dom::query 10\n  mystery_jit 5\n  __psynch_cvwait 7\nBinary Images:\n')
            value=analyze.native(Path(directory))
            self.assertTrue(value['valid'])
            self.assertEqual(value['collapsed_samples'],42)
            self.assertEqual(value['exclusive_buckets'],{'gc':20,'native_dom':10,'unclassified':5,'wait':7})

    def test_incomplete_native_capture_is_reported_not_called_zero_cost(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/'native-sample-000.txt';path.write_text('Target exited before capture')
            value=analyze.native(Path(directory))
            self.assertFalse(value['valid'])
            self.assertEqual(value['invalid_chunks'],[str(path)])

    def test_javascript_self_and_inclusive_samples_have_distinct_meanings(self):
        with tempfile.TemporaryDirectory() as directory:
            profile={'nodes':[{'id':1,'callFrame':{'functionName':'(root)'},'children':[2]},{'id':2,'callFrame':{'functionName':'work','url':'app.js','lineNumber':9}}],'samples':[2,2,1],'timeDeltas':[10,20,5]}
            Path(directory,'one.json').write_text(json.dumps({'entry':'own.test.js','response':{'result':{'profile':profile}}}))
            value=analyze.javascript(Path(directory))
            direct={row['function']:row['sampled_microseconds'] for row in value['self']}
            inclusive={row['function']:row['sampled_microseconds'] for row in value['inclusive']}
            self.assertEqual(direct,{'work':30,'(root)':5})
            self.assertEqual(inclusive,{'(root)':35,'work':30})
            self.assertEqual(value['sample_count'],3)

    def test_malformed_inspector_result_fails_loudly(self):
        with tempfile.TemporaryDirectory() as directory:
            Path(directory,'one.json').write_text(json.dumps({'entry':'own.test.js','response':{'error':{'message':'unsupported'}}}))
            with self.assertRaises((ValueError,AssertionError)):
                analyze.javascript(Path(directory))

    def test_missing_time_delta_is_not_silently_truncated(self):
        with tempfile.TemporaryDirectory() as directory:
            profile={'nodes':[{'id':1,'callFrame':{'functionName':'work'}}],'samples':[1,1],'timeDeltas':[10]}
            Path(directory,'one.json').write_text(json.dumps({'entry':'own.test.js','response':{'result':{'profile':profile}}}))
            with self.assertRaises((ValueError,AssertionError)):
                analyze.javascript(Path(directory))

    def test_resource_samples_keep_shared_rss_limit_and_child_peaks(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/'resources.jsonl'
            rows=[{'sum_rss_kib':30,'processes':[{'name':'native','rss_kib':20},{'name':'node','rss_kib':10}]},{'sum_rss_kib':45,'processes':[{'name':'native','rss_kib':25},{'name':'node','rss_kib':20}]}]
            path.write_text('\n'.join(json.dumps(row) for row in rows))
            value=analyze.resource_samples(path)
            self.assertEqual(value['peak_sum_rss_kib'],45)
            self.assertEqual(value['peak_individual_rss_kib_by_name'],{'native':25,'node':20})
            self.assertIn('double-counts',value['limits'])

    def test_native_time_counts_user_and_system_without_node_wrapper(self):
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/'time.txt';path.write_text('real 1.50\nuser 2.25\nsys 0.50\n10000 maximum resident set size\n')
            value=capture.resources(path)
            self.assertEqual(value['cpu_seconds'],2.75)
            self.assertEqual(value['maximum resident set size'],10000)

    def test_cancelling_test_failures_cannot_fake_matching_profile_results(self):
        project=Path('/project')
        def report(first,second):
            return {'numTotalTests':2,'numPassedTests':1,'numFailedTests':1,'testResults':[{'name':'a.test.js','status':first,'assertionResults':[{'title':'same','status':first}]},{'name':'b.test.js','status':second,'assertionResults':[{'title':'same','status':second}]}]}
        self.assertNotEqual(capture.results(report('passed','failed'),project),capture.results(report('failed','passed'),project))
        self.assertFalse(capture.passed(0,{'success':True,'numPassedTests':0,'numFailedTests':0,'numFailedTestSuites':0}))

    def test_dependency_inputs_cannot_drift_from_the_control_checkout(self):
        with tempfile.TemporaryDirectory() as directory:
            live=Path(directory)/'live';saved=Path(directory)/'saved';live.mkdir();saved.mkdir()
            (live/'Cargo.toml').write_text('version="1"');(saved/'Cargo.toml').write_text('version="1"')
            (live/'Cargo.lock').write_text('locked control graph')
            hashes=overlay.verify_inputs(live,saved)
            self.assertIn('Cargo.lock',hashes)
            self.assertEqual((saved/'Cargo.lock').read_text(),'locked control graph')
            (live/'Cargo.toml').write_text('version="2"')
            with self.assertRaises(ValueError):overlay.verify_inputs(live,saved)

    def test_current_runner_recipe_is_isolated_and_source_bound(self):
        root=Path(__file__).resolve().parents[2]
        watched=[root/'src/runner.rs',root/'src/coverage.rs']
        before=[path.read_bytes() for path in watched]
        with tempfile.TemporaryDirectory() as directory:
            dest=Path(directory);(dest/'src').mkdir()
            for source in watched:(dest/'src'/source.name).write_bytes(source.read_bytes())
            overlay.instrument(dest)
            self.assertIn('Profiler.start', (dest/'src/coverage.rs').read_text())
            self.assertIn('dump_cpu_profile(entry_abs', (dest/'src/runner.rs').read_text())
        self.assertEqual(before,[path.read_bytes() for path in watched])

    def test_explicit_json_artifact_is_used_when_stdout_is_a_status_message(self):
        project=Path('/app');directory=Path('/captures/run')
        self.assertEqual(capture.report_path(['native','--outputFile','report.json'],project,directory),project/'report.json')
        self.assertEqual(capture.report_path(['native','--outputFile=/saved/result.json'],project,directory),Path('/saved/result.json'))
        self.assertEqual(capture.report_path(['native','--reporter','json'],project,directory),directory/'stdout.json')

    def test_declaration_identity_keeps_status_drift_visible_for_generated_titles(self):
        project=Path('/app')
        def report(title,status):
            return {'numTotalTests':1,'testResults':[{'name':'one.test.js','status':'passed','assertionResults':[{'title':title,'status':status,'ancestorTitles':['suite']}]}]}
        left=report('generated uuid A','passed');right=report('generated uuid B','passed')
        self.assertNotEqual(capture.results(left,project),capture.results(right,project))
        self.assertEqual(capture.results(left,project,'declaration'),capture.results(right,project,'declaration'))
        self.assertNotEqual(capture.results(left,project,'declaration'),capture.results(report('generated uuid B','failed'),project,'declaration'))

    def test_capture_reads_declared_json_with_status_only_stdout(self):
        with tempfile.TemporaryDirectory() as directory:
            project=Path(directory);output=project/'capture';artifact=project/'report.json'
            report={'success':True,'numPassedTests':1,'numFailedTests':0,'numFailedTestSuites':0,
                    'testResults':[{'name':'one.test.js','status':'passed','assertionResults':[{'title':'works','status':'passed'}]}]}
            class Process:
                def wait(self):return 0
            def spawn(command,cwd,env,stdout,stderr):
                stdout.write('JSON report written to report.json\n')
                artifact.write_text(json.dumps(report))
                Path(command[command.index('-o')+1]).write_text('real 1.0\nuser 0.8\nsys 0.1\n')
                return Process()
            with patch.object(capture.subprocess,'Popen',side_effect=spawn):
                value=capture.execute(['native','--outputFile','report.json'],project,{},output,False)
            self.assertTrue(value['passed'])
            self.assertEqual(value['report_path'],str(artifact))
            self.assertEqual(value['results']['files'][0]['tests'],[((),'works','passed')])

    def test_old_declared_report_cannot_mask_a_missing_new_report(self):
        with tempfile.TemporaryDirectory() as directory:
            project=Path(directory);output=project/'capture';artifact=project/'report.json'
            old={'success':True,'numPassedTests':1,'numFailedTests':0,'numFailedTestSuites':0,'testResults':[]}
            artifact.write_text(json.dumps(old))
            class Process:
                def wait(self):return 0
            def spawn(command,**kwargs):
                Path(command[command.index('-o')+1]).write_text('real 1.0\nuser 0.8\nsys 0.1\n')
                return Process()
            with patch.object(capture.subprocess,'Popen',side_effect=spawn):
                with self.assertRaises(FileNotFoundError):
                    capture.execute(['native','--outputFile','report.json'],project,{},output,False)
            self.assertEqual(json.loads((output/'preexisting-report.json').read_text()),old)

    def test_source_patch_rejects_changed_or_ambiguous_code(self):
        self.assertEqual(overlay.replace('before marker after','marker','hook'),'before hook after')
        for source in ['before after','marker marker']:
            with self.assertRaises((ValueError,AssertionError)):
                overlay.replace(source,'marker','hook')


if __name__=='__main__':unittest.main()
