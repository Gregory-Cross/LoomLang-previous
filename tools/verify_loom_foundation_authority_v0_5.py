#!/usr/bin/env python3
"""Read-only, stdlib-only documentary Foundation-1-R1 authority verifier.

This does not type-check Loom, run a model checker, grant gate completion,
authenticate a human signature, install routing or authorize implementation.
The exact adopted subject is a trust anchor, not an allowlist supplied by an
untrusted route. Package callers supply a root containing the same relative
postimages; Git, Cargo, network and external host paths are unnecessary.
"""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import sys

SCHEMA = 'loom.authority-routing.v0.5-foundation.1'
VERSION = '0.5.0-foundation.1'
ROUTE = 'docs/audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json'
VERIFIER = 'tools/verify_loom_foundation_authority_v0_5.py'
PAYLOAD = 'b40bcac60d2207711a314f4f5c0403575bc50940a12ef2d0c2d1dbd727e006b2'
ZIP_SHA = 'f06f1fb88ba97d27fc8e6851950f9b239577adad5333551e8a1501f69d29d0a3'
ADOPTION_SHA = '901013ae30072f55c9774a9ffc618da3b04bbbc97a0cb109efc2e708d0b02c2b'
ADOPTION_ID = 'cc466629467ae19775b796c2a66733a4d23fc855a76fb0e82d1399636906f445'
NO_TRANSFER = 'FORBIDDEN_WITHOUT_EXPLICIT_VERSION_SCOPED_MIGRATION'
MAX_FILE_BYTES = 16 * 1024 * 1024
# Exact record pins are rendered from the accepted W0-A/A0/allowlist inputs.
RECORD_PINS = [
    {
        "bytes": 10666,
        "path": "docs/compiler/semantic-charter-v1.md",
        "role": "input:D01",
        "sha256": "287043543c25a17d6017620224fde83babb9b67c3193c76a0e0438511fe1a4c8"
    },
    {
        "bytes": 51182,
        "path": "docs/compiler/semantic-specification-v1.md",
        "role": "input:D02",
        "sha256": "ac34a4896b7993fc5077fc116b421fbd600d5c0cadcf91198807d9f6363f4ef0"
    },
    {
        "bytes": 35242,
        "path": "docs/compiler/mastergraph-schema-v1.md",
        "role": "input:D03",
        "sha256": "60a8672e1556653b85a6437eeba5cff9d8e19cf0f303e5bbde8e5f5bdb9a5ad9"
    },
    {
        "bytes": 10720,
        "path": "docs/compiler/mastergraph-storage-v1.md",
        "role": "input:D04",
        "sha256": "16e7d8197e21e2b19188f88e7a28cab2e4dd7dcde7e453837317f7845f3e4c66"
    },
    {
        "bytes": 98940,
        "path": "docs/compiler/LOOM_SORTS_AND_PARTIAL_THEORIES_v0.1.1-review.1.md",
        "role": "input:D05",
        "sha256": "6a458e42fea9dcd0662e5448b0b0d9704c2dc4969439176237022fa3ce90250d"
    },
    {
        "bytes": 248647,
        "path": "docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md",
        "role": "input:D06",
        "sha256": "bcff14deaec6fe81cd6391e0d2369a2576c1b65b988787bdcf1e909be4fbc66b"
    },
    {
        "bytes": 42552,
        "path": "docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md",
        "role": "input:D07",
        "sha256": "73e5fc0bd9bc28a9381a9f8a0ad1130e55c78274205d9e4a5454fe537fa68704"
    },
    {
        "bytes": 13109,
        "path": "docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv",
        "role": "input:D08",
        "sha256": "c831834409e2958f12fcfad97b63f04e6d0b249bc2aa6e5249849f0bc3a83284"
    },
    {
        "bytes": 7631,
        "path": "docs/audits/LOOM_OWNER_ADOPTION_DECISION_v0.4.0-draft.5.md",
        "role": "input:D09",
        "sha256": "94b1e55763df79b11ffc4ddfce87d5001dcd7a954bc40fa6d77f73f57b564d38"
    },
    {
        "bytes": 47786,
        "path": "docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.4-review.2.tsv",
        "role": "input:D10",
        "sha256": "86e6b0d3ea139aea321c94356cb0824dfb42d6e323801543b8826442a8884475"
    },
    {
        "bytes": 57870,
        "path": "docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.5.0-review.2.tsv",
        "role": "input:D11",
        "sha256": "0c42b1d0a0c8fcda1c388b9f2f0951cf6204afb4d517270f7c85f0c24bdd4aed"
    },
    {
        "bytes": 67061,
        "path": "docs/audits/LOOM_SORTS_REQUIREMENT_DELTA_v0.5.0-review.2.tsv",
        "role": "input:D12",
        "sha256": "2b86efa6fab603d86754dd4f5843eadb06b16eff4cb2a1123eee06420bca4848"
    },
    {
        "bytes": 234968,
        "path": "docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md",
        "role": "input:D18",
        "sha256": "8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b"
    },
    {
        "bytes": 31811,
        "path": "docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.3.md",
        "role": "input:D19",
        "sha256": "1946a380fffb065179146578d7f5d0857647539cf4e720346d72bb041f9af3c1"
    },
    {
        "bytes": 5822,
        "path": "docs/compiler/semantic-charter-v1.3-local-algebra-proposal.1.md",
        "role": "foundation:semantic-charter-v1.3-local-algebra-proposal.1.md",
        "sha256": "8ee8d3ed4ae7c39295759da8bb2039f2525c5ef26064eb574cbcb52e1aa47034"
    },
    {
        "bytes": 15239,
        "path": "docs/compiler/semantic-kernel-v1.3-local-algebra-proposal.1.md",
        "role": "foundation:semantic-kernel-v1.3-local-algebra-proposal.1.md",
        "sha256": "d92409ca61c4e61460298bf9104778a3d18cc15e44748d8f5bea908f3dfe6bea"
    },
    {
        "bytes": 11243,
        "path": "docs/compiler/mastergraph-schema-v1.3-local-algebra-proposal.1.md",
        "role": "foundation:mastergraph-schema-v1.3-local-algebra-proposal.1.md",
        "sha256": "1ca063cb2b33146953418265f04d5cf57d1a6db67bdf8b75e3e81bded1b755ca"
    },
    {
        "bytes": 6818,
        "path": "docs/compiler/mastergraph-storage-v1.3-local-algebra-proposal.1.md",
        "role": "foundation:mastergraph-storage-v1.3-local-algebra-proposal.1.md",
        "sha256": "ba2368ebff1c16f5d0ce8b75cb10bf0bc04f56f3cff77241de8be9ff7c6da38d"
    },
    {
        "bytes": 17953,
        "path": "docs/compiler/LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md",
        "role": "foundation:LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md",
        "sha256": "33e809537aca9376ad02854e79ec313152f465f52548d47c620c3eb468b28928"
    },
    {
        "bytes": 6768,
        "path": "docs/compiler/GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md",
        "role": "foundation:GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md",
        "sha256": "9bdc9772199cba908ad5299aaa4e8ea07f04633e8e8b5b89ae3ed20e10ded92b"
    },
    {
        "bytes": 4785,
        "path": "docs/compiler/DERIVED_CONTRACT_AMENDMENTS.md",
        "role": "foundation:DERIVED_CONTRACT_AMENDMENTS.md",
        "sha256": "3d923345552ed9cda4439ca54074a568cb4e1150a489a79b90f078517aa3e321"
    },
    {
        "bytes": 6153,
        "path": "docs/compiler/UMBRELLA_INTERPRETATION_ADDENDUM_v0.5.0-review.2-foundation.1.md",
        "role": "foundation:UMBRELLA_INTERPRETATION_ADDENDUM_v0.5.0-review.2-foundation.1.md",
        "sha256": "ef4b4dc7b10c95406df606e040c93be9f18890f653ab37b0fb55181945534cd0"
    },
    {
        "bytes": 4835,
        "path": "docs/compiler/LOCAL_STATIC_ALGEBRA_PROFILE_v1-proposal.1.json",
        "role": "foundation:LOCAL_STATIC_ALGEBRA_PROFILE_v1-proposal.1.json",
        "sha256": "4bcdb2a0e7e9e7dbdbe2fa5ff4faf5911058ab159f2c79583dc4e1f1450d1355"
    },
    {
        "bytes": 9465,
        "path": "docs/compiler/GENERIC_ERASURE_OWNER_INVENTORY.json",
        "role": "foundation:GENERIC_ERASURE_OWNER_INVENTORY.json",
        "sha256": "4981bfd94ed594e081b8f967afbc0ae2ba4190d3c215c64388f689757d4f2e4a"
    },
    {
        "bytes": 46064,
        "path": "docs/compiler/MIGRATION_DISPOSITIONS.json",
        "role": "foundation:MIGRATION_DISPOSITIONS.json",
        "sha256": "9d2c45df86c0fc6626ae303aa16226fc3c6533b4ac55152d3145b06c6b8da567"
    },
    {
        "bytes": 6306,
        "path": "docs/compiler/REFERENCE_EVIDENCE_MAP.md",
        "role": "foundation:REFERENCE_EVIDENCE_MAP.md",
        "sha256": "3a3fea1065f85623e06f9e2d44119aed31e3125cc7b20336ef228bc24727f87d"
    },
    {
        "bytes": 12253,
        "path": "docs/compiler/REFERENCE_CLAIM_DISPOSITIONS.json",
        "role": "foundation:REFERENCE_CLAIM_DISPOSITIONS.json",
        "sha256": "85cc24b467873034bde50afce120861cd199828f7b1b4a335e8014391976edc1"
    },
    {
        "bytes": 4849,
        "path": "docs/compiler/ADAPTER_CLAUSE_COVERAGE.json",
        "role": "foundation:ADAPTER_CLAUSE_COVERAGE.json",
        "sha256": "e1e4e5e01d118ef5dafd91fafd7894566c172f2878e55946fd5505fef13cf8fa"
    },
    {
        "bytes": 3920,
        "path": "docs/compiler/OPEN_DECISIONS_AND_NEXT_BOUNDARY.md",
        "role": "foundation:OPEN_DECISIONS_AND_NEXT_BOUNDARY.md",
        "sha256": "f8b04565c13be91956648c125c8f6ddf7373485d7e0aa349886d4558781eccea"
    },
    {
        "bytes": 5722,
        "path": "docs/compiler/COORDINATED_AUTHORITY_INVENTORY.json",
        "role": "foundation:COORDINATED_AUTHORITY_INVENTORY.json",
        "sha256": "1a8ce23d35f386e381e59b7c2cd81d0fbffa25c88e41a16f5e22ee385dbe8c77"
    },
    {
        "bytes": 1924,
        "path": "docs/compiler/OWNER_SELECTION_RECORD.json",
        "role": "foundation:OWNER_SELECTION_RECORD.json",
        "sha256": "1104c326df16bfecb183f38fca2344d7272ec4aeb6572ab7e93d133a6a4f719f"
    },
    {
        "bytes": 9372,
        "path": "tools/verify_loom_authority_package.py",
        "role": "preserved:legacy-verifier",
        "sha256": "013ecacb31de5f144589029dca268a96c661df20c76c6e1d7b86f1be8727edcd"
    },
    {
        "bytes": 88641,
        "path": "docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv",
        "role": "preserved:legacy-matrix",
        "sha256": "446b3d8d97652e53d7d78896de231e7fdb239b0418e60006d3b0da9a774e4090"
    },
    {
        "bytes": 14835,
        "path": "tools/generate_loom_conformance_matrix.py",
        "role": "preserved:legacy-generator",
        "sha256": "7d943c908504df5b100bd617c1ecfa99e2abb40c7bd65cb5a5a744f25ba6d4bd"
    },
    {
        "bytes": 128551,
        "path": "docs/requirements.toml",
        "role": "preserved:compatibility-requirements",
        "sha256": "3d0407ae62cf6a71a3eb2f9f3b9d2d0e6460b1ff7fc63bebc4c91b13013244db"
    },
    {
        "bytes": 11293,
        "path": "docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.3.tsv",
        "role": "preserved:draft5-registry",
        "sha256": "bdfafcd38075f45f58aca7c222dfbd927a78a4e854d876db2e3956841bde8906"
    },
    {
        "bytes": 44094,
        "path": "docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.3.tsv",
        "role": "preserved:draft5-profile",
        "sha256": "4476159b4681171cfdfdcb382fc24abfc85a4ee57fabebdbbf5ad28e9062a1fb"
    },
    {
        "bytes": 57678,
        "path": "docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.4.0-draft.5.tsv",
        "role": "preserved:draft5-digests",
        "sha256": "683b201f5a2149bede82615bcc5099006b24fe1ec8de3a00d6860f0e8e884d2f"
    },
    {
        "bytes": 40414,
        "path": "docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md",
        "role": "preserved:r1-contract",
        "sha256": "a75405e0f24be026b9ff4b80ec79ee86cf5fb1a41f4888c4074c990c20e4e2a8"
    },
    {
        "bytes": 1927,
        "path": "docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1_FREEZE.md",
        "role": "preserved:r1-contract-freeze",
        "sha256": "ea9a4e5ab54395e5dda7eb386d50ae31eb365254c3d4315eaab5a29501fe58dc"
    },
    {
        "bytes": 47662,
        "path": "docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md",
        "role": "preserved:r1-predecessor",
        "sha256": "9dee984937f9c9e848afa2575b9cbf0765f0b03ab6ee87084779b154f44dbe57"
    }
]

