# Structural algorithms and library contracts

The Loom Language and Semantic Model. Draft component; assembly membership is recorded in the manifests. The constructions below are explanatory or proposed library interfaces, not additions to the selected F01–F05 envelope.

A useful library can tell us more than which operations exist. It can tell us when a method applies, how a result relates to its input, and which parts of a computation can be composed or reused. We follow three examples: a finite operation that permits reassociation, a sorted sequence whose properties survive a view, and checked arithmetic summarized without losing overflow.

## 1. Ask for the mathematics the method actually needs

Continue the explicit model from [Theories, models and interpretations](08-theories-models-and-interpretations.md). Let `and_B` denote the exact selected Boolean AND operation:

| First argument | Second argument | Result |
|---|---|---|
| False | False | False |
| False | True | False |
| True | False | False |
| True | True | True |

An algorithm that groups three applications differently needs associativity of this operation. It does not need every property of a richer named structure. Both `and_B(and_B(x,y),z)` and `and_B(x,and_B(y,z))` return True exactly when all three inputs are True; otherwise both return False. This proves the finite mathematical equation. Admission of its evidence and executable realization remain the separate responsibilities described in the preceding chapters.

For the executable example, stipulate an admitted pure, terminating realization on already evaluated Boolean values, with the required usage permissions and no relevant allocation, cleanup, instruction-count or quota observations. Reassociation keeps each value's use and gives the same result. The [compiler companion](../compiler/10-checked-transformation-and-consumption.md) follows those premises through correspondence checking to the actual consuming artifact. An attractive replacement that never reaches that consumer has delivered no optimization.

Change the operation, rather than keeping associativity as an inherited premise. Boolean NAND, `nand_B(x,y) = not(and_B(x,y))`, is not associative: on `(True,True,False)`, the left grouping returns True and the right grouping False. An AND justification cannot authorize NAND merely because the carrier and arity match.

Explicit declaration and recognition are complementary entrances. A user can supply the selected model, or a proposed recognizer can discover a mapping to it. Each still needs the applicable checked relationship. Recognition is useful when it finds the properties a consumer needs; failure to establish a stronger classification need not end the search for a weaker sufficient one.

## 2. Libraries carry algorithms as well as laws

An algorithm contract connects its hypotheses to what it observes and produces. For example, a fold needs an elimination interface, while a particular regrouping additionally needs an applicable composition law. An optimization that skips intermediate states needs a statement about which observations are retained. A law name alone supplies neither an executable implementation nor a cost result.

The retained target prefers implementations written safely and efficiently in Loom so their bodies can participate in semantic reasoning. Opaque implementations remain useful when an admitted realization contract exposes the needed meaning. Body-sensitive optimization needs more access than contract-level reasoning. The native microkernel remains responsible for the relevant host, allocation and ABI boundaries (`TARGET-STDLIB-001`).

Explicit recursion schemes let a library state useful structure directly; recognition can later discover that structure in ordinary recursion. `TARGET-FN-006` retains all five schemes below as extended-library targets. This documentary disposition keeps each visible; it does not claim current implementation support or require them for the first public-language profile.

All five targets are retained with contract requirements identified; concrete
interfaces and implementation are separately selected.

| Scheme | Useful construction | Contract requirements for its eventual selected operation |
|---|---|---|
| cata | Consume a recursive value by combining recursive results | Supported AVS/functor schema, elimination and evaluation order, algebra action, termination, failure and usage |
| ana | Produce a recursive value from successive seeds | Supported schema, seed transitions, stopping/productivity conditions, allocation, failure and ownership |
| hylo | Generate and consume through a shared recursive pattern | Generator/consumer correspondence, allowed intermediate elimination, productivity/termination and observation preservation |
| para | Consume while retaining access to original substructure | Exact substructure/result relationship, borrowing and lifetime, traversal and duplication permissions |
| apo | Generate while permitting an existing substructure to complete a branch | Reuse/insertion correspondence, sharing or ownership transfer, productivity and cleanup |

