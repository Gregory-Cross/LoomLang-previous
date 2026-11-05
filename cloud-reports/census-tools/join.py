#!/usr/bin/env python3
"""Join rustc dead_code diagnostics from census build variants with the syn inventory.

Outputs analysis/items_class.json (per item) and analysis/files.json (per file / module rows).
"""
import json, re, collections, os, sys

S = '/tmp/claude-0/-home-user-LoomLang/e7a03033-0ad0-5966-af14-03baf9156be1/scratchpad/'
REPO = '/home/user/LoomLang/'
inv = json.load(open(S + 'inventory.json'))
mods = {m['id']: m for m in inv['modules']}
items = inv['items']

ALLF = {'categorical-egraph-pilot', 'matroid-selection-pilot', 'traversal-fusion-pilot', 'laminar-matroid-pilot',
        'heap-vector-pilot', 'loomlab-representation-pilot', 'loomlab-atomic-metric-pilot'}

# ---------------- cfg evaluation ----------------
def tokenize(s):
    return re.findall(r'"[^"]*"|[A-Za-z_][A-Za-z0-9_]*|[(),=]', s)

def parse(tokens, i=0):
    t = tokens[i]
    if t in ('all', 'any', 'not') and i + 1 < len(tokens) and tokens[i + 1] == '(':
        i += 2
        args = []
        while tokens[i] != ')':
            node, i = parse(tokens, i)
            args.append(node)
            if tokens[i] == ',':
                i += 1
        return (t, args), i + 1
    if i + 2 < len(tokens) and tokens[i + 1] == '=':
        return ('kv', t, tokens[i + 2].strip('"')), i + 3
    return ('flag', t), i + 1

def evaluate(node, cfg):
    k = node[0]
    if k == 'all':
        return all(evaluate(a, cfg) for a in node[1])
    if k == 'any':
        return any(evaluate(a, cfg) for a in node[1])
    if k == 'not':
        return not evaluate(node[1][0], cfg)
    if k == 'flag':
        return node[1] in cfg['flags']
    if k == 'kv':
        key, val = node[1], node[2]
        if key == 'feature':
            return val in cfg['features']
        return cfg['kv'].get(key) == val
    raise ValueError(node)

def cfg_true(cfgstr, cfg):
    if cfgstr.startswith('cfg_attr:'):
        return True
    toks = tokenize(cfgstr)
    node, _ = parse(toks)
    return evaluate(node, cfg)

def make_cfg(test, allf, m2=False):
    flags = {'unix', 'debug_assertions'}
    if test:
        flags.add('test')
    if m2:
        flags.add('loom_c4_m2_link')
    return {'flags': flags, 'features': ALLF if allf else set(),
            'kv': {'target_pointer_width': '64', 'target_os': 'linux', 'target_arch': 'x86_64', 'target_env': 'gnu',
                   'target_family': 'unix'}}

CONFIGS = {'def': make_cfg(False, False), 'def_test': make_cfg(True, False), 'all': make_cfg(False, True),
           'all_test': make_cfg(True, True), 'all_test_m2': make_cfg(True, True, True)}

VARIANTS = {  # name -> config key
    'asis_def': 'def', 'main_def': 'def', 'pipe_def': 'def', 'run_def': 'def', 'pipe_def_test': 'def_test',
    'asis_all': 'all', 'pipe_all': 'all', 'integ_all': 'all', 'run_all': 'all', 'integ_all_test': 'all_test',
    'asis_all_test': 'all_test', 'integ_all_test_m2': 'all_test_m2',
    'run_def_nounused': 'def', 'run_all_nounused': 'all',
}

def chain_cfgs(mid):
    out = []
    while mid is not None:
        out += mods[mid]['cfgs']
        mid = mods[mid]['parent']
    return out

mod_chain = {mid: chain_cfgs(mid) for mid in mods}

def compiled(item, cfgkey):
    cfg = CONFIGS[cfgkey]
    for c in item['cfgs'] + mod_chain[item['module']]:
        if not cfg_true(c, cfg):
            return False
    return True

def requires_test(item):
    """True if the item is only compiled under cfg(test) (regardless of features)."""
    a = compiled(item, 'all_test_m2')
    b = compiled(item, 'all')
    c = compiled(item, 'all_test')
    return (a or c) and not b and not compiled(item, 'def') and not _compiled_nontest_m2(item)

