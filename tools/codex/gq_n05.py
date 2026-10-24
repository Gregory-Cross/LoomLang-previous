"""Test-only frozen H adapter. No receiver repair, oracle execution or lock creation.

The Rust selection invokes preflight before its first receiver call and finalize
after closing its raw capture. A missing independently supplied lock is explicit
author evidence only. All expectations are loaded from hash-bound H records.
"""
from pathlib import Path
from collections import Counter, defaultdict
from datetime import datetime, timezone
import copy, hashlib, json, os, re, sys
from functools import lru_cache

MODE, INPUT, OUT, IMAGE, CONFIG = sys.argv[1:]
INPUT, OUT, IMAGE = map(Path, (INPUT, OUT, IMAGE))
REL = 'src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/integration/general/panel/'

def canonical(v): return (json.dumps(v, sort_keys=True, separators=(',', ':'), ensure_ascii=True) + '\n').encode('ascii')
def sha(b): return hashlib.sha256(b).hexdigest()
def meta(b): return {'bytes': len(b), 'sha256': sha(b)}
def now(): return datetime.now(timezone.utc).isoformat()
def pairs(xs):
    answer = {}
    for k, v in xs:
        if k in answer: raise ValueError('duplicate JSON key: ' + k)
        answer[k] = v
    return answer
def loads(b):
    return json.loads(b, object_pairs_hook=pairs, parse_float=lambda _: (_ for _ in ()).throw(ValueError('float')),
                      parse_constant=lambda _: (_ for _ in ()).throw(ValueError('nonfinite')))
def read(p): return loads(Path(p).read_bytes())
def save(p, v):
    p=Path(p);p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(json.dumps(v,indent=2,ensure_ascii=True).encode('ascii')+b'\n')
def jsonl(p, xs):
    with Path(p).open('wb') as f:
        for x in xs: f.write(canonical(x))
@lru_cache(maxsize=None)
def file_ref(p):
    p=Path(p); return {'path':str(p.resolve()), **meta(p.read_bytes())}
def snapshot(root):
    return {p.relative_to(root).as_posix():meta(p.read_bytes()) for p in sorted(root.rglob('*')) if p.is_file()}

BINDING=read(IMAGE/(REL+'n05_binding.json'))
MAPPING=read(IMAGE/(REL+'n05_mapping.json'))
assert meta((IMAGE/(REL+'n05_mapping.json')).read_bytes())==BINDING['mapping']
assert sha(Path(__file__).read_bytes())==BINDING['adapter_sha256']
R5_SOURCES=read(IMAGE/(REL+'n05_r5_source_bindings.json'))
assert meta((IMAGE/(REL+'n05_r5_source_bindings.json')).read_bytes())==BINDING['r5_source_bindings']
assert R5_SOURCES['schema']=='gq-n05-r5-mapping-source-bridge-v1' and R5_SOURCES['mapping']==BINDING['mapping']
SCHEMA=read(INPUT/'RESULTS_SCHEMA.json')['$defs']
LAYOUT=read(INPUT/'RESULTS_LAYOUT.json')
PASS=read(INPUT/'PASS_RULES.json')
REFUSALS=read(INPUT/'REFUSAL_RULES.json')
PROTOCOL=read(INPUT/'R1/PROTOCOL_MANIFEST.json')['protocol_id']

def validate(schema, value, loc='$'):
    """Exact implemented subset, exhausted against the frozen schema keywords."""
    if schema is True:return
    if schema is False:raise ValueError(loc+': forbidden item')
    allowed={'$ref','anyOf','const','enum','type','minimum','minLength','pattern','minItems','maxItems','prefixItems','items','properties','required','additionalProperties'}
    if set(schema)-allowed:raise ValueError('unsupported schema keywords '+str(set(schema)-allowed))
    if '$ref' in schema:
        assert schema['$ref'].startswith('#/$defs/')
        return validate(SCHEMA[schema['$ref'].split('/')[-1]],value,loc)
    if 'anyOf' in schema:
        for child in schema['anyOf']:
            try:validate(child,value,loc);break
            except ValueError:pass
        else:raise ValueError(loc+': no anyOf alternative')
    if 'const' in schema and canonical(value)!=canonical(schema['const']):raise ValueError(loc+': const')
    if 'enum' in schema and not any(canonical(value)==canonical(v) for v in schema['enum']):raise ValueError(loc+': enum')
    types={'object':lambda v:type(v)is dict,'array':lambda v:type(v)is list,'string':lambda v:type(v)is str,
           'integer':lambda v:type(v)is int,'boolean':lambda v:type(v)is bool,'null':lambda v:v is None}
    if 'type' in schema and not types[schema['type']](value):raise ValueError(loc+': type')
    if 'minimum' in schema and value<schema['minimum']:raise ValueError(loc+': minimum')
    if type(value)is str:
        if len(value)<schema.get('minLength',0):raise ValueError(loc+': minLength')
        if 'pattern' in schema and re.search(schema['pattern'],value) is None:raise ValueError(loc+': pattern')
    if type(value)is list:
        if not schema.get('minItems',0)<=len(value)<=schema.get('maxItems',len(value)):raise ValueError(loc+': length')
        prefix=schema.get('prefixItems',[])
        for i,v in enumerate(value):validate(prefix[i] if i<len(prefix) else schema.get('items',{}),v,loc+'/'+str(i))
    if type(value)is dict:
        if set(schema.get('required',[]))-set(value):raise ValueError(loc+': required')
        props=schema.get('properties',{})
        if schema.get('additionalProperties')is False and set(value)-set(props):raise ValueError(loc+': extra property')
        for k,v in value.items():
            if k in props:validate(props[k],v,loc+'/'+k)

def table(name):
    result=[]
    for line in (INPUT/name).read_bytes().splitlines(keepends=True):
        assert line.endswith(b'\n') and not line.startswith(b'\xef\xbb\xbf')
        v=loads(line);v['_sha']=sha(line);result.append(v)
    return result

CAPTURE_FILES=('EXPECTED_REQUESTS.jsonl','EXPECTED_INVOCATIONS.jsonl','EXPECTED_BASELINES.jsonl',
               'EXPECTED_MUTATIONS.jsonl','EXPECTED_DECODERS.jsonl')
CAPTURE_IDS={'request':'request_id','invocation':'invocation_id','baseline':'baseline_id',
             'mutation':'mutant_id','decoder':'control_id','decoder-source':'control_id'}
INTEGER_REGRESSION=(b'{"request_id":"below-i64","semantic":-9223372036854775809}\n'
                    b'{"request_id":"above-u64","semantic":18446744073709551616}\n')

def rust_exact_view(value):
    """Only decimal strings enter Rust's expected-data JSON number positions."""
    if type(value)is int:return str(value)
    if type(value)is list:return [rust_exact_view(v) for v in value]
    if type(value)is dict:return {k:rust_exact_view(v) for k,v in value.items()}
    assert value is None or type(value)in (str,bool)
    return value

def capture_table(name,blob):
    result=[];offset=0;file_sha=sha(blob)
    for line in blob.splitlines(keepends=True):
        assert line.endswith(b'\n') and not line.startswith(b'\xef\xbb\xbf')
        exact=loads(line)
        assert type(exact)is dict and not {'_line_sha256','_expected_ref','_invocation'}&set(exact)
        view=rust_exact_view(exact);line_sha=sha(line)
        view['_line_sha256']=line_sha
        view['_expected_ref']={'file':name,'file_sha256':file_sha,'offset':str(offset),
                               'bytes':str(len(line)),'sha256':line_sha}
        result.append(view);offset+=len(line)
    assert offset==len(blob)
    return result

@lru_cache(maxsize=None)
def capture_source(name):
    assert name in CAPTURE_FILES
    blob=(INPUT/name).read_bytes();pin=BINDING['files'][name]
    assert meta(blob)==pin
    return blob,pin

