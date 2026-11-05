#!/usr/bin/env python3
"""Build per-module rows (REACHABILITY.json) and aggregates for the census report."""
import json, collections, os, subprocess, sys
sys.path.insert(0, os.path.dirname(__file__))
S = '/tmp/claude-0/-home-user-LoomLang/e7a03033-0ad0-5966-af14-03baf9156be1/scratchpad/'
REPO = '/home/user/LoomLang/'
inv = json.load(open(S + 'inventory.json'))
ic = json.load(open(S + 'analysis/items_class.json'))
files = json.load(open(S + 'analysis/files.json'))
mods = {m['id']: m for m in inv['modules']}
import importlib.util
spec = importlib.util.spec_from_file_location('join', S + 'analysis/join.py')

# reuse cfg logic without rerunning the whole join: minimal copy
import re
ALLF = {'categorical-egraph-pilot', 'matroid-selection-pilot', 'traversal-fusion-pilot', 'laminar-matroid-pilot',
        'heap-vector-pilot', 'loomlab-representation-pilot', 'loomlab-atomic-metric-pilot'}
def tokenize(s): return re.findall(r'"[^"]*"|[A-Za-z_][A-Za-z0-9_]*|[(),=]', s)
def parse(t, i=0):
    if t[i] in ('all', 'any', 'not') and i + 1 < len(t) and t[i + 1] == '(':
        k = t[i]; i += 2; a = []
        while t[i] != ')':
            n, i = parse(t, i); a.append(n)
            if t[i] == ',': i += 1
        return (k, a), i + 1
    if i + 2 < len(t) and t[i + 1] == '=': return ('kv', t[i], t[i + 2].strip('"')), i + 3
    return ('flag', t[i]), i + 1
def ev(n, c):
    k = n[0]
    if k == 'all': return all(ev(a, c) for a in n[1])
    if k == 'any': return any(ev(a, c) for a in n[1])
    if k == 'not': return not ev(n[1][0], c)
    if k == 'flag': return n[1] in c['flags']
    if n[1] == 'feature': return n[2] in c['features']
    return c['kv'].get(n[1]) == n[2]
def mk(test, allf, m2=False):
    f = {'unix', 'debug_assertions'} | ({'test'} if test else set()) | ({'loom_c4_m2_link'} if m2 else set())
    return {'flags': f, 'features': ALLF if allf else set(), 'kv': {'target_pointer_width': '64', 'target_os': 'linux',
            'target_arch': 'x86_64', 'target_env': 'gnu', 'target_family': 'unix'}}
CF = {'default': mk(False, False), 'default_test': mk(True, False), 'all_features': mk(False, True),
      'all_features_test': mk(True, True), 'all_features_test_m2': mk(True, True, True)}
def chain(mid):
    out = []
    while mid is not None:
        out += mods[mid]['cfgs']; mid = mods[mid]['parent']
    return out
def compiled(mid, key):
    return all(c.startswith('cfg_attr:') or ev(parse(tokenize(c))[0], CF[key]) for c in chain(mid))

# file -> first file-module
file_mod = {}
for m in inv['modules']:
    if not m['inline'] and m['resolved'] and m['file'] not in file_mod:
        file_mod[m['file']] = m
included_into = {inc[0]: inc for inc in inv['included']}
inline_by_file = collections.defaultdict(list)
for m in inv['modules']:
    if m['inline']:
        inline_by_file[m['file']].append(m)

PROD = ('prod_runnable', 'prod_api_static')
TESTONLY = ('test_only', 'integration_or_example')
DEADC = ('dead', 'pub_surface_only')
FEAT = ('feature_prod_runnable', 'feature_prod_api_static', 'feature_integration_or_example', 'feature_test_only',
        'feature_pub_surface_only', 'feature_dead')
ORDER = ['prod_runnable', 'prod_api_static', 'prod_kept_by_used_static', 'integration_or_example', 'test_only', 'pub_surface_only', 'dead',
         'feature_prod_runnable', 'feature_prod_api_static', 'feature_integration_or_example', 'feature_test_only',
         'feature_pub_surface_only', 'feature_dead', 'special_cfg', 'test_code']

def area_of(f):
    p = f.split('/')
    if len(p) >= 3 and p[1] in ('compiler', 'lir', 'codegen', 'pcg', 'loomlab'):
        base = p[2][:-3] if p[2].endswith('.rs') else p[2]
        return '/'.join(p[:2] + [base])
    return '/'.join(p[:2]).replace('.rs', '')

