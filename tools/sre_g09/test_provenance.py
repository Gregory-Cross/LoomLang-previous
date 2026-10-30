"""PROPOSED: Own finite QUAL controls. NOT RUN until singleton receipts exist."""
import argparse
import copy
from dataclasses import replace
import json
from pathlib import Path
import unittest
from unittest import mock
import provenance as p

CONFIG = None


class ProvenanceControls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.guard = Path(CONFIG['guard'])
        cls.population = Path(CONFIG['population']).read_bytes()
        cls.protocol = Path(CONFIG['protocol']).read_bytes()
        cls.source = Path(CONFIG['source_inventory']).read_bytes()
        cls.context = p.registered_context(cls.guard, cls.population, cls.protocol,
            cls.source, CONFIG['expected_source_sha256'], p.REGISTRY)
        cls.rows = sorted((r for r in p.document(cls.population)['rows']
                           if r['split'] == 'train'), key=lambda r: r['base_id'])
        cls.blobs = {k: ('QUAL invented ' + k).encode('ascii') for k in p.ROLES}

    def refused(self, code, function, *args, **kwargs):
        with self.assertRaises(p.Refusal) as caught:
            function(*args, **kwargs)
        self.assertEqual(caught.exception.code, code)

    def run_at(self, stage):
        r = p.QualRun('QUAL-G09-finite', self.context)
        if stage == 'READY':
            return r
        r.begin_training(self.context)
        if stage == 'TRAINING':
            return r
        if stage == 'UNAVAILABLE':
            r.finish_training(self.context, None, refit_success=False,
                              failure_ledger=b'QUAL failed selected refit; ledger retained')
            return r
        r.finish_training(self.context, self.blobs, refit_success=True)
        if stage == 'CALIBRATION_READY':
            return r
        r.begin_calibration(self.context, self.blobs)
        if stage == 'CALIBRATING':
            return r
        r.finish_calibration(self.context, self.blobs, b'QUAL calibrator')
        if stage == 'FROZEN':
            return r
        r.validate_mechanics(self.context, self.blobs, b'QUAL calibrator')
        if stage == 'VALIDATED':
            return r
        self.refused('G11_AND_REAL_CUSTODY_NOT_SUPPLIED', r.request_final)
        return r

    def test_registered_metadata_and_fold_authentication(self):
        self.assertEqual(len(self.rows), 240)
        self.assertEqual([sum(r['fold'] == i for r in self.rows) for i in range(4)], [60]*4)
        p.authenticate_folds(self.context, self.rows, self.population)
        # SOURCE: Seed0 of committed SplitPlan::balanced: seeded FNV1a order,
        # round-robin base counts; public identity metadata only, no fit.
        def fnv(base):
            h = 0xcbf29ce484222325
            for byte in base.encode('ascii'):
                h = ((h ^ byte) * 0x100000001b3) & ((1 << 64)-1)
            return h
        balanced = {row['base_id']: i % 4 for i, row in enumerate(
            sorted(self.rows, key=lambda row: (fnv(row['base_id']), row['base_id'])))}
        self.assertTrue(any(balanced[r['base_id']] != r['fold'] for r in self.rows))
        self.assertEqual([sum(f == i for f in balanced.values()) for i in range(4)], [60]*4)
        for mutation in ('missing', 'duplicate', 'balanced', 'seed', 'sibling', 'unknown'):
            rows = copy.deepcopy(self.rows)
            if mutation == 'missing':
                rows.pop()
            elif mutation == 'duplicate':
                rows[-1] = rows[0]
            elif mutation == 'balanced':
                for i, row in enumerate(rows):
                    row['fold'] = balanced[row['base_id']]
            elif mutation == 'seed':
                rows[0]['generator_seed_u64_decimal'] = '1'
            elif mutation == 'sibling':
                rows[0]['base_id'] += '-sibling'
            else:
                rows[0]['unknown'] = True
            self.refused('REGISTERED_FOLD_TABLE', p.authenticate_folds,
                         self.context, rows, self.population)
        for stage in ('cv0', 'cv1', 'cv2', 'cv3', 'refit'):
            binding = p.transform_binding(self.context, stage)
            p.authenticate_binding(self.context, stage, binding)
            for field in binding:
                changed = dict(binding)
                changed[field] += 'x'
                self.refused('TRANSFORM_BINDING', p.authenticate_binding,
                             self.context, stage, changed)
            self.refused('TRANSFORM_BINDING', p.authenticate_binding,
                         self.context, stage, {**binding, 'extra': 'x'})
        self.refused('FOLD_STAGE', p.transform_binding, self.context, 'balanced')
        for fold in range(5):
            bad = list(self.context.folds)
            bad[fold] = 'e'*64
            self.refused('FOLD_BINDING', p.authenticate_folds,
                         replace(self.context, folds=tuple(bad)), self.rows, self.population)

    def test_registered_input_and_code_drift_refuse(self):
        def auth(**changes):
            args = dict(guard_file=self.guard, population_bytes=self.population,
                protocol_bytes=self.protocol, source_inventory_bytes=self.source,
                expected_source_sha256=CONFIG['expected_source_sha256'], registry_sha256=p.REGISTRY)
            args.update(changes)
            return p.registered_context(**args)
        for code, changes in [
            ('POPULATION_BINDING', {'population_bytes': self.population+b' '}),
            ('PROTOCOL_BINDING', {'protocol_bytes': self.protocol+b' '}),
            ('SOURCE_BINDING', {'source_inventory_bytes': self.source+b' '}),
            ('ANCHOR', {'registry_sha256': 'e'*64}),
            ('ANCHOR', {'expected_source_sha256': True})]:
            self.refused(code, auth, **changes)
        with mock.patch.object(Path, 'read_bytes', return_value=b'print("must never run")'):
            self.refused('GUARD_BINDING', auth)
        self.refused('DUPLICATE_JSON_KEY', p.document, b'{"a":1,"a":2}')
        self.refused('NONFINITE_JSON', p.document, b'{"a":NaN}')

    def test_calibration_core_bytes_and_context_cannot_change(self):
        for stage in ('CALIBRATION_READY', 'CALIBRATING', 'FROZEN'):
            for role in p.ROLES:
                r = self.run_at(stage)
                changed = dict(self.blobs)
                changed[role] += b'-changed'
                function = r.begin_calibration if stage == 'CALIBRATION_READY' else (
                    r.finish_calibration if stage == 'CALIBRATING' else r.validate_mechanics)
                args = (self.context, changed) + (() if stage == 'CALIBRATION_READY' else (b'QUAL calibrator',))
                self.refused('FROZEN_ARTIFACT_DRIFT', function, *args)
                self.assertEqual(r.stage, 'STOP')
                self.assertEqual(r.receipt()['core'], p.artifact_hashes(self.blobs))
        for field in ('registry', 'source'):
            r = self.run_at('FROZEN')
            changed = replace(self.context, **{field: 'e'*64})
            self.refused('CONTEXT_DRIFT', r.validate_mechanics, changed,
                         self.blobs, b'QUAL calibrator')
        for fold in range(5):
            r = self.run_at('CALIBRATION_READY')
            folds = list(self.context.folds)
            folds[fold] = 'e'*64
            self.refused('CONTEXT_DRIFT', r.begin_calibration,
                         replace(self.context, folds=tuple(folds)), self.blobs)
        r = self.run_at('FROZEN')
        self.refused('CALIBRATOR_DRIFT', r.validate_mechanics, self.context,
                     self.blobs, b'changed calibrator')
        self.refused('REGISTERED_CONTEXT', replace, self.context, protocol='e'*64)
        self.refused('REGISTERED_CONTEXT', replace, self.context, population='e'*64)

    def test_phase_matrix_and_sticky_stop(self):
        actions = {
            'begin_training': ('READY', lambda r: r.begin_training(self.context)),
            'finish_training': ('TRAINING', lambda r: r.finish_training(self.context, self.blobs, refit_success=True)),
            'begin_calibration': ('CALIBRATION_READY', lambda r: r.begin_calibration(self.context, self.blobs)),
            'finish_calibration': ('CALIBRATING', lambda r: r.finish_calibration(self.context, self.blobs, b'QUAL calibrator')),
            'validate': ('FROZEN', lambda r: r.validate_mechanics(self.context, self.blobs, b'QUAL calibrator')),
        }
        for stage in p.STAGES:
            for _, (allowed, action) in actions.items():
                r = self.run_at(stage)
                if stage == allowed:
                    action(r)
                    self.assertNotEqual(r.stage, 'STOP')
                else:
                    code = 'G11_AND_REAL_CUSTODY_NOT_SUPPLIED' if stage == 'STOP' else 'WRONG_STAGE'
                    self.refused(code, action, r)
                    first = r.receipt()
                    self.refused(code, r.begin_training, self.context)
                    self.assertEqual(first, r.receipt())
        for stage in p.STAGES:
            r = self.run_at(stage)
            self.refused('G11_AND_REAL_CUSTODY_NOT_SUPPLIED', r.request_final)
        self.refused('QUAL_ONLY', p.QualRun, 'SRE-EVAL-0035-v1', self.context)

    def test_failed_refit_has_no_runnerup_or_reentry(self):
        r = self.run_at('UNAVAILABLE')
        receipt = r.receipt()
        self.assertIsNone(receipt['core'])
        self.assertIsNone(receipt['calibrator'])
        self.assertEqual(receipt['events'][-1]['action'], 'REFIT_UNAVAILABLE')
        self.assertFalse(receipt['events'][-1]['body']['runner_up'])
        self.assertIsNotNone(receipt['unavailable_ledger'])
        self.refused('WRONG_STAGE', r.begin_calibration, self.context, self.blobs)
        self.assertEqual(r.receipt()['unavailable_ledger'], receipt['unavailable_ledger'])
        r = self.run_at('TRAINING')
        self.refused('FAILED_REFIT_HAS_MODEL', r.finish_training, self.context,
                     self.blobs, refit_success=False, failure_ledger=b'QUAL failure')
        r = self.run_at('TRAINING')
        self.refused('EXACT_BYTES', r.finish_training, self.context, None, refit_success=False)

    def test_complete_receipt_chain_and_defensive_copy(self):
        r = self.run_at('VALIDATED')
        record = r.receipt()
        self.assertEqual(record['core'], p.artifact_hashes(self.blobs))
        self.assertEqual(len(record['events']), 5)
        previous = '0'*64
        for i, event in enumerate(record['events']):
            self.assertEqual(event['ordinal'], i)
            self.assertEqual(event['previous'], previous)
            event_digest = event.pop('sha256')
            self.assertEqual(p.digest(p.canonical(event)), event_digest)
            previous = event_digest
        record['core']['model'] = 'forged'
        self.assertEqual(r.receipt()['core'], p.artifact_hashes(self.blobs))
        for blobs in ({}, {**self.blobs, 'unexpected': b'x'},
                      {**self.blobs, 'model': bytearray(b'x')}):
            r = self.run_at('TRAINING')
            code = 'EXACT_BYTES' if 'model' in blobs and type(blobs['model']) is bytearray else 'ARTIFACT_ROLES'
            self.refused(code, r.finish_training, self.context, blobs, refit_success=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--config', required=True)
    parser.add_argument('selection')
    args = parser.parse_args()
    CONFIG = json.loads(Path(args.config).read_bytes())
    suite = unittest.defaultTestLoader.loadTestsFromName(args.selection,
                                                        module=__import__(__name__))
    if suite.countTestCases() != 1:
        raise SystemExit('SOURCE: exact singleton discovery failed')
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    raise SystemExit(0 if result.wasSuccessful() and result.testsRun == 1
                     and not result.skipped else 1)
