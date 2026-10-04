"""Verify documentary bytes/relationships; --repo additionally checks local inputs.

Usage: python -B verify_loom_specification_suite.py PATH_TO_ZIP_OR_SUITE [--repo REPOSITORY]
This program does not execute compiler tests or claim semantic equivalence.
"""
import argparse, csv, hashlib, importlib.util, io, json, posixpath, re, tomllib, zipfile
from pathlib import Path, PurePosixPath

ADR_DECISION_KEYS=(
    'decision_erasure','decision_interface','decision_order',
    'decision_refinement','decision_usage_restriction')
DECISION_DOCUMENT_KEYS=(
    'decision_registry','decision_conventions','decision_traceability_pilot')+ADR_DECISION_KEYS
DECISION_KINDS={
    'SemanticChoice','ImplementationContractAllocation','ValidationGap','SchedulingChoice'}
UNSUPPORTED_DECISION_RELATIONSHIPS=(
    'put_into_effect_by','claims_to_realize','evidence_checks','supersedes')
TRACEABLE_DECISION_FIELDS={
    'id','title','status','authority','reason','replacement','traceability_version',
    'decision_state','decision_kind','effect','governed_by','governing_source_pins',
    'affected_rules','blocks_transitions','scope_authority','scope_profiles',
    'scope_lane','retained_scope','put_into_effect_by','claims_to_realize',
    'evidence_checks','supersedes','reconsider_when'}
MARKDOWN_LINK=r'\[[^\]\n]+\]\(([^)\n]+)\)'
LIVE_SUITE_ORIGIN='docs/spec/suite'
# Closed allowlist for the frozen implementation baseline: its original snapshot
# and exactly the two links it wrote from the former suite directory. Navigation
# only; it supplies no evidence. A visible copy in suite-manifest.json must equal
# it exactly, and only while that original snapshot is present.
FROZEN_BASELINE_LINK_ORIGIN={
    'component':'implementation-baseline.md',
    'sha256':'224a5c5918985c37386456d7718b8c2ea2384feb40e23daa66bf50b833393ffd',
    'bytes':11519,
    'baseline_identity':'eff6b51f88d590ed1e10382e020774372095bc670cc15cc2e17241cfb4f4f966',
    'former_directory':'docs/spec/drafts/specification-suite',
    'role':'FROZEN_BASELINE_NAVIGATION_ONLY',
    'links':{
        '../../../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md':'production_stop',
        '../../../audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md':'private_review'}}

def sha(b): return hashlib.sha256(b).hexdigest()
def enc(o): return (json.dumps(o,indent=2,ensure_ascii=False)+'\n').encode()
def strict_json(data, path):
    def unique_object(pairs):
        result={}
        for key,value in pairs:
            if key in result:
                raise ValueError(f'duplicate JSON key: {key!r}')
            result[key]=value
        return result
    def reject_constant(value):
        raise ValueError(f'nonstandard JSON number: {value}')
    try:
        return json.loads(data.decode('utf-8-sig'), object_pairs_hook=unique_object,
                          parse_constant=reject_constant)
    except ValueError as error:
        raise ValueError(f'{path}: {error}') from error

def heading_slug(heading):
    result=[]; separator=False
    for character in heading:
        if character.isascii() and character.isalnum():
            if separator and result: result.append('-')
            separator=False; result.append(character.lower())
        elif character.isspace() or character=='-':
            separator=True
    return ''.join(result)

