"""Reconciliation predicates remain fail-closed with Python assertions disabled."""
import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1]/'verify_loom_r1_compatibility.py'
SPEC = importlib.util.spec_from_file_location('paired', SCRIPT)
C = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(C)


class ReconciliationTests(unittest.TestCase):
    def setUp(self):
        self.root = Path('C:/selected/repo')
        self.manifest = b'[[requirement]]\nid="A"\nspec="docs/old.md#one"\n[[requirement]]\nid="B"\nspec="docs/old.md#one"\n'
        self.report = dict(status='RELOCATION_CORRESPONDENCE_VERIFIED', authority='CORRESPONDENCE_ONLY',
            legacy_gate_replaced=False, manifest_sha256=C.sha(self.manifest),
            legacy_missing_references=[dict(requirement_id=rid,spec='docs/old.md#one',category='missing_spec') for rid in ['A','B']])
        self.lines = [f'error: requirement `{rid}` references missing spec `C:/selected/repo/docs/old.md`' for rid in ['A','B']]

    def check(self, lines=None, **overrides):
        args = dict(report=self.report,legacy_exit=1,stdout=b'',stderr=('\n'.join(self.lines if lines is None else lines)+'\n').encode(),
            manifest_raw=self.manifest,root=self.root,relocation_subject='subject',legacy_subject='subject')
        args.update(overrides)
        return C.reconcile(**args)

    def reject(self, code, lines=None, **kwargs):
        with self.assertRaises(C.ReconciliationError) as caught:
            self.check(lines, **kwargs)
        self.assertEqual(caught.exception.code,code)

    def test_exact_shared_anchor_multiset_is_composition_not_legacy_pass(self):
        result=self.check()
        self.assertEqual(result['legacy_result'],'EXPECTED_NONZERO')
        self.assertEqual(result['reconciliation_result'],'EXACT_MATCH')
        self.assertEqual(result['obligation_result'],'PENDING_OWNER_SELECTION_AND_ACCEPTANCE')
        self.assertNotIn('PASS', result.values())
        self.assertEqual(len(result['diagnostics']),2)
        self.assertFalse(result['legacy_gate_replaced'])

    def test_reordering_diagnostics_is_allowed(self):
        self.assertEqual(self.check(list(reversed(self.lines)))['reconciliation_result'],'EXACT_MATCH')

    def test_same_count_substitution_is_rejected(self):
        self.reject('DIAGNOSTIC_MULTISET',[self.lines[0],self.lines[0]])

    def test_missing_expected_error_is_rejected(self):
        self.reject('DIAGNOSTIC_MULTISET',self.lines[:1])

    def test_extra_duplicate_is_rejected(self):
        self.reject('DIAGNOSTIC_MULTISET',self.lines+[self.lines[0]])

    def test_empty_stream_is_rejected(self):
        self.reject('DIAGNOSTIC_MULTISET',stderr=b'')

    def test_extra_unrelated_error_is_rejected(self):
        self.reject('UNEXPECTED_DIAGNOSTIC',self.lines+['error: malformed marker'])

    def test_blank_line_is_not_silently_skipped(self):
        self.reject('UNEXPECTED_DIAGNOSTIC',self.lines+[''])

    def test_other_root_is_rejected(self):
        self.reject('DIAGNOSTIC_ROOT',[line.replace('/selected/','/other/') for line in self.lines])

    def test_unknown_requirement_is_rejected(self):
        self.reject('UNKNOWN_REQUIREMENT',[self.lines[0].replace('`A`','`C`'),self.lines[1]])

    def test_stdout_is_not_ignored(self):
        self.reject('UNEXPECTED_STDOUT',stdout=b'error outside stderr')

    def test_legacy_success_crash_or_wrong_exit_is_not_composition(self):
        for code in [0,2,-9,None]:
            with self.subTest(code=code):
                self.reject('LEGACY_EXIT',legacy_exit=code)

    def test_relocation_failure_cannot_be_overridden(self):
        self.report['status']='RELOCATION_REJECTED'
        self.reject('RELOCATION_FAILED')

    def test_different_source_subject_is_rejected(self):
        self.reject('SOURCE_MISMATCH',legacy_subject='other')

    def test_expected_rows_are_bound_to_manifest(self):
        self.report['legacy_missing_references'][0]['spec']='docs/old.md#wrong'
        self.reject('EXPECTED_IDENTITY')

    def test_manifest_bytes_are_bound(self):
        self.reject('MANIFEST_MISMATCH',manifest_raw=self.manifest+b'\n')

    def test_restored_paths_require_scoped_update(self):
        self.report['legacy_missing_references']=[]
        self.reject('UNSUPPORTED_CASE')

    def test_source_inventory_mutation_is_rejected(self):
        for changed in [{'files':{}},{'head':'other'},{'index_sha256':'other'}]:
            with self.subTest(changed=changed),self.assertRaises(C.ReconciliationError):
                C.same_source(changed,{'files':{'a':'h'},'head':'old','index_sha256':'old'})

    def test_pinned_executable_parser_or_input_bytes_cannot_drift(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'input';p.write_bytes(b'original')
            pin=C.sha(p.read_bytes())
            self.assertEqual(C.pinned_file(p,pin,'executable'),b'original')
            p.write_bytes(b'changed')
            for label in ['executable','parser','checker','mapping','Python']:
                with self.subTest(label=label),self.assertRaises(C.ReconciliationError):
                    C.pinned_file(p,pin,label)

    def test_unavailable_baseline_remains_relocation_failure(self):
        spec=importlib.util.spec_from_file_location('relocation',SCRIPT.with_name('verify_loom_compatibility_relocations.py'))
        relocation=importlib.util.module_from_spec(spec);spec.loader.exec_module(relocation)
        from unittest.mock import patch
        with patch.object(relocation.subprocess,'run',return_value=subprocess.CompletedProcess([],128,b'',b'missing baseline')):
            with self.assertRaises(relocation.RelocationError) as caught:
                relocation.git_reader(self.root)('a'*40,'docs/old.md')
        self.assertEqual(caught.exception.code,'BASELINE_UNAVAILABLE')

    def test_duplicate_subject_keys_rejected(self):
        with self.assertRaises(C.ReconciliationError):
            C.load(b'{"checkpoint":"R1-CLOSE","checkpoint":"other"}')

    def test_final_source_mismatch_never_records_satisfied_composition(self):
        from types import SimpleNamespace
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)/'repo'; root.mkdir()
            out = Path(d)/'evidence'
            checker = root/'tools/verify_loom_compatibility_relocations.py'
            mapping = root/'docs/audits/LOOM_COMPATIBILITY_RELOCATIONS_v1.json'
            for p in [checker, mapping]:
                p.parent.mkdir(parents=True, exist_ok=True); p.write_bytes(b'fixture')
            (root/'docs/requirements.toml').write_bytes(self.manifest)
            cargo = Path(d)/'cargo.exe'; cargo.write_bytes(b'fixture cargo')
            state = dict(source_sha256='selected')
            subject = dict(schema='loom.r1-compatibility-subject.v1', checkpoint='R1-CLOSE',
                repository=str(root), source=state, parser_sha256=C.sha(SCRIPT.read_bytes()),
                checker_sha256=C.sha(checker.read_bytes()), mapping_sha256=C.sha(mapping.read_bytes()),
                manifest_sha256=C.sha(self.manifest), baseline_commit='baseline',
                python=dict(path=str(Path(sys.executable).resolve()), sha256=C.sha(Path(sys.executable).read_bytes())),
                cargo=dict(path=str(cargo), sha256=C.sha(cargo.read_bytes())),
                toolchain='stable-x86_64-pc-windows-msvc')
            selection=Path(d)/'subject.json'; selection.write_text(json.dumps(subject))
            report=copy.deepcopy(self.report)
            report.update(mapping_sha256=subject['mapping_sha256'], baseline_commit='baseline')
            diagnostics='\n'.join(line.replace('C:/selected/repo', C.path_text(root)) for line in self.lines)+'\n'
            calls=0
            def snapshot(_):
                nonlocal calls
                calls+=1
                return dict(source_sha256='changed') if calls==9 else state
            def process(argv, **kwargs):
                if 'build' in argv:
                    exe=out/'target/debug/loom-xtask.exe'
                    exe.parent.mkdir(parents=True); exe.write_bytes(b'fixture executable')
                    return subprocess.CompletedProcess(argv,0,b'',b'')
                if str(checker) in argv:
                    return subprocess.CompletedProcess(argv,0,json.dumps(report).encode(),b'')
                return subprocess.CompletedProcess(argv,1,b'',diagnostics.encode())
            args=SimpleNamespace(repo=root,subject=selection,
                expected_subject_sha256=C.sha(selection.read_bytes()),artifact_dir=out)
            with patch.object(C,'snapshot',side_effect=snapshot),patch.object(C.subprocess,'run',side_effect=process):
                with self.assertRaises(C.ReconciliationError) as caught:
                    C.execute(args)
            self.assertEqual(calls,9)
            self.assertEqual(caught.exception.code,'SOURCE_MISMATCH')
            receipt=json.loads((out/'receipt.json').read_bytes())
            self.assertEqual(receipt['result_kind'],'PAIRED_VERIFICATION_REJECTED')
            self.assertEqual(receipt['technical_composition_result'],'NOT_ESTABLISHED')
            self.assertEqual(receipt['obligation_result'],'NOT_ESTABLISHED')
            self.assertEqual(len(receipt['records']),3)

    def test_invalid_case_still_rejects_under_O_and_OO(self):
        # Run the SAME production function, not a duplicated predicate. This
        # child asserts rejection with an unconditional exit, not Python assert.
        script = '''import importlib.util,json,sys
from pathlib import Path
s=importlib.util.spec_from_file_location('paired',sys.argv[1]);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
x=json.loads(sys.argv[2])
try:
 m.reconcile(x['report'],1,b'',x['stderr'].encode(),x['manifest'].encode(),Path('C:/selected/repo'),'s','s')
except m.ReconciliationError as e:
 sys.exit(0 if e.code=='DIAGNOSTIC_MULTISET' else 2)
sys.exit(3)
'''
        data=json.dumps(dict(report=self.report,stderr='\n'.join([self.lines[0]]*2)+'\n',manifest=self.manifest.decode()))
        for flag in ['-O','-OO']:
            with self.subTest(flag=flag):
                p=subprocess.run([sys.executable,flag,'-B','-c',script,str(SCRIPT),data],capture_output=True)
                self.assertEqual(p.returncode,0,p.stderr.decode())


if __name__ == '__main__':
    unittest.main()
