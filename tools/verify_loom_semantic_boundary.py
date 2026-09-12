"""Repeatable Q2 normal-build negative/canonical-positive regression pair.

The exact recovered clients are retained under tools/tests/semantic_boundary.
Run explicitly with --repo and a fresh external --artifact-dir. This checks the
known external boundary, not complete W1-SIG or compiler conformance.
--source-binding additionally records two allowlisted textual binding observations
in a separate receipt. Neither receipt grants conformance or later-phase authority.
"""
import argparse
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import time

from verify_loom_r1_compatibility import ReconciliationError, require, sha, snapshot, same_source

POSITIVE = b'canonical_derive_to_cm\tCM_ACCEPTED:protocol_mapping=true;canonical_definition=true;canonical_protocol=true'
SOURCE_BINDING_SCHEMA = 'loom.source-binding-observations.v1'
SOURCE_BINDING_PROBE = 'tools/tests/semantic_boundary/source_binding_probe.rs'
SOURCE_BINDING_CASES = (
    ('EX-SOURCE-BINDING.1', 'double-plus-one', 'tests/fixtures/lir/double_plus_one.loom'),
    ('EX-SOURCE-BINDING.2', 'distinct', 'tools/tests/semantic_boundary/source_binding_distinct.loom'),
)


def strict_binding_object(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'BINDING_JSON', 'duplicate key: '+key)
        result[key] = value
    return result


def reject_binding_constant(value):
    raise ValueError('non-JSON number: '+value)


def check_source_binding(returncode, stdout, stderr, mode):
    expected = {mode: case for case, mode, _ in SOURCE_BINDING_CASES}
    require(mode in expected, 'BINDING_CASE', 'unknown binding mode')
    require(returncode == 0 and stderr == b'', 'BINDING_EXECUTION', 'binding client must run successfully with empty stderr')
    try:
        record = json.loads(stdout, object_pairs_hook=strict_binding_object,
                            parse_constant=reject_binding_constant)
    except (ValueError, UnicodeError) as exc:
        raise ReconciliationError('BINDING_JSON', str(exc)) from exc
    keys = {'schema', 'case_id', 'mode', 'boundary', 'roots', 'structures', 'occurrences', 'edges'}
    require(type(record) is dict and set(record) == keys, 'BINDING_SCHEMA', 'exact observation fields required')
    require(record['schema'] == SOURCE_BINDING_SCHEMA and record['case_id'] == expected[mode]
            and record['mode'] == mode and record['boundary'] == 'BoundGraph',
            'BINDING_CASE', 'wrong observation identity or boundary')
    counts = (1, 2, 1) if mode == 'double-plus-one' else (2, 0, 2)
    require(all(type(record[key]) is int and record[key] == value
                for key, value in zip(('roots', 'structures', 'occurrences'), counts)),
            'BINDING_COUNTS', 'exact non-vacuous fixture structure required')
    edges = record['edges']
    require(type(edges) is list and len(edges) == counts[2], 'BINDING_EDGES', 'missing or extra variable edges')
    for ordinal, edge in enumerate(edges):
        require(type(edge) is dict and set(edge) == {'root', 'parameter', 'occurrence', 'target'},
                'BINDING_EDGES', 'exact edge fields required')
        require(type(edge['root']) is int and edge['root'] == ordinal,
                'BINDING_EDGES', 'missing, duplicate or wrong root ordinal')
        require(all(type(edge[key]) is str and re.fullmatch(r'bound[0-9]+', edge[key])
                    for key in ('parameter', 'occurrence', 'target')),
                'BINDING_EDGES', 'local BoundId observations required')
        require(edge['target'] == edge['parameter'] and edge['occurrence'] != edge['parameter'],
                'BINDING_TARGET', 'variable must target its own distinct parameter node')
    if mode == 'distinct':
        require(edges[0]['parameter'] != edges[1]['parameter']
                and len({edge[key] for edge in edges for key in ('parameter', 'occurrence')}) == 4,
                'BINDING_ALIAS', 'separate declarations must have distinct binders and occurrences')
    return record


def source_binding_inputs(root, source):
    paths = [SOURCE_BINDING_PROBE, *(path for _, _, path in SOURCE_BINDING_CASES)]
    result = {}
    for relative in paths:
        path = (root/relative).resolve(strict=True)
        require(path.is_relative_to(root), 'BINDING_INPUT', 'allowlisted fixture/probe escaped source')
        digest = sha(path.read_bytes())
        require(source.get('files', {}).get(relative) == digest,
                'BINDING_INPUT', 'fixture/probe is not bound by the selected source: '+relative)
        result[relative] = dict(path=str(path), sha256=digest)
    return result