def validate_decision_traceability(registry_bytes, source_inputs, source_bytes, rules, profiles,
                                   allowed_governing_sources, transition_account_bytes):
    """Validate the bounded v1 ResearchOnly records without interpreting decisions."""
    def nonempty_string(value): return isinstance(value,str) and bool(value.strip())
    def nonempty_strings(value):
        return isinstance(value,list) and bool(value) and all(nonempty_string(v) for v in value)
    def source_record(key):
        assert key in source_inputs, ('decision source key',key)
        record=source_inputs[key]
        assert nonempty_string(record.get('path')), ('decision source path',key)
        assert type(record.get('bytes')) is int and record['bytes']>=0, ('decision source bytes declaration',key)
        assert re.fullmatch(r'[0-9a-f]{64}',record.get('sha256','')), ('decision source sha256',key)
        return record
    def bound_source(key):
        record=source_record(key)
        assert key in source_bytes, ('decision source bytes',key)
        data=source_bytes[key]
        assert len(data)==record.get('bytes') and sha(data)==record.get('sha256'), ('decision source snapshot',key)
        return record,data
    def mentions(text, token):
        return re.search(r'(?<![A-Z0-9-])'+re.escape(token)+r'(?![A-Z0-9-])',text) is not None

    assert set(DECISION_DOCUMENT_KEYS)<=set(source_inputs), 'decision documentary source coverage'
    for key in DECISION_DOCUMENT_KEYS: bound_source(key)
    assert source_bytes['decision_registry']==registry_bytes, 'decision registry binding'
    # Resolve only authored entries in the comparison table, not incidental ID
    # mentions in the journey/rationale. The caller binds this component's bytes.
    comparison=re.split(r'^## Comparison view\s*$',transition_account_bytes.decode('utf-8-sig'),flags=re.M)
    assert len(comparison)==2, 'decision transition comparison section'
    comparison=re.split(r'^## ',comparison[1],maxsplit=1,flags=re.M)[0]
    transition_ids=re.findall(r'^\|\s*(T[0-9]{2,})\s*\|',comparison,re.M)
    assert transition_ids and len(transition_ids)==len(set(transition_ids)), 'decision transition entry inventory'
    transition_ids=set(transition_ids)
    registry=tomllib.loads(registry_bytes.decode('utf-8-sig'))
    decisions=registry.get('decision')
    assert isinstance(decisions,list), 'decision registry records'
    all_ids=[d.get('id') for d in decisions]
    assert all(nonempty_string(i) for i in all_ids) and len(all_ids)==len(set(all_ids)), 'unique decision ids'
    traced=[d for d in decisions if 'traceability_version' in d]
    assert len(traced)==len(ADR_DECISION_KEYS) and all(type(d['traceability_version']) is int and d['traceability_version']==1 for d in traced), 'v1 decision inventory'
    new_authority_paths={source_inputs[key]['path'] for key in ADR_DECISION_KEYS}
    traced_authority_paths=[]
    for decision in traced:
        authority=decision.get('authority','')
        assert authority.count('#')==1, ('decision authority anchor',decision.get('id'))
        authority_path,fragment=authority.split('#')
        assert nonempty_string(authority_path) and nonempty_string(fragment), ('decision authority anchor',decision.get('id'))
        traced_authority_paths.append(authority_path)
    assert set(traced_authority_paths)==new_authority_paths, 'v1 decision authority inventory'
    assert all('traceability_version' in d for d in decisions
               if nonempty_string(d.get('authority')) and d['authority'].split('#',1)[0] in new_authority_paths), 'missing decision traceability version'
    rule_ids=set(rules); profile_ids=set(profiles)
    backlinks={}
    declared_scope=[]; resolved_transitions=[]
    governing_documents=set(); governing_documents_checked=set()
    for decision in traced:
        id=decision['id']
        assert set(decision)==TRACEABLE_DECISION_FIELDS, ('decision field set',id,set(decision)^TRACEABLE_DECISION_FIELDS)
        assert decision.get('status')=='ResearchOnly', ('decision status',id)
        assert decision.get('decision_state')=='Open', ('decision state',id)
        assert decision.get('effect')=='NoSemanticOrImplementationAuthorization', ('decision effect',id)
        assert decision.get('decision_kind') in DECISION_KINDS, ('decision kind',id)
        for field in ['authority','scope_authority','scope_lane','retained_scope','reconsider_when']:
            assert nonempty_string(decision.get(field)), ('decision scope',id,field)
        for field in ['governed_by','governing_source_pins','affected_rules','blocks_transitions','scope_profiles']:
            assert nonempty_strings(decision.get(field)), ('decision nonempty list',id,field)
            assert len(decision[field])==len(set(decision[field])), ('decision duplicate list value',id,field)
        for field in UNSUPPORTED_DECISION_RELATIONSHIPS:
            assert decision.get(field)==[], ('unsupported decision relationship',id,field)
        assert set(decision['affected_rules'])<=rule_ids, ('decision affected rule',id)
        assert set(decision['scope_profiles'])<=profile_ids, ('decision profile',id)
        for reference in decision['blocks_transitions']:
            assert reference.count(':')==1, ('decision transition reference',id,reference)
            transition_id,scope_label=reference.split(':')
            assert transition_id in transition_ids, ('decision transition endpoint',id,transition_id)
            assert nonempty_string(scope_label) and scope_label==scope_label.strip(), ('decision transition scope label',id,reference)
            resolved_transitions.append({'decision_id':id,'transition_id':transition_id,'scope_label':scope_label})
        governed=[]
        for reference in decision['governed_by']:
            assert reference.count('#')==1, ('decision governing reference',id,reference)
            source_key,clause=reference.split('#')
            assert nonempty_string(source_key) and nonempty_string(clause), ('decision governing reference',id,reference)
            if source_key not in source_inputs:
                raise AssertionError(('decision governing source',id,source_key))
            assert source_key in allowed_governing_sources, ('decision governing authority',id,source_key)
            source_record(source_key)
            if source_key not in governed: governed.append(source_key)
            governing_documents.add(source_key)
        expected_pins=[f"{key}@{source_inputs[key].get('sha256','')}" for key in governed]
        assert decision['governing_source_pins']==expected_pins, ('decision governing source pins',id)
        authority_path,authority_fragment=decision['authority'].split('#')
        authority_matches=[key for key,record in source_inputs.items() if record.get('path')==authority_path]
        assert len(authority_matches)==1, ('decision authority path',id)
        _,authority_bytes=bound_source(authority_matches[0])
        authority_text=authority_bytes.decode('utf-8-sig')
        # One authoritative declaration, never an ID inferred from ordinary prose.
        declarations=re.findall(r'^Registry identity:([^\n]*)$',authority_text,re.M)
        assert len(declarations)==1, ('decision self-identity declaration count',id)
        identity=re.fullmatch(r' ([A-Z0-9-]+)\.(?:\s.*)?',declarations[0].rstrip('\r'))
        assert identity and identity[1]==id, ('decision self-identity',id)
        explicit=f'id="{authority_fragment}"' in authority_text
        heading=any(line.startswith('#') and heading_slug(line[1:].lstrip())==authority_fragment
                    for line in authority_text.splitlines())
        assert explicit or heading, ('decision authority fragment',id,authority_fragment)
        for reference in decision['governed_by']:
            source_key,clause=reference.split('#')
            assert mentions(authority_text,source_key) and mentions(authority_text,clause), ('decision authority clause',id,reference)
            # Check governing bytes wherever supplied, including portable bundles.
            # Heading existence does not validate interpretation of the clause.
            if source_key in source_bytes:
                _,governing_bytes=bound_source(source_key)
                governing_text=governing_bytes.decode('utf-8-sig')
                assert re.search(r'^#{1,6}[^\n]*\b'+re.escape(clause)+r'\b',governing_text,re.M), ('decision governing clause',id,reference)
                governing_documents_checked.add(source_key)
        for rule in decision['affected_rules']:
            backlinks.setdefault(rule,[]).append(id)
        declared_scope.append({
            'id':id,'kind':decision['decision_kind'],'profiles':decision['scope_profiles'],
            'authority':decision['scope_authority'],'lane':decision['scope_lane'],
            'retained_scope':decision['retained_scope'],'blocked_transitions':decision['blocks_transitions']})
    return {
        'status':'VERIFIED_OPEN_RESEARCH_ONLY','traceability_version':1,
        'decision_ids':[d['id'] for d in traced],
        'affected_rule_backlinks':{rule:backlinks[rule] for rule in sorted(backlinks)},
        'declared_scope':declared_scope,
        'adr_self_identities_checked':[d['id'] for d in traced],
        'transition_account_sha256':sha(transition_account_bytes),
        'resolved_transition_references':resolved_transitions,
        'transition_scope_labels_semantically_validated':False,
        'governing_documents_content_checked':sorted(governing_documents_checked),
        'governing_documents_pins_only':sorted(governing_documents-governing_documents_checked),
        'governing_clause_interpretation_validated':False,
        'semantic_or_implementation_authorization':False,
        'readiness_or_adoption_evaluated':False}

