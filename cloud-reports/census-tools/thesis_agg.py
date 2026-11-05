#!/usr/bin/env python3
"""Aggregate per-file line classes by thesis dimension. Mapping: longest matching path prefix wins."""
import json, collections, sys
S = '/tmp/claude-0/-home-user-LoomLang/e7a03033-0ad0-5966-af14-03baf9156be1/scratchpad/'
rows = json.load(open(S + 'analysis/rows.json'))['rows']
MAP = json.load(open(S + 'analysis/thesis_map.json'))  # {prefix: dimension}

def dim_of(f):
    best, bl = 'unmapped', -1
    for p, d in MAP.items():
        if (f == p or f.startswith(p.rstrip('/') + '/') or f.startswith(p.rstrip('.rs') + '/') or f == p + '.rs'
                or f.startswith(p)) and len(p) > bl:
            best, bl = d, len(p)
    return best

GROUP = {
    'prod_runnable': 'runnable', 'prod_api_static': 'static_only', 'prod_kept_by_used_static': 'used_static_only',
    'integration_or_example': 'tests_or_examples', 'test_only': 'tests_or_examples', 'test_code': 'test_code',
    'dead': 'dead', 'pub_surface_only': 'dead',
    'feature_prod_runnable': 'pilot', 'feature_prod_api_static': 'pilot', 'feature_integration_or_example': 'pilot',
    'feature_test_only': 'pilot', 'feature_pub_surface_only': 'pilot', 'feature_dead': 'pilot',
    'special_cfg': 'other', 'structure': 'other', 'unattributed': 'other',
}
T = collections.defaultdict(collections.Counter)
unm = collections.Counter()
for r in rows:
    d = dim_of(r['file'])
    if d == 'unmapped':
        unm[r['file']] += r['lines']
    if r['class'] == 'not_compiled':
        T[d]['not_compiled'] += r['lines']
    for k, v in r.get('line_classes', {}).items():
        T[d][GROUP.get(k, 'other')] += v
    T[d]['_total'] += r['lines']
cols = ['runnable', 'static_only', 'used_static_only', 'tests_or_examples', 'test_code', 'pilot', 'dead', 'not_compiled', 'other']
print('| Dimension | Total | ' + ' | '.join(cols) + ' |')
print('|---|' + '---:|' * (len(cols) + 1))
for d, c in sorted(T.items(), key=lambda kv: -kv[1]['_total']):
    print(f"| {d} | {c['_total']:,} | " + ' | '.join(f"{c.get(k, 0):,}" for k in cols) + ' |')
tot = collections.Counter()
for c in T.values():
    tot.update(c)
print(f"| total | {tot['_total']:,} | " + ' | '.join(f"{tot.get(k, 0):,}" for k in cols) + ' |')
if unm:
    print('UNMAPPED', sum(unm.values()), list(unm.items())[:20], file=sys.stderr)
json.dump({d: dict(c) for d, c in T.items()}, open(S + 'analysis/thesis_table.json', 'w'), indent=1)
