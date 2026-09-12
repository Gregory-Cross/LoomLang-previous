"""Discriminating correspondence controls; no gate-substitution claim."""
import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1]/'verify_loom_compatibility_relocations.py'
SPEC = importlib.util.spec_from_file_location('relocations', SCRIPT)
C = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(C)
OLD = 'docs/old/a.md'
NEW = 'docs/new/a.md'
LIVE = 'docs/live.md'
COMMIT = 'a'*40


class CorrespondenceTests(unittest.TestCase):
    def setUp(self):
        self.doc = b'# Title\n\n## Shared\nOriginal whole document.\n## Other\n'
        self.manifest = ('version=1\n'+''.join(
            f'[[requirement]]\nid="{rid}"\nspec="{ref}"\n'
            for rid, ref in [('A', OLD+'#shared'), ('B', OLD+'#shared'), ('C', LIVE+'#live')])).encode()
        self.current = {NEW:self.doc, LIVE:b'# Live\n'}
        self.baseline = {OLD:self.doc, 'docs/requirements.toml':self.manifest}
        self.mapping = dict(schema='loom.compatibility-relocations.v1',kind='pure-relocation',baseline_commit=COMMIT,
            manifest=dict(path='docs/requirements.toml',sha256=C.sha(self.manifest)),
            documents=[dict(**{'from':OLD,'to':NEW},sha256=C.sha(self.doc),bytes=len(self.doc))],
            references=[dict(requirement_id=rid,**{'from':OLD+'#shared','to':NEW+'#shared'}) for rid in ['A','B']])

    def run_mapping(self, raw=None, expected=None):
        raw = raw if raw is not None else json.dumps(self.mapping).encode()
        def baseline(commit, path):
            self.assertEqual(commit, COMMIT)
            return self.baseline.get(path)
        return C.verify(raw, expected or C.sha(raw), self.manifest, self.current.get, baseline)

    def rejects(self, code, **kwargs):
        # Recompute the outer selection pin for intentionally malformed fixtures
        # so negative cases exercise the named inner boundary.
        with self.assertRaises(C.RelocationError) as caught:
            self.run_mapping(**kwargs)
        self.assertEqual(caught.exception.code, code)

    def test_shared_anchor_is_valid_for_distinct_requirement_ids(self):
        result = self.run_mapping()
        self.assertEqual((result['documents'],result['references'],result['distinct_original_references']),(1,2,1))
        self.assertEqual(result['legacy_missing_references'],[
            dict(requirement_id=rid,spec=OLD+'#shared',category='missing_spec') for rid in ['A','B']])
        self.assertFalse(result['legacy_gate_replaced'])
        self.assertFalse(result['independent_acceptance'])
        self.assertEqual(result['authority'],'CORRESPONDENCE_ONLY')

    def test_inputs_are_not_mutated(self):
        before = copy.deepcopy((self.mapping,self.current,self.baseline))
        self.run_mapping()
        self.assertEqual(before,(self.mapping,self.current,self.baseline))

    def test_unselected_mapping_bytes_fail_outer_pin(self):
        raw=json.dumps(self.mapping).encode()
        self.rejects('MAPPING_MISMATCH',raw=raw+b' ',expected=C.sha(raw))

    def test_different_baseline_with_identical_documents_is_not_selected(self):
        pin=C.sha(json.dumps(self.mapping).encode())
        self.mapping['baseline_commit']='b'*40
        self.rejects('MAPPING_MISMATCH',expected=pin)

    def test_self_declared_pin_cannot_replace_selected_pin(self):
        pin=C.sha(json.dumps(self.mapping).encode())
        self.mapping['expected_mapping_sha256']='0'*64
        self.rejects('MAPPING_MISMATCH',expected=pin)

    def test_duplicate_json_keys(self):
        self.rejects('DUPLICATE_JSON_KEY',raw=b'{"schema":1,"schema":2}')

    def test_invalid_json(self):
        self.rejects('SCHEMA',raw=b'{')

    def test_schema_wrong_types_and_extra_fields(self):
        mutations=[('extra',1),('documents',{}),('references',{}),('baseline_commit','HEAD'),
                   ('manifest',None),('kind','semantic-replacement'),('schema','unknown')]
        original=copy.deepcopy(self.mapping)
        for key,value in mutations:
            with self.subTest(key=key):
                self.mapping=copy.deepcopy(original)
                self.mapping[key]=value
                self.rejects('SCHEMA')

    def test_boolean_size_is_not_integer_size(self):
        self.mapping['documents'][0]['bytes']=True
        self.rejects('SCHEMA')

    def test_path_spellings_rejected(self):
        for path in ['../a.md','/docs/a.md','C:/docs/a.md','C:docs/a.md',
                     '//host/docs/a.md','docs\\a.md','docs/../a.md','docs//a.md',
                     'docs/./a.md','docs/a.md:stream','docs/dir./a.md','docs/a?.md',
                     'docs/nul.md','docs/COM1/a.md','docs/a\x00.md','Docs/a.md']:
            with self.subTest(path=path),self.assertRaises(C.RelocationError) as caught:
                C.safe_path(path)
            self.assertEqual(caught.exception.code,'UNSAFE_PATH')

    def test_manifest_current_drift(self):
        self.manifest+=b'\n'
        self.rejects('MANIFEST_MISMATCH')

    def test_manifest_baseline_drift(self):
        self.baseline['docs/requirements.toml']+=b'\n'
        self.rejects('BASELINE_MISMATCH')

    def test_predecessor_absent_or_changed(self):
        for raw in [None,self.doc+b'changed']:
            with self.subTest(raw=raw):
                self.baseline[OLD]=raw
                self.rejects('BASELINE_MISMATCH')

    def test_destination_missing(self):
        del self.current[NEW]
        self.rejects('MISSING_DESTINATION')

    def test_destination_whole_document_changed_outside_anchor(self):
        self.current[NEW]=self.doc.replace(b'Original',b'Altered!')
        self.rejects('DOCUMENT_MISMATCH')

    def test_destination_line_endings_changed(self):
        self.current[NEW]=self.doc.replace(b'\n',b'\r\n')
        self.rejects('DOCUMENT_MISMATCH')

    def test_original_path_reappears_unchanged(self):
        self.current[OLD]=self.doc
        self.assertEqual(self.run_mapping()['legacy_missing_references'],[])

    def test_original_path_reappears_changed(self):
        self.current[OLD]=self.doc+b'changed'
        self.rejects('ORIGINAL_PATH_DRIFT')

    def test_unknown_requirement_id(self):
        self.mapping['references'][0]['requirement_id']='unknown'
        self.rejects('REFERENCE_MISMATCH')

    def test_same_count_dropped_entry_replaced_with_duplicate(self):
        self.mapping['references'][1]=copy.deepcopy(self.mapping['references'][0])
        self.rejects('DUPLICATE_REFERENCE')

    def test_swapped_id_to_reference_bindings(self):
        self.manifest=self.manifest.replace((OLD+'#shared').encode(),(OLD+'#other').encode(),1)
        self.baseline['docs/requirements.toml']=self.manifest
        self.mapping['manifest']['sha256']=C.sha(self.manifest)
        self.mapping['references'][1].update(**{'from':OLD+'#other','to':NEW+'#other'})
        self.rejects('REFERENCE_MISMATCH')

    def test_wrong_but_existing_anchor(self):
        self.mapping['references'][0]['to']=NEW+'#other'
        self.rejects('REFERENCE_MISMATCH')

    def test_wrong_destination_and_case_alias(self):
        for path in ['docs/new/other.md','docs/New/a.md']:
            with self.subTest(path=path):
                self.mapping['references'][0]['to']=path+'#shared'
                self.rejects('REFERENCE_MISMATCH')

    def test_missing_reference(self):
        self.mapping['references'].pop()
        self.rejects('REFERENCE_COVERAGE')

    def test_missing_anchor_despite_matching_document_hashes(self):
        self.doc=b'# No shared anchor\n'
        self.current[NEW]=self.baseline[OLD]=self.doc
        self.mapping['documents'][0].update(sha256=C.sha(self.doc),bytes=len(self.doc))
        self.rejects('MISSING_ANCHOR')

    def test_unmapped_missing_reference_not_tolerated_by_error_count(self):
        # Exchange two known missing identities for one unrelated failure.
        self.current[OLD]=self.doc
        del self.current[LIVE]
        self.rejects('UNMAPPED_MISSING_REFERENCE')

    def test_unused_document_mapping(self):
        self.mapping['documents'].append(dict(**{'from':'docs/old/unused.md','to':'docs/new/unused.md'},sha256=C.sha(self.doc),bytes=len(self.doc)))
        self.baseline['docs/old/unused.md']=self.current['docs/new/unused.md']=self.doc
        self.rejects('REFERENCE_COVERAGE')

    def test_duplicate_document_case_alias(self):
        duplicate=copy.deepcopy(self.mapping['documents'][0])
        duplicate['from']='docs/Old/a.md'
        self.mapping['documents'].append(duplicate)
        self.rejects('DUPLICATE_DOCUMENT')

    def test_relocation_chains_rejected(self):
        self.baseline[NEW]=self.doc
        self.current['docs/third/a.md']=self.doc
        self.mapping['documents'].append(dict(**{'from':NEW,'to':'docs/third/a.md'},sha256=C.sha(self.doc),bytes=len(self.doc)))
        self.rejects('OVERLAPPING_DOCUMENTS')

    def test_duplicate_requirement_in_manifest(self):
        self.manifest=self.manifest.replace(b'id="B"',b'id="A"')
        self.baseline['docs/requirements.toml']=self.manifest
        self.mapping['manifest']['sha256']=C.sha(self.manifest)
        self.rejects('DUPLICATE_REQUIREMENT')

    def test_invalid_manifest(self):
        self.manifest=b'['
        self.baseline['docs/requirements.toml']=self.manifest
        self.mapping['manifest']['sha256']=C.sha(self.manifest)
        self.rejects('SCHEMA')


