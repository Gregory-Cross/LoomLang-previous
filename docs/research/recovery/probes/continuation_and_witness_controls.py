"""CORE9-R1 supplemental finite math controls; not Loom execution or conformance.

Run with Python 3.10+ standard library, assertions enabled, in this directory.
The supplied constructive_controls.py remains unchanged.
"""
from itertools import product
import json
from constructive_controls import build, update, measure


def continuation_controls():
    lo, hi = -4, 3
    intervals = [(a, b) for a in range(lo, hi+1) for b in range(a, hi+1)]
    # All nonempty canonical successful affine summaries whose outputs stay in
    # the carrier, plus one always-overflow summary. No claim of source recovery.
    summaries = [None] + [(a, b, delta) for a, b in intervals
                        for delta in range(lo-a, hi-b+1)]
    checks = 0
    for summary, (c, d), x in product(summaries, intervals, range(lo, hi+1)):
        if summary is None:
            direct = admitted = False
        else:
            a, b, delta = summary
            direct = a <= x <= b and c <= x+delta <= d
            admitted = max(a, c-delta) <= x <= min(b, d-delta)
        assert direct == admitted
        checks += 1
    def run(x):
        for delta in (2, -1):
            x += delta
            if not lo <= x <= hi: return None
        return x
    outcomes = {x: run(x) for x in range(lo, hi+1)}
    assert outcomes[0] == 1 and outcomes[-2] == -1 and outcomes[2] is None
    assert [x for x,y in outcomes.items() if y is not None and y >= 0] == [-1,0,1]
    # Nonempty success and requested target may still have empty intersection.
    assert max(-4, 3-0) > min(-2, 3-0)
    return dict(carrier=[lo,hi],summaries=len(summaries),target_intervals=len(intervals),
                point_checks=checks,derived_admissible_inputs=[-1,0,1],
                overflow_is_not_a_negative_precondition_result=True)


def witness_controls():
    c, d = (0,1), (2,3)
    strict_checks = 0
    for surrounding in product(range(-2,3),repeat=2):
        ct=[x+y for x,y in zip(c,surrounding)]
        dt=[x+y for x,y in zip(d,surrounding)]
        assert min(ct)<min(dt)
        strict_checks += 1
    # Different fixture: non-strict dominance and a stipulated tie order.
    c, d, surrounding = (0,1), (0,3), (0,100)
    costs={('C','red'):0,('D','red'):0,('C','blue'):101,('D','blue'):103}
    minimum=min(costs.values())
    winners={w for w,v in costs.items() if v==minimum}
    retained={w for w in costs if w[0]=='C'}
    assert winners=={('C','red'),('D','red')}
    assert min(costs[w] for w in retained)==minimum and not winners<=retained
    canonical=('D','red')  # Stated contract selects D/red over C/red.
    assert canonical in winners and canonical not in retained
    return dict(strict_surroundings=strict_checks,strict_D_never_optimal=True,
                tied_minimum=minimum,tied_D_lost=True,stipulated_canonical_lost=True)


def maintained_sortedness_controls():
    xs=tuple(range(1024)); old=build(xs)
    good, ng=update(old,512,511)
    bad, nb=update(old,512,-1)
    assert good.measure==measure(xs[:512]+(511,)+xs[513:]) and good.measure.ordered
    assert bad.measure==measure(xs[:512]+(-1,)+xs[513:]) and not bad.measure.ordered
    assert old.measure==measure(xs) and old.measure.ordered
    assert good.left is old.left and bad.left is old.left and ng==nb==11
    return dict(preserving_update_nodes=ng,breaking_update_nodes=nb,old_snapshot_preserved=True)


def enclosure_refinement_controls():
    # C=[0,4], D=[3,5] can describe either order; overlap is no refutation.
    assert 0<3 and 4>3
    coarse_c=(0,4); refined_c=(0,2); d=(3,5)
    assert coarse_c[0]<=refined_c[0]<=refined_c[1]<=coarse_c[1]
    assert not coarse_c[1]<=d[0] and refined_c[1]<d[0]
    # These are stipulated sound enclosures, not observations of a timing range.
    return dict(overlap_inconclusive=True,nested_certified_refinement_settles_order=True)


def singleton_controls():
    def run(x, deltas, lo, hi):
        for d in deltas:
            x += d
            if not lo <= x <= hi: return None
        return x
    assert run(0,(1,-1),0,0) is None and run(0,(-1,1),0,0) is None
    assert run(0,(1,-1),0,1)==0 and run(0,(-1,1),0,1) is None
    return dict(singleton_same_overflow=True,nonsingleton_distinguished=True)


if __name__=='__main__':
    print(json.dumps(dict(kind='supplemental finite mathematical controls, not Loom conformance',
        continuation=continuation_controls(),witness=witness_controls(),
        maintained_sortedness=maintained_sortedness_controls(),
        enclosure_refinement=enclosure_refinement_controls(),
        singleton=singleton_controls()),indent=2,sort_keys=True))