def check_binding_completion(receipt):
    expected = {(feature, case): (mode, path) for feature in ('default', 'all-features')
                for case, mode, path in SOURCE_BINDING_CASES}
    cases = receipt['cases']
    require(type(cases) is list and len(cases) == len(expected),
            'BINDING_COMPLETION', 'all four case/configuration observations required')
    seen = set()
    for case in cases:
        key = (case['features'], case['observation']['case_id'])
        require(key in expected and key not in seen, 'BINDING_COMPLETION', 'wrong or duplicate case/configuration')
        seen.add(key)
        mode, path = expected[key]
        require(case['fixture'] == receipt['inputs'][path], 'BINDING_INPUT', 'stale fixture binding')
        check_source_binding(0, json.dumps(case['observation']).encode(), b'', mode)
        label = case['features']+'-binding-'+mode+'-run'
        runs = [run for run in receipt['records'] if run['label'] == label]
        require(len(runs) == 1 and case['run_label'] == label and runs[0]['exit_code'] == 0
                and runs[0]['source_sha256'] == receipt['source']['source_sha256']
                and runs[0]['argv'] == [case['executable']['path'], case['fixture']['path'], mode]
                and runs[0]['stdout_sha256'] == case['stdout_sha256']
                and runs[0]['stderr_sha256'] == sha(b''),
                'BINDING_COMPLETION', 'missing or mismatched execution record')


def check_negative(returncode, stdout, stderr):
    require(returncode == 1 and stdout == b'', 'NEGATIVE_EXIT', 'negative client must fail at compilation')
    diagnostics = [json.loads(line) for line in stderr.decode('utf-8').splitlines()]
    errors = [d for d in diagnostics if d.get('level') == 'error']
    coded = [d for d in errors if d.get('code') is not None]
    require(len(coded) == 1 and coded[0]['code']['code'] == 'E0425'
            and re.fullmatch(r'cannot find function `validate_existing` in module `(?:[A-Za-z_][A-Za-z_0-9]*::)*semantic_signature`', coded[0]['message']),
            'NEGATIVE_DISCRIMINATOR', 'requires E0425 specifically for validate_existing')
    uncoded = [d for d in errors if d.get('code') is None]
    require(len(uncoded) <= 1 and all(d['message'].startswith('aborting due to 1 previous error') for d in uncoded),
            'UNRELATED_COMPILER_ERROR', 'unexpected uncoded compiler error')
    return dict(result='CONFIGURED_OUT_API_ABSENT', error_code='E0425', symbol='validate_existing')


def check_positive(returncode, stdout, stderr):
    require(returncode == 0 and stdout.rstrip(b'\r\n') == POSITIVE and stderr == b'',
            'POSITIVE_EXECUTION', 'canonical client must execute its exact consumer checks')


def cargo_link_search_args(messages):
    # Direct rustc clients need the native search paths that Cargo supplied to
    # the library build as well as its dependency directory. Preserve Cargo's
    # order and path spelling; never guess a registry version or mutate LIB.
    paths=[]
    for message in messages:
        if message.get('reason')=='build-script-executed':
            linked=message.get('linked_paths',[])
            require(type(linked) is list and all(type(p) is str and bool(p) for p in linked),
                    'LINK_SEARCH_METADATA','malformed Cargo linked_paths')
            for path in linked:
                if path not in paths:paths.append(path)
    return [arg for path in paths for arg in ['-L',path]]