class BoundaryTests(unittest.TestCase):
    def test_xtask_anchor_rules(self):
        self.assertEqual(C.heading_slug('## A+B - C / D!'),'ab-c-d')
        self.assertEqual(C.heading_slug('Café / Σ exact'),'caf-exact')
        self.assertTrue(C.has_anchor(b'### A+B - C / D!\n','ab-c-d'))
        self.assertTrue(C.has_anchor(b'<a id="manual"></a>','manual'))
        self.assertFalse(C.has_anchor(b'  # Indented\n','indented'))
        self.assertFalse(C.has_anchor(b"<a id='single'></a>",'single'))

    def test_invalid_utf8_document(self):
        with self.assertRaises(C.RelocationError) as caught:
            C.has_anchor(b'\xff','title')
        self.assertEqual(caught.exception.code,'ENCODING')

    def test_python_only_whitespace_is_not_a_rust_separator(self):
        self.assertEqual(C.heading_slug('A\x1cB\x1dC\x1eD\x1fE'),'abcde')
        self.assertEqual(C.heading_slug('A\u0085B\u2028C'),'a-b-c')

    def test_python_line_separators_do_not_create_rust_headings(self):
        for separator in ['\r','\x0b','\x0c','\x85','\u2028','\u2029']:
            with self.subTest(separator=repr(separator)):
                self.assertFalse(C.has_anchor(('ordinary'+separator+'# Injected').encode(),'injected'))
        self.assertTrue(C.has_anchor(b'ordinary\r\n# Actual\r\n','actual'))

    def test_reader_present_missing_and_exact_case(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);(root/'docs').mkdir();(root/'docs/a.md').write_bytes(b'# A')
            read=C.current_reader(root)
            self.assertEqual(read('docs/a.md'),b'# A')
            self.assertIsNone(read('docs/missing.md'))
            # On a case-sensitive host this is absent; on Windows reject alias.
            if (root/'docs/A.md').exists():
                with self.assertRaises(C.RelocationError) as caught:read('docs/A.md')
                self.assertEqual(caught.exception.code,'PATH_CASE_MISMATCH')
            else:self.assertIsNone(read('docs/A.md'))

    def test_resolved_escape_rejected_before_read(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp).resolve();read=C.current_reader(root)
            outside=root.parent/'outside.md'
            with patch.object(Path,'resolve',return_value=outside),patch.object(Path,'read_bytes') as opened:
                with self.assertRaises(C.RelocationError) as caught:read('docs/escape.md')
                self.assertEqual(caught.exception.code,'UNSAFE_PATH')
                opened.assert_not_called()

    def test_git_baseline_failure_does_not_fallback(self):
        with patch.object(subprocess,'run',return_value=subprocess.CompletedProcess([],128,b'',b'missing')) as run:
            with self.assertRaises(C.RelocationError) as caught:
                C.git_reader(Path.cwd())(COMMIT,OLD)
            self.assertEqual(caught.exception.code,'BASELINE_UNAVAILABLE')
            self.assertEqual(run.call_count,1)
            self.assertIn(COMMIT+':'+OLD,run.call_args.args[0])

    def test_cli_pin_is_required(self):
        with contextlib.redirect_stderr(io.StringIO()),self.assertRaises(SystemExit) as caught:
            C.main(['--repo','.','--mapping','anything.json'])
        self.assertEqual(caught.exception.code,2)

    def test_cli_io_failure_returns_structured_rejection(self):
        with tempfile.TemporaryDirectory() as tmp,contextlib.redirect_stdout(io.StringIO()) as out:
            code=C.main(['--repo',tmp,'--mapping',str(Path(tmp)/'missing.json'),'--expected-mapping-sha256','0'*64])
            self.assertEqual(code,1)
            self.assertEqual(json.loads(out.getvalue())['code'],'MANIFEST_MISMATCH')


if __name__ == '__main__':
    unittest.main()
