import json
import copy
from pathlib import Path
import sys
import subprocess
import tempfile
import unittest
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from verify_loom_semantic_boundary import check_negative, check_positive, POSITIVE
import verify_loom_semantic_boundary as harness
from verify_loom_r1_compatibility import ReconciliationError


class ExternalBoundaryTests(unittest.TestCase):
    def test_cargo_native_search_paths_are_forwarded_without_version_guessing(self):
        messages=[dict(reason='build-script-executed',linked_paths=['native=C:/registry/exact locked/lib']),
                  dict(reason='compiler-artifact',linked_paths=['ignored']),
                  dict(reason='build-script-executed',linked_paths=['native=C:/registry/exact locked/lib','native=C:/build/generated'])]
        self.assertEqual(harness.cargo_link_search_args(messages),
                         ['-L','native=C:/registry/exact locked/lib','-L','native=C:/build/generated'])
        self.assertEqual(harness.cargo_link_search_args([]),[])

    def test_malformed_cargo_search_paths_reject(self):
        for paths in ['native=wrong-list-type',[None],['']]:
            with self.subTest(paths=paths),self.assertRaises(ReconciliationError):
                harness.cargo_link_search_args([dict(reason='build-script-executed',linked_paths=paths)])

    def diagnostic(self,code='E0425',symbol='validate_existing'):
        return json.dumps(dict(level='error',code=dict(code=code),message='cannot find function `'+symbol+'` in module `semantic_signature`')).encode()

    def test_absence_specific_E0425_is_accepted(self):
        self.assertEqual(check_negative(1,b'',self.diagnostic())['error_code'],'E0425')

    def test_private_but_present_E0603_is_not_absence(self):
        with self.assertRaises(ReconciliationError):check_negative(1,b'',self.diagnostic('E0603'))

    def test_unrelated_missing_symbol_is_not_absence(self):
        with self.assertRaises(ReconciliationError):check_negative(1,b'',self.diagnostic(symbol='other'))

    def test_near_name_and_wrong_symbol_kind_are_not_absence(self):
        for raw in [self.diagnostic(symbol='validate_existing_typo'),
                    self.diagnostic().replace(b'cannot find function',b'cannot find value'),
                    self.diagnostic().replace(b'module `semantic_signature`',b'module `other`')]:
            with self.subTest(raw=raw),self.assertRaises(ReconciliationError):check_negative(1,b'',raw)

    def test_unrelated_import_or_linker_error_is_not_absence(self):
        for raw in [self.diagnostic('E0432'),self.diagnostic()+b'\n'+json.dumps(dict(level='error',code=None,message='linker failed')).encode()]:
            with self.subTest(raw=raw),self.assertRaises(ReconciliationError):check_negative(1,b'',raw)

    def test_success_or_crash_is_not_negative_success(self):
        for code in [0,2,-9]:
            with self.subTest(code=code),self.assertRaises(ReconciliationError):check_negative(code,b'',self.diagnostic())

    def test_positive_requires_executed_consumer_marker(self):
        check_positive(0,POSITIVE+b'\r\n',b'')
        for code,out,err in [(1,POSITIVE,b''),(0,b'',b''),(0,POSITIVE,b'panic')]:
                with self.subTest(code=code,out=out,err=err),self.assertRaises(ReconciliationError):check_positive(code,out,err)

    def test_final_source_mismatch_writes_incomplete_receipt(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)/'repo';root.mkdir();out=Path(d)/'evidence'
            sources=root/'tools/tests/semantic_boundary';sources.mkdir(parents=True)
            for name in ['fixture_boundary_probe.rs','canonical_derive_probe.rs']:
                (sources/name).write_text('source')
            rustc=Path(d)/'rustc.exe';rustc.write_bytes(b'rustc')
            state=dict(source_sha256='original');calls=0
            def snapshot(_):
                nonlocal calls
                calls+=1
                return dict(source_sha256='changed') if calls==20 else state
            def process(argv,**kwargs):
                if 'which' in argv:return subprocess.CompletedProcess(argv,0,str(rustc).encode(),b'')
                if 'build' in argv:
                    target=Path(kwargs['env']['CARGO_TARGET_DIR']);library=target/'debug/libLoom.rlib'
                    library.parent.mkdir(parents=True);library.write_bytes(b'normal library')
                    message=dict(reason='compiler-artifact',target=dict(name='Loom',kind=['lib']),filenames=[str(library)])
                    native=dict(reason='build-script-executed',linked_paths=['native=C:/locked/native'])
                    return subprocess.CompletedProcess(argv,0,(json.dumps(native)+'\n'+json.dumps(message)+'\n').encode(),b'')
                if '--emit=metadata' in argv:return subprocess.CompletedProcess(argv,1,b'',self.diagnostic())
                if '-o' in argv:
                    self.assertIn('native=C:/locked/native',argv)
                    Path(argv[argv.index('-o')+1]).write_bytes(b'canonical executable')
                    return subprocess.CompletedProcess(argv,0,b'',b'')
                return subprocess.CompletedProcess(argv,0,POSITIVE+b'\n',b'')
            with patch.object(harness,'snapshot',side_effect=snapshot),patch.object(harness.subprocess,'run',side_effect=process):
                with self.assertRaises(ReconciliationError) as caught:
                    harness.execute(root,out,Path('cargo'),Path('rustup'))
            self.assertEqual(calls,20)
            self.assertEqual(caught.exception.code,'SOURCE_MISMATCH')
            receipt=json.loads((out/'receipt.json').read_bytes())
            self.assertFalse(receipt['completed'])
            self.assertEqual(receipt['code'],'SOURCE_MISMATCH')
            self.assertEqual(len(receipt['pairs']),2)