class VerificationError(ValueError):
    def __init__(self, code, detail):
        self.code = code
        super().__init__(detail)

def require(condition, code, detail):
    if not condition:
        raise VerificationError(code, detail)

def sha(raw):
    return hashlib.sha256(raw).hexdigest()

def canonical(value):
    return (json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False, allow_nan=False) + '\n').encode('utf-8')

def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'MALFORMED_JSON', 'duplicate JSON key: ' + key)
        result[key] = value
    return result

def decode(raw):
    try:
        return json.loads(raw.decode('utf-8'), object_pairs_hook=unique,
                          parse_constant=lambda x: (_ for _ in ()).throw(ValueError('nonfinite JSON: ' + x)))
    except VerificationError:
        raise
    except (ValueError, UnicodeError, RecursionError) as exc:
        raise VerificationError('MALFORMED_JSON', str(exc)) from exc

def safe_relative(value):
    require(isinstance(value, str) and re.fullmatch(r'[A-Za-z0-9_./-]+', value) is not None,
            'UNSAFE_PATH', 'only canonical ASCII POSIX-relative paths are supported')
    parts = value.split('/')
    reserved = {'CON', 'PRN', 'AUX', 'NUL'} | {x + str(i) for x in ('COM', 'LPT') for i in range(1, 10)}
    require(all(p not in ('', '.', '..') and not p.endswith(('.', ' '))
                and p.split('.')[0].upper() not in reserved for p in parts),
            'UNSAFE_PATH', 'absolute, aliased, parent or device path')
    return parts