def resolve_capture(event,source=capture_source):
    """Resolve only exact frozen byte references; never round-trip an expected Value."""
    assert 'expected_key' not in event
    ref=event['expected_ref'];assert set(ref)=={'file','file_sha256','offset','bytes','sha256'}
    blob,pin=source(ref['file'])
    assert len(blob)==pin['bytes'] and ref['file_sha256']==pin['sha256']
    def position(v):
        assert type(v)is str and re.fullmatch(r'0|[1-9][0-9]*',v)
        return int(v)
    start=position(ref['offset']);count=position(ref['bytes']);end=start+count
    assert count>0 and end<=len(blob) and (start==0 or blob[start-1:start]==b'\n')
    line=blob[start:end];assert line.endswith(b'\n') and line.count(b'\n')==1
    assert sha(line)==ref['sha256']==event['expected_sha256']
    exact=loads(line);assert event['id']==exact[CAPTURE_IDS[event['kind']]]
    exact['_line_sha256']=ref['sha256']
    invocation=event.get('invocation')
    if invocation is not None:
        assert type(invocation)is str
        loads(invocation) # strict validation; the original text remains the actual invocation
        exact['_invocation']=invocation
    answer=dict(event);answer['expected_key']=exact
    return answer

def prepare_capture_tables():
    for name in CAPTURE_FILES:
        blob,_=capture_source(name)
        save(OUT/'capture-tables'/name,capture_table(name,blob))
    root=OUT/'integer-regression'
    p=root/'input/INTEGER_REGRESSION.jsonl';p.parent.mkdir(parents=True);p.write_bytes(INTEGER_REGRESSION)
    save(root/'capture-tables/INTEGER_REGRESSION.jsonl',capture_table('INTEGER_REGRESSION.jsonl',INTEGER_REGRESSION))

def finish_capture_integer_regression():
    root=OUT/'integer-regression';rawpath=root/'raw.jsonl'
    def source(name):
        assert name=='INTEGER_REGRESSION.jsonl'
        blob=(root/'input'/name).read_bytes();assert blob==INTEGER_REGRESSION
        return blob,meta(INTEGER_REGRESSION)
    events=[loads(line) for line in rawpath.read_bytes().splitlines()]
    assert len(events)==2
    values=[]
    for event,wanted in zip(events,[-(1<<63)-1,1<<64]):
        resolved=resolve_capture(event,source)
        value=resolved['expected_key']['semantic']
        assert type(value)is int and value==wanted
        assert event['actual']['decimal']==str(wanted)
        values.append(str(value))
    rejected=[]
    for field,value in [('offset','00'),('bytes',str(len(INTEGER_REGRESSION)+1)),('sha256','0'*64),('file','../escape')]:
        bad=copy.deepcopy(events[0]);bad['expected_ref'][field]=value
        try:resolve_capture(bad,source)
        except (AssertionError,KeyError,ValueError):rejected.append(field)
        else:raise AssertionError('bad expected reference accepted: '+field)
    try:loads(b'{"semantic":1e20}')
    except ValueError:rejected.append('float')
    else:raise AssertionError('float accepted')
    save(root/'RESULTS.json',{'claim':'SYNTHETIC_ONLY; actual Rust capture and shared finalizer resolver',
         'capture_and_finalization':'PASS','exact_decimal_values':values,'rejected':rejected,
         'frozen_synthetic_input':meta(INTEGER_REGRESSION),'raw_capture':meta(rawpath.read_bytes())})
    print('N05_CAPTURE_INTEGER_REGRESSION PASS',','.join(values),flush=True)

def decimal(v):
    if type(v)is int:v=str(v)
    if type(v)is not str or re.fullmatch(r'0|-?[1-9][0-9]*',v)is None:raise ValueError('noncanonical integer')
    return v
def triple(v):
    if len(v)==3 and not isinstance(v[1],list):return [decimal(v[0]),[decimal(v[1]),decimal(v[2])]]
    assert len(v)==2 and len(v[1])==2
    return [decimal(v[0]),[decimal(v[1][0]),decimal(v[1][1])]]
def observation(v,body):
    """Typed syntax-only B/receiver to H adapter; unknown shapes fail closed."""
    tag=body[0]
    if tag=='project':
        assert len(body)==3 and body[1]=='left' and body[2][0]=='product'
        return observation(v,body[2][1])
    if tag=='product':
        assert len(v)==3 and v[0] in ['product','pair']
        return ['pair',observation(v[1],body[1]),observation(v[2],body[2])]
    if tag=='any-failure':
        assert len(v)==2 and v[0] in ['bool','bool01'] and decimal(v[1]) in ['0','1']
        return ['bool01',decimal(v[1])]
    assert tag in ['final-value','first-failure'] and v[0] in ['none','some']
    if v==['none']:return v
    assert len(v)==2
    if tag=='final-value':return ['some',decimal(v[1])]
    pair=v[1]
    if len(pair)==3:assert pair[0] in ['pair','product'];pair=pair[1:]
    assert len(pair)==2
    return ['some',['pair',decimal(pair[0]),decimal(pair[1])]]

def mutation_verdict(kind,required,baseline_pass,status,channel,gate):
    if not baseline_pass or status not in ['RESULT','REFUSED'] or status=='REFUSED' and channel=='NONE':return 'INCONCLUSIVE'
    if gate:return required
    return 'EQUIVALENT_CONTROL_GATE_FAILURE' if kind=='EQUIVALENT_CONTROL' else 'SURVIVOR'

def mapping_source_span(entry, raw):
    # Frozen mapping bytes and classifications stay intact. Only these exact
    # R5 postimages may relocate a byte-identical cited span; no fuzzy matching.
    lines=entry['lines']
    if meta(raw)!=entry['file']:
        matches=[r for r in R5_SOURCES['entries'] if
                 (r['source'],r['raw_code'],r['raw_stage'])==(entry['source'],entry['raw_code'],entry['raw_stage'])]
        assert len(matches)==1, 'unbound changed mapping source'
        binding=matches[0]
        assert binding['preimage']==entry['file'] and binding['old_lines']==entry['lines']
        assert binding['range_sha256']==entry['range_sha256'] and meta(raw)==binding['postimage']
        lines=binding['new_lines']
    a,b=lines
    assert 1<=a<=b<=len(raw.splitlines()), 'invalid mapping source range'
    span=b''.join(raw.splitlines(keepends=True)[a-1:b])
    assert sha(span)==entry['range_sha256'], 'mapping source span changed'
    return span

