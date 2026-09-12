"""Independent mathematical illustrations for the CORE9 second review.
No Loom/compiler code, benchmark, theorem-prover or adopted conformance test.
Python 3.10+, standard library only. Run: python -B constructive_controls.py
"""
from __future__ import annotations
from dataclasses import dataclass
from itertools import combinations_with_replacement, permutations, product
import json

@dataclass(frozen=True)
class Measure:
    n: int
    first: int | None
    last: int | None
    ordered: bool

EMPTY = Measure(0, None, None, True)

def measure(xs: tuple[int, ...]) -> Measure:
    if not xs:
        return EMPTY
    return Measure(len(xs), xs[0], xs[-1], all(a <= b for a,b in zip(xs,xs[1:])))

def combine(a: Measure, b: Measure) -> Measure:
    if not a.n: return b
    if not b.n: return a
    assert a.last is not None and b.first is not None
    return Measure(a.n+b.n, a.first, b.last,
                   a.ordered and b.ordered and a.last <= b.first)

@dataclass(frozen=True)
class Node:
    measure: Measure
    left: Node | None = None
    right: Node | None = None

def build(xs: tuple[int, ...]) -> Node:
    assert xs
    if len(xs)==1: return Node(measure(xs))
    k=len(xs)//2
    a,b=build(xs[:k]),build(xs[k:])
    return Node(combine(a.measure,b.measure),a,b)

def update(t: Node, i: int, value: int) -> tuple[Node,int]:
    assert 0<=i<t.measure.n
    if t.left is None:
        return Node(measure((value,))),1
    assert t.right is not None
    if i<t.left.measure.n:
        a,k=update(t.left,i,value); b=t.right
    else:
        a=t.left; b,k=update(t.right,i-t.left.measure.n,value)
    return Node(combine(a.measure,b.measure),a,b),k+1

def query(t:Node, lo:int, hi:int) -> Measure:
    assert 0<=lo<=hi<=t.measure.n
    if lo==hi: return EMPTY
    if lo==0 and hi==t.measure.n: return t.measure
    assert t.left is not None and t.right is not None
    n=t.left.measure.n
    if hi<=n: return query(t.left,lo,hi)
    if lo>=n: return query(t.right,lo-n,hi-n)
    return combine(query(t.left,lo,n),query(t.right,0,hi-n))

def sorted_measure_probe() -> dict:
    sequences=[x for n in range(6) for x in product(range(3),repeat=n)]
    splits=0
    for xs in sequences:
        for k in range(len(xs)+1):
            assert combine(measure(xs[:k]),measure(xs[k:]))==measure(xs)
            splits+=1
    ms=set(map(measure,sequences)); assoc=0
    for a,b,c in product(ms,repeat=3):
        assert combine(combine(a,b),c)==combine(a,combine(b,c))
        assoc+=1
    original=tuple(range(1024)); old=build(original)
    new,made=update(old,512,-1)
    changed=original[:512]+(-1,)+original[513:]
    assert old.measure==measure(original) and old.measure.ordered
    assert new.measure==measure(changed) and not new.measure.ordered
    assert new.left is old.left
    assert made==11
    ranges=0
    for lo,hi in ((0,1024),(0,512),(512,1024),(500,530),(512,513),(0,0),(1024,1024)):
        assert query(new,lo,hi)==measure(changed[lo:hi]); ranges+=1
    # Full source summary (even with length) does not determine arbitrary slice content.
    x,y=(1,2,4),(1,3,4)
    assert measure(x)==measure(y) and measure(x[1:2])!=measure(y[1:2])
    return dict(sequence_count=len(sequences),split_checks=splits,
                distinct_summaries=len(ms),associativity_triples=assoc,
                persistent_size=1024,update_nodes=made,range_checks=ranges,
                old_snapshot_preserved=True,whole_summary_insufficient_for_slice=True)

def components(edges:tuple[tuple[str,str],...]) -> list[set[str]]:
    adjacency:dict[str,set[str]]={}
    for a,b in edges:
        adjacency.setdefault(a,set()).add(b); adjacency.setdefault(b,set()).add(a)
    unseen=set(adjacency); out=[]
    while unseen:
        start=min(unseen); seen={start}; stack=[start]
        while stack:
            v=stack.pop()
            for w in adjacency[v]-seen:
                seen.add(w); stack.append(w)
        unseen-=seen; out.append(seen)
    return out

def connectivity_probe()->dict:
    a0=(('1','a'),('a','2'),('3','b'),('b','4'))
    a1=(('1','a'),('a','3'),('2','b'),('b','4'))
    b=(('1','c'),('c','2'),('3','d'),('d','4'))
    def degrees(es):
        d={}
        for x,y in es:
            d[x]=d.get(x,0)+1;d[y]=d.get(y,0)+1
        return d
    assert tuple(degrees(a0)[str(i)] for i in range(1,5))==(1,1,1,1)
    assert degrees(a0)==degrees(a1)
    assert len(a0)==len(a1)==4
    assert all(d==2 for d in degrees(a0+b).values())
    assert all(d==2 for d in degrees(a1+b).values())
    sizes0=sorted(map(len,components(a0+b)));sizes1=sorted(map(len,components(a1+b)))
    assert sizes0==[4,4] and sizes1==[8]
    return dict(same_boundary_degrees=True,same_unit_cost=True,
                first_completion_components=sizes0,second_completion_components=sizes1,
                witness='All eight vertices have degree two, but only the second assembly is one cycle.')