def historical_link_origin(manifest, files):
    """Return the frozen baseline link origin while its original snapshot is present, else None."""
    origin=FROZEN_BASELINE_LINK_ORIGIN
    component={r['path']:r for r in manifest['components']}.get(origin['component'],{})
    present=(component.get('sha256')==origin['sha256'] and component.get('bytes')==origin['bytes']
             and manifest['identities']['ImplementationBaselineIdentity']==origin['baseline_identity'])
    if 'historical_link_origins' not in manifest:
        assert not present, 'historical link origin missing'
        return None
    # Typed comparison: current metadata can never refresh or widen the allowlist.
    assert json.dumps(manifest['historical_link_origins'],sort_keys=True)==json.dumps([origin],sort_keys=True), 'historical link origin allowlist'
    assert present, 'historical link origin binding'
    # Defensive: implied by the pinned bytes and identity, kept against an edited constant.
    outward=[link for link in re.findall(MARKDOWN_LINK,files[origin['component']].decode('utf-8'))
             if not re.match(r'[a-z]+://',link) and link.partition('#')[0]
             and posixpath.normpath(posixpath.join(posixpath.dirname(origin['component']),link.partition('#')[0])).startswith('../')]
    assert sorted(outward)==sorted(origin['links']), 'historical link origin coverage'
    sources=manifest['identity_payloads']['implementation_baseline']['source_inputs']
    for link,key in origin['links'].items():
        assert key in sources and posixpath.normpath(posixpath.join(origin['former_directory'],link))==sources[key]['path'], 'historical link origin referent'
    return origin

def historical_link(origin, path, link):
    return origin is not None and path==origin['component'] and link in origin['links']

def frozen_link_referent(repo, origin, link):
    """Resolve one frozen baseline link lexically from its former directory, inside the repository."""
    rel=posixpath.normpath(posixpath.join(origin['former_directory'],link.partition('#')[0]))
    root=Path(repo).resolve(); p=(root/rel).resolve()
    assert rel!='..' and not rel.startswith(('../','/')) and p.is_relative_to(root) and p.is_file(), ('historical repo link',link)
    return p

def repo_link_referent(repo, origin, path, link):
    """Resolve one outward suite link: an allowlisted frozen baseline link from its former directory while the
    exception is active, every other link from the live suite directory."""
    if historical_link(origin,path,link):
        return 'historical_origin',frozen_link_referent(repo,origin,link)
    rel=posixpath.normpath(posixpath.join(posixpath.dirname(path),link.partition('#')[0]))
    p=(Path(repo)/LIVE_SUITE_ORIGIN/rel).resolve(); assert p.is_file(),('external repo link',link)
    return 'repository_external',p