def read_local(root, relative):
    parts = safe_relative(relative)
    path = Path(root).resolve()
    try:
        for part in parts:
            path = path / part
            state = path.lstat()
            require(not stat.S_ISLNK(state.st_mode)
                    and not (getattr(state, 'st_file_attributes', 0) & 0x400),
                    'UNSAFE_PATH', 'symlink/reparse point is not a routed regular path')
        require(stat.S_ISREG(state.st_mode), 'UNSAFE_PATH', 'routed member is not a regular file')
        require(state.st_size <= MAX_FILE_BYTES, 'RESOURCE_LIMIT', 'routed file exceeds documentary bound')
        with path.open('rb') as stream:
            raw = stream.read(MAX_FILE_BYTES + 1)
        require(len(raw) <= MAX_FILE_BYTES, 'RESOURCE_LIMIT', 'routed file grew beyond documentary bound')
        return raw
    except FileNotFoundError as exc:
        raise VerificationError('MISSING_RECORD', relative) from exc
    except OSError as exc:
        raise VerificationError('IO_ERROR', relative + ': ' + str(exc)) from exc

def adoption_from_route(route):
    item = route.get('adoption')
    require(isinstance(item, dict) and set(item) == {'file_sha256', 'record_identity', 'exact_record_base64'},
            'SCHEMA_MISMATCH', 'adoption record fields')
    require(item['file_sha256'] == ADOPTION_SHA and item['record_identity'] == ADOPTION_ID,
            'IDENTITY_MISMATCH', 'wrong adoption binding')
    try:
        raw = base64.b64decode(item['exact_record_base64'], validate=True)
    except (ValueError, TypeError) as exc:
        raise VerificationError('MALFORMED_JSON', 'invalid embedded adoption bytes') from exc
    require(sha(raw) == ADOPTION_SHA, 'IDENTITY_MISMATCH', 'embedded adoption postimage')
    record = decode(raw)
    require(record['record_identity'] == {'domain': 'loom.documentary.a0-record.v1', 'sha256': ADOPTION_ID},
            'IDENTITY_MISMATCH', 'adoption identity domain')
    require(sha(b'loom.documentary.a0-record.v1\0' + canonical(record['body'])) == ADOPTION_ID,
            'IDENTITY_MISMATCH', 'adoption identity reconstruction')
    body = record['body']
    require(body['status'] == 'ADOPTED' and body['gate_id'] == 'A0-ADOPT'
            and body['payload_sha256'] == PAYLOAD and body['zip_sha256'] == ZIP_SHA,
            'IDENTITY_MISMATCH', 'adoption subject/status')
    return body