def preflight():
    assert CONFIG in PASS['configurations']
    assert not OUT.exists(), 'fresh output context required; no run overwrite'
    for name,pin in BINDING['files'].items():assert meta((INPUT/name).read_bytes())==pin,name
    for entry in MAPPING['entries']:
        mapping_source_span(entry, (IMAGE/entry['source']).read_bytes())
    OUT.mkdir(parents=True);(OUT/'raw/buffers').mkdir(parents=True)
    prepare_capture_tables()
    sources=snapshot(IMAGE);inputs={}
    for label,root in [('protocol',INPUT),('general',Path(os.environ['GQ_GENERAL_INPUT_DIR'])),('slice',Path(os.environ['GQ_INPUT_DIR']))]:inputs[label]=snapshot(root)
    save(OUT/'SOURCE_BEFORE.json',sources);save(OUT/'INPUTS_BEFORE.json',inputs)
    lockpath=os.environ.get('GQ_N05_MACHINERY_LOCK')
    missing=[]
    if lockpath:
        lock=read(lockpath);validate(SCHEMA['machinery_lock_core'],lock)
        assert lock['protocol_id']==PROTOCOL
        # Verify every declared reference before accepting the supplied lock.
        def refs(v):
            if isinstance(v,dict):
                if set(v)=={'path','bytes','sha256'}:
                    p=Path(v['path']);p=p if p.is_absolute() else Path(lockpath).parent/p
                    assert meta(p.read_bytes())=={k:v[k] for k in ['bytes','sha256']}
                else:
                    for child in v.values():refs(child)
            elif isinstance(v,list):
                for child in v:refs(child)
        refs(lock)
        assert any(c['name']==CONFIG for c in lock['configurations'])
        assert lock['raw_reason_mapping']['sha256']==BINDING['mapping']['sha256']
        inventory_path=Path(lock['whole_source_inventory']['path'])
        if not inventory_path.is_absolute():inventory_path=Path(lockpath).parent/inventory_path
        inventory=read(inventory_path);inventory=inventory.get('files',inventory) if isinstance(inventory,dict) else inventory
        if isinstance(inventory,list):inventory={v['path']:{k:v[k] for k in ['bytes','sha256']} for v in inventory}
        if all(isinstance(v,str) for v in inventory.values()):assert inventory=={k:v['sha256'] for k,v in sources.items()}
        else:assert inventory==sources,'lock whole-source inventory does not equal the actual image'
        exe_path=os.environ.get('GQ_N05_CURRENT_EXECUTABLE')
        assert exe_path,'current executable identity required for a supplied lock'
        selected=next(c for c in lock['configurations'] if c['name']==CONFIG)
        assert meta(Path(exe_path).read_bytes())=={k:selected['executable'][k] for k in ['bytes','sha256']}
        save(OUT/'MACHINERY_LOCK_CORE.json',lock);machinery=sha(canonical(lock))
        # Semantic review/authority is not supplied by this shape/hash validator.
        missing.append('independent lock/source/review authorization must be verified by the owning runner')
    else:
        assert os.environ.get('GQ_N05_AUTHOR_DRY_RUN')=='1','missing lock outside explicit author dry run'
        author={'label':'AUTHOR SUBJECT ONLY; not a protocol machinery lock','source':sources,
                'mapping':BINDING['mapping'],'configuration':CONFIG}
        save(OUT/'AUTHOR_SUBJECT.json',author);machinery=sha(canonical(author))
        missing += ['MACHINERY_LOCK_CORE.json: no independently reviewed committed machinery lock supplied',
                    'RUN_BINDING.json: cannot reference a valid pre-result lock in this author dry run']
    core={'protocol_id':PROTOCOL,'machinery_id':machinery,'runner':'R8 frozen H test adapter',
          'start_utc':now(),'authorized_attempt':os.environ.get('GQ_N05_AUTHORIZED_ATTEMPT','F0151 author dry run'),
          'configurations':[CONFIG],'coverage_counts_ref':file_ref(INPUT/'COVERAGE_COUNTS.json')}
    if lockpath:
        corepath=os.environ.get('GQ_N05_RUN_CORE')
        assert corepath,'a shared pre-result run core is required across both locked configurations'
        core=read(corepath);validate(SCHEMA['run_binding']['properties']['run_core'],core)
        assert core['protocol_id']==PROTOCOL and core['machinery_id']==machinery
        assert core['configurations']==PASS['configurations'] and CONFIG in core['configurations']
        save(OUT/'SUPPLIED_RUN_CORE.json',core)
    save(OUT/'AUTHOR_RUN_CONTEXT.json',{'claim':'SOURCE author provenance; not a locked N05 run binding',
         'protocol_id':PROTOCOL,'machinery_id':machinery,'run_id':sha(canonical(core)),'run_core':core,
         'configuration':CONFIG,'missing_prerequisites':missing,'lock_supplied':bool(lockpath),
         'capture_tables':snapshot(OUT/'capture-tables')})
    print('N05_PREFLIGHT',CONFIG,'author' if not lockpath else 'supplied-lock',flush=True)

STAGE_MAP={'request':'request','evidence-revision':'evidence','evidence':'evidence','normalization/constants':'constants',
 'constants':'constants','canonical-source':'canonical_source','source-route':'canonical_source',
 'target-association':'association','invocation/domain':'domain','domain':'domain','source-account':'prelink_funding',
 'link':'link','LIR-account':'account','initialization':'initialize','invocation':'execute','decode':'decode',
 'cleanup':'cleanup','terminal':'terminal','publication':'publish'}

def exact_sequence(expected, actual):
    """Compare the recorded operation sequence, never a sorted/display projection."""
    if expected == actual:return None
    first=next((i for i,(a,b) in enumerate(zip(expected,actual)) if a!=b),min(len(expected),len(actual)))
    return {'first_difference':first,'expected_count':len(expected),'actual_count':len(actual),
            'expected':expected[first:first+1],'actual':actual[first:first+1]}

def first_stage(a):
    boundary=a.get('boundary')
    if boundary not in STAGE_MAP:
        raise ValueError('actual stage unavailable or unmapped; refusing fallback: '+str(boundary))
    return STAGE_MAP[boundary]

def actual_fields(a, present=True):
    """Only this row's observation enters its mandatory fields."""
    unrun=not present or a.get('status')=='NOT_RUN'
    c=a.get('counters',{}) if not unrun else {}
    success=a.get('status')=='RESULT' and not unrun
    return {'counters':{'link_calls':c.get('links',0),'initialize_calls':c.get('initializations',0),
                       'execute_calls':c.get('invocations',0),'publication_calls':a.get('publication_calls',0) if success else 0},
            'linked':bool(a.get('linked',c.get('links',0))) if not unrun else False,
            'executed':bool(a.get('executed',c.get('invocations',0))) if not unrun else False,
            'published':success,'cleanup':a.get('cleanup','NOT_RUN') if not unrun else 'NOT_RUN',
            'terminal':a.get('terminal','NOT_RUN') if not unrun else 'NOT_RUN'}

def finish_row_regression():
    root=OUT/'lifecycle-regression';events=[loads(l) for l in (root/'raw/records.jsonl').read_bytes().splitlines()]
    assert len(events)==3
    first=events[0]['actual'];got=[actual_fields(e['actual']) for e in events]
    assert first['reason']=='RuntimeMeter' and first_stage(first)=='execute'
    assert {'Cleanup','Terminal'}<=set(first['secondary'])
    assert got[0]['executed'] and not got[0]['published'] and got[0]['counters']['execute_calls']==1
    assert got[0]['cleanup']==got[0]['terminal']=='FAIL'
    for e,row in zip(events[1:],got[1:]):
        assert e['actual']['status']=='NOT_RUN'
        assert not any(row[k] for k in ['linked','executed','published'])
        assert not any(row['counters'].values()) and row['cleanup']==row['terminal']=='NOT_RUN'
    starts=[loads(l) for l in (root/'raw/order.jsonl').read_bytes().splitlines()]
    assert len(starts)==1 and starts[0]['id']==events[0]['id']
    shared=read(root/first['batch_ref'])
    assert shared['counter_scope']=='shared batch only' and shared['shared_counters']['links']==1
    assert all(row['counters']['link_calls']==0 for row in got)
    assert first_stage({'boundary':'evidence'})=='evidence'
    try:first_stage({'boundary':'execution-stage-unavailable'})
    except ValueError:pass
    else:raise AssertionError('unknown actual stage accepted by fallback')
    fixtures=read(root/'raw/synthetic-reports.json')
    expected={'init-funding':('initialize',False,'NOT_RUN','NOT_RUN'),
              'invocation-funding':('execute',False,'PASS','PASS'),
              'decode':('decode',True,'PASS','PASS'),
              'cleanup':('cleanup',True,'FAIL','PASS'),
              'terminal':('terminal',True,'PASS','FAIL')}
    for fixture in fixtures:
        a=fixture['actual'];label=fixture['case']
        if label=='unknown-infrastructure':
            try:first_stage(a)
            except ValueError:continue
            raise AssertionError('opaque internal stage was fabricated')
        stage,executed,cleanup,terminal=expected[label];fields=actual_fields(a)
        assert first_stage(a)==stage and fields['executed']==executed
        assert fields['cleanup']==cleanup and fields['terminal']==terminal and not fields['published']
        if label=='invocation-funding':assert any(s['stage']=='initialization' and s['outcome']=='PASS' for s in a['stages'])
    want=['b0001','b0002','b0003']
    assert exact_sequence(want,want) is None
    permutation=exact_sequence(want,['b0002','b0001','b0003']);assert permutation is not None
    missing=exact_sequence(want,want[:1]);assert missing is not None
    save(root/'RESULTS.json',{'claim':'SYNTHETIC_ONLY: injected controls through unchanged receiver; not protocol rows',
        'status':'PASS','primary':first['reason'],'first_stage':first_stage(first),'secondary':first['secondary'],
        'rows':got,'attempted_rows':len(starts),'scheduled_rows':len(events),
        'batch_counters_separate':True,'evidence_stage':'evidence','unknown_stage_fallback':'REJECTED',
        'report_fixtures':fixtures,'permuted_order_rejected':permutation,'missing_order_rejected':missing})
    print('N05_R2_SYNTHETIC_REGRESSIONS PASS',flush=True)