def main():
    if not __debug__:
        raise SystemExit('Run without -O: documentary assertions must be enabled.')
    ap=argparse.ArgumentParser(); ap.add_argument('input'); ap.add_argument('--repo'); args=ap.parse_args()
    source=Path(args.input); archive=None
    if source.is_file():
        archive=zipfile.ZipFile(source)
        entries=[z.filename for z in archive.infolist() if not z.is_dir()]
        assert len(entries)==len(set(entries)), 'duplicate archive entries'
        for name in entries:
            assert not name.startswith('/') and '\\' not in name and ':' not in name and '..' not in PurePosixPath(name).parts, name
        files={n[len('specification-suite/'):]:archive.read(n) for n in entries if n.startswith('specification-suite/')}
    else:
        files={p.relative_to(source).as_posix():p.read_bytes() for p in source.rglob('*') if p.is_file()}
    # Parse every bundled JSON component before interpreting any authority.
    # This includes descriptive and baseline records, not just normative fields.
    objects={name:strict_json(data,name) for name,data in files.items() if name.endswith('.json')}
    def obj(n): return objects[n]
    def table(n): return list(csv.DictReader(io.StringIO(files[n].decode('utf-8-sig')),delimiter='\t'))
    m=obj('suite-manifest.json'); expected={r['path'] for r in m['components']}|{'suite-manifest.json'}
    assert set(files)==expected, ('component inventory',set(files)^expected)
    assert len(expected)==len(m['components'])+1
    for r in m['components']:
        assert len(files[r['path']])==r['bytes'] and sha(files[r['path']])==r['sha256'],r['path']
    n=obj('normative-manifest.json')
    revision_roles={
        'suite-manifest.json':('loom.specification-review-bundle.v3','assembly_revision'),
        'normative-manifest.json':('loom.normative-specification-assembly.draft.v3','assembly_revision'),
        'rule-model.json':('loom.spec-suite.rule-model.v5','component_revision'),
        'profiles.json':('loom.spec-suite.profile-register.pilot.v2','component_revision'),
        'examples.json':('loom.spec-suite.examples.v4','component_revision'),
        'conformance-vectors.json':('loom.spec-suite.candidate-conformance-vectors.v2','component_revision')}
    for name,(schema,field) in revision_roles.items():
        value=obj(name)
        assert value['schema']==schema, ('revision schema',name)
        assert isinstance(value.get(field),str) and value[field].strip(), ('missing revision field',name,field)
        forbidden_fields={'suite_revision','review_revision','revision','assembly_revision','component_revision'}-{field}
        assert not (set(value)&forbidden_fields), ('ambiguous revision field',name)
    assert sha(files['normative-manifest.json'])==m['identities']['NormativeSpecificationIdentity']
    for r in n['corpus']:
        assert sha(files[r['path']])==r['sha256'] and len(files[r['path']])==r['bytes']
    forbidden={'roadmap','gate_registry','structure_proposal','guide','historical_semantics','production_stop','private_review'}
    assert not (set(n['retained_normative_inputs'])&forbidden)
    assert not any(k.startswith('source_') for k in n['retained_normative_inputs'])
    assert not any(r['path'] in {'implementation-baseline.md','transition-map.md','review-notes.md','examples.json','requirement-map.tsv','target-inventory.tsv','baseline-source-inventory.json','authority-dispositions.tsv','conformance-vectors.json'} for r in n['corpus'])
    assert any(r['path']=='README.md' for r in n['corpus'])
    authority=n['machine_metadata_authority']
    for name in ['profiles.json','rule-model.json']:
        metadata=obj(name)
        assert all(k in metadata for k in authority[name]['normative_top_level_fields'])
        for r in metadata.get('rules',[]):
            assert all(k in r for k in authority[name].get('normative_rule_fields',[]))
    for k,v in n['retained_normative_inputs'].items(): assert v==m['source_inputs'][k]
    payloads=m['identity_payloads']
    assert set(payloads)=={'implementation_baseline','transition_account'}, 'identity payload coverage'
    components={r['path']:r for r in m['components']}
    baseline=payloads['implementation_baseline']; transition=payloads['transition_account']
    baseline_paths=[r['path'] for r in baseline['components']]
    assert len(baseline_paths)==2 and set(baseline_paths)=={'implementation-baseline.md','baseline-source-inventory.json'}, 'baseline component coverage'
    assert transition['component']['path']=='transition-map.md', 'transition component path'
    for r in baseline['components']+[transition['component']]:
        # The main inventory has already been checked against delivered bytes.
        assert r==components.get(r['path']), ('identity component mismatch',r['path'])
    for records in [baseline['source_inputs'],transition['inputs']]:
        for key,r in records.items():
            assert r==m['source_inputs'].get(key), ('identity source mismatch',key)
    for key,identity in [('implementation_baseline','ImplementationBaselineIdentity'),('transition_account','TransitionAccountIdentity')]:
        payload=payloads[key]
        assert sha(enc(payload))==m['identities'][identity]
    assert transition['normative_comparison']==m['identities']['NormativeSpecificationIdentity'], 'transition normative comparison'
    assert transition['baseline_comparison']==m['identities']['ImplementationBaselineIdentity'], 'transition baseline comparison'
    frozen=historical_link_origin(m,files)
    assert m['adoption'] is None and n['adoption'] is None and m['conformance_claim']=='NONE'
    assert re.fullmatch(r'[0-9a-f]{64}',m.get('prior_review_identity','')), 'declared predecessor identity'
    assert m['prior_review_identity']!=sha(files['suite-manifest.json']), 'self predecessor identity'

    rx=re.compile(rb'^<!-- rule:([A-Z0-9-]+) -->\n.*?^<!-- /rule:\1 -->\n?',re.M|re.S)
    blocks={}; definitions={}; anchors={}; links=internal=external=historical=0
    definition_rx=re.compile(rb'^<!-- definition:(DEF-[A-Z0-9-]+) -->\n.*?^<!-- /definition:\1 -->\n?',re.M|re.S)
    for path,b in files.items():
        if not path.endswith('.md'): continue
        text=b.decode('utf-8'); assert text.count('```')%2==0,('fence',path)
        for hit in re.finditer(r'<a id="([^"]+)"></a>',text):
            assert hit[1] not in anchors; anchors[hit[1]]=path
        for hit in rx.finditer(b):
            id=hit[1].decode(); assert id not in blocks; blocks[id]=(path,hit[0])
        for hit in definition_rx.finditer(b):
            id=hit[1].decode(); assert id not in definitions; definitions[id]=(path,hit[0])
        for link in re.findall(MARKDOWN_LINK,text):
            links+=1
            if re.match(r'[a-z]+://',link): external+=1; continue
            target,_,fragment=link.partition('#'); rel=posixpath.normpath(posixpath.join(posixpath.dirname(path),target)) if target else path
            if rel.startswith('../'):
                if historical_link(frozen,path,link): historical+=1
                else: external+=1
                if args.repo: repo_link_referent(args.repo,frozen,path,link)
                continue
            assert rel in files,('broken internal link',path,link)
            if fragment: assert f'id="{fragment}"'.encode() in files[rel],('fragment',link)
            internal+=1
    model=obj('rule-model.json'); rules={r['id']:r for r in model['rules']}
    role_contract=model['statement_role_contract']
    legacy_ids={f'{volume}-EVAL-{i:03}' for volume in ['LANG','COMP'] for i in range(1,4)}
    assert role_contract['primary_role']=='PRIMARY_RULE' and role_contract['legacy_role']=='LEGACY_NORMATIVE_RESTATEMENT', 'statement role contract'
    assert set(role_contract['legacy_rule_ids'])==legacy_ids and len(role_contract['legacy_rule_ids'])==6, 'legacy statement set'
    assert role_contract['reserved_uninstantiated_roles']==['DERIVED_COROLLARY','SEMANTIC_CHANGE'], 'reserved statement roles'
    assert role_contract['exposition_role']=='EXPOSITORY_RESTATEMENT' and role_contract['semantic_derivation_verified'] is False, 'exposition role contract'
    assert 'statement_role_contract' in authority['rule-model.json']['normative_top_level_fields'] and 'statement_role' in authority['rule-model.json']['normative_rule_fields'], 'statement role metadata authority'
    for id,r in rules.items():
        expected_role='LEGACY_NORMATIVE_RESTATEMENT' if id in legacy_ids else 'PRIMARY_RULE'
        assert r.get('statement_role')==expected_role, ('statement role',id)
        if id in legacy_ids:
            assert r['decision_provenance']=={'role':'RETAINED_CLAUSE_SUBORDINATE_RESTATEMENT','new_semantic_decision':None} and r['lineage'], ('legacy statement provenance',id)
    assert legacy_ids<=set(rules), 'missing legacy statement'
    chapter_records=role_contract['chapter_records']
    chapter_paths=[record['path'] for record in chapter_records]
    corpus_chapter_paths={record['path'] for record in n['corpus']
                          if record['path'].startswith(('language/','compiler/'))
                          and record['path'].endswith('.md')}
    assert len(chapter_paths)==len(set(chapter_paths)), 'duplicate declared chapter'
    assert set(chapter_paths)==corpus_chapter_paths, 'declared chapter coverage'
    for record in chapter_records:
        assert set(record)=={'path','outside_rule_material_role','owned_rule_ids'}, ('declared chapter shape',record.get('path'))
        path=record['path']; owned=record['owned_rule_ids']
        assert record['outside_rule_material_role']=='EXPOSITORY_RESTATEMENT', ('declared chapter role',path)
        assert path in files and any(r['path']==path for r in n['corpus']), ('unbound declared chapter',path)
        assert isinstance(owned,list) and len(owned)==len(set(owned)), ('declared chapter owners',path)
        actual={id for id,(block_path,_) in blocks.items() if block_path==path}
        modeled={id for id,rule in rules.items() if rule['path']==path}
        assert set(owned)==actual==modeled, ('declared chapter owners',path)
        # Count raw tokens as well as parsed blocks so malformed/unpaired markers
        # cannot evade the declared ownership comparison.
        assert files[path].count(b'<!-- rule:')==len(owned), ('raw opening rule marker count',path)
        assert files[path].count(b'<!-- /rule:')==len(owned), ('raw closing rule marker count',path)
    assert len(rules)==len(model['rules']) and set(rules)==set(blocks)
    assert set(anchors)==set(rules)|set(definitions), 'unregistered source anchor'
    state={}; topo=[]
    def visit(id):
        assert id in rules,id
        assert state.get(id)!=1,('normative cycle',id)
        if state.get(id)==2:return
        state[id]=1
        for dep in rules[id]['depends_on']:visit(dep)
        state[id]=2;topo.append(id)
    for id,r in rules.items():
        visit(id); p,b=blocks[id]
        assert p==r['path'] and sha(b)==r['rule_exact_bytes_sha256'] and len(b)==r['rule_exact_bytes_length'],id
        assert r['conformance_subjects'] and r['applicability'] and not r['open_semantic_dependencies'],id
        assert r['governance_design'] or r['lineage'],('unmapped substantive rule',id)
        assert set(r['see_also']+r['corresponds_to'])<=set(rules)
    assert 'evidence_checking' in rules['LANG-OP-009']['conformance_subjects']
    assert 'compiler_phase' in rules['LANG-OP-006']['conformance_subjects']
    assert 'compiler_phase' in rules['LANG-OP-010']['conformance_subjects']
    claimed_definitions=set()
    for c,v in model['definition_owners'].items():
        assert v['defined_by'] in rules,c
        if 'definition_anchor' in v:
            anchor=v['definition_anchor']
            assert anchor in definitions and anchor not in claimed_definitions, ('definition ownership',c)
            path,span=definitions[anchor]; owner_path,owner_block=blocks[v['defined_by']]
            assert f'<a id="{anchor}"></a>'.encode() in span, ('definition anchor outside span',c)
            assert path==owner_path and span in owner_block, ('definition outside owning rule',c)
            claimed_definitions.add(anchor)
    assert claimed_definitions==set(definitions), 'unowned definition span'
    assert not model['mutually_defined_groups']
    assert model['replacement_closure']['adopted_new_rules']==[]
    assert model['replacement_closure']['superseded_old_clauses']==[]
    def close(seeds):
        found=set()
        def add(id):
            if id in found:return
            found.add(id)
            for d in rules[id]['depends_on']:add(d)
        for id in seeds:add(id)
        return found
    closed=close(['LANG-OP-007']); assert {'LANG-FOUND-001','LANG-FOUND-002','LANG-OP-006','SUITE-CONV-001'}<=closed
    domain_motion_closed=close(['LANG-OP-008'])
    assert {'LANG-OP-005','LANG-OP-006'}<=domain_motion_closed, 'domain-motion dependency closure'
    # Advisory only: an explicit mention is a review lead, not inferred authority.
    # Ignore explanatory links outside governing blocks and each block's own ID.
    reference_diagnostics=[]
    for id,(_,block) in blocks.items():
        mentioned=set(re.findall(r'\b(?:SUITE|LANG|COMP)-[A-Z]+-\d{3}\b',block.decode()))-{id}
        for referenced in sorted(mentioned-close([id])):
            reference_diagnostics.append({'rule':id,'referenced_rule':referenced,'disposition':'REVIEW_CLASSIFICATION_REQUIRED'})

    maps=table('requirement-map.tsv'); targets=table('target-inventory.tsv')
    assert m['migration']['selected_atoms']==len(maps), 'selected migration atom count'
    assert len({r['atom_id'] for r in maps})==len(maps)
    assert len(targets)==len({r['requirement_id'] for r in targets})==185
    target_ids={r['requirement_id'] for r in targets}
    for r in maps:
        assert r['pilot_anchor'] in rules and r['source_key'] in m['source_inputs']
        if r['source_key']=='target':assert r['source_clause'] in target_ids
        assert all(r[k] for k in ['conditions','required_conclusion','exceptions','timing','permission_review'])
    mapped={r['pilot_anchor'] for r in maps}
    assert mapped=={id for id,r in rules.items() if not r['governance_design']}
    for t in targets:
        actual=[r for r in maps if r['source_key']=='target' and r['source_clause']==t['requirement_id']]
        assert t['atom_ids']==';'.join(r['atom_id'] for r in actual)
        assert t['evidence_transfer']=='NONE' and t['equivalence_status']=='NOT_ESTABLISHED'
    examples=obj('examples.json'); assert examples['execution_status']=='NOT_RUN'
    preservation_ids={'EX-CONSTANT-FOLD','EX-DEAD-COMPUTATION'}
    typed_preservation={e['id'] for e in examples['examples']
                        if 'reasoning_record_kind' in e}
    assert typed_preservation==preservation_ids, 'preservation reasoning record inventory'
    expected_preservation_results={
        'EX-CONSTANT-FOLD.1':'ESTABLISHED',
        'EX-CONSTANT-FOLD.2':'REFUTED',
        'EX-DEAD-COMPUTATION.1':'ESTABLISHED',
        'EX-DEAD-COMPUTATION.2':'NOT_ESTABLISHED'}
    ids=set(); cases=0
    case_ids=set()
    for e in examples['examples']:
        assert e['id'] not in ids;ids.add(e['id'])
        assert set(e['anchors'])<=set(rules) and e['control_group'] and len(e['cases'])>=2
        if e['id'] in preservation_ids:
            assert e['reasoning_record_kind']=='PRESERVATION_PROPOSITION', ('preservation reasoning record',e['id'])
            common=e['common_prerequisites']
            assert set(common)=={'status','rules','facts'} and common['status']=='ASSUMED_FOR_DOCUMENTARY_CASE', ('preservation common prerequisites',e['id'])
            assert isinstance(common['rules'],list) and common['rules'] and set(common['rules'])<=set(rules), ('preservation common rule',e['id'])
            assert isinstance(common['facts'],list) and common['facts'] and all(isinstance(f,str) and f.strip() for f in common['facts']), ('preservation common fact',e['id'])
            claim=e['preservation_claim']
            assert claim['relation']=='EQUIVALENCE', ('preservation relation',e['id'])
            assert isinstance(claim['input_binding'],str) and claim['input_binding'].strip(), ('preservation input binding',e['id'])
            assert isinstance(claim['observations_compared'],list) and claim['observations_compared'] and all(isinstance(v,str) and v.strip() for v in claim['observations_compared']), ('preservation observations',e['id'])
            assert isinstance(claim['qualification'],str) and claim['qualification'].strip(), ('preservation qualification',e['id'])
        for c in e['cases']:
            assert c['id'] not in case_ids, ('duplicate example case',c['id'])
            case_ids.add(c['id'])
            assert 'governing_rule' not in c and c['observed_outcome'] is None
            assert set(c['prerequisite_rules'])<=set(rules), ('example prerequisite rule',c['id'])
            assert c['decisive_rule'] is None or c['decisive_rule'] in rules, ('example decisive rule',c['id'])
            assert c['decisive_rule'] is not None or c['supporting_sources'], ('example missing authority',c['id'])
            for support in c['supporting_sources']:
                assert support['source_key'] in n['retained_normative_inputs'], ('example supporting source',c['id'])
                assert isinstance(support['clause'],str) and support['clause'].strip(), ('example supporting clause',c['id'])
                if support['source_key']=='target':
                    assert support['clause'] in target_ids, ('example supporting clause',c['id'])
            if e['id'] in preservation_ids:
                assert 'prerequisite_assumptions' not in c and 'preservation_claim' not in c, ('inherited preservation assumptions',c['id'])
                assert isinstance(c['case_facts'],list) and c['case_facts'] and all(isinstance(f,str) and f.strip() for f in c['case_facts']), ('preservation case fact',c['id'])
                assert isinstance(c['checked_proposition'],str) and c['checked_proposition'].strip(), ('preservation checked proposition',c['id'])
                assert c['expected_proposition_result'] in {'ESTABLISHED','REFUTED','NOT_ESTABLISHED'}, ('preservation proposition result',c['id'])
                assert c['expected_proposition_result']==expected_preservation_results[c['id']], ('preservation expected result',c['id'])
            assert c['decisive_difference'] and c['expected_disposition'] and c['expected_boundary'];cases+=1
    invocation=next(e for e in examples['examples'] if e['id']=='EX-INVOCATION-FACTS')
    for c in invocation['cases']:
        assert c['decisive_rule']=='COMP-OP-006', ('invocation decisive rule',c['id'])
        assert 'COMP-OP-005' in c['prerequisite_rules'], ('invocation realization prerequisite',c['id'])
    narrative=set()
    for p,b in files.items():
        if p.endswith('.md'):narrative.update(re.findall(r'\bEX-[A-Z0-9-]+\b',b.decode()))
    assert narrative==ids,(narrative,ids)
    profiles=obj('profiles.json'); assert len(profiles['profiles'])==8
    assert profiles['claims'][0]['profile'] is False and profiles['capabilities'][0]['profile'] is False
    assert n['semantic_edition'] is None
    assert n['informative_module_index']
    assert len({r['id'] for r in n['informative_module_index']})==len(n['informative_module_index'])
    for module in n['informative_module_index']:
        assert module['language'] in files and module['compiler'] in files
    vectors=obj('conformance-vectors.json')
    assert vectors['status']=='PROPOSED_REVIEW_ONLY' and vectors['acceptance']=='NOT_ACCEPTED'
    assert vectors['gate_effect']=='CREATES_NO_GATE' and vectors['normative_adoption'] is None
    assert vectors['execution_status']=='NOT_RUN'
    assert len(vectors['vectors'])==len({v['id'] for v in vectors['vectors']})==2
    for v in vectors['vectors']:
        assert v['prerequisites'] and v['profile_bindings'] and v['existing_requirement']
        assert set(v['governing_rules'])<=set(rules) and v['counterexample_owner'] in rules
        for c in v['cases']:assert c['observed_outcome'] is None and c['required_outcome']
        for s in v['governing_sources']:assert s['source_key'] in m['source_inputs']
    dispositions=table('authority-dispositions.tsv')
    assert len(dispositions)==len({d['path'] for d in dispositions})
    assert all(d['current_authority_role'] and d['retained_scope'] and d['role_basis'] for d in dispositions)
    assert not any(d['migration_disposition']=='FROZEN_LINEAGE' for d in dispositions)

    decision_declared='decision_registry' in m['source_inputs']
    decision_report={'status':'NOT_DECLARED_IN_SUITE_MANIFEST'}
    if decision_declared:
        assert set(DECISION_DOCUMENT_KEYS)<=set(m['source_inputs']), 'decision documentary source coverage'
        if archive:
            decision_source_bytes={}
            for key in DECISION_DOCUMENT_KEYS:
                record=m['source_inputs'][key]
                archive_path='review-inputs/'+record['path']
                assert archive_path in entries, ('archive decision review input',archive_path)
                data=archive.read(archive_path)
                assert len(data)==record['bytes'] and sha(data)==record['sha256'], ('archive decision source snapshot',key)
                decision_source_bytes[key]=data
            for key in n['retained_normative_inputs']:
                record=m['source_inputs'][key]
                archive_path='review-inputs/'+record['path']
                if archive_path in entries:
                    data=archive.read(archive_path)
                    assert len(data)==record['bytes'] and sha(data)==record['sha256'], ('archive governing source snapshot',key)
                    decision_source_bytes[key]=data
            decision_report=validate_decision_traceability(
                decision_source_bytes['decision_registry'],m['source_inputs'],decision_source_bytes,
                rules,{p['id'] for p in profiles['profiles']},set(n['retained_normative_inputs']),files['transition-map.md'])
        elif not args.repo:
            decision_report={
                'status':'NOT_CHECKED_INPUTS_UNAVAILABLE',
                'semantic_or_implementation_authorization':False,
                'readiness_or_adoption_evaluated':False}

    checked_sources=0
    if args.repo:
        repo=Path(args.repo)
        profile_rows={r['requirement_id']:r for r in csv.DictReader(io.StringIO((repo/m['source_inputs']['profile_map']['path']).read_text(encoding='utf-8-sig')),delimiter='\t')}
        for v in vectors['vectors']:
            for binding in v['profile_bindings']:assert binding==profile_rows[binding['requirement_id']]
        for d in dispositions:assert sha((repo/d['path']).read_bytes())==d['sha256']
        repo_source_bytes={}
        for key,r in m['source_inputs'].items():
            b=(repo/r['path']).read_bytes(); assert sha(b)==r['sha256'] and len(b)==r['bytes'],r['path'];checked_sources+=1
            repo_source_bytes[key]=b
        for r in m['governing_route_declared_records']:
            b=(repo/r['path']).read_bytes(); assert sha(b)==r['sha256'] and len(b)==r['bytes'],r['path'];checked_sources+=1
        parser_path=repo/m['source_inputs']['requirement_parser']['path']
        spec=importlib.util.spec_from_file_location('retained_requirement_parser',parser_path); parser=importlib.util.module_from_spec(spec);spec.loader.exec_module(parser)
        parsed=parser.sections((repo/m['source_inputs']['target']['path']).read_text(encoding='utf-8-sig'))
        assert set(parsed)==target_ids
        for t in targets:assert parsed[t['requirement_id']]['sha256']==t['source_clause_sha256']
        clause_refs={(r['source_key'],r['source_clause']) for r in maps}
        clause_refs.update((s['source_key'],s['clause']) for e in examples['examples'] for c in e['cases'] for s in c['supporting_sources'])
        source_texts={key:(repo/m['source_inputs'][key]['path']).read_text(encoding='utf-8-sig') for key in {k for k,_ in clause_refs}}
        for key,clause in sorted(clause_refs):
            text=source_texts[key]
            if key=='primitive':assert re.search(r'^## '+re.escape(clause)+r'\.',text,re.M),(key,clause)
            else:assert re.search(r'^#{1,4} .*\b'+re.escape(clause)+r'\b',text,re.M),(key,clause)
        if decision_declared:
            repository_decision_report=validate_decision_traceability(
                repo_source_bytes['decision_registry'],m['source_inputs'],repo_source_bytes,
                rules,{p['id'] for p in profiles['profiles']},set(n['retained_normative_inputs']),files['transition-map.md'])
            if archive:
                repository_decision_report['archive_review_inputs']={
                    'status':decision_report['status'],
                    'governing_documents_content_checked':decision_report['governing_documents_content_checked'],
                    'governing_documents_pins_only':decision_report['governing_documents_pins_only']}
            decision_report=repository_decision_report
    status=('DOCUMENTARY_PORTABLE_CHECKS_PASSED_DECISION_INPUTS_NOT_CHECKED'
            if decision_report['status']=='NOT_CHECKED_INPUTS_UNAVAILABLE'
            else 'DOCUMENTARY_CHECK_PASSED')
    report={'status':status,'review_identity':sha(files['suite-manifest.json']),'normative_identity':m['identities']['NormativeSpecificationIdentity'],'suite_files':len(files),'rules':len(rules),'migration_atoms':len(maps),'target_ids':len(targets),'partially_excerpted_target_ids':sum(bool(t['atom_ids']) for t in targets),'example_clusters':len(ids),'unexecuted_cases':cases,'links':{'total':links,'included':internal,'repository_external':external,'historical_origin':historical},'normative_dependency_cycle':False,'definition_owners':len(model['definition_owners']),'source_records_checked':checked_sources,'source_verification':bool(args.repo),'compiler_tests_run':False,'semantic_equivalence_proven':False}
    report['decision_traceability']=decision_report
    report['candidate_vectors']=len(vectors['vectors'])
    report['candidate_vectors_adopted']=False
    report['semantic_edition_assigned']=False
    report['identity_payload_relationships_checked']=True
    report['domain_motion_dependency_closure']=sorted(domain_motion_closed)
    report['explicit_rule_reference_diagnostics']=reference_diagnostics
    report['dependency_completeness_proven']=False
    report['strict_json_components_checked']=len(objects)
    report['fine_grained_definition_spans']=len(definitions)
    report['semantic_modules']=len(n['informative_module_index'])
    report['definition_inventory_complete']=False
    report['marked_rule_blocks']=len(rules)
    report['primary_owning_rules']=sum(r['statement_role']=='PRIMARY_RULE' for r in rules.values())
    report['legacy_normative_restatements']=len(legacy_ids)
    report['declared_chapters']=len(chapter_records)
    report['expository_only_chapters']=sum(not record['owned_rule_ids'] for record in chapter_records)
    report['semantic_derivation_verified']=False
    report['prior_review_identity_verification']='DECLARED_FORMAT_ONLY; predecessor bytes not supplied'
    print(json.dumps(report,indent=2))
    if archive:archive.close()
if __name__=='__main__':main()
