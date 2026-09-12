"""New finite mathematical probe, not recovered code or Loom conformance.
Carrier [-4,3]. Canonical summaries preserve only final value/common overflow.
Python standard library. No repository modifications, no network.
"""
from collections import deque
from itertools import product
import json
import hashlib
from pathlib import Path

if not __debug__:
    raise SystemExit("Run without -O; this reference experiment uses assertions.")

L, U = -4, 3
C = tuple(range(L, U + 1))
O = None
IDENTITY = (L, U, 0)

def action(s, x):
    if s is None:
        return None
    a, b, d = s
    return x + d if a <= x <= b else None

def compose(a, b):
    if a is None or b is None:
        return None
    lo = max(a[0], b[0] - a[2])
    hi = min(a[1], b[1] - a[2])
    return None if lo > hi else (lo, hi, a[2] + b[2])

def direct(word, x):
    for d in word:
        x += d
        if x < L or x > U:
            return None
    return x

def repeat(s, n):
    assert n >= 0
    if n == 0:
        return IDENTITY
    if s is None:
        return None
    a, b, d = s
    if d == 0:
        return s
    # Decide failure before computing any large displacement.
    if n > 1 + (b-a)//abs(d):
        return None
    shift = (n-1)*d
    return (a-min(0,shift), b-max(0,shift), n*d)

summaries = [None] + [(a,b,d) for a in C for b in C if a<=b
                      for d in range(L-a, U-b+1)]
assert len(summaries) == 205
index = {s:i for i,s in enumerate(summaries)}
tables = [tuple(action(s,x) for x in C) for s in summaries]
assert len(set(tables)) == len(summaries)

# Independent concrete exploration uses pointwise checked additions, not the
# summary formula. Each distinct table retains one generating source block.
start = tuple(C)
words = {start: ()}
queue = deque([start])
while queue:
    t = queue.popleft()
    for d in (-2,-1,0,1,2):
        out = tuple(None if x is None or not L <= x+d <= U else x+d for x in t)
        if out not in words:
            words[out] = words[t] + (d,)
            queue.append(out)
assert set(words) == set(tables)
for table, word in words.items():
    assert tuple(direct(word,x) for x in C) == table

pairs = comparisons = 0
mul = [[0]*len(summaries) for _ in summaries]
for i,a in enumerate(summaries):
    for j,b in enumerate(summaries):
        c = compose(a,b)
        assert c in index
        mul[i][j] = index[c]
        for x in C:
            y = action(a,x)
            expected = None if y is None else action(b,y)
            assert action(c,x) == expected
            comparisons += 1
        pairs += 1

associativity = 0
for i in range(len(summaries)):
    for j in range(len(summaries)):
        left_row = mul[mul[i][j]]
        right_row = mul[i]
        middle_row = mul[j]
        for k in range(len(summaries)):
            assert left_row[k] == right_row[middle_row[k]]
            associativity += 1

repeat_comparisons = 0
for s, table in zip(summaries, tables):
    word = words[table]
    for n in range(25):
        powered = repeat(s,n)
        assert powered in index
        for x in C:
            assert action(powered,x) == direct(word*n,x)
            repeat_comparisons += 1

# Same final-value/overflow summary does not preserve failure position.
def first_failure(word, x):
    for i,d in enumerate(word,1):
        x += d
        if x < L or x > U:
            return i
    return None
w1, w2 = (1,-1), (0,1,-1)
assert tuple(direct(w1,x) for x in C) == tuple(direct(w2,x) for x in C)
assert first_failure(w1,U) == 1 and first_failure(w2,U) == 2

print(json.dumps({
    'scope': 'NEW_FINITE_MATHEMATICAL_PROBE_NOT_LOOM_CONFORMANCE',
    'source_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    'carrier': [L,U], 'observations': 'final integer value or common overflow only',
    'status': 'PASS', 'canonical_summaries': len(summaries),
    'independently_reached_source_block_tables': len(words),
    'largest_retained_source_block_length': max(map(len,words.values())),
    'ordered_compositions': pairs, 'pointwise_composition_checks': comparisons,
    'associativity_triples': associativity,
    'direct_repeated_block_checks': repeat_comparisons,
    'repetition_counts_tested': [0,24],
    'failure_location_counterexample': {'blocks':[w1,w2], 'input':U,
                                       'failure_steps':[1,2]},
    'no_historical_programs_or_compiler_tested': True
},indent=2))
