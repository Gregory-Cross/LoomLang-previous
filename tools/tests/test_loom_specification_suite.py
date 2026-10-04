"""Regress documentary identity relationships using disposable suite copies.

Run: python -B tools/tests/test_loom_specification_suite.py
Optional --suite and --checker paths support a staged documentary revision.
These tests do not build or run the Loom compiler.
"""
import argparse
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
import zipfile

DEFAULT_REPO = Path(__file__).resolve().parents[2]
SUITE = DEFAULT_REPO / 'docs/spec/suite'
CHECKER = Path(__file__).resolve().parents[1] / 'verify_loom_specification_suite.py'
REVIEW_INPUTS = Path(__file__).resolve().parents[1] / 'review-inputs'
if not REVIEW_INPUTS.is_dir():
    REVIEW_INPUTS = DEFAULT_REPO
TRANSITION_FIXTURE = b'# Transition account\n\n## Comparison view\n\n| ID | Description |\n|---|---|\n| T04 | Real transition |\n\n## Journey view\nT99 is only a mention.\n'

def encode(value):
    return (json.dumps(value, indent=2, ensure_ascii=False) + '\n').encode()

def record(path, content):
    return dict(path=path, bytes=len(content), sha256=hashlib.sha256(content).hexdigest())

def refresh_identity(manifest, key):
    name = {'implementation_baseline': 'ImplementationBaselineIdentity',
            'transition_account': 'TransitionAccountIdentity'}[key]
    manifest['identities'][name] = hashlib.sha256(encode(manifest['identity_payloads'][key])).hexdigest()

def bind_manifest(files, manifest):
    for component in manifest['components']:
        component.update(record(component['path'], files[component['path']]))
    files['suite-manifest.json'] = encode(manifest)

def rebind_normative(files, manifest):
    normative = json.loads(files['normative-manifest.json'])
    for component in normative['corpus']:
        component.update(record(component['path'], files[component['path']]))
    files['normative-manifest.json'] = encode(normative)
    identity = hashlib.sha256(files['normative-manifest.json']).hexdigest()
    manifest['identities']['NormativeSpecificationIdentity'] = identity
    manifest['identity_payloads']['transition_account']['normative_comparison'] = identity
    refresh_identity(manifest, 'transition_account')