def _compiled_nontest_m2(item):
    cfg = make_cfg(False, True, True)
    for c in item['cfgs'] + mod_chain[item['module']]:
        if not cfg_true(c, cfg):
            return False
    return True

# ---------------- diagnostics ----------------
LINTABLE = {'fn', 'struct', 'enum', 'union', 'trait', 'type', 'const', 'static', 'impl_fn', 'impl_const',
            'impl_type', 'macro_rules', 'trait_fn', 'trait_const', 'trait_type'}
by_file_line = collections.defaultdict(list)
for it in items:
    if it['kind'] in LINTABLE:
        by_file_line[(it['file'], it['ident_line'])].append(it)

def load_dead(variant):
    path = S + 'logs/' + variant + '.json'
    dead, unmatched = set(), collections.Counter()
    if not os.path.exists(path):
        return None, None
    for line in open(path):
        m = json.loads(line)
        if m.get('reason') != 'compiler-message' or m['target']['name'] != 'Loom':
            continue
        msg = m['message']
        code = (msg.get('code') or {}).get('code')
        if code not in ('dead_code', 'unused_macros'):
            continue
        text = msg['message']
        names = re.findall(r'`([^`]+)`', text)
        for sp in msg['spans']:
            if not sp['is_primary']:
                continue
            key = (sp['file_name'], sp['line_start'])
            cands = by_file_line.get(key, [])
            if len(cands) > 1:
                c2 = [c for c in cands if c['name'] in names]
                cands = c2 or cands
            if cands:
                for c in cands:
                    dead.add(c['id'])
            else:
                if 'field' in text or 'variant' in text:
                    unmatched['member(field/variant)'] += 1
                else:
                    unmatched['unmatched:' + text.split('`')[0].strip()] += 1
    return dead, unmatched

dead_sets, unmatched_all = {}, {}
for v in VARIANTS:
    d, u = load_dead(v)
    if d is not None:
        dead_sets[v] = d
        unmatched_all[v] = dict(u)

# ---------------- per-item liveness ----------------
by_id = {it['id']: it for it in items}
# self-type resolution for impl blocks and trait-impl members
type_items = collections.defaultdict(list)
for it in items:
    if it['kind'] in ('struct', 'enum', 'union', 'type', 'trait'):
        type_items[it['name']].append(it)

def last_seg(ty):
    ty = re.sub(r'<.*', '', ty or '').strip()
    ty = ty.replace('&', '').replace('mut ', '').strip()
    return ty.split('::')[-1].strip()

def resolve_self(it):
    name = last_seg(it.get('self_ty'))
    cands = type_items.get(name, [])
    same_mod = [c for c in cands if c['module'] == it['module']]
    if same_mod:
        return same_mod[0]
    same_file = [c for c in cands if c['file'] == it['file']]
    if same_file:
        return same_file[0]
    if len(cands) == 1:
        return cands[0]
    return None

def state(it, v):
    """'absent' | 'dead' | 'live' for item under variant v."""
    if not compiled(it, VARIANTS[v]):
        return 'absent'
    k = it['kind']
    if k in LINTABLE and not (k.startswith('impl_') and it.get('trait_')):
        return 'dead' if it['id'] in dead_sets[v] else 'live'
    if k == 'impl' or (k.startswith('impl_') and it.get('trait_')):
        # attach to self type (and trait for trait impls)
        owner = resolve_self(it if k == 'impl' else by_id[it['parent_item']])
        if k.startswith('impl_') and it['kind'] in LINTABLE and not it.get('trait_'):
            return 'dead' if it['id'] in dead_sets[v] else 'live'
        if owner is not None and owner['id'] in dead_sets[v]:
            return 'dead'
        if k == 'impl':
            # an inherent impl block whose every member is dead is dead
            members = [x for x in children[it['id']] if x['kind'] in LINTABLE]
            if members and not it.get('trait_') and all(x['id'] in dead_sets[v] for x in members):
                return 'dead'
        return 'live'
    return 'other'

children = collections.defaultdict(list)
for it in items:
    if it['parent_item'] is not None:
        children[it['parent_item']].append(it)

V_ORDER = list(dead_sets.keys())