Every enabled scheme inherits the complete common `TARGET-FN-006` contract: its supported AVS/functor schema, evaluation order, termination or productivity, failure behavior, capture/invocation obligations, usage and lawful optimization evidence. The table highlights each scheme's particular problem; omitted cells do not waive common requirements. Its eventual subprofile declares the exact mandatory subset and passing verticals. No scheme's absence can be hidden by a single “recursion schemes” row, and an unrelated extended feature need not wait for every scheme.

### Derive a map from a supported description

A proposed structural derivation begins with an explicit supported datatype
grammar, not a method named `map`. For a polynomial description built from a
constant K, parameter A, sums and products, construct `map(f)` for `f:A→B`
componentwise: leave constants unchanged, apply f at parameter positions,
preserve the chosen sum injection, and map each product component. Structural
induction establishes identity and composition for this mathematical action.
The result includes the exact description and its derivation, so a receiving
model checker can determine what was actually established.

For an admitted finite recursive description such as
`List A = μX.(1 + A×X)`, the corresponding construction preserves the empty
case and maps the head and recursive tail. Induction on finite values supplies
the laws. Extending this account to other fixed points needs their selected
formation and induction/productivity contracts; the notation alone grants none.
A negative occurrence such as `A→Bool` is outside this polynomial grammar.
Precomposition with `f:A→B` transports predicates from B to A, not A to B.
A covariant predicate pushforward needs a separately supported construction,
such as existential quantification over fibers; this grammar does not derive
it or establish its executability for arbitrary domains.

These are proposed derivation contracts, not current generic implementation
support. A separately supplied map can have its own checked laws without having
been derived by this grammar. Neither route automatically authorizes executable
fusion: the fold bridge in §6 below
and compiler companion still require their precise operation equations and
evaluation, failure, resource and usage correspondence.

### A context can update a fold result

The September 12 Draft10 continuation gives the same supported description
another use: describing the context around a selected subtree.

**One missing child.** For the finite tree `Leaf(A) | Branch(Tree A,Tree A)`,
the one-layer description is `A+X²`. Here A describes the leaf elements and X
marks a recursive child position. Differentiating with respect to X describes a
layer with one recursive child missing. There are two frame forms: a left hole
with its right sibling retained, or a right hole with its left sibling retained.
A stack of these frames records how to put the selected subtree occurrence back
into its surrounding tree. Differentiating with respect to A would instead focus
an element.

**Updating the summary.** Let h be a pure fold, and let `a:B×B→B` combine the
two child summaries at a branch. If b is the summary at the hole, a left-hole
frame produces `a(b,h(right))`; a right-hole frame produces `a(h(left),b)`.

Apply the frames in their actual stack order. Induction gives
`h(plug(context,t))=act_h(context,h(t))`: folding the tree after placing t in
the hole gives the same result as applying the context’s frames to the summary
`h(t)`. Exact cached sibling summaries can therefore avoid folding unchanged
siblings again after a replacement. This needs no associativity or commutativity
law, because the context keeps the original parenthesization and order.

For `a(x,y)=2x+3y`, an inner left hole with sibling summary 4 gives `2b+12`;
an outer right hole with sibling summary 5 gives `10+3b`. Inside-out composition
is `6b+46`, whereas reversing the frames gives `6b+32`. A bag of ancestors
is insufficient. A shared `Branch(s,s)` can reuse the summary of s but still
uses it twice. A left-occurrence edit is not a global edit of the shared node.