def load_checker():
    spec = importlib.util.spec_from_file_location('staged_specification_checker', CHECKER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

def decision_fixture():
    semantic = {
        'generic': b'# G-01 Generic authority\n',
        'target': b'# T-01 Target authority\n\n# T-02 Target authority\n',
        'kernel_base': b'# K-01 Kernel authority\n'}
    documents = {
        'decision_conventions': ('docs/adr/README.md', b'Decision conventions.\n'),
        'decision_traceability_pilot': ('docs/adr/001-specification-traceability.md', b'Traceability pilot.\n'),
        'decision_erasure': ('docs/adr/002-selected-f05-erasure-allocation.md', b'# ADR 002: Selected-F05 early-erasure allocation\n\ngeneric G-01 and target T-01.\n'),
        'decision_interface': ('docs/adr/003-public-outcome-information.md', b'# ADR 003: Public outcome information and usable continuations\n\ntarget T-02.\n'),
        'decision_order': ('docs/adr/004-application-evaluation-order.md', b'# ADR 004: Application evaluation order\n\nkernel_base K-01.\n'),
        'decision_refinement': ('docs/adr/005-sort-refinement-and-intersection.md', b'# ADR 005: Sort refinement and intersection\n\ntarget T-01.\n'),
        'decision_usage_restriction': ('docs/adr/006-declared-usage-restriction.md', b'# ADR 006: Declared usage restriction\n\ntarget T-02.\n')}
    source_bytes = dict(semantic)
    source_inputs = {key: record(f'docs/{key}.md', data) for key, data in semantic.items()}
    for key, (path, data) in documents.items():
        identities={'decision_erasure':'ADL-RESEARCH-003','decision_interface':'ADL-RESEARCH-004','decision_order':'ADL-RESEARCH-005',
                    'decision_refinement':'ADL-RESEARCH-006','decision_usage_restriction':'ADL-RESEARCH-007'}
        if key in identities:
            data+=f"Registry identity: {identities[key]}. Status: ResearchOnly.\n".encode()
        source_inputs[key] = record(path, data)
        source_bytes[key] = data

    def decision(id, authority, kind, governed_by, affected_rules, scope_profiles):
        governed_sources=[]
        for reference in governed_by:
            key=reference.split('#',1)[0]
            if key not in governed_sources: governed_sources.append(key)
        values = {
            'id': id, 'title': id, 'status': 'ResearchOnly', 'authority': authority,
            'reason': 'Open question.', 'replacement': '', 'traceability_version': 1,
            'decision_state': 'Open', 'decision_kind': kind,
            'effect': 'NoSemanticOrImplementationAuthorization',
            'governed_by': governed_by,
            'governing_source_pins': [f"{key}@{source_inputs[key]['sha256']}" for key in governed_sources],
            'affected_rules': affected_rules, 'blocks_transitions': ['T04:reviewed-scope'],
            'scope_authority': 'Bounded prospective scope', 'scope_profiles': scope_profiles,
            'scope_lane': 'Future lane only', 'retained_scope': 'Existing authority retained',
            'put_into_effect_by': [], 'claims_to_realize': [], 'evidence_checks': [],
            'supersedes': [], 'reconsider_when': 'A premise changes.'}
        lines=['[[decision]]']
        for key,value in values.items():
            encoded = str(value) if isinstance(value,int) else json.dumps(value)
            lines.append(f'{key} = {encoded}')
        return '\n'.join(lines)

    registry = ('version = 1\nledger = "docs/archive/architecture-decision-ledger.md"\n\n' + '\n\n'.join([
        decision('ADL-RESEARCH-003', documents['decision_erasure'][0]+'#adr-002-selected-f05-early-erasure-allocation',
                 'ImplementationContractAllocation', ['generic#G-01','target#T-01'], ['R-001','R-002'], ['P1']),
        decision('ADL-RESEARCH-004', documents['decision_interface'][0]+'#adr-003-public-outcome-information-and-usable-continuations',
                 'ImplementationContractAllocation', ['target#T-02'], ['R-002'], ['P2']),
        decision('ADL-RESEARCH-005', documents['decision_order'][0]+'#adr-004-application-evaluation-order',
                 'SemanticChoice', ['kernel_base#K-01'], ['R-003'], ['P1','P2']),
        decision('ADL-RESEARCH-006', documents['decision_refinement'][0]+'#adr-005-sort-refinement-and-intersection',
                 'SemanticChoice', ['target#T-01'], ['R-003'], ['P1']),
        decision('ADL-RESEARCH-007', documents['decision_usage_restriction'][0]+'#adr-006-declared-usage-restriction',
                 'SemanticChoice', ['target#T-02'], ['R-001'], ['P2'])]) + '\n').encode()
    source_inputs['decision_registry'] = record('docs/architecture-decisions.toml', registry)
    source_bytes['decision_registry'] = registry
    rules = {'R-001': {'path': 'a.md'}, 'R-002': {'path': 'b.md'}, 'R-003': {'path': 'c.md'}}
    return registry, source_inputs, source_bytes, rules, {'P1','P2'}

class IdentityBindings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = {p.relative_to(SUITE).as_posix(): p.read_bytes()
                      for p in SUITE.rglob('*') if p.is_file()}
        if 'suite-manifest.json' not in cls.source:
            raise RuntimeError('Supply an existing suite with --suite')

    def check_copy(self, mutate=None, failure=None, finalize=None):
        files = copy.deepcopy(self.source)
        manifest = json.loads(files['suite-manifest.json'])
        if mutate:
            mutate(files, manifest)
        bind_manifest(files, manifest)
        if finalize:
            finalize(files)
        temp_parent = Path(tempfile.gettempdir()).resolve()
        with tempfile.TemporaryDirectory(prefix='loom-spec-binding-', dir=temp_parent) as directory:
            root = Path(directory).resolve()
            self.assertEqual(root.parent, temp_parent)
            for path, content in files.items():
                target = root / path
                self.assertTrue(target.resolve().is_relative_to(root))
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(content)
            run = subprocess.run([sys.executable, '-B', str(CHECKER), str(root)],
                                 capture_output=True, text=True)
        if failure:
            self.assertNotEqual(run.returncode, 0, 'Inconsistent suite accepted:\n' + run.stdout)
            self.assertIn(failure, run.stderr)
            return None
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        return json.loads(run.stdout)

    def expected_portable_status(self):
        manifest=json.loads(self.source['suite-manifest.json'])
        return ('DOCUMENTARY_PORTABLE_CHECKS_PASSED_DECISION_INPUTS_NOT_CHECKED'
                if 'decision_registry' in manifest['source_inputs'] else 'DOCUMENTARY_CHECK_PASSED')

    def test_valid_suite(self):
        report = self.check_copy()
        self.assertEqual(report['status'], self.expected_portable_status())
        if 'decision_registry' in json.loads(self.source['suite-manifest.json'])['source_inputs']:
            self.assertEqual(report['decision_traceability']['status'], 'NOT_CHECKED_INPUTS_UNAVAILABLE')
        self.assertEqual(report['explicit_rule_reference_diagnostics'], [])
        self.assertEqual(report['primary_owning_rules'], 38)
        self.assertEqual(report['legacy_normative_restatements'], 6)
        chapters = [data for path, data in self.source.items()
                    if path.startswith(('language/', 'compiler/')) and path.endswith('.md')]
        self.assertGreater(len(chapters), 0)
        self.assertEqual(report['declared_chapters'], len(chapters))
        self.assertEqual(report['expository_only_chapters'],
                         sum(b'<!-- rule:' not in data for data in chapters))
        self.assertEqual(report['links']['historical_origin'], 2)

    def test_archive_with_declared_registry_requires_review_inputs(self):
        manifest=json.loads(self.source['suite-manifest.json'])
        if 'decision_registry' not in manifest['source_inputs']:
            self.skipTest('suite does not declare decision traceability inputs')
        temp_parent=Path(tempfile.gettempdir()).resolve()
        with tempfile.TemporaryDirectory(prefix='loom-spec-archive-',dir=temp_parent) as directory:
            archive_path=Path(directory)/'suite.zip'
            with zipfile.ZipFile(archive_path,'w') as archive:
                for path,data in self.source.items():
                    archive.writestr('specification-suite/'+path,data)
            run=subprocess.run([sys.executable,'-B',str(CHECKER),str(archive_path)],
                               capture_output=True,text=True)
        self.assertNotEqual(run.returncode,0,'Archive without decision review inputs accepted')
        self.assertIn('archive decision review input',run.stderr)

    def test_stale_baseline_component(self):
        def mutate(files, manifest):
            files['implementation-baseline.md'] += b'\nNew baseline observation.\n'
        self.check_copy(mutate, 'identity component mismatch')

    def test_stale_baseline_inventory(self):
        def mutate(files, manifest):
            files['baseline-source-inventory.json'] += b'\n'
        self.check_copy(mutate, 'identity component mismatch')

    def test_unexpected_identity_payload(self):
        def mutate(files, manifest):
            manifest['identity_payloads']['unexpected'] = copy.deepcopy(manifest['identity_payloads']['transition_account'])
        self.check_copy(mutate, 'identity payload coverage')

    def test_stale_transition_component(self):
        def mutate(files, manifest):
            files['transition-map.md'] += b'\nNew transition observation.\n'
        self.check_copy(mutate, 'identity component mismatch')

    def test_missing_baseline_component(self):
        def mutate(files, manifest):
            manifest['identity_payloads']['implementation_baseline']['components'].pop()
            refresh_identity(manifest, 'implementation_baseline')
            manifest['identity_payloads']['transition_account']['baseline_comparison'] = manifest['identities']['ImplementationBaselineIdentity']
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'baseline component coverage')

    def test_wrong_transition_component_path(self):
        def mutate(files, manifest):
            manifest['identity_payloads']['transition_account']['component'] = record('implementation-baseline.md', files['implementation-baseline.md'])
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'transition component path')

    def test_stale_baseline_source(self):
        def mutate(files, manifest):
            sources = manifest['identity_payloads']['implementation_baseline']['source_inputs']
            sources[next(iter(sources))]['sha256'] = '0' * 64
            refresh_identity(manifest, 'implementation_baseline')
            manifest['identity_payloads']['transition_account']['baseline_comparison'] = manifest['identities']['ImplementationBaselineIdentity']
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'identity source mismatch')

    def test_stale_transition_source(self):
        def mutate(files, manifest):
            sources = manifest['identity_payloads']['transition_account']['inputs']
            sources[next(iter(sources))]['bytes'] += 1
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'identity source mismatch')

    def test_stale_normative_comparison(self):
        def mutate(files, manifest):
            manifest['identity_payloads']['transition_account']['normative_comparison'] = '0' * 64
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'transition normative comparison')

    def test_stale_baseline_comparison(self):
        def mutate(files, manifest):
            manifest['identity_payloads']['transition_account']['baseline_comparison'] = '0' * 64
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'transition baseline comparison')

    def test_consistent_baseline_update(self):
        def mutate(files, manifest):
            files['implementation-baseline.md'] += b'\nConsistently bound new observation.\n'
            baseline = manifest['identity_payloads']['implementation_baseline']
            for component in baseline['components']:
                component.update(record(component['path'], files[component['path']]))
            refresh_identity(manifest, 'implementation_baseline')
            manifest['identity_payloads']['transition_account']['baseline_comparison'] = manifest['identities']['ImplementationBaselineIdentity']
            refresh_identity(manifest, 'transition_account')
            # A rebound baseline does not carry the frozen link exception.
            manifest.pop('historical_link_origins')
        report = self.check_copy(mutate)
        self.assertEqual(report['status'], self.expected_portable_status())
        self.assertEqual(report['links']['historical_origin'], 0)

    def test_historical_link_origin_record_rejections(self):
        manifest = json.loads(self.source['suite-manifest.json'])
        original = manifest['historical_link_origins'][0]
        production, review = list(original['links'])
        third = '../../../../src/compiler/linker.rs'

        def rebind(files, manifest, markdown=b'\nConsistently bound new observation.\n', inventory=False):
            if inventory:
                files['baseline-source-inventory.json'] += b'\n'
            else:
                files['implementation-baseline.md'] += markdown
            baseline = manifest['identity_payloads']['implementation_baseline']
            for component in baseline['components']:
                component.update(record(component['path'], files[component['path']]))
            refresh_identity(manifest, 'implementation_baseline')
            manifest['identity_payloads']['transition_account']['baseline_comparison'] = manifest['identities']['ImplementationBaselineIdentity']
            refresh_identity(manifest, 'transition_account')

        def refreshed(files, manifest, extra=None):
            origin = copy.deepcopy(original)
            origin.update(sha256=hashlib.sha256(files['implementation-baseline.md']).hexdigest(),
                          bytes=len(files['implementation-baseline.md']),
                          baseline_identity=manifest['identities']['ImplementationBaselineIdentity'])
            origin['links'].update(extra or {})
            manifest['historical_link_origins'] = [origin]

        def changed(edit):
            def mutate(files, manifest):
                origin = copy.deepcopy(original)
                result = edit(origin)
                manifest['historical_link_origins'] = result if isinstance(result, list) else [origin]
            return mutate

        def rebound_third_link(files, manifest):
            rebind(files, manifest, b'\n[extra](' + third.encode() + b')\n')
            refreshed(files, manifest, {third: 'source_linker'})

        cases = [
            ('rebound baseline, original record', lambda f, m: rebind(f, m), 'historical link origin binding'),
            ('rebound baseline, refreshed record', lambda f, m: (rebind(f, m), refreshed(f, m)), 'historical link origin allowlist'),
            ('rebound baseline with a third link and pair', rebound_third_link, 'historical link origin allowlist'),
            ('rebound inventory only, original record', lambda f, m: rebind(f, m, inventory=True), 'historical link origin binding'),
            ('third pair', changed(lambda o: o['links'].update({third: 'source_linker'})), 'historical link origin allowlist'),
            ('hash', changed(lambda o: o.update(sha256='0' * 64)), 'historical link origin allowlist'),
            ('length', changed(lambda o: o.update(bytes=o['bytes'] + 1)), 'historical link origin allowlist'),
            ('identity', changed(lambda o: o.update(baseline_identity='0' * 64)), 'historical link origin allowlist'),
            ('directory', changed(lambda o: o.update(former_directory='docs/spec/suite')), 'historical link origin allowlist'),
            ('role', changed(lambda o: o.update(role='LIVE_LINK')), 'historical link origin allowlist'),
            ('component', changed(lambda o: o.update(component='README.md')), 'historical link origin allowlist'),
            ('swapped keys', changed(lambda o: o.update(links={production: 'private_review', review: 'production_stop'})),
             'historical link origin allowlist'),
            ('changed spelling', changed(lambda o: o.update(links={production.replace('../../../', '../../'): 'production_stop',
                                                                   review: 'private_review'})),
             'historical link origin allowlist'),
            ('extra field', changed(lambda o: o.update(note='widened')), 'historical link origin allowlist'),
            ('missing field', changed(lambda o: o.pop('role')), 'historical link origin allowlist'),
            ('two records', changed(lambda o: [o, copy.deepcopy(o)]), 'historical link origin allowlist'),
            ('float length', changed(lambda o: o.update(bytes=float(o['bytes']))), 'historical link origin allowlist'),
            ('record removed', lambda f, m: m.pop('historical_link_origins'), 'historical link origin missing')]
        for name, mutate, failure in cases:
            with self.subTest(case=name):
                self.check_copy(mutate, failure)

    def test_historical_link_origin_repo_resolution(self):
        checker = load_checker()
        origin = json.loads(self.source['suite-manifest.json'])['historical_link_origins'][0]
        self.assertEqual(origin, checker.FROZEN_BASELINE_LINK_ORIGIN)
        production, review = list(origin['links'])
        production_path = 'docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md'
        review_path = 'docs/audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md'
        chapter = 'language/01-values-bindings-and-functions.md'
        third = '../../../../src/compiler/linker.rs'
        temp_parent = Path(tempfile.gettempdir()).resolve()
        with tempfile.TemporaryDirectory(prefix='loom-spec-history-', dir=temp_parent) as directory:
            repo = Path(directory).resolve()
            for path in (production_path, review_path):
                (repo / path).parent.mkdir(parents=True, exist_ok=True)
                (repo / path).write_bytes(b'Navigation referent.\n')

            def resolve(active, path, link):
                return checker.repo_link_referent(repo, active, path, link)

            with self.subTest(case='frozen links resolve from the former directory'):
                self.assertEqual(resolve(origin, origin['component'], production), ('historical_origin', repo / production_path))
                self.assertEqual(resolve(origin, origin['component'], review), ('historical_origin', repo / review_path))
            with self.subTest(case='chapter keeping an old-depth spelling is not rescued'):
                with self.assertRaisesRegex(AssertionError, 'external repo link'):
                    resolve(origin, chapter, '../' + production)
            with self.subTest(case='corrected live spelling resolves'):
                self.assertEqual(resolve(origin, chapter, production), ('repository_external', repo / production_path))
            with self.subTest(case='README using a frozen spelling is not rescued'):
                with self.assertRaisesRegex(AssertionError, 'external repo link'):
                    resolve(origin, 'README.md', production)
            with self.subTest(case='escaping join is rejected'):
                with self.assertRaisesRegex(AssertionError, 'historical repo link'):
                    checker.frozen_link_referent(repo, dict(origin, former_directory='docs'), '../../outside.md')
            with self.subTest(case='rebound baseline without the record has no exception'):
                files = copy.deepcopy(self.source)
                manifest = json.loads(files['suite-manifest.json'])
                files['implementation-baseline.md'] += b'\n[extra](' + third.encode() + b')\n'
                baseline = manifest['identity_payloads']['implementation_baseline']
                for component in baseline['components']:
                    component.update(record(component['path'], files[component['path']]))
                refresh_identity(manifest, 'implementation_baseline')
                manifest.pop('historical_link_origins')
                bind_manifest(files, manifest)
                active = checker.historical_link_origin(manifest, files)
                self.assertIsNone(active)
                for link in (production, review, third):
                    with self.assertRaisesRegex(AssertionError, 'external repo link'):
                        resolve(active, origin['component'], link)
            with self.subTest(case='missing review input'):
                (repo / review_path).unlink()
                with self.assertRaisesRegex(AssertionError, 'historical repo link'):
                    resolve(origin, origin['component'], review)

    def test_domain_motion_closure(self):
        report = self.check_copy()
        self.assertIn('LANG-OP-006', report['domain_motion_dependency_closure'])

    def test_missing_domain_motion_dependency(self):
        def mutate(files, manifest):
            model = json.loads(files['rule-model.json'])
            rule = next(r for r in model['rules'] if r['id'] == 'LANG-OP-008')
            rule['depends_on'] = [r for r in rule['depends_on'] if r != 'LANG-OP-006']
            files['rule-model.json'] = encode(model)
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'domain-motion dependency closure')

    def test_explicit_reference_scanner_is_advisory(self):
        def mutate(files, manifest):
            files['README.md'] = files['README.md'].replace(
                b'<!-- /rule:SUITE-CONV-001 -->',
                b'\nProbe reference: LANG-OP-010.\n<!-- /rule:SUITE-CONV-001 -->')
            block = re.search(rb'^<!-- rule:SUITE-CONV-001 -->\n.*?^<!-- /rule:SUITE-CONV-001 -->\n?',
                              files['README.md'], re.M | re.S)[0]
            model = json.loads(files['rule-model.json'])
            rule = next(r for r in model['rules'] if r['id'] == 'SUITE-CONV-001')
            rule['rule_exact_bytes_sha256'] = hashlib.sha256(block).hexdigest()
            rule['rule_exact_bytes_length'] = len(block)
            files['rule-model.json'] = encode(model)
            rebind_normative(files, manifest)
        report = self.check_copy(mutate)
        self.assertEqual(report['status'], self.expected_portable_status())
        self.assertEqual(report['explicit_rule_reference_diagnostics'], [
            {'rule': 'SUITE-CONV-001', 'referenced_rule': 'LANG-OP-010',
             'disposition': 'REVIEW_CLASSIFICATION_REQUIRED'}])
        self.assertFalse(report['dependency_completeness_proven'])

    def test_duplicate_normative_json_key(self):
        def mutate(files, manifest):
            files['profiles.json'] = files['profiles.json'].replace(
                b'{', b'{"required_acceptance": "WEAK_FIRST_INTERPRETATION",', 1)
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'duplicate JSON key')

    def test_duplicate_descriptive_json_key(self):
        def mutate(files, manifest):
            files['examples.json'] = files['examples.json'].replace(
                b'{', b'{"execution_status": "CLAIMED_RUN",', 1)
        self.check_copy(mutate, 'duplicate JSON key')

    def test_nonstandard_json_numbers(self):
        for token in [b'NaN', b'Infinity', b'-Infinity']:
            with self.subTest(token=token.decode()):
                def mutate(files, manifest):
                    files['profiles.json'] = files['profiles.json'].replace(
                        b'{', b'{"descriptive_probe": ' + token + b',', 1)
                    rebind_normative(files, manifest)
                self.check_copy(mutate, 'nonstandard JSON number')

    def test_strict_parse_in_baseline_inventory(self):
        def mutate(files, manifest):
            files['baseline-source-inventory.json'] = files['baseline-source-inventory.json'].replace(
                b'{', b'{"descriptive_probe": 1, "descriptive_probe": 2,', 1)
            baseline = manifest['identity_payloads']['implementation_baseline']
            for component in baseline['components']:
                component.update(record(component['path'], files[component['path']]))
            refresh_identity(manifest, 'implementation_baseline')
            manifest['identity_payloads']['transition_account']['baseline_comparison'] = manifest['identities']['ImplementationBaselineIdentity']
            refresh_identity(manifest, 'transition_account')
        self.check_copy(mutate, 'duplicate JSON key')

    def test_duplicate_manifest_key(self):
        def finalize(files):
            files['suite-manifest.json'] = files['suite-manifest.json'].replace(
                b'{', b'{"adoption": "conflicting claim",', 1)
        self.check_copy(failure='duplicate JSON key', finalize=finalize)

    def test_duplicate_nested_key(self):
        def mutate(files, manifest):
            files['examples.json'] = files['examples.json'].replace(
                b'{', b'{"descriptive_probe": {"a": 1, "a": 2},', 1)
        self.check_copy(mutate, 'duplicate JSON key')

    def test_review_and_normative_revisions_are_independent(self):
        def mutate(files, manifest):
            manifest['assembly_revision'] = 'review-only-followup.1'
        self.assertEqual(self.check_copy(mutate)['status'], self.expected_portable_status())

    def test_component_revision_is_not_assembly_revision(self):
        def mutate(files, manifest):
            profile = json.loads(files['profiles.json'])
            profile['component_revision'] = 'profile-component.7'
            files['profiles.json'] = encode(profile)
            rebind_normative(files, manifest)
        self.assertEqual(self.check_copy(mutate)['status'], self.expected_portable_status())

    def test_legacy_global_revision_field_rejects(self):
        def mutate(files, manifest):
            profile = json.loads(files['profiles.json'])
            profile['suite_revision'] = 'ambiguous-global-stamp'
            files['profiles.json'] = encode(profile)
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'ambiguous revision field')

    def test_missing_assembly_revision_rejects(self):
        def mutate(files, manifest):
            manifest.pop('assembly_revision')
        self.check_copy(mutate, 'missing revision field')

    def test_definition_must_be_inside_its_owner(self):
        def mutate(files, manifest):
            model = json.loads(files['rule-model.json'])
            model['definition_owners']['ExactDomain']['defined_by'] = 'LANG-OP-002'
            files['rule-model.json'] = encode(model)
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'definition outside owning rule')

    def test_example_support_must_name_a_bound_source(self):
        def mutate(files, manifest):
            examples = json.loads(files['examples.json'])
            example = next(e for e in examples['examples'] if e['id'] == 'EX-EMPTY-CONTEXT')
            example['cases'][0]['supporting_sources'][0]['source_key'] = 'not_bound'
            files['examples.json'] = encode(examples)
        self.check_copy(mutate, 'example supporting source')

    def test_definition_anchor_must_be_inside_its_span(self):
        def mutate(files, manifest):
            path = 'language/07-operations-definedness-and-failure.md'
            anchor = b'<a id="DEF-EXACT-DOMAIN"></a>\n'
            marker = b'<!-- definition:DEF-EXACT-DOMAIN -->\n'
            files[path] = files[path].replace(anchor, b'').replace(marker, anchor + marker)
            model = json.loads(files['rule-model.json'])
            rule = next(r for r in model['rules'] if r['id'] == 'LANG-OP-001')
            block = re.search(rb'^<!-- rule:LANG-OP-001 -->\n.*?^<!-- /rule:LANG-OP-001 -->\n?', files[path], re.M | re.S)[0]
            rule['rule_exact_bytes_sha256'] = hashlib.sha256(block).hexdigest()
            rule['rule_exact_bytes_length'] = len(block)
            files['rule-model.json'] = encode(model)
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'definition anchor outside span')

    def change_empty_example(self, edit, failure=None):
        def mutate(files, manifest):
            examples = json.loads(files['examples.json'])
            example = next(e for e in examples['examples'] if e['id'] == 'EX-EMPTY-CONTEXT')
            edit(example['cases'][0])
            files['examples.json'] = encode(examples)
        return self.check_copy(mutate, failure)

    def test_review_input_cannot_supply_normative_example_authority(self):
        def edit(case):
            case['supporting_sources'][0]['source_key'] = 'documentary_checker'
        self.change_empty_example(edit, 'example supporting source')

    def test_blank_supporting_clause_rejects(self):
        def edit(case):
            case['supporting_sources'][0]['clause'] = '  '
        self.change_empty_example(edit, 'example supporting clause')

    def test_unknown_target_supporting_clause_rejects(self):
        def edit(case):
            case['supporting_sources'][0] = dict(source_key='target', clause='TARGET-UNKNOWN-999')
        self.change_empty_example(edit, 'example supporting clause')

    def test_invalid_example_prerequisite_rejects(self):
        self.change_empty_example(lambda c: c['prerequisite_rules'].append('LANG-NONE-999'), 'example prerequisite rule')

    def test_invalid_example_decisive_rule_rejects(self):
        self.change_empty_example(lambda c: c.update(decisive_rule='LANG-NONE-999'), 'example decisive rule')

    def test_example_with_no_decisive_rule_or_source_rejects(self):
        self.change_empty_example(lambda c: c.update(decisive_rule=None, supporting_sources=[]), 'example missing authority')

    def test_retained_source_only_example_is_permitted(self):
        report = self.change_empty_example(lambda c: c.update(decisive_rule=None))
        self.assertEqual(report['status'], self.expected_portable_status())

    def mutate_model(self, edit, failure):
        def mutate(files, manifest):
            model = json.loads(files['rule-model.json'])
            edit(model)
            files['rule-model.json'] = encode(model)
            rebind_normative(files, manifest)
        self.check_copy(mutate, failure)

    def test_role_classes_do_not_confer_new_authority(self):
        for role in ['PRIMARY_RULE', 'DERIVED_COROLLARY', 'SEMANTIC_CHANGE', 'EXPOSITORY_RESTATEMENT', 'TYPO']:
            with self.subTest(role=role):
                def edit(model):
                    next(r for r in model['rules'] if r['id']=='LANG-EVAL-001')['statement_role']=role
                self.mutate_model(edit, 'statement role')

    def test_legacy_statement_requires_original_provenance(self):
        for field in ['decision', 'lineage']:
            with self.subTest(field=field):
                def edit(model):
                    r=next(r for r in model['rules'] if r['id']=='LANG-EVAL-001')
                    if field=='decision':r['decision_provenance']['new_semantic_decision']='invented'
                    else:r['lineage']=[]
                self.mutate_model(edit, 'legacy statement provenance')

    def test_legacy_set_cannot_grow(self):
        self.mutate_model(lambda m:m['statement_role_contract']['legacy_rule_ids'].append('LANG-FOUND-001'), 'legacy statement set')

    def test_expository_only_chapter_rejects_rule_block(self):
        def mutate(files, manifest):
            model=json.loads(files['rule-model.json'])
            record=next(r for r in model['statement_role_contract']['chapter_records']
                        if not r['owned_rule_ids'])
            files[record['path']]+=b'\n<!-- rule:LANG-NEW-999 -->\nNew obligation.\n<!-- /rule:LANG-NEW-999 -->\n'
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'declared chapter owners')

    def test_role_contract_must_be_normative_metadata(self):
        def mutate(files, manifest):
            n=json.loads(files['normative-manifest.json'])
            n['machine_metadata_authority']['rule-model.json']['normative_top_level_fields'].remove('statement_role_contract')
            files['normative-manifest.json']=encode(n)
            rebind_normative(files,manifest)
        self.check_copy(mutate, 'statement role metadata authority')

    def test_selected_atom_count_matches_tsv(self):
        for count in [146,148]:
            with self.subTest(count=count):
                self.check_copy(lambda f,m:m['migration'].update(selected_atoms=count), 'selected migration atom count')

    def test_declared_predecessor_must_be_sha256(self):
        self.check_copy(lambda f,m:m.update(prior_review_identity='not-a-sha256'), 'declared predecessor identity')

    def test_example_case_ids_unique(self):
        def mutate(files,manifest):
            e=json.loads(files['examples.json'])
            e['examples'][0]['cases'][1]['id']=e['examples'][0]['cases'][0]['id']
            files['examples.json']=encode(e)
        self.check_copy(mutate, 'duplicate example case')

    def test_declared_chapter_owner_mismatch(self):
        def edit(model):
            record=next(r for r in model['statement_role_contract']['chapter_records']
                        if 'LANG-FOUND-005' in r['owned_rule_ids'])
            record['owned_rule_ids'].remove('LANG-FOUND-005')
        self.mutate_model(edit, 'declared chapter owners')

    def test_raw_malformed_rule_marker_rejects(self):
        def mutate(files, manifest):
            model=json.loads(files['rule-model.json'])
            record=next(r for r in model['statement_role_contract']['chapter_records']
                        if not r['owned_rule_ids'])
            files[record['path']]+=b'\n<!-- rule:BROKEN -->\n'
            rebind_normative(files, manifest)
        self.check_copy(mutate, 'raw opening rule marker count')

    def test_fully_rebound_rule_relocation_is_permitted(self):
        def mutate(files, manifest):
            model=json.loads(files['rule-model.json'])
            rule=next(r for r in model['rules'] if r['id']=='LANG-FOUND-005')
            source=rule['path']; target='language/01-values-bindings-and-functions.md'
            block_rx=re.compile(rb'^<!-- rule:LANG-FOUND-005 -->\n.*?^<!-- /rule:LANG-FOUND-005 -->\n?',re.M|re.S)
            block=block_rx.search(files[source])[0]
            files[source]=block_rx.sub(b'',files[source],count=1)
            files[target]=files[target].rstrip(b'\n')+b'\n\n'+block
            old_link=b'03-functions-scope-and-callables.md#LANG-FOUND-005'
            new_link=b'01-values-bindings-and-functions.md#LANG-FOUND-005'
            for path in list(files):
                if path.endswith('.md'):
                    files[path]=files[path].replace(old_link,new_link)
            rule['path']=target
            records=model['statement_role_contract']['chapter_records']
            next(r for r in records if r['path']==source)['owned_rule_ids'].remove(rule['id'])
            next(r for r in records if r['path']==target)['owned_rule_ids'].append(rule['id'])
            files['rule-model.json']=encode(model)
            rebind_normative(files,manifest)
        self.assertEqual(self.check_copy(mutate)['status'],self.expected_portable_status())

    def change_example(self, edit, failure):
        def mutate(files, manifest):
            examples=json.loads(files['examples.json'])
            edit(examples)
            files['examples.json']=encode(examples)
        self.check_copy(mutate, failure)

    def test_preservation_case_cannot_inherit_assumptions(self):
        def edit(examples):
            cluster=next(e for e in examples['examples'] if e['id']=='EX-CONSTANT-FOLD')
            cluster['cases'][1]['prerequisite_assumptions']=['positive premise']
        self.change_example(edit, 'inherited preservation assumptions')

    def test_preservation_result_required_and_enumerated(self):
        for mode in ['missing','invalid']:
            with self.subTest(mode=mode):
                def edit(examples):
                    case=next(e for e in examples['examples'] if e['id']=='EX-CONSTANT-FOLD')['cases'][1]
                    if mode=='missing':case.pop('expected_proposition_result')
                    else:case['expected_proposition_result']='MAYBE'
                failure='expected_proposition_result' if mode=='missing' else 'preservation proposition result'
                self.change_example(edit, failure)

    def test_preservation_case_fact_and_proposition_nonblank(self):
        for field in ['case_facts','checked_proposition']:
            with self.subTest(field=field):
                def edit(examples):
                    case=next(e for e in examples['examples'] if e['id']=='EX-DEAD-COMPUTATION')['cases'][0]
                    case[field]=[''] if field=='case_facts' else '  '
                failure='preservation case fact' if field=='case_facts' else 'preservation checked proposition'
                self.change_example(edit, failure)

    def test_preservation_list_fields_reject_strings(self):
        for field in ['common_facts','observations','case_facts']:
            with self.subTest(field=field):
                def edit(examples):
                    cluster=next(e for e in examples['examples'] if e['id']=='EX-CONSTANT-FOLD')
                    if field=='common_facts':cluster['common_prerequisites']['facts']='not-a-list'
                    elif field=='observations':cluster['preservation_claim']['observations_compared']='not-a-list'
                    else:cluster['cases'][0]['case_facts']='not-a-list'
                failure={'common_facts':'preservation common fact',
                         'observations':'preservation observations',
                         'case_facts':'preservation case fact'}[field]
                self.change_example(edit, failure)

    def test_preservation_control_results_remain_distinct(self):
        def edit(examples):
            case=next(e for e in examples['examples'] if e['id']=='EX-DEAD-COMPUTATION')['cases'][1]
            case['expected_proposition_result']='REFUTED'
        self.change_example(edit, 'preservation expected result')

    def test_preservation_common_rule_must_resolve(self):
        def edit(examples):
            cluster=next(e for e in examples['examples'] if e['id']=='EX-CONSTANT-FOLD')
            cluster['common_prerequisites']['rules'].append('COMP-NONE-999')
        self.change_example(edit, 'preservation common rule')

    def test_invocation_fact_uses_actual_call_owner(self):
        for mode in ['wrong_decisive','missing_realization']:
            with self.subTest(mode=mode):
                def edit(examples):
                    case=next(e for e in examples['examples'] if e['id']=='EX-INVOCATION-FACTS')['cases'][0]
                    if mode=='wrong_decisive':case['decisive_rule']='COMP-OP-005'
                    else:case['prerequisite_rules'].remove('COMP-OP-005')
                failure='invocation decisive rule' if mode=='wrong_decisive' else 'invocation realization prerequisite'
                self.change_example(edit, failure)

