"""PROPOSED: G09-03 QUAL provenance adapter. No study/custody authority.

The caller supplies an independently authenticated source-inventory digest.
Hashes prove equality to that anchor, not identity of a human or access denial.
This adapter records controller artifacts; it does not reimplement CV selection,
fit a model, calibrate coefficients, open final data, or authenticate execution.
"""
from dataclasses import dataclass
from pathlib import Path
import hashlib
import importlib.util
import json
import re
import sys

PROTOCOL = 'e7502f0a3ac3b736677fe2105cacb41b3e6e24d25a8c8655a34ac4be7214f9dc'
POPULATION = 'f102ad198ecb1362ea64e7f4f9f2faf872b135637e2354cb7f3abea108c48dda'
GUARD = 'a1faf5b5747239df9d155b020f01a8959c80978b79aed63713f9db6f03a61539'
REGISTRY = '02f4c30042afd84f349de72e6283575c36bf114cac2cc6500bf93aa6f765c509'
ROLES = ('model', 'scaler', 'drop', 'products', 'config', 'cv_ledger')
STAGES = ('READY', 'TRAINING', 'CALIBRATION_READY', 'CALIBRATING',
          'FROZEN', 'VALIDATED', 'UNAVAILABLE', 'STOP')


class Refusal(ValueError):
    def __init__(self, code):
        self.code = code
        super().__init__(code)


def require(ok, code):
    if not ok:
        raise Refusal(code)


def digest(raw):
    require(type(raw) is bytes, 'EXACT_BYTES')
    return hashlib.sha256(raw).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'),
                      ensure_ascii=True, allow_nan=False).encode('ascii')


def _pairs(items):
    result = {}
    for k, v in items:
        require(k not in result, 'DUPLICATE_JSON_KEY')
        result[k] = v
    return result


def document(raw):
    require(type(raw) is bytes, 'EXACT_BYTES')
    try:
        return json.loads(raw, object_pairs_hook=_pairs,
                          parse_constant=lambda _: (_ for _ in ()).throw(
                              Refusal('NONFINITE_JSON')))
    except (UnicodeError, ValueError) as exc:
        if isinstance(exc, Refusal):
            raise
        raise Refusal('JSON') from exc


def _hash(value):
    return type(value) is str and re.fullmatch('[0-9a-f]{64}', value) is not None


@dataclass(frozen=True)
class Context:
    protocol: str
    population: str
    registry: str
    source: str
    folds: tuple

    def __post_init__(self):
        require(all(_hash(x) for x in (self.protocol, self.population,
                                      self.registry, self.source)), 'CONTEXT')
        require(type(self.folds) is tuple and len(self.folds) == 5
                and all(_hash(x) for x in self.folds), 'CONTEXT_FOLDS')
        require(self.protocol == PROTOCOL and self.population == POPULATION,
                'REGISTERED_CONTEXT')

    def identity(self):
        return digest(canonical({'version': 'g09-03-qual-v1',
                                 'protocol': self.protocol,
                                 'population': self.population,
                                 'registry': self.registry,
                                 'source': self.source,
                                 'folds': self.folds}))