def expected_route(body, adoption):
    return {
        'schema': SCHEMA, 'route_version': VERSION, 'verifier': VERIFIER,
        'authority_scope': 'DOCUMENTARY_SUCCESSOR_AUTHORITY_ONLY',
        'filename_authority': 'NONE_IDENTITY_AND_ADOPTION_BINDING_ONLY',
        'adoption': adoption, 'payload_sha256': PAYLOAD, 'foundation_zip_sha256': ZIP_SHA,
        'version_tuple': body['target_adoption_subject']['version_tuple'],
        'records': RECORD_PINS,
        'predecessor_lane': body['predecessor_lane'],
        'predecessor_compatibility': {'version': '0.3.2', 'verifier': 'tools/verify_loom_authority_package.py',
                                     'status': 'RETAINED_COMPATIBILITY_NOT_SUCCESSOR_CONFORMANCE'},
        'same_spelled_gate_transfer': NO_TRANSFER,
        'old_evidence_transferred': False, 'implementation_authorized': False,
        'gate_completion_claims': [], 'conformance_claim': 'NONE',
        'selected_fixtures': body['target_adoption_subject']['selected_fixtures'],
        'selected_migration_rows': body['target_adoption_subject']['selected_matrix_rows'],
        'disabled_capabilities': body['disabled_capabilities'],
        'h3_interpretation': body['h3_interpretation'],
        'external_evidence_interpretation': 'Archive-relative references remain bound to the adopted external payload; not arbitrary worktree paths',
        'installation_permission': 'SEPARATE_OWNER_APPROVED_W0_B_TRANSACTION_REQUIRED',
    }