class DecisionTraceability(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.checker=load_checker()

    def check(self, registry=None, source_inputs=None, source_bytes=None, rules=None, profiles=None,
              transition=TRANSITION_FIXTURE):
        fixture=decision_fixture()
        return self.checker.validate_decision_traceability(
            registry if registry is not None else fixture[0],
            source_inputs if source_inputs is not None else fixture[1],
            source_bytes if source_bytes is not None else fixture[2],
            rules if rules is not None else fixture[3],
            profiles if profiles is not None else fixture[4],
            {'generic','target','kernel_base'},transition)

    def test_rehashed_nonexistent_transition_rejects(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        registry=registry.replace(b'T04:reviewed-scope',b'T99:reviewed-scope',1)
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        with self.assertRaisesRegex(AssertionError,'decision transition endpoint'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_malformed_transition_references_reject(self):
        for replacement in [b'T04',b'T04:',b'T04: ',b'T04:scope:extra']:
            with self.subTest(reference=replacement):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                registry=registry.replace(b'T04:reviewed-scope',replacement,1)
                inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
                source_bytes['decision_registry']=registry
                with self.assertRaisesRegex(AssertionError,'decision transition'):
                    self.check(registry,inputs,source_bytes,rules,profiles)

    def test_missing_and_duplicate_transition_entries_reject(self):
        for transition in [TRANSITION_FIXTURE.replace(b'| T04 |',b'| T05 |'),
                           TRANSITION_FIXTURE.replace(b'| T04 | Real transition |',b'| T04 | One |\n| T04 | Two |'),
                           TRANSITION_FIXTURE.replace(b'## Comparison view',b'## No comparison')]:
            with self.subTest(transition=transition):
                with self.assertRaisesRegex(AssertionError,'decision transition'):
                    self.check(transition=transition)

    def test_rehashed_wrong_missing_duplicate_and_malformed_self_identity_reject(self):
        declaration=b'Registry identity: ADL-RESEARCH-003. Status: ResearchOnly.\n'
        for replacement in [
                declaration.replace(b'003',b'999'),b'',declaration+declaration,
                b'Registry identity: \n',
                b'An ordinary prose mention of ADL-RESEARCH-003 is not a declaration.\n']:
            with self.subTest(replacement=replacement):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                source_bytes['decision_erasure']=source_bytes['decision_erasure'].replace(declaration,replacement)
                inputs['decision_erasure']=record(inputs['decision_erasure']['path'],source_bytes['decision_erasure'])
                with self.assertRaisesRegex(AssertionError,'decision self-identity'):
                    self.check(registry,inputs,source_bytes,rules,profiles)

    def test_scope_label_is_recorded_not_semantically_validated(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        registry=registry.replace(b'reviewed-scope',b'a reviewed activity label',1)
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        report=self.check(registry,inputs,source_bytes,rules,profiles)
        self.assertEqual(report['resolved_transition_references'][0]['scope_label'],'a reviewed activity label')
        self.assertFalse(report['transition_scope_labels_semantically_validated'])
        self.assertFalse(report['governing_clause_interpretation_validated'])
        self.assertEqual(len(report['adr_self_identities_checked']),5)

    def test_absent_governing_bytes_are_reported_pins_only(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        for key in ('generic','target','kernel_base'): del source_bytes[key]
        report=self.check(registry,inputs,source_bytes,rules,profiles)
        self.assertEqual(report['governing_documents_content_checked'],[])
        self.assertEqual(report['governing_documents_pins_only'],['generic','kernel_base','target'])

    def test_rehashed_governing_heading_removal_rejects(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        old=inputs['generic']['sha256'].encode()
        source_bytes['generic']=source_bytes['generic'].replace(b'# G-01',b'G-01')
        inputs['generic']=record(inputs['generic']['path'],source_bytes['generic'])
        registry=registry.replace(old,inputs['generic']['sha256'].encode())
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        with self.assertRaisesRegex(AssertionError,'decision governing clause'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_valid_open_decisions_create_no_authorization(self):
        report=self.check()
        self.assertEqual(report['status'],'VERIFIED_OPEN_RESEARCH_ONLY')
        self.assertEqual(len(report['decision_ids']),5)
        self.assertFalse(report['semantic_or_implementation_authorization'])
        self.assertFalse(report['readiness_or_adoption_evaluated'])
        self.assertEqual(report['governing_documents_content_checked'],['generic','kernel_base','target'])
        self.assertEqual(report['governing_documents_pins_only'],[])

    def test_valid_real_heading_anchor_pattern(self):
        report=self.check()
        scope={entry['id']:entry for entry in report['declared_scope']}
        self.assertEqual(scope['ADL-RESEARCH-003']['authority'],'Bounded prospective scope')

    def test_missing_empty_and_wrong_authority_anchors_reject(self):
        full=b'docs/adr/002-selected-f05-erasure-allocation.md#adr-002-selected-f05-early-erasure-allocation'
        for replacement,failure in [
                (b'docs/adr/002-selected-f05-erasure-allocation.md','decision authority anchor'),
                (b'docs/adr/002-selected-f05-erasure-allocation.md#','decision authority anchor'),
                (b'docs/adr/002-selected-f05-erasure-allocation.md#wrong-anchor','decision authority fragment')]:
            with self.subTest(replacement=replacement.decode()):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                registry=registry.replace(full,replacement,1)
                inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
                source_bytes['decision_registry']=registry
                with self.assertRaisesRegex(AssertionError,failure):
                    self.check(registry,inputs,source_bytes,rules,profiles)

    def test_stale_governing_dependency_pin_rejects_with_rule_text_unchanged(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        changed=source_bytes['generic']+b'Editorial change.\n'
        inputs['generic']=record(inputs['generic']['path'],changed)
        source_bytes['generic']=changed
        with self.assertRaisesRegex(AssertionError,'decision governing source pins'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_moved_rule_stable_id_moves_generated_backlink_without_adr_edit(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        before=self.check(registry,inputs,source_bytes,rules,profiles)['affected_rule_backlinks']
        rules['R-002']['path']='moved/chapter.md'
        after=self.check(registry,inputs,source_bytes,rules,profiles)['affected_rule_backlinks']
        self.assertEqual(after,before)
        self.assertEqual(after['R-002'],['ADL-RESEARCH-003','ADL-RESEARCH-004'])

    def test_unknown_rule_profile_clause_and_source_reject(self):
        replacements=[
            (b'"R-001"',b'"R-999"','decision affected rule'),
            (b'"P1"',b'"P999"','decision profile'),
            (b'generic#G-01',b'generic#G-99','decision authority clause'),
            (b'generic#G-01',b'unknown#G-01','decision governing source'),
            (b'generic#G-01',b'decision_conventions#G-01','decision governing authority')]
        for old,new,failure in replacements:
            with self.subTest(failure=failure):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                registry=registry.replace(old,new,1)
                inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
                source_bytes['decision_registry']=registry
                with self.assertRaisesRegex(AssertionError,failure):
                    self.check(registry,inputs,source_bytes,rules,profiles)

    def test_purported_acceptance_cannot_grant_effect(self):
        for old,new,failure in [
                (b'decision_state = "Open"',b'decision_state = "Accepted"',b'decision state'),
                (b'effect = "NoSemanticOrImplementationAuthorization"',b'effect = "SemanticAuthorization"',b'decision effect')]:
            with self.subTest(failure=failure.decode()):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                registry=registry.replace(old,new,1)
                inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
                source_bytes['decision_registry']=registry
                with self.assertRaisesRegex(AssertionError,failure.decode()):
                    self.check(registry,inputs,source_bytes,rules,profiles)

    def test_nonempty_evidence_is_outside_supported_scope(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        registry=registry.replace(b'evidence_checks = []',b'evidence_checks = ["claimed-pass"]',1)
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        with self.assertRaisesRegex(AssertionError,'unsupported decision relationship'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_scoped_successor_supersession_requires_conceptual_review(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        registry=registry.replace(b'supersedes = []',b'supersedes = ["ADL-RESEARCH-001"]',1)
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        with self.assertRaisesRegex(AssertionError,'unsupported decision relationship'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_resolved_allocation_requires_conceptual_review(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        registry=registry.replace(b'decision_state = "Open"',b'decision_state = "Resolved"',1)
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        with self.assertRaisesRegex(AssertionError,'decision state'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_wrong_source_snapshot_rejects(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        source_bytes['decision_conventions']+=b'Unbound bytes.\n'
        with self.assertRaisesRegex(AssertionError,'decision source snapshot'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_unknown_extension_and_missing_traceability_version_reject(self):
        for old,new,failure in [
                (b'traceability_version = 1',b'traceability_version = 1\nunknown_effect = "x"',b'decision field set'),
                (b'traceability_version = 1',b'unrelated_version = 1',b'v1 decision inventory')]:
            with self.subTest(failure=failure.decode()):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                registry=registry.replace(old,new,1)
                inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
                source_bytes['decision_registry']=registry
                with self.assertRaisesRegex(AssertionError,failure.decode()):
                    self.check(registry,inputs,source_bytes,rules,profiles)

    def test_duplicate_decision_id_rejects(self):
        registry,inputs,source_bytes,rules,profiles=decision_fixture()
        registry=registry.replace(b'ADL-RESEARCH-004',b'ADL-RESEARCH-003',1)
        inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
        source_bytes['decision_registry']=registry
        with self.assertRaisesRegex(AssertionError,'unique decision ids'):
            self.check(registry,inputs,source_bytes,rules,profiles)

    def test_traced_records_must_match_declared_adr_documents(self):
        for mode,failure in [('missing','v1 decision inventory'),('undeclared','v1 decision authority inventory')]:
            with self.subTest(mode=mode):
                registry,inputs,source_bytes,rules,profiles=decision_fixture()
                if mode=='missing':
                    registry=registry.rsplit(b'\n\n[[decision]]',1)[0]+b'\n'
                else:
                    registry=registry.replace(b'docs/adr/006-declared-usage-restriction.md#',b'docs/adr/007-undeclared.md#',1)
                inputs['decision_registry']=record(inputs['decision_registry']['path'],registry)
                source_bytes['decision_registry']=registry
                with self.assertRaisesRegex(AssertionError,failure):
                    self.check(registry,inputs,source_bytes,rules,profiles)

class PortableDecisionInputs(unittest.TestCase):
    """Exercise real bundled review inputs without --repo or checkout fallback."""
    def check_archive(self, mode='valid'):
        files={p.relative_to(SUITE).as_posix():p.read_bytes() for p in SUITE.rglob('*') if p.is_file()}
        manifest=json.loads(files['suite-manifest.json'])
        checker=load_checker()
        keys=set(checker.DECISION_DOCUMENT_KEYS)|{'target','generic','algebra','kernel_base'}
        source={key:(REVIEW_INPUTS/manifest['source_inputs'][key]['path']).read_bytes() for key in keys}
        if mode in {'transition','identity'}:
            key='decision_registry' if mode=='transition' else 'decision_erasure'
            old,new=(b'T04:early-erasure-implementation',b'T99:early-erasure-implementation') if mode=='transition' else (b'Registry identity: ADL-RESEARCH-003',b'Registry identity: ADL-RESEARCH-999')
            self.assertIn(old,source[key])
            source[key]=source[key].replace(old,new,1)
            manifest['source_inputs'][key]=record(manifest['source_inputs'][key]['path'],source[key])
        elif mode=='stale-governing':
            source['generic']+=b'Unbound appendix.\n'
        elif mode=='heading':
            old_hash=manifest['source_inputs']['generic']['sha256'].encode()
            source['generic']=re.sub(rb'^#{1,6}([^\n]*\bG-01\b[^\n]*)',rb'\1',source['generic'],flags=re.M)
            self.assertNotEqual(hashlib.sha256(source['generic']).hexdigest(),old_hash.decode())
            new_record=record(manifest['source_inputs']['generic']['path'],source['generic'])
            manifest['source_inputs']['generic']=new_record
            normative=json.loads(files['normative-manifest.json'])
            normative['retained_normative_inputs']['generic']=new_record
            files['normative-manifest.json']=encode(normative)
            source['decision_registry']=source['decision_registry'].replace(old_hash,new_record['sha256'].encode())
            manifest['source_inputs']['decision_registry']=record(manifest['source_inputs']['decision_registry']['path'],source['decision_registry'])
            rebind_normative(files,manifest)
        elif mode=='pins-only':
            for key in ('target','generic','algebra','kernel_base'):del source[key]
        bind_manifest(files,manifest)
        with tempfile.TemporaryDirectory(prefix='loom-spec-portable-') as directory:
            archive=Path(directory)/'reading.zip'
            with zipfile.ZipFile(archive,'w') as out:
                for name,data in files.items():out.writestr('specification-suite/'+name,data)
                for key,data in source.items():out.writestr('review-inputs/'+manifest['source_inputs'][key]['path'],data)
            run=subprocess.run([sys.executable,'-B',str(CHECKER),str(archive)],capture_output=True,text=True)
        return run

    def test_bundled_governing_sources_checked_without_repo(self):
        run=self.check_archive()
        self.assertEqual(run.returncode,0,run.stderr)
        report=json.loads(run.stdout)['decision_traceability']
        self.assertEqual(report['governing_documents_content_checked'],['algebra','generic','kernel_base','target'])
        self.assertEqual(report['governing_documents_pins_only'],[])
        self.assertFalse(report['governing_clause_interpretation_validated'])

    def test_unbundled_governing_sources_report_pins_only(self):
        run=self.check_archive('pins-only')
        self.assertEqual(run.returncode,0,run.stderr)
        report=json.loads(run.stdout)['decision_traceability']
        self.assertEqual(report['governing_documents_content_checked'],[])
        self.assertEqual(report['governing_documents_pins_only'],['algebra','generic','kernel_base','target'])

    def test_rehashed_portable_relationship_mutations_reject(self):
        for mode,error in [('transition','decision transition endpoint'),('identity','decision self-identity'),
                           ('stale-governing','archive governing source snapshot'),('heading','decision governing clause')]:
            with self.subTest(mode=mode):
                run=self.check_archive(mode)
                self.assertNotEqual(run.returncode,0,run.stdout)
                self.assertIn(error,run.stderr)

if __name__ == '__main__':
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument('--suite', type=Path, default=SUITE)
    parser.add_argument('--checker', type=Path, default=CHECKER)
    parser.add_argument('--review-inputs', type=Path, default=REVIEW_INPUTS)
    options, remaining = parser.parse_known_args()
    SUITE, CHECKER = options.suite.resolve(), options.checker.resolve()
    REVIEW_INPUTS = options.review_inputs.resolve()
    unittest.main(argv=[sys.argv[0], *remaining])
