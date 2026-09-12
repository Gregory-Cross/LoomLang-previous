"""Narrow documentary verifier tests; all mutations use disposable directories.

Set LOOM_FOUNDATION_TEST_ROOT to an externally prepared complete postimage root.
Otherwise use the containing repository (after a separately authorized install).
These tests do not exercise or claim Loom semantic conformance.
"""
import base64
import copy
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

SOURCE_ROOT = Path(os.environ.get('LOOM_FOUNDATION_TEST_ROOT', Path(__file__).resolve().parents[2]))
spec = importlib.util.spec_from_file_location('foundation_verifier', SOURCE_ROOT / 'tools/verify_loom_foundation_authority_v0_5.py')
v = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v)

class FoundationAuthorityTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.baseline_report = v.verify(SOURCE_ROOT)
        cls.route_bytes = v.read_local(SOURCE_ROOT, v.ROUTE)
        cls.route = v.decode(cls.route_bytes)
        cls.members = {e['path']: v.read_local(SOURCE_ROOT, e['path']) for e in cls.route['records']}

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='loom-w0b-verifier-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for name, raw in self.members.items():
            self.put(name, raw)
        self.put(v.ROUTE, self.route_bytes)

    def put(self, name, raw):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)

    def reject_mutation(self, mutate):
        route = copy.deepcopy(self.route)
        mutate(route)
        self.put(v.ROUTE, v.canonical(route))
        with self.assertRaises(v.VerificationError):
            v.verify(self.root)

    def test_exact_route_succeeds_without_git_or_cargo(self):
        result = v.verify(self.root)
        self.assertEqual(result['status'], 'FOUNDATION_AUTHORITY_VERIFIED')
        self.assertEqual(result['verified_local_records'], 41)
        self.assertFalse(result['implementation_authorized'])
        self.assertEqual(result['conformance_claim'], 'NONE')
        self.assertFalse((self.root / '.git').exists())

    def test_missing_route_fails(self):
        (self.root / v.ROUTE).unlink()
        with self.assertRaises(v.VerificationError) as caught:
            v.verify(self.root)
        self.assertEqual(caught.exception.code, 'MISSING_RECORD')

    def test_malformed_json_fails(self):
        self.put(v.ROUTE, b'{')
        with self.assertRaises(v.VerificationError) as caught:
            v.verify(self.root)
        self.assertEqual(caught.exception.code, 'MALFORMED_JSON')

    def test_duplicate_json_key_fails(self):
        self.put(v.ROUTE, b'{"schema":"duplicate",' + self.route_bytes[1:])
        with self.assertRaises(v.VerificationError) as caught:
            v.verify(self.root)
        self.assertEqual(caught.exception.code, 'MALFORMED_JSON')

    def test_nested_duplicate_json_key_fails(self):
        raw = self.route_bytes.replace(b'"file_sha256":', b'"file_sha256":"duplicate","file_sha256":', 1)
        self.put(v.ROUTE, raw)
        with self.assertRaises(v.VerificationError):
            v.verify(self.root)

    def test_nonfinite_json_fails(self):
        self.put(v.ROUTE, b'{"nan":NaN}')
        with self.assertRaises(v.VerificationError):
            v.verify(self.root)

    def test_missing_companion_fails(self):
        row = next(e for e in self.route['records'] if e['role'].startswith('foundation:'))
        (self.root / row['path']).unlink()
        with self.assertRaises(v.VerificationError) as caught:
            v.verify(self.root)
        self.assertEqual(caught.exception.code, 'MISSING_RECORD')

    def test_mutated_companion_fails_under_unchanged_route(self):
        row = next(e for e in self.route['records'] if e['role'].startswith('foundation:'))
        self.put(row['path'], b'changed')
        with self.assertRaises(v.VerificationError) as caught:
            v.verify(self.root)
        self.assertEqual(caught.exception.code, 'CONTENT_MISMATCH')

    def test_mutated_predecessor_fails(self):
        row = next(e for e in self.route['records'] if e['role'] == 'preserved:legacy-verifier')
        self.put(row['path'], b'changed')
        with self.assertRaises(v.VerificationError):
            v.verify(self.root)

    def test_unsafe_names_fail_before_filesystem_use(self):
        for name in ('../escape', '/escape', 'C:/escape', 'C:\\escape', 'file:stream', 'CON', 'NUL.txt',
                     'dir/LPT1.md', 'dir./x', 'dir /x', 'a//b', './a', 'a\\b', 'a/../b', '//host/share', ''):
            with self.subTest(name=name):
                self.reject_mutation(lambda r, name=name: r['records'][0].update(path=name))

    def test_symlink_member_rejected_when_supported(self):
        row = self.route['records'][0]
        original = self.root / row['path']
        external = self.root / 'link-target'
        external.write_bytes(original.read_bytes())
        original.unlink()
        try:
            original.symlink_to(external)
        except OSError as exc:
            self.skipTest('host cannot create symlink: ' + str(exc))
        with self.assertRaises(v.VerificationError) as caught:
            v.verify(self.root)
        self.assertEqual(caught.exception.code, 'UNSAFE_PATH')

    def test_windows_reparse_flag_is_rejected_without_host_privilege(self):
        target = self.root / 'docs'
        original = Path.lstat
        def observed(path, *args, **kwargs):
            state = original(path, *args, **kwargs)
            if path == target:
                return SimpleNamespace(st_mode=state.st_mode, st_file_attributes=0x400)
            return state
        with patch.object(Path, 'lstat', observed):
            with self.assertRaises(v.VerificationError) as caught:
                v.read_local(self.root, self.route['records'][0]['path'])
        self.assertEqual(caught.exception.code, 'UNSAFE_PATH')

    def test_verifier_has_no_repository_mutation(self):
        before = {p.relative_to(self.root).as_posix(): p.read_bytes() for p in self.root.rglob('*') if p.is_file()}
        v.verify(self.root)
        after = {p.relative_to(self.root).as_posix(): p.read_bytes() for p in self.root.rglob('*') if p.is_file()}
        self.assertEqual(before, after)

    def test_cli_success_and_failure_exit_status(self):
        command = [sys.executable, '-B', str(SOURCE_ROOT / v.VERIFIER), '--repo', str(self.root), '--route', v.ROUTE]
        ok = subprocess.run(command, capture_output=True, text=True)
        self.assertEqual(ok.returncode, 0, ok.stderr + ok.stdout)
        self.assertEqual(json.loads(ok.stdout)['status'], 'FOUNDATION_AUTHORITY_VERIFIED')
        (self.root / v.ROUTE).unlink()
        bad = subprocess.run(command, capture_output=True, text=True)
        self.assertNotEqual(bad.returncode, 0)
        self.assertEqual(json.loads(bad.stdout)['error_code'], 'MISSING_RECORD')