def classify(it):
    st = {v: state(it, v) for v in V_ORDER}
    if it['kind'] in ('use', 'extern_crate', 'mod', 'macro_call', 'other', 'foreign_mod'):
        if it['kind'] == 'mod' and requires_test(it):
            return 'test_code', st
        return 'structure', st
    if requires_test(it) or it['is_test']:
        return 'test_code', st
    if it['kind'] == 'macro_rules':
        # rustc counts a macro as used when any compiled code expands it, even code that never runs,
        # so a macro definition's liveness says nothing about runtime reachability.
        if st.get('asis_def') == 'dead' or st.get('asis_all') == 'dead':
            return 'dead', st
        return 'structure', st
    g = st.get
    if g('run_def') == 'live':
        if g('run_def_nounused') == 'dead':
            return 'prod_kept_by_used_static', st
        return 'prod_runnable', st
    if g('pipe_def') == 'live':
        return 'prod_api_static', st
    if g('main_def') == 'live':
        return 'prod_runnable', st
    default_compiled = g('asis_def') != 'absent'
    if default_compiled:
        if g('integ_all') == 'live':
            return 'integration_or_example', st
        if g('pipe_def_test') == 'live' or g('integ_all_test') == 'live' or g('integ_all_test_m2') == 'live':
            return 'test_only', st
        if g('asis_def') == 'live':
            return 'pub_surface_only', st
        return 'dead', st
    # feature- or special-cfg-only
    if g('asis_all') != 'absent':
        if g('run_all') == 'live':
            if g('run_all_nounused') == 'dead':
                return 'prod_kept_by_used_static', st
            return 'feature_prod_runnable', st
        if g('pipe_all') == 'live':
            return 'feature_prod_api_static', st
        if g('integ_all') == 'live':
            return 'feature_integration_or_example', st
        if g('integ_all_test') == 'live' or g('integ_all_test_m2') == 'live':
            return 'feature_test_only', st
        if g('asis_all') == 'live':
            return 'feature_pub_surface_only', st
        return 'feature_dead', st
    return 'special_cfg', st

cls = {}
states = {}
for it in items:
    c, st = classify(it)
    cls[it['id']] = c
    states[it['id']] = st

# ---------------- line attribution ----------------
file_lines = {}
for m in mods.values():
    if not m['inline'] and m['resolved']:
        file_lines[m['file']] = m['end_line']
for inc in inv['included']:
    file_lines[inc[0]] = sum(1 for _ in open(REPO + inc[0], errors='ignore'))

items_by_file = collections.defaultdict(list)
seen = set()
for it in items:
    key = (it['file'], it['start_line'], it['end_line'], it['kind'], it['name'])
    if key in seen:
        continue  # file compiled twice (oracle.rs): count once
    seen.add(key)
    items_by_file[it['file']].append(it)

RANK = ['prod_runnable', 'prod_api_static', 'integration_or_example', 'test_only', 'pub_surface_only', 'dead',
        'feature_prod_runnable', 'feature_prod_api_static', 'feature_integration_or_example', 'feature_test_only',
        'feature_pub_surface_only', 'feature_dead', 'special_cfg', 'test_code', 'structure']

file_rows = {}
for f, n in file_lines.items():
    owner = [None] * (n + 2)
    span = [10**9] * (n + 2)
    for it in items_by_file.get(f, []):
        ext = it['end_line'] - it['start_line']
        for ln in range(max(1, it['start_line']), min(n, it['end_line']) + 1):
            if ext < span[ln]:
                span[ln] = ext
                owner[ln] = it
    counts = collections.Counter()
    for ln in range(1, n + 1):
        it = owner[ln]
        if it is None:
            counts['unattributed'] += 1
        else:
            c = cls[it['id']]
            if c == 'structure' and it['kind'] == 'mod':
                c = 'structure'
            counts[c] += 1
    file_rows[f] = {'file': f, 'lines': n, 'line_classes': dict(counts)}

out = {'variants': V_ORDER, 'unmatched': unmatched_all,
       'item_class_counts': dict(collections.Counter(cls.values())),
       'dead_counts': {v: len(s) for v, s in dead_sets.items()}}
json.dump({'items': [{'id': it['id'], 'file': it['file'], 'kind': it['kind'], 'name': it['name'],
                      'start': it['start_line'], 'end': it['end_line'], 'class': cls[it['id']],
                      'states': states[it['id']]} for it in items], 'meta': out},
          open(S + 'analysis/items_class.json', 'w'))
json.dump(file_rows, open(S + 'analysis/files.json', 'w'))
print(json.dumps(out, indent=1))
tot = collections.Counter()
for r in file_rows.values():
    tot.update(r['line_classes'])
print('LINES by class', sum(tot.values()), dict(tot.most_common()))
