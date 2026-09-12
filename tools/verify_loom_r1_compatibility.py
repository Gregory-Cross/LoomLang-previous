"""Candidate paired verification for R1-CLOSE, never a legacy-command pass.

Build and run the unchanged legacy checker and pinned relocation checker against
one quiescent, selected source. An exact technical composition is not owner
selection, independent acceptance, a new registry gate, or a global error waiver.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
import tomllib


class ReconciliationError(ValueError):
    def __init__(self, code, detail):
        self.code = code
        super().__init__(detail)


def require(condition, code, detail):
    if not condition:
        raise ReconciliationError(code, detail)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def strict_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'DUPLICATE_KEY', key)
        result[key] = value
    return result


def load(raw):
    return json.loads(raw, object_pairs_hook=strict_object)


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':')).encode()


def path_text(path):
    text = str(path).replace('\\', '/')
    return text[4:] if text.startswith('//?/') else text


def reconcile(report, legacy_exit, stdout, stderr, manifest_raw, root,
              relocation_subject, legacy_subject):
    """Complete diagnostic multiset; no skipped unknown lines or count waiver."""
    require(relocation_subject == legacy_subject, 'SOURCE_MISMATCH', 'paired subjects differ')
    require(report.get('status') == 'RELOCATION_CORRESPONDENCE_VERIFIED'
            and report.get('authority') == 'CORRESPONDENCE_ONLY'
            and report.get('legacy_gate_replaced') is False,
            'RELOCATION_FAILED', 'correspondence not verified')
    require(legacy_exit == 1, 'LEGACY_EXIT', f'expected completed exit 1, got {legacy_exit}')
    require(stdout == b'', 'UNEXPECTED_STDOUT', 'legacy output contract changed')
    require(sha(manifest_raw) == report.get('manifest_sha256'), 'MANIFEST_MISMATCH', 'paired manifest')
    requirements = tomllib.loads(manifest_raw.decode('utf-8'))['requirement']
    by_id = {r['id']: r['spec'] for r in requirements}
    require(len(by_id) == len(requirements), 'DUPLICATE_REQUIREMENT', 'manifest')
    expected = report.get('legacy_missing_references')
    require(type(expected) is list and bool(expected), 'UNSUPPORTED_CASE', 'requires mapped missing references')
    keys = {'requirement_id', 'spec', 'category'}
    for row in expected:
        require(type(row) is dict and set(row) == keys
                and row['category'] == 'missing_spec'
                and row['requirement_id'] in by_id
                and by_id[row['requirement_id']] == row['spec'],
                'EXPECTED_IDENTITY', 'invalid expected diagnostic identity')
    actual = []
    # split only the actual line terminator; an extra blank/unknown diagnostic
    # is not discarded. Accept LF or CRLF emitted by the selected executable.
    text = stderr.decode('utf-8', errors='strict')
    lines = text.split('\n')
    if lines[-1] == '':
        lines.pop()
    for line in lines:
        line = line.removesuffix('\r')
        match = re.fullmatch(r'error: requirement `([^`]+)` references missing spec `([^`]+)`', line)
        require(match is not None, 'UNEXPECTED_DIAGNOSTIC', repr(line))
        rid, observed = match.groups()
        require(rid in by_id, 'UNKNOWN_REQUIREMENT', rid)
        expected_path = path_text(root) + '/' + by_id[rid].split('#')[0]
        require(path_text(observed) == expected_path, 'DIAGNOSTIC_ROOT', observed)
        actual.append(dict(requirement_id=rid, spec=by_id[rid], category='missing_spec'))
    identity = lambda row: (row['requirement_id'], row['spec'], row['category'])
    require(Counter(map(identity, actual)) == Counter(map(identity, expected)),
            'DIAGNOSTIC_MULTISET', 'complete legacy diagnostic multiset differs')
    return dict(legacy_result='EXPECTED_NONZERO', legacy_exit_code=legacy_exit,
                relocation_result='VERIFIED', reconciliation_result='EXACT_MATCH',
                technical_composition_result='SATISFIED_BY_COMPOSITION',
                obligation_result='PENDING_OWNER_SELECTION_AND_ACCEPTANCE',
                checkpoint='R1-CLOSE', legacy_gate_replaced=False,
                independent_acceptance=False, diagnostics=actual)


def git(root, *args):
    result = subprocess.run(['git', '-c', 'safe.directory='+root.as_posix(), *args],
                            cwd=root, capture_output=True)
    require(result.returncode == 0, 'GIT_INPUT_UNAVAILABLE', result.stderr.decode(errors='replace'))
    return result.stdout


def snapshot(root):
    paths = sorted(set(git(root, 'ls-files', '-z', '--cached', '--others', '--exclude-standard').decode().split('\0')) - {''})
    files = {}
    for relative in paths:
        p = root / relative
        require(p.resolve().is_relative_to(root), 'SOURCE_ESCAPE', relative)
        files[relative] = sha(p.read_bytes()) if p.is_file() else None
    return dict(files=files, source_sha256=sha(canonical(files)),
                head=git(root, 'rev-parse', 'HEAD').decode().strip(),
                index_sha256=sha((root/'.git/index').read_bytes()))


def same_source(actual, selected):
    require(actual == selected, 'SOURCE_MISMATCH', 'source, HEAD, inventory or index changed')


def pinned_file(path, expected, label):
    require(type(expected) is str and re.fullmatch('[0-9a-f]{64}', expected), 'SCHEMA', label+' digest')
    raw = path.read_bytes()
    require(sha(raw) == expected, 'INPUT_MISMATCH', label)
    return raw


def execute(args):
    root = args.repo.resolve(strict=True)
    subject_raw = pinned_file(args.subject, args.expected_subject_sha256, 'subject selection')
    subject = load(subject_raw)
    require(subject.get('schema') == 'loom.r1-compatibility-subject.v1'
            and subject.get('checkpoint') == 'R1-CLOSE', 'SCHEMA', 'R1-CLOSE subject only')
    require(subject.get('repository') == str(root), 'SOURCE_MISMATCH', 'repository root')
    out = args.artifact_dir.resolve()
    require(not out.is_relative_to(root), 'OUTPUT_SCOPE', 'evidence must be outside source')
    require(not out.exists(), 'OUTPUT_EXISTS', str(out))
    out.mkdir(parents=True)
    receipt = dict(schema='loom.r1-compatibility-receipt.v1', checkpoint='R1-CLOSE',
                   repository=str(root), subject_sha256=sha(subject_raw),
                   obligation_result='NOT_ESTABLISHED', records=[])
    def save():
        (out/'receipt.json').write_text(json.dumps(receipt, indent=2)+'\n', encoding='utf-8')
    def bound():
        same_source(snapshot(root), subject['source'])
        for p, h, label in pinned:
            pinned_file(p, h, label)
    try:
        parser = Path(__file__).resolve()
        checker = root/'tools/verify_loom_compatibility_relocations.py'
        mapping = root/'docs/audits/LOOM_COMPATIBILITY_RELOCATIONS_v1.json'
        python = Path(sys.executable).resolve(strict=True)
        cargo = Path(subject['cargo']['path']).resolve(strict=True)
        require(str(python) == subject['python']['path'], 'INTERPRETER_MISMATCH', str(python))
        pinned = [(parser, subject['parser_sha256'], 'parser'),
                  (checker, subject['checker_sha256'], 'checker'),
                  (mapping, subject['mapping_sha256'], 'mapping'),
                  (python, subject['python']['sha256'], 'Python'),
                  (cargo, subject['cargo']['sha256'], 'Cargo launcher')]
        bound()
        receipt.update(parser_sha256=sha(parser.read_bytes()), checker_sha256=sha(checker.read_bytes()),
                       source=subject['source'], python=subject['python'], cargo=subject['cargo'])
        target = out/'target'
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS='2',
                   CARGO_NET_OFFLINE='true', PYTHONDONTWRITEBYTECODE='1',
                   LOOM_AUTHORITY_PYTHON=str(python), GIT_CONFIG_COUNT='1',
                   GIT_CONFIG_KEY_0='safe.directory', GIT_CONFIG_VALUE_0=root.as_posix())
        env.pop('UPDATE_GOLDENS', None)
        def run(label, argv):
            bound()
            started = time.monotonic()
            result = subprocess.run(argv, cwd=root, env=env, capture_output=True)
            (out/(label+'.stdout')).write_bytes(result.stdout)
            (out/(label+'.stderr')).write_bytes(result.stderr)
            receipt['records'].append(dict(label=label, argv=argv, exit_code=result.returncode,
                seconds=time.monotonic()-started, source_sha256=subject['source']['source_sha256'],
                stdout_sha256=sha(result.stdout), stderr_sha256=sha(result.stderr)))
            save()
            bound()
            return result
        toolchain = subject['toolchain']
        require(toolchain == 'stable-x86_64-pc-windows-msvc', 'UNSUPPORTED_CASE', 'selected Windows toolchain')
        build = run('build-legacy', [str(cargo), '+'+toolchain, 'build', '--offline', '--locked',
                    '--manifest-path', 'tools/xtask/Cargo.toml', '-j', '2'])
        require(build.returncode == 0, 'BUILD_FAILED', 'legacy executable was not built')
        exe = target/'debug/loom-xtask.exe'
        exe_hash = sha(exe.read_bytes())
        receipt['executable'] = dict(path=str(exe), sha256=exe_hash, built_for_source=subject['source']['source_sha256'])
        relocation = run('relocation', [str(python), '-B', str(checker), '--repo', str(root),
            '--mapping', str(mapping), '--expected-mapping-sha256', subject['mapping_sha256']])
        require(relocation.returncode == 0 and relocation.stderr == b'', 'RELOCATION_FAILED', 'checker process failed')
        report = load(relocation.stdout)
        require(report['mapping_sha256'] == subject['mapping_sha256'], 'INPUT_MISMATCH', 'reported mapping')
        require(report['baseline_commit'] == subject['baseline_commit']
                and report['manifest_sha256'] == subject['manifest_sha256'], 'INPUT_MISMATCH', 'reported predecessor')
        pinned_file(exe, exe_hash, 'legacy executable')
        legacy = run('legacy', [str(exe), 'spec-check', 'manifest'])
        pinned_file(exe, exe_hash, 'legacy executable')
        result = reconcile(report, legacy.returncode, legacy.stdout, legacy.stderr,
            (root/'docs/requirements.toml').read_bytes(), root,
            subject['source']['source_sha256'], snapshot(root)['source_sha256'])
        bound()
        receipt.update(result, result_kind='PAIRED_VERIFICATION_CANDIDATE',
                       mapping_sha256=subject['mapping_sha256'], baseline_commit=subject['baseline_commit'],
                       manifest_sha256=subject['manifest_sha256'])
        save()
        return receipt
    except (ReconciliationError, OSError, ValueError, KeyError, TypeError) as exc:
        receipt.update(result_kind='PAIRED_VERIFICATION_REJECTED',
                       technical_composition_result='NOT_ESTABLISHED',
                       obligation_result='NOT_ESTABLISHED',
                       code=getattr(exc, 'code', 'EXECUTION_ERROR'), detail=str(exc))
        save()
        raise


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--subject', type=Path, required=True)
    parser.add_argument('--expected-subject-sha256', required=True)
    parser.add_argument('--artifact-dir', type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        result = execute(args)
    except (ReconciliationError, OSError, ValueError, KeyError, TypeError) as exc:
        print(json.dumps(dict(result_kind='PAIRED_VERIFICATION_REJECTED', code=getattr(exc, 'code', 'EXECUTION_ERROR'), detail=str(exc))))
        return 1
    print(json.dumps({k: result[k] for k in ['result_kind', 'legacy_result', 'relocation_result',
          'reconciliation_result', 'technical_composition_result', 'obligation_result']}))
    return 0


if __name__ == '__main__':
    sys.exit(main())