def registered_context(guard_file, population_bytes, protocol_bytes,
                       source_inventory_bytes, expected_source_sha256,
                       registry_sha256):
    """SOURCE: Registered public metadata only. No cost/label/feature generation.

    expected_source_sha256 is a run-card/custodian trust anchor, not a candidate
    field. The source inventory is a frozen path-to-file-hash map; physical file
    preservation remains the build/replay caller's obligation.
    """
    require(_hash(expected_source_sha256) and registry_sha256 == REGISTRY, 'ANCHOR')
    require(digest(population_bytes) == POPULATION, 'POPULATION_BINDING')
    require(digest(protocol_bytes) == PROTOCOL, 'PROTOCOL_BINDING')
    require(digest(source_inventory_bytes) == expected_source_sha256,
            'SOURCE_BINDING')
    source = document(source_inventory_bytes)
    require(type(source) is dict and bool(source)
            and all(type(k) is str and _hash(v) for k, v in source.items()),
            'SOURCE_INVENTORY')
    # SOURCE: Execute the reviewed dependency's library admission, never its
    # author test scripts. Hash the exact bytes used to compile, avoiding a
    # hash-then-import reread of the code itself. Adjacent documents are checked
    # by the dependency's locked-document routine.
    path = Path(guard_file)
    code = path.read_bytes()
    require(digest(code) == GUARD, 'GUARD_BINDING')
    spec = importlib.util.spec_from_loader('_g09_03_lineage', loader=None)
    module = importlib.util.module_from_spec(spec)
    module.__file__ = str(path)
    previous_module = sys.modules.get(spec.name)
    sys.modules[spec.name] = module
    try:
        exec(compile(code, str(path), 'exec'), module.__dict__)
        population = document(population_bytes)
        module.validate_population(population)
    except module.GuardError as exc:
        raise Refusal('LINEAGE_' + exc.code) from exc
    finally:
        if previous_module is None:
            sys.modules.pop(spec.name, None)
        else:
            sys.modules[spec.name] = previous_module
    rows = sorted((r for r in population['rows'] if r['split'] == 'train'),
                  key=lambda r: r['base_id'])
    # SOURCE: Full registered row records retain seeds/keys/family as identity
    # metadata only. These bytes never enter a numeric predictor.
    folds = tuple(digest(canonical([r for r in rows if r['fold'] != f]))
                  for f in range(4)) + (digest(canonical(rows)),)
    return Context(PROTOCOL, POPULATION, registry_sha256,
                   expected_source_sha256, folds)


def authenticate_folds(context, proposed_training_rows, population_bytes):
    require(digest(population_bytes) == context.population, 'POPULATION_BINDING')
    population = document(population_bytes)
    rows = sorted((r for r in population['rows'] if r['split'] == 'train'),
                  key=lambda r: r['base_id'])
    require(type(proposed_training_rows) is list
            and canonical(proposed_training_rows) == canonical(rows),
            'REGISTERED_FOLD_TABLE')
    expected = tuple(digest(canonical([r for r in rows if r['fold'] != f]))
                     for f in range(4)) + (digest(canonical(rows)),)
    require(expected == context.folds, 'FOLD_BINDING')


def transform_binding(context, stage):
    """PROPOSED: Exact six-field input to G08 TransformBinding, not a fit receipt."""
    require(type(context) is Context, 'CONTEXT')
    require(type(stage) is str and stage in ('cv0', 'cv1', 'cv2', 'cv3', 'refit'), 'FOLD_STAGE')
    ordinal = 4 if stage == 'refit' else int(stage[-1])
    return {'protocol': 'SRE-EVAL-0037-R1',
            'protocol_sha256': context.protocol,
            'registry_sha256': context.registry,
            'manifest_sha256': context.folds[ordinal],
            'source_sha256': context.source, 'fold': stage}


def authenticate_binding(context, stage, candidate):
    require(type(candidate) is dict
            and candidate == transform_binding(context, stage), 'TRANSFORM_BINDING')


def artifact_hashes(blobs):
    require(type(blobs) is dict and set(blobs) == set(ROLES), 'ARTIFACT_ROLES')
    return {k: digest(blobs[k]) for k in ROLES}


