"""SOURCE: streamed PB9 count/order audit, never whole Rust/G2 admission.

The source name index orders (parent numeric index, string-before-number,
UTF-8 bytes or u64 value). Inversion counts equal sorted-vector movement.
Only name keys, six reference target counters and group occurrences survive
each line. No expression arena or whole JSON DOM is retained.
"""
from array import array
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import time

EXPR = re.compile(rb'^\{"ie":([0-9]+),"([A-Za-z0-9_]+)":')
SIMPLE = {b'bvar', b'sort', b'app', b'lam', b'forallE', b'letE'}
U64 = (1 << 64) - 1


def checked(n):
    if not 0 <= n <= U64: raise ValueError('u64 arithmetic overflow')
    return n


def movement(keys):
    """Exact inversions in O(n log n); duplicates refuse, no giant insert_at."""
    ordered = sorted(keys)
    if any(a == b for a,b in zip(ordered,ordered[1:])): raise ValueError('duplicate index key')
    ranks = {key:i+1 for i,key in enumerate(ordered)}
    tree = array('I',[0]) * (len(keys)+1)
    moved = 0
    for seen,key in enumerate(keys):
        pos = ranks[key]; p = pos; below = 0
        while p:
            below += tree[p]; p -= p & -p
        moved = checked(moved + seen - below)
        while pos < len(tree):
            tree[pos] += 1; pos += pos & -pos
    return moved


def small_trace(keys):
    """Independent literal binary search and vector insert for bounded fixtures."""
    ordered = []; moved = probes = comparison = stored_text = 0
    for key in keys:
        low,high = 0,len(ordered)
        while low < high:
            middle = low + (high-low)//2; old = ordered[middle]; probes += 1
            if isinstance(key,tuple):
                kw = lambda k: 5+len(k[2]) if k[1] == 0 else 13
                comparison += kw(old)+kw(key)
                stored_text += len(old[2]) if old[1] == 0 else 0
            else: comparison += 8
            if old == key: raise ValueError('duplicate index key')
            if old < key: low = middle+1
            else: high = middle
        moved += len(ordered)-low; ordered.insert(low,key)
    return {'movements':moved,'probes':probes,'comparison_bytes':comparison,'stored_text_read':stored_text}


