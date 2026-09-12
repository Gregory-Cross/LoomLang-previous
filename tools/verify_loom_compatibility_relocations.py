"""Verify an explicitly pinned, identity-preserving requirement relocation view.

This checks correspondence only. It never substitutes for the legacy manifest
gate, authorizes semantic replacement, changes a file, or grants approval.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tomllib


class RelocationError(ValueError):
    def __init__(self, code: str, detail: str):
        self.code = code
        super().__init__(detail)


def require(condition, code, detail):
    if not condition:
        raise RelocationError(code, detail)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def strict_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'DUPLICATE_JSON_KEY', key)
        result[key] = value
    return result


def fields(obj, keys, label):
    require(type(obj) is dict and set(obj) == set(keys), 'SCHEMA', label)


def digest(value):
    require(type(value) is str and re.fullmatch(r'[0-9a-f]{64}', value), 'SCHEMA', 'SHA-256')
    return value


def safe_path(value):
    require(type(value) is str and bool(value), 'UNSAFE_PATH', repr(value))
    p = PurePosixPath(value)
    require(not p.is_absolute() and '/'.join(p.parts) == value
            and all(part not in {'.', '..'} and not part.endswith((' ', '.')) for part in p.parts)
            and not any(ord(ch) < 32 or ch in '\\:#<>"|?*' for ch in value)
            and not any(re.fullmatch(r'(con|prn|aux|nul|com[1-9]|lpt[1-9])',
                                     part.split('.')[0], re.IGNORECASE) for part in p.parts)
            and p.parts[0] == 'docs' and p.suffix in {'.md', '.toml'},
            'UNSAFE_PATH', value)
    return value


def reference(value):
    require(type(value) is str and value.count('#') == 1, 'SCHEMA', 'path#anchor')
    path, anchor = value.split('#')
    safe_path(path)
    require(path.endswith('.md') and bool(re.fullmatch(r'[a-z0-9][a-z0-9-]*', anchor)),
            'SCHEMA', value)
    return path, anchor


def rust_whitespace(ch):
    # Rust char::is_whitespace uses Unicode White_Space; Python additionally
    # treats U+001C..U+001F as whitespace. Those controls are not separators here.
    return ch.isspace() and ch not in '\x1c\x1d\x1e\x1f'


def heading_slug(heading):
    # Match xtask's existing ASCII heading rule, not a new Markdown dialect.
    output = []
    separator = False
    for ch in heading:
        if ch.isascii() and ch.isalnum():
            if separator and output:
                output.append('-')
            separator = False
            output.append(ch.lower())
        elif rust_whitespace(ch) or ch == '-':
            separator = True
    return ''.join(output)


def has_anchor(raw, anchor):
    try:
        text = raw.decode('utf-8')
    except UnicodeDecodeError as exc:
        raise RelocationError('ENCODING', str(exc)) from exc
    # Rust str::lines splits only LF/CRLF, not Unicode separators or lone CR.
    # Leading whitespace and CRLF suffixes do not change heading_slug's output.
    return f'id="{anchor}"' in text or any(
        line.startswith('#') and heading_slug(line[1:]) == anchor
        for line in text.split('\n'))


def verify(raw_mapping, expected_mapping_sha256, manifest_raw, read_current, read_baseline):
    """Readers return bytes or None for absence; all other I/O failures propagate."""
    digest(expected_mapping_sha256)
    require(sha(raw_mapping) == expected_mapping_sha256, 'MAPPING_MISMATCH', 'unselected mapping bytes')
    try:
        mapping = json.loads(raw_mapping, object_pairs_hook=strict_object)
    except (json.JSONDecodeError, UnicodeDecodeError) as exc:
        raise RelocationError('SCHEMA', str(exc)) from exc
    fields(mapping, ['schema', 'kind', 'baseline_commit', 'manifest', 'documents', 'references'], 'mapping')
    require(mapping['schema'] == 'loom.compatibility-relocations.v1'
            and mapping['kind'] == 'pure-relocation', 'SCHEMA', 'only pure relocation is supported')
    commit = mapping['baseline_commit']
    require(type(commit) is str and re.fullmatch(r'[0-9a-f]{40}', commit), 'SCHEMA', 'baseline commit')
    fields(mapping['manifest'], ['path', 'sha256'], 'manifest binding')
    require(mapping['manifest']['path'] == 'docs/requirements.toml', 'SCHEMA', 'manifest location')
    manifest_hash = digest(mapping['manifest']['sha256'])
    require(sha(manifest_raw) == manifest_hash, 'MANIFEST_MISMATCH', 'current manifest')
    baseline_manifest = read_baseline(commit, 'docs/requirements.toml')
    require(baseline_manifest is not None and sha(baseline_manifest) == manifest_hash,
            'BASELINE_MISMATCH', 'original manifest')
    try:
        requirements = tomllib.loads(manifest_raw.decode('utf-8'))['requirement']
    except (tomllib.TOMLDecodeError, UnicodeDecodeError, KeyError) as exc:
        raise RelocationError('SCHEMA', 'manifest: '+str(exc)) from exc
    require(type(requirements) is list and requirements, 'SCHEMA', 'requirements')
    by_id = {}
    for item in requirements:
        require(type(item) is dict and type(item.get('id')) is str and item['id'], 'SCHEMA', 'requirement ID')
        require(item['id'] not in by_id, 'DUPLICATE_REQUIREMENT', item['id'])
        reference(item.get('spec'))
        by_id[item['id']] = item['spec']

    require(type(mapping['documents']) is list and mapping['documents'], 'SCHEMA', 'documents')
    documents, destinations, contents = {}, set(), {}
    for doc in mapping['documents']:
        fields(doc, ['from', 'to', 'sha256', 'bytes'], 'document')
        old, new = safe_path(doc['from']), safe_path(doc['to'])
        require(old.endswith('.md') and new.endswith('.md') and old.casefold() != new.casefold(),
                'SCHEMA', 'distinct Markdown locations')
        require(old.casefold() not in {p.casefold() for p in documents}
                and new.casefold() not in destinations, 'DUPLICATE_DOCUMENT', old)
        require(type(doc['bytes']) is int and doc['bytes'] >= 0, 'SCHEMA', 'document byte size')
        expected = digest(doc['sha256'])
        predecessor = read_baseline(commit, old)
        require(predecessor is not None and len(predecessor) == doc['bytes'] and sha(predecessor) == expected,
                'BASELINE_MISMATCH', old)
        current = read_current(new)
        require(current is not None, 'MISSING_DESTINATION', new)
        require(len(current) == doc['bytes'] and sha(current) == expected,
                'DOCUMENT_MISMATCH', new)
        existing = read_current(old)
        require(existing is None or existing == predecessor, 'ORIGINAL_PATH_DRIFT', old)
        documents[old] = doc
        destinations.add(new.casefold())
        contents[old] = current

    require(not destinations.intersection(p.casefold() for p in documents),
            'OVERLAPPING_DOCUMENTS', 'relocation chains are not supported')

    require(type(mapping['references']) is list, 'SCHEMA', 'references')
    expected_refs = {rid: spec for rid, spec in by_id.items() if reference(spec)[0] in documents}
    seen, used_documents = set(), set()
    for row in mapping['references']:
        fields(row, ['requirement_id', 'from', 'to'], 'reference')
        rid = row['requirement_id']
        require(type(rid) is str and rid not in seen, 'DUPLICATE_REFERENCE', repr(rid))
        require(rid in expected_refs and expected_refs[rid] == row['from'], 'REFERENCE_MISMATCH', rid)
        old, anchor = reference(row['from'])
        new, new_anchor = reference(row['to'])
        require(new == documents[old]['to'] and new_anchor == anchor, 'REFERENCE_MISMATCH', rid)
        require(has_anchor(contents[old], anchor), 'MISSING_ANCHOR', row['to'])
        seen.add(rid)
        used_documents.add(old)
    require(seen == set(expected_refs), 'REFERENCE_COVERAGE', 'missing original requirement reference')
    require(used_documents == set(documents), 'REFERENCE_COVERAGE', 'unused document mapping')

    # Enumerate exact missing reference identities, not a tolerated error count.
    current_cache = {}
    missing = []
    for rid, spec in by_id.items():
        old, _ = reference(spec)
        if old not in current_cache:
            current_cache[old] = read_current(old)
        if current_cache[old] is None:
            require(old in documents, 'UNMAPPED_MISSING_REFERENCE', rid+': '+spec)
            missing.append(dict(requirement_id=rid, spec=spec, category='missing_spec'))
    return dict(status='RELOCATION_CORRESPONDENCE_VERIFIED', mapping_sha256=expected_mapping_sha256,
                manifest_sha256=manifest_hash, baseline_commit=commit, documents=len(documents),
                references=len(seen), distinct_original_references=len(set(expected_refs.values())),
                legacy_missing_references=sorted(missing, key=lambda r:(r['requirement_id'],r['spec'])),
                authority='CORRESPONDENCE_ONLY', legacy_gate_replaced=False, independent_acceptance=False)


def current_reader(root):
    root = root.resolve(strict=True)
    def read(relative):
        safe_path(relative)
        path = root/relative
        try:
            resolved = path.resolve(strict=True)
        except FileNotFoundError:
            return None
        require(resolved.is_relative_to(root), 'UNSAFE_PATH', relative)
        # Case aliases on a case-insensitive host must not silently change the
        # exact path selected by the mapping. Inspect lexical path components.
        parent = root
        for part in PurePosixPath(relative).parts:
            require(part in {p.name for p in parent.iterdir()}, 'PATH_CASE_MISMATCH', relative)
            parent = parent/part
        return resolved.read_bytes()
    return read


def git_reader(root):
    def read(commit, relative):
        safe_path(relative)
        result = subprocess.run(['git', '-c', f'safe.directory={root.as_posix()}',
                                 'show', f'{commit}:{relative}'], cwd=root, capture_output=True)
        require(result.returncode == 0, 'BASELINE_UNAVAILABLE', relative)
        return result.stdout
    return read


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--mapping', type=Path, required=True)
    parser.add_argument('--expected-mapping-sha256', required=True)
    args = parser.parse_args(argv)
    try:
        root = args.repo.resolve(strict=True)
        read = current_reader(root)
        manifest = read('docs/requirements.toml')
        require(manifest is not None, 'MANIFEST_MISMATCH', 'missing current manifest')
        result = verify(args.mapping.read_bytes(), args.expected_mapping_sha256, manifest, read, git_reader(root))
    except (RelocationError, OSError) as exc:
        print(json.dumps(dict(status='RELOCATION_REJECTED', code=getattr(exc,'code','IO_ERROR'), detail=str(exc)), sort_keys=True))
        return 1
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == '__main__':
    sys.exit(main())