class QualRun:
    """PROPOSED: Terminal, single-use receipt recorder around external controllers.

    Only QUAL run IDs are admitted. No status from this class authorizes a real
    worker, proves a callback ran, or substitutes for G09-09/custody/G10/G11.
    """
    def __init__(self, run_id, expected):
        require(type(run_id) is str and re.fullmatch('QUAL-G09-[A-Za-z0-9_-]+',
                                                   run_id), 'QUAL_ONLY')
        require(type(expected) is Context, 'CONTEXT')
        self._expected = expected
        self._run_id = run_id
        self._stage = 'READY'
        self._core = None
        self._calibrator = None
        self._events = []
        self._failure = None
        self._unavailable_ledger = None

    @property
    def stage(self):
        return self._stage

    def receipt(self):
        # SOURCE: Reparse canonical bytes so callers cannot mutate internal state.
        return document(canonical({'claim': 'SOURCE recorded QUAL receipts only',
                                   'run_id': self._run_id, 'stage': self._stage,
                                   'context': self._expected.identity(),
                                   'core': self._core,
                                   'calibrator': self._calibrator,
                                   'failure': self._failure,
                                   'unavailable_ledger': self._unavailable_ledger,
                                   'events': self._events}))

    def _stop(self, code):
        if self._stage != 'STOP':
            self._stage = 'STOP'
            self._failure = code
            self._record('STOP', {'cause': code})
        raise Refusal(self._failure)

    def _record(self, action, body):
        previous = self._events[-1]['sha256'] if self._events else '0' * 64
        event = {'action': action, 'body': body, 'previous': previous,
                 'ordinal': len(self._events)}
        self._events.append({**event, 'sha256': digest(canonical(event))})

    def _admit(self, stage, context):
        if self._stage == 'STOP':
            self._stop(self._failure)
        if self._stage != stage:
            self._stop('WRONG_STAGE')
        if type(context) is not Context or context != self._expected:
            self._stop('CONTEXT_DRIFT')

    def begin_training(self, context):
        self._admit('READY', context)
        self._stage = 'TRAINING'
        self._record('BEGIN_TRAINING', {'context': context.identity()})

    def finish_training(self, context, blobs, *, refit_success, failure_ledger=None):
        self._admit('TRAINING', context)
        if type(refit_success) is not bool:
            self._stop('REFIT_STATUS')
        if not refit_success:
            if blobs is not None:
                self._stop('FAILED_REFIT_HAS_MODEL')
            try:
                self._unavailable_ledger = digest(failure_ledger)
            except Refusal as exc:
                self._stop(exc.code)
            self._stage = 'UNAVAILABLE'
            self._record('REFIT_UNAVAILABLE', {'runner_up': False,
                         'ledger': self._unavailable_ledger})
            return
        if failure_ledger is not None:
            self._stop('SUCCESS_HAS_FAILURE_LEDGER')
        try:
            self._core = artifact_hashes(blobs)
        except Refusal as exc:
            self._stop(exc.code)
        self._stage = 'CALIBRATION_READY'
        self._record('FROZEN_TRAINING', dict(self._core))

    def begin_calibration(self, context, blobs):
        self._admit('CALIBRATION_READY', context)
        self._same_core(blobs)
        self._stage = 'CALIBRATING'
        self._record('BEGIN_CALIBRATION', dict(self._core))

    def _same_core(self, blobs):
        try:
            current = artifact_hashes(blobs)
        except Refusal as exc:
            self._stop(exc.code)
        if current != self._core:
            self._stop('FROZEN_ARTIFACT_DRIFT')

    def finish_calibration(self, context, blobs, calibrator):
        self._admit('CALIBRATING', context)
        self._same_core(blobs)
        try:
            self._calibrator = digest(calibrator)
        except Refusal as exc:
            self._stop(exc.code)
        self._stage = 'FROZEN'
        self._record('FROZEN_CALIBRATION', {'calibrator': self._calibrator})

    def validate_mechanics(self, context, blobs, calibrator):
        self._admit('FROZEN', context)
        self._same_core(blobs)
        try:
            same = digest(calibrator) == self._calibrator
        except Refusal as exc:
            self._stop(exc.code)
        if not same:
            self._stop('CALIBRATOR_DRIFT')
        self._stage = 'VALIDATED'
        self._record('VALIDATE_MECHANICS', {'tuning': False})

    def request_final(self):
        self._stop('G11_AND_REAL_CUSTODY_NOT_SUPPLIED')