def scan(path, expected_sha256, expected_bytes, progress=None):
    path = Path(path); before = path.stat()
    if before.st_size != expected_bytes: raise ValueError('fixture length drift')
    h = hashlib.sha256(); began = time.monotonic()
    counts = Counter(names=1,levels=1,exprs=0,decls=0,types=0,ctors=0,recs=0,rules=0,children=0,text=0,declared=0)
    tags = Counter(); refs = {r:Counter() for r in ['ExpressionConstant','ProjectionOwner','AllGroup','ConstructorOwner','ConstructorList','RecursorRule']}
    keys = []; declared = []; groups = []
    raw_bytes = longest = records = metadata = metadata_members = key_probes = key_compare_bytes = key_text = 0
    max_metadata_bytes = 0
    def children(node):
        if isinstance(node,dict):
            for name,value in node.items():
                if name in ['levelParams','all','ctors','us'] and isinstance(value,list) and all(type(x) is int for x in value):
                    counts['children'] += len(value)
                elif name not in ['data']: children(value)
        elif isinstance(node,list):
            for item in node: children(item)
    def group(body,record):
        for pos,target in enumerate(body.get('all',[])):
            refs['AllGroup'][target] += 1; groups.append((record,body['name'],target,pos))
    with path.open('rb',buffering=1024*1024) as f:
        for line in f:
            records += 1; h.update(line); raw_bytes += len(line)
            if not line.endswith(b'\n') or b'\r' in line: raise ValueError('non-LF framing')
            longest = max(longest,len(line)-1)
            match = EXPR.match(line)
            if match and match[2] in SIMPLE:
                if int(match[1]) != counts['exprs']: raise ValueError('expression index drift')
                counts['exprs'] += 1; tags[match[2].decode()] += 1
            else:
                obj = json.loads(line)
                if 'in' in obj:
                    if obj['in'] != counts['names']: raise ValueError('name index drift')
                    counts['names'] += 1
                    if 'str' in obj:
                        node = obj['str']; value = node['str'].encode('utf-8'); key = (node['pre'],0,value)
                        counts['text'] += len(value); tags['str'] += 1
                    else:
                        node = obj['num']; key = (node['pre'],1,node['i']); tags['num'] += 1
                    if not 0 <= key[0] < obj['in']: raise ValueError('name parent drift')
                    keys.append(key)
                elif 'il' in obj:
                    if obj['il'] != counts['levels']: raise ValueError('level index drift')
                    counts['levels'] += 1; tags[next(k for k in obj if k != 'il')] += 1
                elif 'ie' in obj:
                    if obj['ie'] != counts['exprs']: raise ValueError('expression index drift')
                    counts['exprs'] += 1; tag = next(k for k in obj if k != 'ie'); tags[tag] += 1; body = obj[tag]
                    if tag == 'const': refs['ExpressionConstant'][body['name']] += 1
                    elif tag == 'proj': refs['ProjectionOwner'][body['typeName']] += 1
                    elif tag in ['natVal','strVal']: counts['text'] += len(body.encode('utf-8'))
                    elif tag == 'mdata':
                        metadata += 1; data = body['data']; metadata_members += len(data)
                        key_bytes = [len(k.encode('utf-8')) for k in data]
                        key_probes += len(data)*(len(data)-1)//2
                        key_compare_bytes += max(0,len(data)-1)*sum(key_bytes)
                        key_text += sum(key_bytes)
                        max_metadata_bytes = max(max_metadata_bytes,len(line)-1)
                        # Captured S/D payloads are flat object/string members;
                        # richer inputs need a separately reviewed scan contract.
                        if not all(isinstance(v,str) for v in data.values()): raise ValueError('metadata scan contract: non-string member')
                    children(obj)
                elif 'meta' in obj:
                    tags['meta'] += 1
                    head = obj['meta']
                    counts['text'] += sum(len(head[a][b].encode('utf-8')) for a,b in [('exporter','name'),('exporter','version'),('format','version'),('lean','githash'),('lean','version')])
                else:
                    tag,body = next(iter(obj.items())); tags[tag] += 1; record = counts['decls']; counts['decls'] += 1
                    if tag == 'inductive':
                        for family in ['types','ctors','recs']:
                            counts[family] += len(body[family])
                            for part in body[family]:
                                declared.append(part['name']); group(part,record)
                                if family == 'types':
                                    for target in part['ctors']: refs['ConstructorList'][target] += 1
                                elif family == 'ctors': refs['ConstructorOwner'][part['induct']] += 1
                                else:
                                    counts['rules'] += len(part['rules'])
                                    for rule in part['rules']: refs['RecursorRule'][rule['ctor']] += 1
                    else:
                        if tag not in ['axiom','def','thm','opaque','quot']: raise ValueError('unknown declaration record')
                        declared.append(body['name']); group(body,record)
                    children(body)
            if records % 2_000_000 == 0 and progress: progress(records,raw_bytes)
    after = path.stat()
    if (before.st_size,before.st_mtime_ns) != (after.st_size,after.st_mtime_ns): raise ValueError('fixture changed while scanned')
    if raw_bytes != expected_bytes or h.hexdigest() != expected_sha256: raise ValueError('fixture digest drift')
    counts['declared'] = len(declared)
    if max(raw_bytes,*counts.values()) >= 1 << 32: raise ValueError('actual u32 source range/index bound exceeded')
    declared_set = set(declared)
    if len(declared_set) != len(declared): raise ValueError('duplicate declaration name')
    missing = [(r,n,c) for r,targets in refs.items() for n,c in targets.items() if n not in declared_set]
    missing_groups = [r for r in groups if r[2] not in declared_set]
    def name(index):
        parts = []
        while index:
            pre,kind,value = keys[index-1]
            parts.append({'tag':'str','value':value.decode('utf-8')} if kind == 0 else {'tag':'num','value':value})
            index = pre
            if len(parts) > 1024: raise ValueError('name path bound')
        return list(reversed(parts))
    named_audit = [{'record':rec,'owner_index':own,'target_index':target,'position':pos,'role':'AllGroup','owner':name(own),'target':name(target)} for rec,own,target,pos in missing_groups]
    name_moved = movement(keys); declared_moved = movement(declared)
    probes_upper = sum(i.bit_length() for i in range(len(keys)))
    decl_probes_upper = sum(i.bit_length() for i in range(len(declared)))
    max_text = max((len(k[2]) for k in keys if k[1] == 0),default=0)
    max_key = max(13,5+max_text)
    comparison_upper = sum(i.bit_length()*((5+len(k[2]) if k[1] == 0 else 13)+max_key) for i,k in enumerate(keys))
    result = {'claim':'SOURCE streamed data/order counts; INFERENCE symbolic costs','path':str(path),'bytes':raw_bytes,'sha256':h.hexdigest(),'records':records,'max_line_bytes':longest,'counts':dict(counts),'wire_tags':dict(tags),'metadata':metadata,'metadata_string_members':metadata_members,'max_metadata_line_bytes':max_metadata_bytes,'references':{k:{'occurrences':sum(v.values()),'distinct_targets':len(v)} for k,v in refs.items()},'missing_reference_counts':{'distinct':len({n for _,n,_ in missing}),'occurrences':sum(c for _,_,c in missing),'AllGroup_distinct':len({r[2] for r in missing_groups}),'AllGroup_occurrences':len(missing_groups)},'group_missing_rows':named_audit,'name_index':{'order':'parent numeric index, string before number, UTF8 bytes/u64 value; source.rs::order','insertions':len(keys),'exact_movements':name_moved,'exact_shift_read_bytes':4*name_moved,'exact_insert_and_shift_output_bytes':4*(len(keys)+name_moved),'exact_insert_and_shift_work':len(keys)+name_moved,'probes_upper':probes_upper,'compare_bytes_upper':comparison_upper,'stored_text_read_upper':probes_upper*max_text,'max_segment_text_bytes':max_text},'declared_index':{'order':'type/ctor/rec fixed traversal then numeric name index; source.rs::decl_record/declare','insertions':len(declared),'exact_movements':declared_moved,'exact_shift_read_bytes':4*declared_moved,'exact_insert_and_shift_output_bytes':4*(len(declared)+declared_moved),'exact_insert_and_shift_work':len(declared)+declared_moved,'probes_upper':decl_probes_upper,'compare_bytes_upper':8*decl_probes_upper},'metadata_key_workspace_two_pass_costs':{'key_entry_reads':2*key_probes,'key_compared_and_read_bytes':2*key_compare_bytes,'decoded_key_copy_bytes':2*key_text,'key_writes':2*metadata_members},'source_linear_bulk_costs':{'R_base':4*raw_bytes,'H_base':raw_bytes,'W_scan_decode_base':3*raw_bytes,'meaning':'hash+scan+two token passes; excludes recognition, scalar read/write, metadata frame/key operations, name probes and insertions, census/query/receipt and caller IO'},'wall_seconds':time.monotonic()-began,'scope':'Not full grammar validation, G3 admission, full G2 decode, normalization, semantic/profile or capacity qualification. Fast simple-expression tag scan deliberately retains no expression graph. Actual immutable digest guards the reference set.'}
    if len(keys) <= 2000:
        result['name_index']['bounded_literal_trace'] = small_trace(keys)
        result['declared_index']['bounded_literal_trace'] = small_trace(declared)
        assert result['name_index']['bounded_literal_trace']['movements'] == name_moved
        assert result['declared_index']['bounded_literal_trace']['movements'] == declared_moved
    return result


def main():
    p = argparse.ArgumentParser(); p.add_argument('--input',required=True);p.add_argument('--sha256',required=True);p.add_argument('--bytes',type=int,required=True);p.add_argument('--output',required=True)
    a = p.parse_args(); target = Path(a.output)
    if target.exists(): raise ValueError('fresh output required')
    result = scan(a.input,a.sha256,a.bytes,lambda rows,n:print(f'SOURCE: streamed {rows} rows / {n} bytes',flush=True))
    target.parent.mkdir(parents=True,exist_ok=True)
    target.write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8',newline='\n')
    print(json.dumps({'claim':'SOURCE','scan':'PASS','bytes':result['bytes'],'name_movements':result['name_index']['exact_movements'],'wall_seconds':result['wall_seconds']}))


if __name__ == '__main__': main()