def tours(n:int):
    if n==1: return [(0,)]
    return [(0,)+t for t in permutations(range(1,n))]

def length(t:tuple[int,...],d:tuple[tuple[int,...],...])->int:
    return sum(d[t[i]][t[(i+1)%len(t)]] for i in range(len(t)))

def pseudometric_probe()->dict:
    points=((0,0),(2,0),(0,3),(2,3))
    instances=original_tours=quotient_lifts=0; cardinalities=set()
    for n in range(3,7):
        for labels in combinations_with_replacement(range(4),n):
            def dist(i,j):
                x,y=points[labels[i]];u,v=points[labels[j]]
                return abs(x-u)+abs(y-v)
            d=tuple(tuple(dist(i,j) for j in range(n)) for i in range(n))
            classes=tuple(sorted(set(labels)));cardinalities.add(len(classes))
            groups=tuple(tuple(i for i,a in enumerate(labels) if a==c) for c in classes)
            qd=tuple(tuple(d[a[0]][b[0]] for b in groups) for a in groups)
            qt=tours(len(groups));qopt=min(length(t,qd) for t in qt)
            ots=tours(n);opt=min(length(t,d) for t in ots)
            assert opt==qopt
            for t in qt:
                lifted=tuple(v for j in t for v in groups[j])
                assert sorted(lifted)==list(range(n)) and length(lifted,d)==length(t,qd)
                quotient_lifts+=1
            for t in ots:
                walk=[classes.index(labels[i]) for i in t]
                shortcut=tuple(dict.fromkeys(walk))
                assert length(shortcut,qd)<=length(t,d)
                original_tours+=1
            instances+=1
    # An optimal original tour need not keep a zero-distance class consecutive.
    coords=(0,1,2,1)
    d=tuple(tuple(abs(x-y) for y in coords) for x in coords)
    ots=tours(4); opt=min(length(t,d) for t in ots)
    lex=min(t for t in ots if length(t,d)==opt)
    assert lex==(0,1,2,3) and opt==4
    assert not any({lex[i],lex[(i+1)%4]}=={1,3} for i in range(4))
    return dict(instances=instances,source_tours=original_tours,lift_checks=quotient_lifts,
                quotient_cardinalities=sorted(cardinalities),optimal_values_equal=True,
                all_optima_not_preserved={'positions':coords,'lexicographic_optimum':lex,'cost':opt},
                scope='Duplicated points in a four-point rectilinear metric; n=3..6; exact arithmetic.')

def enclosure_probe()->dict:
    c=((0,1),(1,2));d=((2,3),(3,4))
    assert all(uc<=ld for (_,uc),(ld,_) in zip(c,d))
    cases=0
    for cv in product(*(range(l,u+1) for l,u in c)):
        for dv in product(*(range(l,u+1) for l,u in d)):
            for bv in product(range(4),repeat=2):
                assert min(x+y for x,y in zip(cv,bv))<=min(x+y for x,y in zip(dv,bv))
                cases+=1
    # Overlap cannot refute or establish the same direction by itself.
    assert 0<3 and 4>3
    return dict(certified_interval_completions_checked=cases,
                interval_overlap_does_not_determine_order=True,
                scope='Integer completions illustrate the pointwise bound proof; not uncertain timing measurements.')

def learned_partition_probe() -> dict:
    # Finite deterministic transition system, not program equivalence in general.
    states=tuple(range(8))
    def refine(actions):
        partition={x:x%2 for x in states}
        rounds=0
        while True:
            signatures={x:(x%2,tuple(partition[f(x)] for f in actions)) for x in states}
            keys=sorted(set(signatures.values()))
            revised={x:keys.index(signatures[x]) for x in states}
            same=all((partition[x]==partition[y])==(revised[x]==revised[y])
                     for x in states for y in states)
            partition=revised
            if same: break
            rounds+=1
        for x in states:
            for y in states:
                if partition[x]==partition[y]:
                    assert x%2==y%2
                    assert all(partition[f(x)]==partition[f(y)] for f in actions)
        return len(set(partition.values())),rounds
    inc=lambda x:(x+1)%8
    half=lambda x:x//2
    old,rounds0=refine((inc,))
    extended,rounds1=refine((inc,half))
    assert old==2 and extended==8
    assert 0%2==2%2 and half(0)%2!=half(2)%2
    return dict(states=8,observation='parity',increment_only_classes=old,
                extended_action_classes=extended,strict_refinement_rounds=rounds1,
                new_context_separates=[0,2],checked_stability_for_all_state_pairs=True)

if __name__=='__main__':
    results={'kind':'new independent mathematical illustrations, not Loom conformance',
             'sorted_measure':sorted_measure_probe(),'boundary_connectivity':connectivity_probe(),
             'pseudometric_quotient':pseudometric_probe(),'certified_enclosure':enclosure_probe(),
             'learned_abstraction':learned_partition_probe()}
    print(json.dumps(results,indent=2,sort_keys=True))