def execute(root, out, cargo, rustup, source_binding=False, target_cache_dir=None):
    root=root.resolve(strict=True);out=out.resolve()
    require(not out.exists() and not out.is_relative_to(root), 'OUTPUT_SCOPE', 'fresh external output required')
    if target_cache_dir is not None:
        target_cache_dir = target_cache_dir.resolve()
        require(not target_cache_dir.is_relative_to(root)
                and not root.is_relative_to(target_cache_dir)
                and not target_cache_dir.is_relative_to(out) and not out.is_relative_to(target_cache_dir),
                'CACHE_SCOPE', 'cache must be external to source and separate from fresh evidence output')
    out.mkdir(parents=True)
    start=snapshot(root)
    result=dict(schema='loom.q2-external-regression.v1', source=start, records=[], pairs=[], completed=False,
                harness_sha256=sha(Path(__file__).read_bytes()), independent_acceptance=False)
    binding = None
    guarded = []
    if source_binding:
        binding = dict(schema=SOURCE_BINDING_SCHEMA, adapter='source-binding-v1', source=start,
                       harness_sha256=result['harness_sha256'], inputs={}, records=result['records'], cases=[],
                       completed=False, conformance_claim='NONE', independent_acceptance=False)
    def save():
        (out/'receipt.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8')
        if binding is not None:
            (out/'source-binding-receipt.json').write_text(json.dumps(binding,indent=2)+'\n',encoding='utf-8')
    def check_guards():
        for path, digest in guarded:
            require(sha(path.read_bytes()) == digest, 'BINDING_INPUT', 'consumed input changed: '+str(path))
    env=dict(os.environ,CARGO_NET_OFFLINE='true',CARGO_BUILD_JOBS='2',PYTHONDONTWRITEBYTECODE='1',
             GIT_CONFIG_COUNT='1',GIT_CONFIG_KEY_0='safe.directory',GIT_CONFIG_VALUE_0=root.as_posix())
    env.pop('UPDATE_GOLDENS',None)
    def run(label,argv,extra=None):
        same_source(snapshot(root),start)
        check_guards()
        t=time.monotonic();p=subprocess.run(argv,cwd=root,env={**env,**(extra or {})},capture_output=True)
        (out/(label+'.stdout')).write_bytes(p.stdout);(out/(label+'.stderr')).write_bytes(p.stderr)
        result['records'].append(dict(label=label,argv=argv,exit_code=p.returncode,seconds=time.monotonic()-t,
            stdout_sha256=sha(p.stdout),stderr_sha256=sha(p.stderr),source_sha256=start['source_sha256']))
        save();same_source(snapshot(root),start);check_guards()
        return p
    try:
        if binding is not None:
            save()
            require(start.get('files', {}).get('tools/verify_loom_semantic_boundary.py') == result['harness_sha256'],
                    'BINDING_INPUT', 'executing harness differs from selected source')
            binding['inputs'] = source_binding_inputs(root, start)
            guarded.extend((Path(item['path']), item['sha256']) for item in binding['inputs'].values())
        toolchain='stable-x86_64-pc-windows-msvc'
        which=run('rustc-path',[str(rustup),'which','--toolchain',toolchain,'rustc'])
        require(which.returncode==0,'RUSTC_UNAVAILABLE','cannot resolve selected toolchain')
        rustc=Path(which.stdout.decode().strip()).resolve(strict=True)
        result['rustc']=dict(path=str(rustc),sha256=sha(rustc.read_bytes()))
        if binding is not None:
            binding['rustc'] = result['rustc']
            binding['toolchain'] = toolchain
            guarded.append((rustc, result['rustc']['sha256']))
        if target_cache_dir is not None:
            result['target_cache_dir'] = str(target_cache_dir)
            if binding is not None:
                binding['target_cache_dir'] = str(target_cache_dir)
        for label,features in [('default',[]),('all-features',['--all-features'])]:
            target_base = target_cache_dir or out
            target=(target_base/(label+'-target')).resolve()
            require(not target.is_relative_to(root) and target.parent == target_base
                    and target.name == label+'-target',
                    'CACHE_SCOPE', 'resolved feature target must remain in its separate external directory')
            built=run(label+'-build',[str(cargo),'+'+toolchain,'build','--offline','--locked','--lib',*features,
                      '--message-format=json','-j','2'],{'CARGO_TARGET_DIR':str(target)})
            require(built.returncode==0,'BUILD_FAILED',label)
            messages=[json.loads(line) for line in built.stdout.decode().splitlines() if line.startswith('{')]
            artifacts=[m for m in messages if m.get('reason')=='compiler-artifact'
                and m.get('target',{}).get('name')=='Loom' and 'lib' in m['target']['kind']]
            libs=[Path(f) for m in artifacts for f in m['filenames'] if f.endswith('.rlib')]
            require(len(libs)==1,'LIBRARY_IDENTITY','expected one Cargo-reported normal Loom library')
            library=libs[0].resolve(strict=True)
            require(library.is_relative_to(target),'LIBRARY_IDENTITY','library outside selected target')
            library_hash=sha(library.read_bytes())
            if binding is not None:
                guarded.append((library, library_hash))
            sources=root/'tools/tests/semantic_boundary'
            negative=sources/'fixture_boundary_probe.rs';positive=sources/'canonical_derive_probe.rs'
            link_search=cargo_link_search_args(messages)
            common=[str(rustc),'--edition=2021','--extern','Loom='+str(library),'-L','dependency='+str(target/'debug/deps'),*link_search]
            neg=run(label+'-negative',common+[str(negative),'--emit=metadata','--error-format=json','-o',str(out/(label+'-negative.rmeta'))])
            classification=check_negative(neg.returncode,neg.stdout,neg.stderr)
            require(not (out/(label+'-negative.rmeta')).exists(),'NEGATIVE_ARTIFACT','unexpected successful metadata')
            require(sha(library.read_bytes())==library_hash,'LIBRARY_IDENTITY','library changed after negative')
            exe=out/(label+'-canonical.exe')
            pos=run(label+'-positive-build',common+[str(positive),'-o',str(exe)])
            require(pos.returncode==0,'POSITIVE_BUILD','canonical client failed compilation')
            exe_hash=sha(exe.read_bytes())
            observed=run(label+'-positive-run',[str(exe)])
            check_positive(observed.returncode,observed.stdout,observed.stderr)
            require(sha(exe.read_bytes())==exe_hash and sha(library.read_bytes())==library_hash,
                    'LIBRARY_IDENTITY','paired executable/library changed')
            result['pairs'].append(dict(features=label,library=dict(path=str(library),sha256=library_hash),
                cargo_link_search_args=link_search,
                negative=classification,negative_source_sha256=sha(negative.read_bytes()),
                positive_source_sha256=sha(positive.read_bytes()),positive_executable_sha256=exe_hash,
                positive='CANONICAL_DERIVE_TO_CM_EXECUTED'))
            save()
            if binding is not None:
                probe = Path(binding['inputs'][SOURCE_BINDING_PROBE]['path'])
                binding_exe = out/(label+'-source-binding.exe')
                compiled = run(label+'-binding-build', common+[str(probe), '-o', str(binding_exe)])
                require(compiled.returncode == 0, 'BINDING_BUILD', 'binding probe failed compilation')
                binding_exe_hash = sha(binding_exe.read_bytes())
                guarded.append((binding_exe, binding_exe_hash))
                for _, mode, relative in SOURCE_BINDING_CASES:
                    fixture = binding['inputs'][relative]
                    run_label = label+'-binding-'+mode+'-run'
                    observed = run(run_label, [str(binding_exe), fixture['path'], mode])
                    observation = check_source_binding(observed.returncode, observed.stdout, observed.stderr, mode)
                    binding['cases'].append(dict(features=label, fixture=fixture, observation=observation,
                        library=dict(path=str(library), sha256=library_hash), cargo_link_search_args=link_search,
                        executable=dict(path=str(binding_exe), sha256=binding_exe_hash), run_label=run_label,
                        stdout_sha256=sha(observed.stdout), result='OBSERVED_EXPECTATION_MATCH'))
                    save()
        same_source(snapshot(root),start)
        check_guards()
        if binding is not None:
            check_binding_completion(binding)
            binding['completed'] = True
        result['completed']=True
        save()
        return result
    except (ReconciliationError,OSError,ValueError,KeyError,TypeError) as exc:
        if binding is not None:
            binding.update(completed=False,error=str(exc),code=getattr(exc,'code','EXECUTION_ERROR'))
        result.update(completed=False,error=str(exc),code=getattr(exc,'code','EXECUTION_ERROR'));save();raise


def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,required=True)
    parser.add_argument('--artifact-dir',type=Path,required=True)
    parser.add_argument('--cargo',type=Path,required=True)
    parser.add_argument('--rustup',type=Path,required=True)
    parser.add_argument('--source-binding',action='store_true',help='also execute the two allowlisted BoundGraph observation cases')
    parser.add_argument('--target-cache-dir',type=Path,help='external cache root; always rebuild current source with Cargo')
    args=parser.parse_args(argv)
    try:
        result=execute(args.repo,args.artifact_dir,args.cargo,args.rustup,
                       source_binding=args.source_binding,target_cache_dir=args.target_cache_dir)
    except (ReconciliationError,OSError,ValueError,KeyError,TypeError) as exc:
        print(json.dumps(dict(result='Q2_EXTERNAL_REGRESSION_REJECTED',detail=str(exc))))
        return 1
    print(json.dumps(dict(result='Q2_EXTERNAL_PAIRS_VERIFIED',pairs=len(result['pairs']),source_sha256=result['source']['source_sha256'])))
    return 0


if __name__=='__main__':
    sys.exit(main())