def binding_observation(mode):
    # Fixed local-ID examples of the probe's actual edge schema; no success flag.
    distinct = mode == 'distinct'
    edges = [dict(root=0, parameter='bound2', occurrence='bound3', target='bound2')]
    if distinct:
        edges.append(dict(root=1, parameter='bound4', occurrence='bound5', target='bound4'))
    return dict(schema=harness.SOURCE_BINDING_SCHEMA,
                case_id='EX-SOURCE-BINDING.2' if distinct else 'EX-SOURCE-BINDING.1',
                mode=mode, boundary='BoundGraph', roots=2 if distinct else 1,
                structures=0 if distinct else 2, occurrences=len(edges), edges=edges)


class SourceBindingTests(unittest.TestCase):
    def test_exact_binding_edge_observations_are_accepted(self):
        for mode in ('double-plus-one', 'distinct'):
            record = binding_observation(mode)
            self.assertEqual(harness.check_source_binding(0, json.dumps(record).encode(), b'', mode), record)

    def test_binding_output_requires_a_real_completed_run(self):
        raw = json.dumps(binding_observation('distinct')).encode()
        for code, out, err in [(1, raw, b''), (-9, raw, b''), (0, b'', b''),
                               (0, b'OBSERVED_EXPECTATION_MATCH', b''), (0, raw, b'warning')]:
            with self.subTest(code=code, out=out, err=err), self.assertRaises(ReconciliationError):
                harness.check_source_binding(code, out, err, 'distinct')

    def test_binding_output_rejects_malformed_duplicate_and_extra_json(self):
        raw = json.dumps(binding_observation('distinct')).encode()
        bad = [b'{', b'[]', raw+raw, b'\xff',
               raw.replace(b'"roots": 2', b'"roots": 2, "roots": 2'),
               raw.replace(b'"target": "bound2"', b'"target": "bound2", "target": "bound2"'),
               raw.replace(b'"roots": 2', b'"roots": NaN')]
        for output in bad:
            with self.subTest(output=output), self.assertRaises(ReconciliationError):
                harness.check_source_binding(0, output, b'', 'distinct')

    def test_binding_wrong_case_boundary_shape_or_zero_observations_reject(self):
        mutations = [('case_id', 'EX-SOURCE-BINDING.1'), ('mode', 'double-plus-one'),
                     ('boundary', 'MonoCat'), ('roots', 0), ('roots', True),
                     ('occurrences', 0), ('structures', 1), ('edges', []), ('schema', 'unknown')]
        for key, value in mutations:
            record = binding_observation('distinct'); record[key] = value
            with self.subTest(key=key, value=value), self.assertRaises(ReconciliationError):
                harness.check_source_binding(0, json.dumps(record).encode(), b'', 'distinct')
        with self.assertRaises(ReconciliationError):
            harness.check_source_binding(0, b'{}', b'', 'arbitrary')

    def test_wrong_target_duplicate_root_and_merged_binders_reject(self):
        records = []
        wrong = binding_observation('distinct'); wrong['edges'][1]['target'] = 'bound2'; records.append(wrong)
        merged = binding_observation('distinct')
        merged['edges'][1].update(parameter='bound2', target='bound2'); records.append(merged)
        duplicate = binding_observation('distinct'); duplicate['edges'][1]['root'] = 0; records.append(duplicate)
        absent = binding_observation('distinct'); absent['edges'].pop(); records.append(absent)
        self_edge = binding_observation('double-plus-one')
        self_edge['edges'][0]['occurrence'] = 'bound2'; records.append(self_edge)
        malformed = binding_observation('distinct'); malformed['edges'][0]['target'] = 2; records.append(malformed)
        for record in records:
            with self.subTest(record=record), self.assertRaises(ReconciliationError):
                harness.check_source_binding(0, json.dumps(record).encode(), b'', record['mode'])

    def receipt(self):
        receipt = dict(source=dict(source_sha256='selected'), inputs={}, records=[], cases=[])
        for feature in ('default', 'all-features'):
            for case_id, mode, path in harness.SOURCE_BINDING_CASES:
                fixture = dict(path='/repo/'+path, sha256=harness.sha(path.encode()))
                receipt['inputs'][path] = fixture
                executable = dict(path='/out/'+feature+'-source-binding.exe', sha256='exe')
                raw = json.dumps(binding_observation(mode)).encode()
                label = feature+'-binding-'+mode+'-run'
                receipt['records'].append(dict(label=label, exit_code=0, source_sha256='selected',
                    argv=[executable['path'], fixture['path'], mode],
                    stdout_sha256=harness.sha(raw), stderr_sha256=harness.sha(b'')))
                receipt['cases'].append(dict(features=feature, fixture=fixture, executable=executable,
                    observation=binding_observation(mode), run_label=label, stdout_sha256=harness.sha(raw)))
        return receipt

    def test_completion_requires_every_exact_case_and_execution(self):
        harness.check_binding_completion(self.receipt())
        missing = self.receipt(); missing['cases'].pop()
        duplicate = self.receipt(); duplicate['cases'][-1] = copy.deepcopy(duplicate['cases'][0])
        no_run = self.receipt(); no_run['records'].pop()
        duplicate_run = self.receipt(); duplicate_run['records'].append(copy.deepcopy(duplicate_run['records'][0]))
        wrong_source = self.receipt(); wrong_source['records'][0]['source_sha256'] = 'stale'
        wrong_fixture = self.receipt(); wrong_fixture['cases'][0]['fixture'] = dict(path='/other.loom', sha256='wrong')
        wrong_argv = self.receipt(); wrong_argv['records'][0]['argv'][1] = '/other.loom'
        failed_run = self.receipt(); failed_run['records'][0]['exit_code'] = 1
        for receipt in (missing, duplicate, no_run, duplicate_run, wrong_source, wrong_fixture, wrong_argv, failed_run):
            with self.subTest(receipt=receipt), self.assertRaises(ReconciliationError):
                harness.check_binding_completion(receipt)

    def exercise_harness(self, failure=None, cache=False):
        # Trigger mutations by the consumed run, never by snapshot-call counts.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)/'repo'; root.mkdir()
            out = Path(directory)/'evidence'
            sources = root/'tools/tests/semantic_boundary'; sources.mkdir(parents=True)
            for name in ('fixture_boundary_probe.rs', 'canonical_derive_probe.rs', 'source_binding_probe.rs'):
                (sources/name).write_text('probe')
            for _, _, relative in harness.SOURCE_BINDING_CASES:
                path = root/relative; path.parent.mkdir(parents=True, exist_ok=True); path.write_text('fixture')
            (root/'tools/verify_loom_semantic_boundary.py').write_bytes(Path(harness.__file__).read_bytes())
            rustc = Path(directory)/'rustc.exe'; rustc.write_bytes(b'rustc')
            initial = dict(source_sha256='selected', files={path.relative_to(root).as_posix(): harness.sha(path.read_bytes())
                                                         for path in root.rglob('*') if path.is_file()})
            changed = False
            builds = []
            cache_dir = Path(directory)/'cache' if cache else None
            if cache:
                for feature in ('default', 'all-features'):
                    old = cache_dir/(feature+'-target')/'debug/libLoom.rlib'
                    old.parent.mkdir(parents=True); old.write_bytes(b'stale cached library')
            def snapshot(_):
                return {**initial, 'source_sha256': 'changed'} if changed else initial
            def process(argv, **kwargs):
                nonlocal changed
                if 'which' in argv:
                    return subprocess.CompletedProcess(argv, 0, str(rustc).encode(), b'')
                if 'build' in argv:
                    target = Path(kwargs['env']['CARGO_TARGET_DIR']); builds.append(target)
                    library = target/'debug/libLoom.rlib'
                    library.parent.mkdir(parents=True, exist_ok=True); library.write_bytes(b'current cargo library')
                    message = dict(reason='compiler-artifact', target=dict(name='Loom', kind=['lib']), filenames=[str(library)])
                    return subprocess.CompletedProcess(argv, 0, (json.dumps(message)+'\n').encode(), b'')
                if '--emit=metadata' in argv:
                    diagnostic = dict(level='error', code=dict(code='E0425'),
                                      message='cannot find function `validate_existing` in module `semantic_signature`')
                    return subprocess.CompletedProcess(argv, 1, b'', json.dumps(diagnostic).encode())
                if '-o' in argv:
                    if failure == 'compile' and any(str(arg).endswith('source_binding_probe.rs') for arg in argv):
                        return subprocess.CompletedProcess(argv, 1, b'', b'compile failure')
                    Path(argv[argv.index('-o')+1]).write_bytes(b'executable')
                    return subprocess.CompletedProcess(argv, 0, b'', b'')
                if str(argv[0]).endswith('-source-binding.exe'):
                    mode = argv[2]
                    if failure == 'source' and 'all-features' in str(argv[0]) and mode == 'distinct':
                        changed = True
                    if failure in ('fixture', 'probe', 'library', 'executable'):
                        path = {'fixture': Path(argv[1]), 'probe': sources/'source_binding_probe.rs',
                                'library': builds[-1]/'debug/libLoom.rlib', 'executable': Path(argv[0])}[failure]
                        path.write_bytes(b'changed after invocation')
                    raw = b'' if failure == 'missing_run' else json.dumps(binding_observation(mode)).encode()
                    return subprocess.CompletedProcess(argv, 0, raw, b'')
                return subprocess.CompletedProcess(argv, 0, POSITIVE+b'\n', b'')
            with patch.object(harness, 'snapshot', side_effect=snapshot), patch.object(harness.subprocess, 'run', side_effect=process):
                if failure:
                    with self.assertRaises(ReconciliationError):
                        harness.execute(root, out, Path('cargo'), Path('rustup'), source_binding=True, target_cache_dir=cache_dir)
                else:
                    harness.execute(root, out, Path('cargo'), Path('rustup'), source_binding=True, target_cache_dir=cache_dir)
            q2 = json.loads((out/'receipt.json').read_bytes())
            binding = json.loads((out/'source-binding-receipt.json').read_bytes())
            self.assertEqual(q2['completed'], not bool(failure))
            self.assertEqual(binding['completed'], not bool(failure))
            self.assertEqual(binding['conformance_claim'], 'NONE')
            if not failure:
                self.assertEqual(len(binding['cases']), 4)
                self.assertEqual(len(q2['pairs']), 2)
                self.assertEqual(len(builds), 2)
                expected_root = cache_dir or out
                self.assertEqual(builds, [expected_root/(feature+'-target') for feature in ('default', 'all-features')])
                self.assertTrue(all(case['library']['sha256'] == harness.sha(b'current cargo library') for case in binding['cases']))

    def test_optional_group_completes_without_replacing_q2_result(self):
        self.exercise_harness()

    def test_external_cache_still_uses_current_cargo_build_and_consumed_library(self):
        self.exercise_harness(cache=True)

    def test_optional_group_failures_never_leave_successful_receipts(self):
        for failure in ('compile', 'missing_run', 'fixture', 'probe', 'library', 'executable', 'source'):
            with self.subTest(failure=failure):
                self.exercise_harness(failure=failure)

    def test_unbound_fixture_is_rejected_before_execution(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for relative in (harness.SOURCE_BINDING_PROBE, *(path for _, _, path in harness.SOURCE_BINDING_CASES)):
                path = root/relative; path.parent.mkdir(parents=True, exist_ok=True); path.write_text('input')
            with self.assertRaises(ReconciliationError):
                harness.source_binding_inputs(root, dict(files={}))

    def test_cache_cannot_overlap_source_or_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)/'repo'; root.mkdir()
            out = Path(directory)/'evidence'
            for cache in (root, root/'cache', out, out/'cache', Path(directory)):
                with self.subTest(cache=cache), self.assertRaises(ReconciliationError):
                    harness.execute(root, out, Path('cargo'), Path('rustup'), target_cache_dir=cache)
                self.assertFalse(out.exists())