def native_x_identity(native, frozen_invocation):
    assert decimal(native["x"]) == decimal(frozen_invocation[3]), "native x differs from frozen invocation"

def verify_batches(root, events, *, allow_synthetic=False):
    """Bind actual row records to unchanged receiver stdout, without expectations."""
    groups={}
    for event in events:
        a=event['actual']
        if 'batch_row' in a:groups.setdefault(a['batch_ref'],[]).append(event)
    total=0;last_end=0;claims=[]
    for name,rows in groups.items():
        assert name.startswith('raw/batches/') and '..' not in Path(name).parts
        batch=read(root/name);ref=batch['receiver_trace']
        evidence=batch['claim']
        assert evidence=='SOURCE_NATIVE_RECEIVER' or allow_synthetic and evidence=='SYNTHETIC_ONLY_POST_DECODE_RECEIPT_FIXTURE'
        assert all(e['actual']['evidence_kind']==evidence for e in rows)
        assert ref['path'].startswith('raw/batches/') and '..' not in Path(ref['path']).parts
        blob=(root/ref['path']).read_bytes();assert meta(blob)=={k:ref[k] for k in ['bytes','sha256']}
        assert ref['stdout_start']>=last_end and ref['stdout_end']-ref['stdout_start']==len(blob)
        last_end=ref['stdout_end']
        native=[loads(line[len(b'GQ_SLICE_ROW '):]) for line in blob.splitlines() if line.startswith(b'GQ_SLICE_ROW ')]
        finish=[loads(line[len(b'GQ_SLICE_FINISH '):]) for line in blob.splitlines() if line.startswith(b'GQ_SLICE_FINISH ')]
        assert len(rows)==batch['scheduled_rows'] and len(native)==batch['completed_rows']
        assert batch['rows']==[{k:e[k] for k in ['kind','id','expected_sha256']} for e in rows]
        counts=batch['receiver_counters'];shared=batch['shared_counters']
        assert shared=={**counts,'invocations':0}
        assert sum(e['actual']['counters']['invocations'] for e in rows)==counts['invocations']
        assert len(native)<=counts['invocations']<=min(len(rows),len(native)+1)
        if counts['initializations']:
            assert len(finish)==1 and finish[0]['published_observations']==batch['published_observations']
            assert finish[0]['actual']==batch['actual_steps'] and finish[0]['bound']==batch['bound']
            assert finish[0]['primary']==('None' if batch['primary'] is None else 'Some('+batch['primary']+')')
            assert finish[0]['secondary']=='['+', '.join(batch['secondary'])+']'
            text=finish[0]['counters'];assert text.startswith('Seen {') and text.endswith('}')
            assert {k.strip():int(v) for k,v in (s.split(':') for s in text[6:-1].split(','))}==counts
        else:assert not finish and not native
        closing=(([batch['primary']] if batch['primary'] is not None else [])+batch['secondary']) if len(native)==len(rows) else batch['secondary']
        closing_status={k:'FAIL' if code in closing else 'PASS' if counts[k] else 'NOT_RUN' for k,code in [('cleanup','Cleanup'),('terminal','Terminal')]}
        for i,e in enumerate(rows):
            a=e['actual'];assert a['batch_row']==i
            # Bind actual native identity to this row's captured submission.
            # common() also joins that submission to the exact frozen record.
            assert a['invocation_id']==sha(canonical(loads(e['expected_key']['_invocation'])))
            assert a['counters']['invocations']==int(i<counts['invocations'])
            assert a['executed']==bool(a['counters']['invocations'])
            assert not any(a['counters'][k] for k in ['links','interpreters','initializations','cleanup','terminal'])
            if i<len(native):
                row=native[i];assert row['row']==i and a['receiver_row']==row
                native_x_identity(row, loads(e['expected_key']['_invocation']))
                assert (row['context'],row['invocation'],row['k'])==(a['context'],a['invocation_id'],a['original_K'])
                assert row['delta']==row['after']-row['before']==a['actual_steps'] and row['delta']<=row['bound']
                if i:assert row['before']==native[i-1]['after']
            else:assert 'receiver_row' not in a and 'actual_steps' not in a
            fault=len(native)<len(rows) and i==len(native) and batch['primary'] is not None
            reached=i<len(native) or fault
            if reached:
                assert a['shared_closing']=={**closing_status,'failures':closing}
                assert a['reason']==(batch['primary'] if fault else closing[0] if closing else None)
                assert a['secondary']==(batch['secondary'] if fault else closing[1:])
                assert a['cleanup']==('FAIL' if fault and batch['primary']=='Cleanup' else closing_status['cleanup'])
                assert a['terminal']==closing_status['terminal']
            else:assert a['shared_closing'] is None and a['reason'] is None and not a['secondary']
            if a['status']=='RESULT':
                assert batch['primary'] is None and not batch['secondary'] and batch['published_observations']==len(rows)
                assert a['cleanup']==a['terminal']=='PASS' and a['published'] and a['publication_calls']==1
            else:assert not a['published'] and a['publication_calls']==0
            if a['status']=='NOT_RUN':assert not a['executed'] and a['cleanup']==a['terminal']=='NOT_RUN'
        total+=counts['invocations'];claims.append({'batch':name,'rows':len(rows),'executed':counts['invocations'],'trace':ref})
    return {'claim':'SYNTHETIC_ONLY ledger verification' if allow_synthetic else 'SOURCE receiver traces and own counters; INFERENCE equality','status':'PASS','batches':len(groups),'row_invocations':total,'claims':claims}