rows = []
allrs = sorted(subprocess.check_output("cd %s && find src -name '*.rs'" % REPO, shell=True, text=True).split())
for f in allrs:
    n = sum(1 for _ in open(REPO + f, errors='ignore'))
    m = file_mod.get(f)
    inc = included_into.get(f)
    if m is None and inc is not None:
        m = mods[inc[3]]
    row = {'file': f, 'lines': n, 'area': area_of(f)}
    if m is None:
        row.update({'module': None, 'class': 'not_compiled', 'simple': 'not_compiled',
                    'why': 'separate crate (src/external_tsp_checker has its own Cargo.toml)' if 'external_tsp_checker' in f
                    else 'no mod declaration or include! reaches this file', 'line_classes': {}, 'compiled_in': {}})
        rows.append(row); continue
    lc = files.get(f, {}).get('line_classes', {})
    comp = {k: compiled(m['id'], k) for k in CF}
    row['module'] = m['path'] if f not in included_into else m['path'] + ' (via include!)'
    row['declared_at'] = (f"{m['decl_file']}:{m['decl_line']}" if m.get('decl_file') else None) if f not in included_into \
        else f"{inc[1]}:{inc[2]} include!"
    row['module_cfgs'] = chain(m['id'])
    row['compiled_in'] = comp
    row['line_classes'] = lc
    row['inline_modules'] = [{'path': im['path'], 'lines': im['end_line'] - im['start_line'] + 1,
                              'cfgs': im['cfgs'], 'start_line': im['start_line']} for im in inline_by_file.get(f, [])]
    code = {k: v for k, v in lc.items() if k in ORDER}
    if not (comp['default'] or comp['all_features']):
        if comp['default_test'] or comp['all_features_test']:
            cls = 'test_code'
        elif comp['all_features_test_m2']:
            cls = 'test_code'  # needs --cfg loom_c4_m2_link as well as test
        else:
            cls = 'special_cfg'
    else:
        present = [k for k in ORDER if code.get(k, 0) > 0 and k != 'test_code']
        if present:
            cls = present[0]
        elif code.get('test_code'):
            cls = 'test_code_inline_only'
        else:
            cls = 'structure_only'
    row['class'] = cls
    simple = {'prod_runnable': 'production', 'prod_api_static': 'production_static_only',
              'prod_kept_by_used_static': 'production_inert_used_static',
              'integration_or_example': 'test_only', 'test_only': 'test_only', 'test_code': 'test_code',
              'test_code_inline_only': 'test_code', 'pub_surface_only': 'dead', 'dead': 'dead',
              'special_cfg': 'special_cfg', 'structure_only': 'structure'}.get(cls)
    if simple is None and cls.startswith('feature_'):
        simple = 'feature_pilot'
    row['simple'] = simple
    if not comp['default'] and comp['all_features']:
        row['features_needed'] = sorted({c for c in chain(m['id']) if 'feature' in c})
    rows.append(row)

# structure-only modules: inherit best class of children (files under the same dir stem)
best = {}
for r in rows:
    best[r['file']] = r['class']
for r in rows:
    if r['class'] == 'structure_only':
        stem = r['file'][:-3] if not r['file'].endswith('mod.rs') else r['file'][:-7]
        kids = [x['class'] for x in rows if x['file'].startswith(stem + '/') and x['class'] in ORDER]
        kids = [k for k in ORDER if k in kids]
        r['class_note'] = 'only mod declarations/use items; best child class: ' + (kids[0] if kids else 'none')

json.dump({'rows': rows}, open(S + 'analysis/rows.json', 'w'), indent=0)

# aggregates
tot = collections.Counter(); byclass_files = collections.Counter(); simple_lines = collections.Counter()
for r in rows:
    byclass_files[r['class']] += 1
    simple_lines[r['simple']] += r['lines']
    for k, v in r.get('line_classes', {}).items():
        tot[k] += v
print('files by module class', dict(byclass_files.most_common()))
print('physical lines by simple module class', dict(simple_lines.most_common()), sum(simple_lines.values()))
print('lines by line class', dict(tot.most_common()), sum(tot.values()))
area = collections.defaultdict(collections.Counter)
for r in rows:
    a = r['area']
    area[a]['_lines'] += r['lines']; area[a]['_files'] += 1
    for k, v in r.get('line_classes', {}).items():
        area[a][k] += v
    if r['class'] == 'not_compiled':
        area[a]['not_compiled'] += r['lines']
json.dump({a: dict(c) for a, c in area.items()}, open(S + 'analysis/areas.json', 'w'), indent=0)