The [research companion](../../../research/recovery/regina-second-pass-constructive-contracts.md#datatype-contexts)
develops these proposed context laws, not a new rule or an executed library.
A datatype derivative describes holes; an incremental function derivative
describes output changes. A lawful connection needs the selected fold and its
observations. An owned traversal additionally retains produced target parts and
remaining source parts, with distinct cleanup obligations if a callback fails.
Stack safety, constant memory and effect-preserving fusion do not follow from
the structural equation.

## 3. Move a property through a lawful view

The sequence in [Generics and staged requirements](09-generics-and-staged-requirements.md) is sorted under an exact selected total ordering `≤_O`. The ordering is part of the statement: `[1,2,3]` is nondecreasing under ordinary integer order, but not under its reversal.

Suppose `ys = xs[i:j]`, with `0 ≤ i ≤ j ≤ |xs|`, denotes the contiguous slice. Every adjacent pair in `ys` is an adjacent pair in `xs`, so the established sortedness of `xs` supplies sortedness of `ys` under the same order. The slice is nonempty precisely when `i < j`. At `i = j`, sortedness remains available while a method requiring nonemptiness remains unavailable.

This transports a property through an exact relationship; it does not reuse a fact about one subject as though it named another. A linked sequence and an immutable borrowed-buffer view may expose the same proposed elimination interface while having different physical constructors. The view's realization must establish element order, boundaries, source relationship, lifetime and state stability. The mathematical slice argument neither allocates a witness token nor proves borrowing safe.

Two sorted sequences reveal a second useful relationship. For nonempty sorted `a` and `b`, their concatenation is sorted if `last(a) ≤_O first(b)`. Internal adjacent comparisons are already justified; only the joining pair is new. `[1,4] ++ [3,5]` fails that boundary test. An empty component needs no fabricated endpoint: concatenation then has the other component's contents.

The resulting sequence can feed the same specialized consumer regardless of whether its property came from a producer, an admitted check, or this transport. Checking sortedness solely to take a minimum is not a demonstrated speedup: an adjacent check and an ordinary minimum scan both use `n−1` comparisons in the simple comparison model. Reused producer knowledge or repeated operations may change the cost question.

### Maintain the relationship while constructing an update

The same join argument can maintain sortedness without rescanning the complete
sequence. The [summary lesson, §2](11-summaries-observations-and-reusable-answers.md)
defines the empty/nonempty annotation, derives its combination law, and shows
which queries factor through it. Here the important point is what its established
answer permits the library consumer to do. A completed negative sortedness answer
is different from a sufficient recognizer declining without a conclusion.

Store annotations over a balanced immutable sequence tree. A point replacement
creates a new leaf and recomputes only its ancestors; unaffected subtrees remain
shared. With ordinary integer order, replace element 512 of `[0,1,...,1023]` by
511: the new sequence is still nondecreasing. Replace it instead by −1: the
new sequence is not sorted. Both updates leave the old root describing the old
sorted sequence. Construction establishes the new subject's property account;
it does not reuse an old fact across an unexplained mutation.

Now use those new roots at the actual consumer:

| Replacement at index 512 | New sortedness | First element | Actual minimum |
|---|---|---:|---:|
| 511 | True | 0 | 0 |
| −1 | False | 0 | −1 |

For the first root, construction establishes the annotation under ordinary order,
length establishes nonemptiness, and the admitted sorted-sequence minimum method
returns 0. For the second, the old root's positive fact cannot authorize the new
root: blindly returning its first element gives the wrong answer. A general scan
can return −1 under its own arbitrary-nonempty-sequence contract. It does not make
the sortedness check succeed. A future interface requiring only a minimal first
element could admit `[0,2,1]`, but that would be a separately selected contract,
not a weakening of this sorted-sequence interface.

The finite reference tree constructs 11 nodes per replacement, including the
leaf. Under balance and constant-cost annotation assumptions this means
logarithmically many summary combinations, not a measured Loom speedup. The
chosen realization still owes comparison, element-access, allocation, sharing,
ownership and failure contracts. No particular balancing scheme or physical
witness layout is selected here.

The root annotation is not a universal view oracle. `[1,2,4]` and `[1,3,4]` have
equal root annotations but different middle-element slices. A retained tree can
answer range queries by combining relevant fragments; the root summary alone
cannot recover the discarded information. Retaining source structure and
retaining a summary have different jobs. Finger trees provide an established
example of monoid-annotated sequences and splitting by a monotone predicate;
the [verified AFP development](https://isa-afp.org/entries/Finger-Trees.html)
is a source of contracts and algorithms, not a mandated Loom representation.

The arithmetic summary tree below and this sequence tree share a design pattern:
compositional annotations over retained structure. Their observations, validity
conditions and failure behavior remain distinct. The [research companion](../../../research/recovery/recovery-to-target-design.md)
continues from maintaining a known summary to discovering which information a
consumer actually needs.

### Useful facts can be byproducts of useful work

A proposed **certifying producer** returns an ordinary value together with
applicable semantic postconditions. An admitted sort may establish that its
normal result `ys` is sorted under `O` and is a permutation of its exact input
`xs`; a slice establishes the selected source relationship and can transport
sortedness; the update above constructs its new property account. These facts
need not come from an additional checking pass or occupy runtime proof fields.

Their force comes from the admitted producer's successful-result contract, not
from calling the operation “sort” or attaching a Boolean. Failure, interruption,
mutation, a changed order or a different input does not inherit those postconditions.
The [callable account](03-functions-scope-and-callables.md) supplies the general
successful-result boundary; the compiler companion explains how later consumers
retain the exact subject and justification. This is a library pattern, not new
syntax or a universal proof-token representation.

Two ordinary clients can reuse this work. Suppose an admitted sort under ordinary
integer order turns `[3,1,2]` into `[1,2,3]` and establishes permutation and
sortedness. One client asks the sorted-and-nonempty minimum operation for 1.
Another takes the nonempty slice `[2,3]` and asks the same operation for 2, using
the slice relationship established above. Neither client proves sorting correct
again. The author/producer contracts supply that work; the clients still meet
order, subject, nonemptiness, lifetime and other applicability conditions.
An empty slice cannot use the nonempty method, and decoding bytes labeled
“sorted” cannot replace the required data/property/order binding and admitted
validation. Correct calls do not establish an unstated whole-application goal.

## 4. Separate a relation's meaning from its access plan

Take the finite set relation `{(a,1),(a,2),(b,2)}`. A forward query at `a` has two results; an index cannot turn that into a function. The restriction `{(a,1),(b,2)}` is functional and reverse-unique. It is total on the selected domain `{a,b}`; enlarging that domain to include `c` restores a missing-result case. These statements use set semantics, not duplicate-counting bag semantics.

Functionality permits at most one forward answer. Reverse uniqueness permits at most one reverse answer. A reverse index can reduce access work without establishing either property, while reverse uniqueness does not construct an index. A library may offer relation composition with separately selected materialization and query plans. This is a proposed relational-library direction; `W7-COLLECTIONS` retains its own Map/Set work, and current exact AVS matching is not redefined as general view elimination.

For a concrete example, let `Append(xs,ys,zs)` mean `xs ++ ys = zs` for finite
lists. With `xs,ys` supplied, a forward implementation computes one `zs`.
With all three supplied, a checker decides that equation. With only `zs` supplied,
an enumerator can return its `|zs|+1` ordered prefix/suffix splits: `[a,b]` gives
`([], [a,b])`, `([a], [b])`, and `([a,b], [])`. Each mode needs a separately
supplied operational contract, including input positions, answer multiplicity,
termination, ordering if promised, effects and usage. The relation alone does
not provide executable inversion. An index changes access cost, not these meanings.

The common semantic object is a **relation fiber**. For relation R and a declared
division into supplied coordinates I and requested coordinates O, define
`Fiber_R(i) = {o | R(i,o)}`. A proposed mode is an executable capability over
that fiber, not a new meaning inferred from agreement between implementations:

| Advertised capability | Relationship to the selected fiber |
|---|---|
| Compute one | A normally returned o belongs to the fiber; existence/termination promises are additional |
| Compute unique | Establish that the fiber is a singleton and return its member |
| Exact check | A completed Boolean decision is true exactly when the supplied o belongs |
| Complete enumeration | The completed result covers exactly the fiber, with the declared duplicate/multiplicity policy |
| Sufficient recognition | Acceptance establishes membership; refusal need not establish nonmembership |

These are informative design contracts, not new language-level obligations or an
adopted universal mode system. Empty fibers need a declared domain or no-answer
behavior; nonempty does not imply singleton. Infinite enumeration needs its own
productivity/coverage contract, not a fictional completed finite collection.
The forward Append fiber is a singleton, unlike many useful relations.

Each implementation establishes its advertised relationship to **R itself**.
For Append, computing `([a],[b])` gives `[a,b]`, an exact checker accepts that
triple, and complete enumeration includes `([a],[b])`. A computation returning
`ys++xs` and a checker testing that same reversed equation can agree and both
fail to realize Append. Pairwise agreement is no independent semantic oracle.
An enumerator returning the first split twice and the last once returns three
valid answers yet omits the middle split. Soundness plus expected count does not
establish completeness when duplicates remain possible. An interrupted valid
prefix cannot establish nonmembership for unseen tuples.

The exact checker above presupposes an admitted decision method for the necessary
equality; finite lists do not make arbitrary element equality decidable.
Compute-then-compare is an alternative plan only under its equality, allocation,
usage and failure contracts. Future planning may compose supplied modes using
checked dataflow; mathematical coherence alone does not finish that operational
argument. [Mercury's mode account](https://mercurylang.org/information/doc-latest/mercury_reference_manual/Modes.html)
provides a precedent for mode-specific code and common declarative meaning,
not a promise mechanism adopted by Loom.

## 5. Summarize successful behavior and failure together

Stipulate a nonempty integer carrier `[L,U]`, fixed offsets, and finite effect-free blocks whose only observations are the final value or one common overflow outcome. The block `checked +1; checked −1` returns its input when `x < U`, and overflows when `x = U`. Its summary is a guarded identity: successful-input interval `[L,U−1]` and displacement zero. If `L = U`, that interval is empty and every input overflows.

Reversing the two steps gives interval `[L+1,U]`. Both blocks have net displacement zero, yet their failure domains differ when `L<U`. On the singleton carrier, both blocks always overflow. The nonsingleton control shows why a summary needs more than the final affine action. The [research companion](../../../research/recovery/recovery-to-target-design.md) derives prefix summaries and bounded canonical interval summaries, their composition, and exact repetition conditions.

Those summaries preserve the stipulated outcome, not every possible observation. At input `U`, `+1;−1` fails at its first step while `0;+1;−1` fails at its second. They have the same final-value/common-overflow summary. A consumer observing failure position needs additional source-linked information.

This is also the opportunity for constructive search: learn a useful combination, retain its exact expansion or modular contract, and later find a summary that makes its execution cheaper. Compressed description, reusable justification and accelerated execution are separate achievements. The companion develops them together with boundary search, repair and the Observatory; none is a new prerequisite for ordinary compilation.

## 6. Share a recipe without confusing its execution processes

A pure list recipe can say “map mathematical integer successor, then retain the
first element.” Over finite inputs, eager and demand-driven realizations both
produce `[2]` from `[1,100]`, assuming pure terminating total arithmetic and a
contract observing only the result. That does not make their operational behavior
interchangeable under a stronger contract.

Replace successor by checked increment on `[0,9]` and input `[1,9]`. Eager mapping
over the entire input overflows at 9 before taking the prefix. A demand-driven
process that stops after producing 2 returns `[2]` without reaching 9. They are
not equivalent realizations of a contract observing overflow. Initialization,
step order, early termination, completion, state per execution, ownership and
cleanup belong to the chosen process contract. A reusable recipe need not fix
one storage representation, but cannot erase these distinctions.

Whether executions realize the same recipe is **relative to the required
observations**, not settled by shared surface combinators. Extensional collection
functions can suffice for pure total result-only use. Stronger contracts can
observe produced prefixes, demand, effects, failure, early termination, cleanup,
resources and usage/linearity. Ordinary library functions, existing semantic
representations, an explicit `Map/Filter/Take/Compose` algebra and transducer-like
encodings remain alternatives. This account selects neither a new recipe IR nor
two mandatory language objects before their consumer contracts are understood.

Sharing a recipe does not share every execution's state. Independent `Take(1)`
applications to `[1,2]` and `[3,4]` produce `[1]` and `[3]`. Reusing an exhausted
counter would incorrectly make the second result `[]`. [Clojure's transducer account](https://clojure.org/reference/transducers)
illustrates reducing-function transformations and process-local state; this is
a comparison, not adoption of that representation.

A positive summary law retains the demand boundary. Fix k≥0 and finite already
available sequences with result-only observations. Then
`take_k(a++b)=take_k(take_k(a)++take_k(b))`. Consequently
`u ⋆ v = take_k(u++v)` is associative, with identity `[]` on sequences of length
at most k: both groupings retain the first k elements of the same concatenation.
The carrier restriction matters for the identity. Taking one per chunk and
concatenating `[a,b]` with `[c,d]` yields `[a,c]`; combining with ⋆ yields `[a]`.
This law does not authorize speculative execution of failing or effectful later
chunks. The checked-overflow control above still applies.

Fold fusion connects two folds by an explicit map between their results.

**The folds.** For finite lists over A, `fold_a : List A → B` has base `b0` and
step `a : A×B→B`. The second fold, `fold_c : List A → C`, has base `c0` and step
`c : A×C→C`.

**The bridge.** Let `h:B→C`. Establish `h(b0)=c0` for the bases and
`h(a(x,b))=c(x,h(b))` for each step. Induction then gives
`h(fold_a(xs))=fold_c(xs)`: folding with a and then applying h gives the same
result as folding with c.

**Example.** Let the first fold sum mathematical integers, let h double its
argument, and let c add twice each element. Both sides give 6 on `[1,2]`. If c
instead performs ordinary summation, the step equation fails and the two sides
give 6 and 3. Naming both operations `cata` does not establish the bridge.

Executable fusion must also preserve the required evaluation, failure, resource
and usage behavior, as the
[compiler companion](../compiler/10-checked-transformation-and-consumption.md)
explains.

The [cooperation account](../../../research/loomlab/06_information_cooperation_and_exact_tsp.md)
extends this lesson to bounds, feasible candidates and checked repairs. Those
interfaces have different result contracts: preserving some minimizing witness
is useful for one solver but is not a substitute for preserving an ordinary
program's required observations.

## 7. Recognize a tractable representation for a named consumer

A finite relation can carry checked evidence that a particular operation
preserves it, and that evidence can justify a selected conversion and solver.
On Booleans, implication `{00,01,11}` is closed under coordinatewise majority
and has the 2-CNF description `not x or y`. Even parity
`x xor y xor z = 0` instead admits the affine/minority operation: majority of
`000`, `011` and `101` is `001`, outside the relation. Carrier and arity alone
therefore cannot select the algorithm. One exact operation must preserve every
relation used by the selected template, including its empty-relation and
constant-pin conventions.

A useful first library experiment checks a finite explicit relation, converts a
majority/bijunctive case to clauses or an affine case to equations, and sends
that representation to an independently specified 2-SAT or row-solving
consumer. The converted formula must describe exactly the original relation
(after existentially projecting auxiliary variables), not merely consist of
clauses true of its tuples. The converter relates returned assignments to that
original relation. A satisfiable answer needs one valid reconstruction; an
unsatisfiable answer needs complete coverage. Optimization, enumeration and
counting require stronger cost, tie and multiplicity contracts.

A finite counting control makes the auxiliary-variable qualification concrete.
Over `x,y in {0,1}`, let `R(x) iff exists y. x=0`. The original relation has
one public solution, `x=0`, while the auxiliary formula has two extended
witnesses, `(0,0)` and `(0,1)`. Splitting on `y` creates disjoint branches in
the extended state but overlapping projections onto `x`. A claimed count of the
original relation therefore needs a declared finite counted-variable domain and
complete feasible coverage, plus projected counting, an explicit multiplicity
correction, or unique auxiliary witnesses. Correct satisfiability reconstruction
alone does not establish that count.

Primitive-positive relation recipes preserve suitable operations through
conjunction, equality, wiring and existential witnesses. That theorem need not
make eager elimination cheap. A succinct recipe may retain auxiliaries or a
checked decomposition instead of materializing an enormous table. Measure
recognition, certificate checking, conversion, solving, reconstruction, memory
and arithmetic bit cost separately. A closure witness is applicability evidence,
not a generic claim that one propagation algorithm solves every tractable
template.

The [Draft13 research companion](../../../research/recovery/structural-dispatch-boundaries-and-refinable-reals.md)
places this structural-dispatch example with complete residual case trees,
boundary certificates and refinable numeric consumers. Those are selectable
experiments, not new syntax, a universal relation IR or a current compiler
capability.

Next: [Checked transformation and result consumption](../compiler/10-checked-transformation-and-consumption.md)