def validate_route(route):
    require(isinstance(route, dict), 'SCHEMA_MISMATCH', 'route must be an object')
    require(route.get('route_version') == VERSION, 'UNSUPPORTED_VERSION', 'missing/unsupported route version')
    require(route.get('schema') == SCHEMA, 'SCHEMA_MISMATCH', 'unsupported route schema')
    require(route.get('verifier') == VERIFIER, 'IDENTITY_MISMATCH', 'wrong successor verifier')
    rows = route.get('records')
    require(isinstance(rows, list), 'SCHEMA_MISMATCH', 'records must be an array')
    paths, roles = set(), set()
    for entry in rows:
        require(isinstance(entry, dict) and set(entry) == {'role', 'path', 'sha256', 'bytes'}, 'SCHEMA_MISMATCH', 'record fields')
        safe_relative(entry['path'])
        require(entry['path'].lower() not in paths and entry['role'] not in roles, 'SCHEMA_MISMATCH', 'duplicate routed path/role')
        paths.add(entry['path'].lower()); roles.add(entry['role'])
    body = adoption_from_route(route)
    # Canonical equality preserves type distinctions (false is not integer 0),
    # ordering and exact inventory. Extra/missing records cannot broaden scope.
    require(canonical(route) == canonical(expected_route(body, route['adoption'])),
            'ROUTE_MISMATCH', 'route differs from the version-pinned adopted contract')
    return body

def verify(root, route_path=ROUTE):
    require(route_path == ROUTE, 'IDENTITY_MISMATCH', 'noncanonical route location')
    raw = read_local(root, route_path); route = decode(raw); body = validate_route(route)
    for entry in route['records']:
        content = read_local(root, entry['path'])
        require(len(content) == entry['bytes'] and sha(content) == entry['sha256'],
                'CONTENT_MISMATCH', entry['path'])
    # Retained proposals are intentionally not rewritten after owner adoption.
    # Interpret this bounded field inventory, not new mathematical semantics.
    by_role = {e['role']: e for e in route['records']}
    migration = decode(read_local(root, by_role['foundation:MIGRATION_DISPOSITIONS.json']['path']))
    require([r['selected_row']['component_id'] for r in migration['rows']] == route['selected_migration_rows']
            and all(r['approval_does_not_transfer_prior_evidence'] is True for r in migration['rows']),
            'ROUTE_MISMATCH', 'migration selection/transfer')
    profile = decode(read_local(root, by_role['foundation:LOCAL_STATIC_ALGEBRA_PROFILE_v1-proposal.1.json']['path']))
    require([f['id'] for f in profile['fixtures']] == route['selected_fixtures'], 'ROUTE_MISMATCH', 'finite profile selection')
    return {'status': 'FOUNDATION_AUTHORITY_VERIFIED', 'route_version': VERSION,
            'payload_sha256': PAYLOAD, 'route_sha256': sha(raw), 'adoption_record_identity': ADOPTION_ID,
            'verified_local_records': len(route['records']), 'old_evidence_transferred': False,
            'implementation_authorized': False, 'conformance_claim': 'NONE'}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', required=True, help='directory of routed repository/package postimages; Git is not needed')
    parser.add_argument('--route', default=ROUTE)
    args = parser.parse_args()
    try:
        result = verify(args.repo, args.route)
    except (VerificationError, KeyError, TypeError, RecursionError) as exc:
        print(json.dumps({'status': 'REJECTED', 'error_code': getattr(exc, 'code', 'SCHEMA_MISMATCH'), 'detail': str(exc)}, sort_keys=True))
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0

if __name__ == '__main__':
    sys.exit(main())