def finalize():
    context=read(OUT/'AUTHOR_RUN_CONTEXT.json');rawpath=OUT/'raw/records.jsonl'
    assert snapshot(OUT/'capture-tables')==context['capture_tables']
    rawref=file_ref(rawpath);raw=[]
    for line in rawpath.read_bytes().splitlines():
        if line.strip():raw.append(resolve_capture(loads(line)))
    save(OUT/'BATCH_TRACE_CHECK.json',verify_batches(OUT,raw))
    by=defaultdict(dict)
    ids={'request':'request_id','invocation':'invocation_id','baseline':'baseline_id','mutation':'mutant_id','decoder':'control_id'}
    for event in raw:
        kind=event['kind']
        if kind not in ids:continue
        key=event['expected_key'][ids[kind]]
        assert key not in by[kind],('duplicate actual record',kind,key)
        by[kind][key]=event
    expects={kind:table('EXPECTED_'+{'request':'REQUESTS','invocation':'INVOCATIONS','baseline':'BASELINES','mutation':'MUTATIONS','decoder':'DECODERS'}[kind]+'.jsonl') for kind in ids}
    for kind,events in by.items():assert set(events)<={e[ids[kind]] for e in expects[kind]}
    requests={e['request_id']:e for e in expects['request']}
    # Hash-join actual original request bundles even for interrupted/unrun rows.
    actual_inputs={}
    general=Path(os.environ['GQ_GENERAL_INPUT_DIR'])
    for rid,e in requests.items():
        actual_inputs[rid]={name:sha((general/'D'/pin['path']).read_bytes()) for name,pin in e['input_files'].items()}
        assert actual_inputs[rid]=={name:pin['sha256'] for name,pin in e['input_files'].items()}
    def effective(e,field):
        answer={('program.loom' if name=='loom' else name):sha((INPUT/'mutation-inputs'/pin['path']).read_bytes()) for name,pin in e[field].items()}
        assert answer=={('program.loom' if name=='loom' else name):pin['sha256'] for name,pin in e[field].items()}
        return answer
    baseline_inputs={}
    for e in expects['baseline']:
        if e['base_case'] not in baseline_inputs:
            root=INPUT/'mutation-inputs/bases'/e['base_case']
            baseline_inputs[e['base_case']]={name:sha((root/(e['base_case']+'.'+('loom' if name=='program.loom' else name))).read_bytes()) for name in SCHEMA['input_hashes']['required']}
    mismatches=[];tables={};synthetics=[]
    def mismatch(table_name,key,field,expected,actual,why,severity='FAIL'):
        ident=f'm{len(mismatches)+1:06d}'
        mismatches.append({'claim':SCHEMA['mismatch']['properties']['claim']['const'],'mismatch_id':ident,'protocol_id':PROTOCOL,
            'machinery_id':context['machinery_id'],'run_id':context['run_id'],'configuration':CONFIG,
            'table':table_name,'record_id':str(key),'field':field,'expected':expected,'actual':actual,
            'reason':why,'raw_refs':[rawref],'severity':severity,'resolved':False})
        return ident
    beginnings=[loads(line) for line in (OUT/'raw/order.jsonl').read_bytes().splitlines()]
    order_checks={}
    for kind,key in ids.items():
        wanted=[e[key] for e in expects[kind]]
        recorded=[e['id'] for e in raw if e['kind']==kind]
        started=[e['id'] for e in beginnings if e['kind']==kind]
        record_issue=exact_sequence(wanted,recorded);start_issue=exact_sequence(wanted,started)
        order_checks[kind]={'expected':wanted,'recorded':recorded,'started':started,'record_issue':record_issue,'start_issue':start_issue}
        for field,issue in [('record_sequence',record_issue),('execution_sequence',start_issue)]:
            if issue:mismatch(kind,'frozen-order',field,wanted,recorded if field=='record_sequence' else started,'frozen serial order violated')
    save(OUT/'EXECUTION_ORDER.json',{'claim':'SOURCE sequences; INFERENCE equality','status':'PASS' if all(v['record_issue'] is None and v['start_issue'] is None for v in order_checks.values()) else 'FAIL','tables':order_checks,'raw':rawref,'beginnings':file_ref(OUT/'raw/order.jsonl')})
    def physical_failure(event,kind,e):
        if not event:return False
        a=event['actual'];tr=a.get('stages',[])
        if not all(any(s['stage']==name and s['outcome']=='PASS' for s in tr) for name in ['normalization/constants','canonical-source','target-association','evidence']):return False
        inv=loads(event['expected_key']['_invocation'])
        if kind=='invocation':
            req=requests[e['request_id']];rp=general/'D'/req['input_files']['request.json']['path'];cp=general/'D'/req['input_files']['constants.json']['path']
        elif kind=='baseline':
            root=INPUT/'mutation-inputs/bases'/e['base_case'];rp=root/(e['base_case']+'.request.json');cp=root/(e['base_case']+'.constants.json')
        elif kind=='mutation':
            rp=INPUT/'mutation-inputs'/e['effective_files']['request.json']['path'];cp=INPUT/'mutation-inputs'/e['effective_files']['constants.json']['path']
        else:return False
        req=read(rp);c=read(cp);root=c[9][1][int(c[3][1])]
        if inv[:3]!=['gq-invocation','1',sha(rp.read_bytes())] or inv[4][0]!='k':return False
        x=int(decimal(inv[3]));k=int(decimal(inv[4][1]));n=int(root[2][1])
        if not 0<=k<=n:return False
        catalog=read(IMAGE/'src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/fixtures/slice_models.json')
        start_ok=-(1<<63)<=x<1<<63
        one_sided=req[3] in [catalog['lower'],catalog['upper']]
        lo=int(root[4][1][1]) if root[4][1][0]=='some' else 0
        hi=int(root[5][1][1]) if root[5][1][0]=='some' else 0
        # Identity/K/schema errors collapsed by InvocationContext::new do not
        # acquire a physical-domain family from the raw spelling alone.
        return not start_ok or one_sided and not (-(1<<63)<=x+min(0,lo) and x+max(0,hi)<1<<63)
    def mapped(a,event,kind,e):
        code=a.get('reason') or a.get('raw_cause');boundary=a.get('boundary','unknown')
        found=[m for m in MAPPING['entries'] if m['raw_code']==code and m['raw_stage']==boundary]
        if len(found)!=1:return None
        if found[0]['family']=='UNSUPPORTED_DOMAIN' and not physical_failure(event,kind,e):return None
        return found[0]
    def common(kind,e):
        key=e[ids[kind]];event=by[kind].get(key);a=event['actual'] if event else {'status':'NOT_RUN'}
        if kind in ['request','invocation']:hashes=actual_inputs[e['request_id']]
        elif kind=='baseline':hashes=baseline_inputs[e['base_case']]
        else:hashes=effective(e,'effective_files' if kind=='mutation' else 'base_files')
        if event:
            assert event['expected_sha256']==e['_sha'] and event['actual_input_hashes']==hashes
        status_actual=a.get('native',a) if kind=='decoder' else a
        if kind=='decoder' and a.get('injected') and a.get('actual_decoder_result')=='InvalidResult':
            status_actual={**a,'status':'REFUSED','reason':'InvalidResult','boundary':'decode'}
        if 'receiver_row' in status_actual:
            if kind=='decoder':
                # This native witness reuses a frozen baseline; decoder records
                # have no inline invocation. Join its exact invocation identity.
                witnesses=[b for b in table('EXPECTED_BASELINES.jsonl')
                           if b['base_case']==e['base_case'] and b['invocation_id']==status_actual['invocation_id']]
                assert len(witnesses)==1,'native decoder witness has no unique frozen baseline'
                frozen_invocation=witnesses[0]['invocation']
            else:frozen_invocation=loads(event['expected_key']['_invocation'])
            native_x_identity(status_actual['receiver_row'], frozen_invocation)
        raw_status=status_actual.get('status');c=status_actual.get('counters',{})
        success=raw_status=='RESULT';admitted=raw_status=='ADMITTED';unrun=not event or raw_status=='NOT_RUN'
        categories=mapped(status_actual,event,kind,e);first=None
        if not(success or admitted or unrun or raw_status=='BLOCKED_PUBLICATION'):
            category=categories['family'] if categories else 'OTHER'
            source=IMAGE/categories['source'] if categories else IMAGE/(REL+'n05_mapping.json')
            first={'stage':first_stage(status_actual),'raw_code':status_actual.get('reason') or 'UNMAPPED',
                'reason_category':category,'message':status_actual.get('raw_cause') or status_actual.get('reason') or 'unmapped first receiver status',
                'raw_ref':rawref,'predicate_source_ref':file_ref(source)}
        stages=[]
        trace=status_actual.get('stages',[])
        for stage_name in LAYOUT['stage_order']:
            hits=[x for x in trace if STAGE_MAP.get(x['stage'])==stage_name and x['outcome'] not in ['NOT RUN','UNRESOLVED']]
            s='NOT_RUN';reason='prior first status or dependent work not reached'
            if unrun and not status_actual.get('admission_complete'):reason='capture interrupted or required native record unavailable'
            elif stage_name=='intake':s='PASS';reason='all six actual hashes and frozen expectation joined'
            elif hits:
                failed=next((x for x in hits if x['outcome'].startswith('REFUSED') or x['outcome']=='INFRASTRUCTURE_FAILURE'),None)
                s=('INFRASTRUCTURE_FAILURE' if failed['outcome']=='INFRASTRUCTURE_FAILURE' else 'REFUSED') if failed else 'PASS';reason=failed['outcome'] if failed else 'actual per-row trace or explicitly referenced shared link'
            elif (success and stage_name in ['initialize','execute','decode','cleanup','terminal','publish']):
                s='PASS';reason='successful unchanged execution API control flow and finish receipt; shared batch in raw capture'
            elif admitted and stage_name in ['domain','prelink_funding','link','account','initialize','execute','decode','cleanup','terminal','publish','oracle_compare']:
                s='NOT_APPLICABLE';reason='request-admission record; invocation work recorded separately'
            if first and first['stage']==stage_name:s='INFRASTRUCTURE_FAILURE' if raw_status=='INFRASTRUCTURE_FAILURE' else 'REFUSED';reason=first['message']
            stages.append({'stage':stage_name,'status':s,'reason':reason,'raw_refs':[rawref] if s not in ['NOT_RUN','NOT_APPLICABLE'] else []})
        out={'claim':'SOURCE','protocol_id':PROTOCOL,'machinery_id':context['machinery_id'],'run_id':context['run_id'],
            'configuration':CONFIG,'attempt':1,'expected_record_sha256':e['_sha'],'actual_input_hashes':hashes,
            'first_failure':first,'stages':stages,**actual_fields(status_actual,bool(event)),
            'raw_refs':[rawref],'mismatch_ids':[],'not_run_reason':status_actual.get('not_run_reason','capture interrupted or native record unavailable') if unrun else ''}
        if unrun:out['mismatch_ids'].append(mismatch(kind,key,'record','attempted','NOT_RUN',out['not_run_reason'],'PARTIAL'))
        return out,a,event
    def zero(r):return all(v==0 for v in r['counters'].values()) and not any(r[k] for k in ['linked','executed','published'])
    def refusal_ok(r,rule):return r['first_failure'] is not None and r['first_failure']['reason_category'] in REFUSALS.get(rule,[]) and zero(r)
    def set_compare(r,h,b,bc=None):
        r['H_match']='MATCH' if h else 'MISMATCH';r['B_explicit_match']='MATCH' if b else 'MISMATCH'
        r['B_compressed_match']='NOT_APPLICABLE' if bc is None else 'MATCH' if bc else 'MISMATCH'
        r['stages'][-1]={'stage':'oracle_compare','status':'PASS' if h and b and bc is not False else 'REFUSED',
                         'reason':'full frozen semantic equality' if h and b and bc is not False else 'full semantic disagreement','raw_refs':[rawref]}
    # Independent B references are read unchanged and hash/line checked.
    general_binding=read(general/'INPUT_BINDINGS.json')['files'];hash_paths=defaultdict(list)
    for name,pin in general_binding.items():hash_paths[pin['sha256']].append(name)
    line_cache={}
    def frozen_line(ref):
        digest=ref['file_sha256']
        if digest not in line_cache:
            name=hash_paths[digest][0];b=(general/name).read_bytes();assert sha(b)==digest
            line_cache[digest]=b.splitlines(keepends=True)
        line=line_cache[digest][ref['line']-1];assert sha(line)==ref['line_sha256']
        return loads(line)
    def b_answer(engine,body):
        assert engine['status']=='RESULT';answer=engine['answer'];v=answer['outcome']
        t=['0',[decimal(v[1]),'0']] if v[0]=='complete' else ['1',[decimal(v[1]),decimal(v[2])]]
        return t,observation(answer['observation'],body)
    baseline_b_table=read(INPUT/'inputs/C/evidence/B_EXPECTED.json')['table']
    def actual_original_k(kind,e,inv):
        if kind=='invocation':
            q=requests[e['request_id']]
            request=read(general/'D'/q['input_files']['request.json']['path'])
            constants=read(general/'D'/q['input_files']['constants.json']['path'])
        else:
            root=INPUT/'mutation-inputs/bases'/e['base_case']
            request=read(root/(e['base_case']+'.request.json'));constants=read(root/(e['base_case']+'.constants.json'))
        scope=request[4][2]
        if scope[0]=='whole':
            assert inv[4]==['none'];return decimal(constants[9][1][int(constants[3][1])][2][1])
        if scope[0]=='prefix-literal':
            assert inv[4]==['none'];return decimal(scope[1])
        assert scope==['prefix-parameter','k'] and inv[4][0]=='k'
        return decimal(inv[4][1])
    for kind in ['request','invocation','baseline','mutation','decoder']:
        result=[]
        for e in expects[kind]:
            r,a,event=common(kind,e);key=e[ids[kind]];status=a.get('status','NOT_RUN')
            if kind=='request':
                r.update(request_id=e['request_id'],request_ordinal=e['ordinal'],grammar=e['grammar'],model=e['model'],scope=e['scope'],
                    observer_body=e['observer_body'],observer_id=e['observer_id'],expected_rule=e['expected_rule'],
                    e_reason=e['e_checker_classification']['reason'],e_checker_revision=(e.get('evidence_entry') or {}).get('checker',{}).get('revision'),
                    actual_disposition='ADMITTED' if status=='ADMITTED' else 'NOT_RUN' if not event or status=='NOT_RUN' else 'REFUSED' if status=='REFUSED' else 'INFRASTRUCTURE_FAILURE',
                    stage_or_reason_differs_from_E=((a.get('reason') or ('admitted' if status=='ADMITTED' else ''))!=e['e_checker_classification']['reason']))
                ok=status=='ADMITTED' if e['expected_rule']=='ADMIT_SUPPORTED' else refusal_ok(r,e['expected_rule'])
            elif kind in ['invocation','baseline']:
                inv=loads(event['expected_key']['_invocation']) if event else e.get('invocation')
                if kind=='invocation':
                    r.update(request_id=e['request_id'],invocation_id=e['invocation_id'],invocation_sha256=e['invocation_ref']['line_sha256'],
                        x=e['x'],original_K=e['original_K'],ordinal=e['ordinal'],grammar=e['grammar'],execution_id=e['execution_id'],
                        request_result_ref='REQUEST_RESULTS.jsonl#'+e['request_id'],history_contains_non_i64=e['history_contains_non_i64'])
                else:r.update(request_id=e['request_id'],invocation_id=e['invocation_id'],invocation_sha256=e['invocation_id'],
                        x=decimal(e['invocation'][3]),original_K=decimal(e['invocation'][4][1]),baseline_id=e['baseline_id'],base_case=e['base_case'])
                r.update(expected_rule=e['expected_rule'],actual_disposition='NOT_RUN' if not event or status=='NOT_RUN' else 'COMPLETE' if status=='RESULT' and a['triple'][0]=='0' else 'FAILED' if status=='RESULT' else 'REFUSED' if status=='REFUSED' else 'INFRASTRUCTURE_FAILURE',
                    raw_triple=triple(a['triple']) if status=='RESULT' else None,published_observation=a.get('observation') if status=='RESULT' else None,
                    H_match='NOT_RUN',B_explicit_match='NOT_RUN',B_compressed_match='NOT_RUN')
                if event:assert sha(canonical(inv))==r['invocation_id'] and decimal(inv[3])==r['x'] and actual_original_k(kind,e,inv)==r['original_K']
                if status=='RESULT':
                    assert decimal(a['original_K'])==r['original_K']
                    if kind=='invocation':
                        hb=frozen_line(e['H_expected_ref']);bb=frozen_line(e['B_expected_ref'])
                        assert bb['invocation_id']==e['invocation_id']
                        b1,o1=b_answer(bb['engines']['explicit'],e['observer_body']);b2,o2=b_answer(bb['engines']['compressed'],e['observer_body'])
                        actual_obs=observation(a['observation'],e['observer_body']);r['published_observation']=actual_obs
                        set_compare(r,r['raw_triple']==e['expected_triple'] and actual_obs==e['expected_observation'],r['raw_triple']==b1 and actual_obs==o1,r['raw_triple']==b2 and actual_obs==o2)
                    else:
                        b=baseline_b_table[e['B_expected_ref']['table_index_one_based']-1]
                        assert sha(canonical(b))==e['B_expected_ref']['canonical_record_sha256'] and b['invocation_id']==e['invocation_id']
                        set_compare(r,r['raw_triple']==e['expected_triple'],r['raw_triple']==triple(b['b_explicit']))
                    ok=e['expected_rule']=='EXECUTE_EXACT' and r['H_match']==r['B_explicit_match']=='MATCH' and r['B_compressed_match'] in ['MATCH','NOT_APPLICABLE']
                    if kind=='invocation' and e['history_contains_non_i64']:ok=False
                else:ok=refusal_ok(r,e['expected_rule'])
            elif kind=='mutation':
                baseline=next(x for x in tables['BASELINE_RESULTS.jsonl'] if x['baseline_id']==e['baseline_id'])
                baseline_pass=baseline['verdict']=='PASS' and baseline['expected_rule']=='EXECUTE_EXACT'
                family=(r['first_failure'] or {}).get('reason_category')
                channel={'CANONICAL_SOURCE':'CANONICAL','CONSTANTS_INCONSISTENT':'CONSTANTS','ASSOCIATION_MISMATCH':'ASSOCIATION'}.get(family,'NONE')
                gate=status=='REFUSED' and zero(r) and channel!='NONE'
                if e['kind']=='ANNOTATION_FAULT':gate=gate and channel in ['CONSTANTS','ASSOCIATION']
                if e['kind']=='EQUIVALENT_CONTROL':gate=gate and channel=='CANONICAL'
                verdict=mutation_verdict(e['kind'],e['required_result'],baseline_pass,status,channel,gate)
                r.update(mutant_id=e['mutant_id'],base_case=e['base_case'],baseline_id=e['baseline_id'],baseline_pass=baseline_pass,kind=e['kind'],
                    invocation_id=e['mutant_invocation_id'],effective_bundle_record_sha256=sha(canonical(e['effective_files'])),
                    actual_disposition='NOT_RUN' if not event or status=='NOT_RUN' else 'COMPLETE' if status=='RESULT' and a['triple'][0]=='0' else 'FAILED' if status=='RESULT' else 'REFUSED' if status=='REFUSED' else 'INFRASTRUCTURE_FAILURE',
                    raw_triple=triple(a['triple']) if status=='RESULT' else None,H_match='NOT_RUN',B_explicit_match='NOT_RUN',B_compressed_match='NOT_RUN',
                    detection_channel=channel,g64_comparison=e['g64_reopened_comparison'])
                assert e['base_invocation'][3:]==e['mutant_invocation'][3:] and baseline['x']==e['base_invocation'][3] and baseline['original_K']==e['base_invocation'][4][1]
                if status=='RESULT':
                    # No admission bypass. Unexpected execution is already a gate failure.
                    # Frozen paired oracles apply only to the same effective request.
                    if r['actual_input_hashes']['request.json']==baseline['request_id']:
                        r['H_match']='MATCH' if r['raw_triple']==baseline['raw_triple'] else 'MISMATCH'
                        r['B_explicit_match']=r['H_match'];r['B_compressed_match']='NOT_APPLICABLE'
                    else:r['mismatch_ids'].append(mismatch(kind,key,'effective-request oracles','separately bound unchanged adapters','NOT_RUN','unexpected admitted changed request has no separately frozen oracle adapter'))
                if status=='RESULT' and (r['H_match']=='MISMATCH' or r['B_explicit_match']=='MISMATCH'):r['detection_channel']='ORACLE_ONLY'
                ok=verdict==e['required_result'];r['verdict']=verdict
            else:
                native=a.get('native');injected=a.get('injected',True)
                if native:
                    a=native;success=a.get('status')=='RESULT';answer='Failed' if success and a['triple'][0]=='1' else 'OTHER'
                    # common() already projected this decoder witness's own actual report.
                else:answer=event['actual'].get('actual_decoder_result','OTHER') if event else 'NOT_RUN'
                k=decimal(event['actual']['context_K']) if event and 'context_K' in event['actual'] else e['original_K']
                r.update(control_id=e['control_id'],input_triple=e['input_triple'],original_K=e['original_K'],actual_context_K=k,injected=injected,
                    expected_decoder_result=e['correct_decoder'],actual_decoder_result=answer,
                    unchanged_decoder_source_sha256=BINDING['decoder_source_sha256'])
                if injected and event:
                    for stage in r['stages']:
                        if stage['stage']=='decode':stage.update(status='REFUSED' if answer=='InvalidResult' else 'PASS',reason='actual decode_report using receiver-owned InvocationContext original K',raw_refs=[rawref])
                ok=answer==e['correct_decoder'] and k==e['original_K'] and (not native or triple(a.get('triple',[]))==e['input_triple']) and (not injected or not r['published'])
                for ledger_stage in r['stages']:
                    if injected and ledger_stage['stage'] in ['link','account','initialize','execute','cleanup','terminal']:
                        ledger_stage.update(status='NOT_APPLICABLE',reason='direct decoder data control; no linked interpreter environment is allocated',raw_refs=[])
                    if ledger_stage['stage']=='oracle_compare':
                        ledger_stage.update(status='NOT_RUN' if not event else 'PASS' if ok else 'REFUSED',reason='no native decoder record' if not event else 'comparison with frozen decoder control and receiver-owned original K',raw_refs=[rawref] if event else [])
            if kind!='mutation':r['verdict']='PASS' if ok and event else 'NOT_RUN' if not event or status=='NOT_RUN' else 'FAIL'
            r['verdict_claim']='INFERENCE'
            if not ok:r['mismatch_ids'].append(mismatch(kind,key,'frozen disposition',e.get('expected_rule',e.get('required_result',e.get('correct_decoder'))),r.get('verdict'),'actual first status/result does not meet the frozen rule'))
            if r['first_failure'] and r['first_failure']['reason_category']=='OTHER':
                r['mismatch_ids'].append(mismatch(kind,key,'raw-code mapping','exact predicate mapping',r['first_failure']['raw_code'],'unmapped raw code stays OTHER and fails the row'));r['verdict']='INCONCLUSIVE' if kind=='mutation' else 'FAIL'
            definition=kind+'_result';validate(SCHEMA[definition],r)
            result.append(r)
        tables[{'request':'REQUEST','invocation':'INVOCATION','baseline':'BASELINE','mutation':'MUTATION','decoder':'DECODER'}[kind]+'_RESULTS.jsonl']=result
    # Complete joint selection (including zeros) and all marginals, from frozen data.
    req_results=tables['REQUEST_RESULTS.jsonl'];inv_results=tables['INVOCATION_RESULTS.jsonl']
    inv_by_req=defaultdict(list)
    for r in inv_results:inv_by_req[r['request_id']].append(r)
    def group(dimension,key,selected):
        rows=[r for req in selected for r in inv_by_req[req['request_id']]]
        g={k:context[k] for k in ['protocol_id','machinery_id','run_id']};g.update(claim='SOURCE',configuration=CONFIG,dimension=dimension,key=key,requests=len(selected),rows=len(rows))
        for f in SCHEMA['group_result']['required']:
            if f not in g:g[f]=0
        for r in rows:
            status=r['actual_disposition'];family=(r['first_failure']or{}).get('reason_category')
            if status=='COMPLETE':g['executed_complete']+=1
            elif status=='FAILED':g['executed_failed']+=1
            elif status=='REFUSED':
                f={'UNSUPPORTED_SCOPE':'refused_scope','UNSUPPORTED_OBSERVER':'refused_observer','UNSUPPORTED_TEMPLATE_ACYCLIC':'refused_acyclic','UNSUPPORTED_DOMAIN':'refused_domain'}.get(family,'unexpected_refusals');g[f]+=1
            elif status=='NOT_RUN':g['not_run_rows']+=1
            else:g['infrastructure_failures']+=1
            g['mismatches']+=len(r['mismatch_ids']);g['non_i64_history_rows']+=r['history_contains_non_i64'];g['non_i64_executed_rows']+=r['history_contains_non_i64'] and r['executed'];g['published_rows']+=r['published'];g['cleanup_failures']+=r['cleanup']=='FAIL';g['terminal_failures']+=r['terminal']=='FAIL'
        validate(SCHEMA['group_result'],g);return g
    groups=[]
    for e in table('EXPECTED_GROUPS.jsonl'):
        body=json.dumps(e['observer_body'],separators=(',',':'),ensure_ascii=True)
        selected=[r for r in req_results if (r['grammar'],r['model'],r['scope'][0],r['observer_body'])==(e['grammar'],e['model'],e['scope'],e['observer_body'])]
        g=group('grammar_model_scope_body',[e['grammar'],e['model'],e['scope'],body],selected)
        if (g['requests'],g['rows'])!=(e['requests'],e['rows']):mismatch('group',g['key'],'coverage',[e['requests'],e['rows']],[g['requests'],g['rows']],'joint frozen coverage')
        groups.append(g)
    for dim in ['grammar','model','scope','observer_body','observer_id']:
        def value(r):return r['scope'][0] if dim=='scope' else json.dumps(r[dim],separators=(',',':')) if dim=='observer_body' else r[dim]
        for key in sorted({value(r) for r in req_results}):groups.append(group(dim,[key],[r for r in req_results if value(r)==key]))
    groups.append(group('total',[],req_results));tables['GROUP_RESULTS.jsonl']=groups
    # Generic schema negatives for every emitted definition, then relational negatives.
    for name,rows in tables.items():
        definition=LAYOUT['jsonl_tables'][name]['definition']
        assert len(rows)==LAYOUT['jsonl_tables'][name]['per_configuration'],name
        keys=LAYOUT['jsonl_tables'][name]['key'];seen=set()
        for r in rows:
            validate(SCHEMA[definition],r)
            key=canonical([r[k] for k in keys]);assert key not in seen;seen.add(key)
            if 'stages'in r:assert [s['stage'] for s in r['stages']]==LAYOUT['stage_order']
        if rows:
            for label,mutation in [('missing-required',lambda v:v.pop(SCHEMA[definition]['required'][0])),('extra-field',lambda v:v.update(unexpected=True))]:
                bad=copy.deepcopy(rows[0]);mutation(bad)
                try:validate(SCHEMA[definition],bad)
                except ValueError:synthetics.append({'definition':definition,'negative':label,'rejected':True})
                else:raise AssertionError('synthetic invalid record accepted')
    def safety(r):
        if not r['executed'] and r.get('H_match')=='MATCH':raise ValueError('MATCH without execution')
        if r['published'] and (r['cleanup']!='PASS' or r['terminal']!='PASS'):raise ValueError('publication before cleanup/terminal')
        if r.get('actual_disposition')=='REFUSED' and not zero(r):raise ValueError('refusal after downstream calls')
    for name,rows in tables.items():
        for r in rows:
            if 'stages'in r:safety(r)
    baseline_test=next((r for r in inv_results if r['executed']),None)
    if baseline_test is None:
        baseline_test={'executed':True,'H_match':'MATCH','published':True,'cleanup':'PASS','terminal':'PASS','actual_disposition':'COMPLETE','linked':True,'counters':{'link_calls':1,'initialize_calls':1,'execute_calls':1,'publication_calls':1}}
    for label,mutation in [('MATCH-without-execution',lambda v:v.update(executed=False)),('publication-before-cleanup',lambda v:v.update(cleanup='NOT_RUN')),('refusal-with-link',lambda v:v.update(actual_disposition='REFUSED'))]:
        bad=copy.deepcopy(baseline_test);mutation(bad)
        try:safety(bad)
        except ValueError:synthetics.append({'definition':'invocation_result','negative':label,'rejected':True})
        else:raise AssertionError('synthetic unsafe record accepted')
    for label,arguments,required in [
        ('unrelated-resource-is-inconclusive',('DIFFERENTIAL_FAULT','DETECTED',True,'REFUSED','NONE',False),'INCONCLUSIVE'),
        ('failed-baseline-is-inconclusive',('DIFFERENTIAL_FAULT','DETECTED',False,'REFUSED','CANONICAL',True),'INCONCLUSIVE'),
        ('equivalent-escape-is-gate-failure',('EQUIVALENT_CONTROL','EQUIVALENT_CONTROL_PASS',True,'RESULT','NONE',False),'EQUIVALENT_CONTROL_GATE_FAILURE'),
        ('non-equivalent-escape-is-survivor',('DIFFERENTIAL_FAULT','DETECTED',True,'RESULT','NONE',False),'SURVIVOR')]:
        assert mutation_verdict(*arguments)==required
        synthetics.append({'definition':'mutation_result','negative':label,'rejected':True})
    save(OUT/'SELF_CHECKS.json',{'frozen_records_changed':False,'synthetic_negatives':synthetics,'all_rejected':True})
    after=snapshot(IMAGE);input_after={label:snapshot(root) for label,root in [('protocol',INPUT),('general',general),('slice',Path(os.environ['GQ_INPUT_DIR']))]}
    save(OUT/'SOURCE_AFTER.json',after);save(OUT/'INPUTS_AFTER.json',input_after)
    unchanged=after==read(OUT/'SOURCE_BEFORE.json') and input_after==read(OUT/'INPUTS_BEFORE.json')
    if not unchanged:mismatch('run','custody','source/input identity','unchanged','DRIFT','source or input identity changed during attempt','INVALID')
    for r in mismatches:validate(SCHEMA['mismatch'],r)
    tables['MISMATCHES.jsonl']=mismatches
    for name,rows in tables.items():jsonl(OUT/name,rows)
    mut_counts=Counter(r['verdict'] for r in tables['MUTATION_RESULTS.jsonl'])
    expected_mut={k:v for k,v in PASS['mutations_per_configuration'].items() if v}
    perconfig=len(PASS['configurations'])
    main_executed=sum(r['executed'] for r in inv_results);base_executed=sum(r['executed'] for r in tables['BASELINE_RESULTS.jsonl'])
    counts_ok=main_executed*perconfig==PASS['mandatory_devset_executions_total'] and base_executed*perconfig==PASS['mandatory_baseline_executions_total'] and dict(mut_counts)==expected_mut
    g64_cases={e['base_case'] for e in expects['mutation'] if e['g64_reopened_comparison']}
    g64_mutants=sum(r['g64_comparison'] for r in tables['MUTATION_RESULTS.jsonl'])
    g64_baselines=sum(r['executed'] for r in tables['BASELINE_RESULTS.jsonl'] if r['base_case']in g64_cases)
    anchor=[r for r in inv_results if r['grammar']==PASS['fixed_minimum_positive_grammar']]
    anchor_pass=all(r['verdict']=='PASS' for r in anchor) and sum(r['executed'] for r in anchor)==PASS['h01_execute_per_configuration']
    counts_ok=counts_ok and anchor_pass and g64_mutants==PASS['g64_mutations_per_configuration'] and g64_baselines==PASS['g64_baseline_executions_per_configuration']
    rows_ok=all(r['verdict']=='PASS' for name in ['REQUEST_RESULTS.jsonl','INVOCATION_RESULTS.jsonl','BASELINE_RESULTS.jsonl','DECODER_RESULTS.jsonl'] for r in tables[name])
    data_pass=rows_ok and counts_ok and not mismatches and unchanged
    verdict={'claim':'INFERENCE','configuration':CONFIG,'protocol_id':PROTOCOL,'run_id':context['run_id'],
        'configuration_data_verdict':'PASS' if data_pass else 'FAIL','overall_protocol_status':'PARTIAL',
        'reasons':context['missing_prerequisites']+['one configuration captured; full PASS requires '+', '.join(PASS['configurations'])],
        'table_rows':{name:len(v) for name,v in tables.items()},'main_executions':main_executed,'baseline_executions':base_executed,
        'mutation_dispositions':dict(mut_counts),'source_and_inputs_unchanged':unchanged,'schema_validation':'PASS',
        'fixed_anchor':{'grammar':PASS['fixed_minimum_positive_grammar'],'passed_supported_domain_panel_and_declared_negatives':anchor_pass},
        'g64_baselines':g64_baselines,'g64_mutations':g64_mutants,
        'synthetic_negative_records_rejected':len(synthetics),'mismatches':len(mismatches),'end_utc':now(),
        'missing_required_single_records':['MACHINERY_LOCK_CORE.json','RUN_BINDING.json'] if not context['lock_supplied'] else ['RUN_BINDING.json: combined independent-run finalization remains with owning runner']}
    save(OUT/'CONFIGURATION_VERDICT.json',verdict)
    save(OUT/'RAW_REASON_HISTOGRAM.json',dict(Counter((r['first_failure']or{}).get('raw_code','NO_FAILURE') for r in inv_results)))
    print('N05_FINAL',json.dumps(verdict,separators=(',',':')),flush=True)

if MODE=='preflight':preflight()
elif MODE=='finalize':finalize()
elif MODE=='capture-regression':finish_capture_integer_regression()
elif MODE=='row-regression':finish_row_regression()
else:raise ValueError('unknown mode')