def change_role(route, role):
    next(e for e in route['records'] if e['role'] == role)['sha256'] = '0' * 64

MUTATIONS = {
    'wrong_payload': lambda r: r.update(payload_sha256='0' * 64),
    'wrong_zip': lambda r: r.update(foundation_zip_sha256='0' * 64),
    'wrong_adoption_hash': lambda r: r['adoption'].update(file_sha256='0' * 64),
    'wrong_adoption_identity': lambda r: r['adoption'].update(record_identity='0' * 64),
    'mutated_embedded_adoption': lambda r: r['adoption'].update(exact_record_base64=base64.b64encode(b'{}').decode()),
    'wrong_target': lambda r: change_role(r, 'input:D06'),
    'wrong_roadmap': lambda r: change_role(r, 'input:D07'),
    'wrong_registry': lambda r: change_role(r, 'input:D08'),
    'wrong_profile': lambda r: change_role(r, 'input:D10'),
    'wrong_digest': lambda r: change_role(r, 'input:D11'),
    'duplicate_path': lambda r: r['records'][1].update(path=r['records'][0]['path']),
    'duplicate_role': lambda r: r['records'][1].update(role=r['records'][0]['role']),
    'missing_required_record': lambda r: r['records'].pop(),
    'extra_required_record': lambda r: r['records'].append(dict(r['records'][0], role='invented', path='extra.md')),
    'reordered_records': lambda r: r['records'].reverse(),
    'unknown_field': lambda r: r.update(unrecognized=True),
    'old_evidence_transfer': lambda r: r.update(old_evidence_transferred=True),
    'same_gate_transfer': lambda r: r.update(same_spelled_gate_transfer='ALLOWED'),
    'completion_transfer': lambda r: r.update(gate_completion_claims=['Draft.5::W1-EA -> v0.5::W1-EA']),
    'capabilities_enabled': lambda r: r.update(disabled_capabilities=[]),
    'implementation_enabled': lambda r: r.update(implementation_authorized=True),
    'false_replaced_by_integer_zero': lambda r: r.update(old_evidence_transferred=0),
    'missing_version': lambda r: r.pop('route_version'),
    'unknown_version': lambda r: r.update(route_version='0.6'),
    'unknown_schema': lambda r: r.update(schema='unknown'),
    'legacy_verifier_substitution': lambda r: r.update(verifier='tools/verify_loom_authority_package.py'),
    'missing_fixture': lambda r: r['selected_fixtures'].pop(),
    'missing_migration_row': lambda r: r['selected_migration_rows'].pop(),
    'drop_h3_interpretation': lambda r: r.update(h3_interpretation=''),
}

for name, mutate in MUTATIONS.items():
    def test(self, mutate=mutate):
        self.reject_mutation(mutate)
    setattr(FoundationAuthorityTests, 'test_reject_' + name, test)

if __name__ == '__main__':
    unittest.main()
