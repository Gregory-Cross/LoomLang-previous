# FOEQ-1 checking, bounded attempts and resource contract

**ADOPTED STAGE B TARGET, 2026-10-08; every implementation control NOT RUN.** This supplements CONTRACT and WIRE_FORMAT. It neither installs a theorem prover nor changes any existing compiler limit. The profile is a small first-order equational kernel; Lean proof reconstruction, higher-order logic, quotient carriers, partial functions, dependent equality and model isomorphism are outside it.

## 1. Precisely which mathematical question

Given formed structures X and Y, require the exact supplied bijection `m` between universe parameters, sorts and operations, preserving complete signatures and application conventions. Translate every Y law into X's signature. Let `AX` be X's **complete** ordered law population and `AYm` the complete mapped Y population.

`Equivalent(X,Y,m)` means both `AX ⊢ every law in AYm` and `AYm ⊢ every law in AX`, in FOEQ-1 below. It preserves law truth over the same mapped signatures. It is not equivalence of arbitrary interpretations, and it does not erase declarations, multiplicity from stored content, source provenance or exact record identities.

Failure under one proposed map says nothing about a different map. A counterexample refutes this `Equivalent(...,m)` only. A caller asking whether *some* correspondence exists must scope and exhaust its separate finite map search before making an all-maps claim; Stage B provides no such general negative certificate.

No extra SSG/global theorem axioms are imported. The only assumptions are the specified side's complete laws, the signature, universally quantified term variables and the fixed equational logic. A proof using a new axiom or hidden cache lemma fails even if that axiom is accepted elsewhere. A later extension admitting explicit assumptions needs a new, reviewable rule and must bind them in the claim.

## 2. Independent proof checker

A direction fixes a target law, including its ordered variable-sort context Γ. Proof terms use only Γ and the mapped subject's exact operation slots. Each term is independently type-derived. Universes are checked by the signature map; proof rules do not prove universe equalities.

Allowed nodes, in topological order (children reference earlier indices only):

| Tag | Rule payload | Independent check and derived conclusion |
| --- | --- | --- |
| 0 | `Refl(term)` | Type-check term; conclude `term = term` |
| 1 | `Axiom(source_law_slot, V(substitution_term))` | Slot is in this direction's complete assumption side; one term per quantified variable with exact sort; derive both sides by capture-free, first-order substitution into that source law |
| 2 | `Sym(child)` | Derive child `a=b`; conclude `b=a` |
| 3 | `Trans(left_child,right_child)` | Derive `a=b` and `b'=c`; independently compare full typed `b`/`b'`; only if equal conclude `a=c` |
| 4 | `Congr(operation_slot,V(children))` | Exact arity; each child conclusion has its argument sort; conclude equality of the applications of that **same** operation to both argument lists |

No rewrite oracle, normalization-by-search callback, proof hash, cached judgment, advertised result type or arbitrary named theorem is a rule. No axiom may point to the target direction's unproved goals. A zero-argument Congr is allowed only for an actual nullary operation. It proves a constant equal to itself, not another constant of the same sort.

Variable indices are relative to Γ; substitutions cannot capture binders because the term language has no term binders. The checker reconstructs all conclusions, compares the designated final node's entire equation with the goal, and rejects forward references, cycles, missing/extra final goals, unconsumed DAG nodes and extra context variables. Each direction has one proof entry for **every** target-law occurrence in target-slot order; even duplicate-shaped target laws need separate goal references (their proof bytes may be shared through exact validated objects).

This small kernel is sound by induction on those five equational rules when the signatures/axioms were formed correctly. That is the mathematical rationale, **not a formal verification result for future Rust**. Completeness of the bounded search is neither promised nor required. An independently supplied finite proof can succeed even when search would fail.

## 3. Exact proof and counterexample encodings

Use WIRE_FORMAT primitives. Proof nodes have inferred conclusions, not stored claims:

```text
ProofNode = U8(0) || Term
          | U8(1) || U32(source_law_slot) || V(Term substitution)
          | U8(2) || U32(child)
          | U8(3) || U32(left_child) || U32(right_child)
          | U8(4) || U32(operation_slot) || V(U32 child)

GoalProof = U32(target_law_slot) || V(ProofNode) || U32(final_node)
EquationalProof = R(Map of kind SignatureBijection) || U8(certificate_kind)
                  || V(GoalProof X_proves_Y) || V(GoalProof Y_proves_X)
certificate_kind = 0 Bidirectional | 1 XProvesY | 2 YProvesX | 3 ExactBijection
```

For kind3, the referred map is instead `PresentationBijection`, both proof vectors are empty, and the checker independently executes the full exact presentation check. It is the only logical-equivalence certificate kind admitted in Exact mode. Kinds1/2 require only their named nonempty-or-complete-empty goal population and no opposite entries. They are permitted for explicitly authorized one-way obligations, never a bidirectional result. A structure with no laws can have an empty complete target population; an unproved nonempty population cannot be substituted for it.

Proof terms are written in X's signature coordinates. In the reverse direction, the checker maps Y axioms into those coordinates and proves X laws there. This avoids ambiguous “current side” coordinates. Axiom slots still address the actual source-side ordered law population before mapping. The checker recomputes the map for every relevant reference; an assertion that the maps were previously checked is insufficient.

```text
Counterexample = R(Map of kind SignatureBijection)
                 || U8(satisfied_side: 0 X, 1 mapped_Y)
                 || V(U32 carrier_size in X_sort_order)
                 || V(V(U32 operation_result) in X_operation_order)
                 || U32(falsified_other_law_slot)
                 || V(U32 falsifying_variable_value)
```

All carriers are finite, nonempty sets `0..size-1`, with `size <= max_counter_carrier` from the request. Tables cover precisely the full Cartesian argument domain (checked integer multiplication), ordered lexicographically with last argument fastest. Nullary tables have one entry. Every result lies in the declared result carrier. This is a mathematical counterinterpretation of the **FOEQ-1 translated presentation**, not automatic admission as a Loom executable ModelCore or a Lean-kernel refutation. Universe annotations constrain signature correspondence; the first-order countermodel does not assert new cumulative-universe or dependent-type facts about Lean.

For **every law on the asserted satisfied side**, enumerate all valuations of its quantified variables, evaluate both sides exactly, and require equality. Then independently type/range-check the supplied valuation and require unequal values for the chosen law on the other side. No subset of checked axioms, random sample, table fragment, search trace or an implementation exception is a counterexample. Evaluation exhaustion produces NotEstablished, even if search predicted a violation. Finite values/indices use integers only.

If both a proof and a counterexample appear to check for the same subjects/map/profile, that is a checker-integrity failure: stop and retain both evidence objects for diagnosis. Do not pick one based on precedence or freshness.

## 4. Bounded attempt algorithm and three outcomes

The initial attempt provider is a finite deterministic syntactic equational search, with provider version separate from checker identity. It has no network, theorem cache requirement or SRE side effect. It may consume explicitly supplied untrusted proof/counterexample candidates, but checking them consumes the same request budget.

1. Form/reconstruct subjects and check the signature bijection. If a supplied exact presentation bijection succeeds, emit the exact certificate. Otherwise prepare the complete two-direction goal census.
2. For each goal in direction and slot order, try exact axiom instantiation and a bounded breadth-first equation-rewrite search from the goal's left term to its right term. Enumerate subterm positions in preorder, source axioms in slot order, and forward before reverse orientation. Match variables by exact sort and consistent whole-term equality. Rewriting a subterm is justified by Axiom/Sym and the exact Congr context; consecutive steps use Trans. All emitted proof nodes must independently check.
3. If an orientation has variables on its replacement side absent from its matching side, do not invent values. For this initial provider skip that orientation and record `ProviderIncompleteRule`; independently supplied proofs using it remain checkable. It is a search limitation, not a restriction on what FOEQ-1 can establish. Our selected associativity and unit laws do not need this orientation to produce the planned positives.
4. Every new term must meet explicit node/depth limits. Every generated candidate, visited-state lookup, hash and equality check is charged. The visited set compares full typed canonical terms on hash hit; collisions reject. There is a finite search-state limit and a finite global attempt budget. Deterministic ordering plus all limits are recorded so refusal can be reproduced.
5. Counterexample enumeration, if requested, is a distinct bounded branch of the same owning attempt. Enumerate carrier-size tuples from 1 through the given bound, and complete well-typed tables lexicographically, subject to `max_counter_candidates`. Before accepting a candidate, run §3's exhaustive checker. Do not allocate an entire space of candidates in advance.

The request/profile specifies finite sub-budgets for proof search, counterexample search and final checking **before** starting; these are capped allocations within the single parent allowance, not new spending accounts. No stage consumes the reserved final-check/cleanup allowance. Search can alternate fairly or use a declared proof-first schedule; the initial profile selects proof-first, then counterexamples with their pre-reserved share. The precise sub-budgets are operational inputs recorded alongside Limits; they cannot exceed it. An implementation may decline search and accept only supplied certificates until the provider is independently reviewed, but that state is **proof-provider incomplete**, not completion of the owner's “try proofs” facility.

Only independent checker success yields ProvedEquivalent or Refuted. Otherwise return NotEstablished with the exact obstruction. Exhaustive failure within this provider's finite term/table bounds still cannot prove general inequivalence. It says only that no answer was found within those declared bounds. No outcome silently narrows or expands the actual source axioms.

## 5. One aggregate account, explicit finite budget

The library request requires all finite operands below; there is **no new universal production numeric ceiling** in this paper. The host's applicable transaction budget is an outer cap; the effective child allowance is its remaining amount intersected with the request, never a reset. No existing compiler 128 MiB, 64 MiB or other limit is raised, reinterpreted or claimed to cover this new profile. Proposed tests compute their exact boundary from independent concrete operands.

| Counter | Unit and charge rule |
| --- | --- |
| W | Deterministic scalar work events: each AST/record visit, index/proof-rule step, arithmetic/check step and comparison-control step costs one; byte traffic is charged separately below |
| R | Every byte read as input/authority, including framing, reference keys, index probes, source reconstruction and replay; rereads are charged again |
| C | For each complete byte comparison of lengths a,b, precharge `a+b`, even if an early mismatch is possible; compare contents/lengths after authorization |
| O | Canonical/output/workspace byte writes and copies: actual written length; proof/node/index encodings included |
| H | Bytes fed to a digest, including framing/domain/version; hashing is never free because those bytes were previously read |
| A | Cumulative logical storage reservation and release allowance: precharge `2*n` for a new n-byte region, plus W allocation/release bookkeeping credits; no refund after later failure |
| L | Live logical reserved bytes, including retained input/predecessor, temporary/checker state, candidate/result and publication workspace. Preauthorize the new simultaneous peak before allocation; release only the live amount on disposal |
| Q | Each proposed mapping, proof rewrite candidate or counterinterpretation tried, including rejected ones; one unit before evaluation, not just accepted candidates |

Additional finite shape bounds: maximum nesting depth, term nodes, proof nodes, visited search states, countercarrier size and countercandidate count. These defend stacks/iteration dimensions; none substitutes for byte/work accounting. Record L's peak and ending live amount separately in the attempt diagnostics. WIRE_FORMAT Result records peak L; no implication that memory is still live afterward.

The eight counters are the **adopted Stage B MG operation account**, not a relabelling or claimed implementation of the compiler's historical sixteen-counter diagnostic. A future bridge must price its actual calls once in the owning account and state both units. No resource saving is asserted by sharing a logical template.

### 5.1 Implementation entry operands

Before writing the implementation subject's tests, its account must pin concrete container layouts and construction paths: size/alignment of each fixed record, offsets/slots in bounded arenas, buffer capacities, key/value/index records, queue/visited-set entries, proof conclusions/substitutions, source-normalization memo entries and diagnostics. This paper does not invent `size_of` values for future Rust types. The grammar fixes encoded byte lengths; implementation allocation bytes are separately measured or derived from the actual layout.

Use bounded exact-capacity buffers/arenas where possible. If a growable container is used, authorize its full next capacity, copy, overlap and eventual release **before** growth. An allocator's physical overhead is outside this logical account and must be reported separately in capacity measurements. Do not call the logical-byte bound a RAM bound. A container that cannot establish its charged capacity bound is not acceptable for the metered implementation path.

The source/subject owning operation includes template/index construction, structure formation, model obligations, source or snapshot reconstruction, comparison, proof checking, digest collision handling, output encoding and publication. A cold path cannot quietly use an uncharged warm index. Warm reuse requires a matching checked subject/profile and an explicit valid retained index; retain/requery and live storage still count.

### 5.2 Precharge and refusal

Every event enumerates its complete vector debit before its effect. Check overflow and all counter/shape limits, then atomically commit that event's debits and execute it. If any requested debit fails, no part of **that event** occurs; previous successful events remain charged. Reserve fixed failure-record space and cleanup credits before work begins. Cleanup must not allocate an unbounded error/backtrace or revisit an unpriced graph.

Record the first denied event `(stage, operation, counter_id, accepted, denied_operand, ceiling)` with the retained subject/mode, bound checker/profile and exact reason. Here stage is the phase and operation is the specific charged operation; neither is inferred from the failing counter. Their pair is represented by the registered `event_code` in WIRE_FORMAT section 5. Supply that typed code before precharging the event and preserve it unchanged on refusal. Within an event, choose the first failing counter in fixed order W,R,C,O,H,A,L,Q, then the declared shape-limit order; do not partly debit earlier counters. Do not substitute a later parent error for it. Mathematical outcome stays NotEstablished/resource refusal. Old snapshots, declarations, model admissions and input custody remain unchanged. Checks of every retained owner/identity/live reservation accompany integrated refusal controls.

Independent checker replay uses its own explicit allowance under its host owner; it does not inherit a saved claim that checking was free or already paid. Search expenditure is not needed for offline replay, but replay's reconstruction/checking cost is real. Work that generated an unused speculative proof is diagnostic history outside the consumed-certificate bundle.

### 5.3 Concrete independently countable boundary operands

| Operation | Operand to enumerate independently in its control |
| --- | --- |
| Header/sequence parse | 17-byte magic + three U16 + 32-byte N = **55** header bytes; each vector count is 8 bytes; reject invalid counts before body allocation |
| Template/structure encoding | Sum every scalar width, vector count, reference (34 bytes), universe and term node in the fixture grammar; no expected value read from a successful meter replay |
| Given-map lookup | Exact map population, each checked binary-search iteration, the full compared key/body lengths and the complete followed reference bytes |
| Bound equation | Exact variable vector, operation-slot applications and argument/variable nodes from the selected law binding |
| Axiom instantiation | Complete source axiom and substitution bytes; every resulting term node; duplicate variable occurrences cause repeated output where materialized |
| Transitivity | Full middle terms a,b: C=`len(a)+len(b)`, plus their actual typed-derivation/read steps; no pointer-equality escape |
| Fresh buffer | A=`2*n`, O=`n` for content copy, L increases by n during overlap; a later copy refusal retains the successful storage debit |
| Finite Bool associativity | 2³=8 valuations; for each, both sides have two binary applications, **32** applications in total; charge actual node/table reads separately |
| Bool left/right unit laws | Two valuations each, one binary and one nullary application per equation's nonvariable side; **8** total applications for both laws |
| Snapshot publication | Complete manifest/reference/output bytes, old+new root overlap, fixed atomic pointer write, and prepaid release/rollback bookkeeping |

Exact/one-short controls target one named event/counter at a time with other allowances sufficient. They first establish the unchanged baseline and that the target operation is reached. A short input failing before the target is not the intended resource control. Expected operands come from grammar/layout/fixture enumeration independent of the successful implementation meter. Additional integrated controls require preserved predecessor authority and no partial publishing.

## 6. Paper mathematical subjects

**Required Stage B controls, NOT RUN; not executed implementation evidence:**

- `SG+AssocSym`: same signature as SG; adds the reversed associativity equation. It differs literally, but SG proves the extra law with Axiom then Sym, while the other direction uses the original associativity axiom. Check all goal entries.
- `MON-RIGHT` vs `MON`: both have mul and unit; the first has associativity and right-unit only. The two-element left-projection table `m(x,y)=x` with unit0 satisfies its laws but falsifies left-unit at x=1. That is a complete finite counterexample under the identity signature map.
- NAND: table `[1,1,1,0]`; same binary signature but not a model of SG. This is a model-admission negative, not a proof that Monoid cannot supply Semigroup.
- Two operations: a proof congruence step cannot swap same-shaped `o0` and `o1`. A map that selects OR rather than AND changes the selected interpretation even if a presentation-level relationship still holds.
- Search-limit refusal: choose a request whose target is not yet established under its declared attempt budget; return NotEstablished, retain full subject, and never cache it as Refuted. A supplied independently checkable certificate may succeed under a separate sufficient replay budget without pretending the earlier search passed.

The independent paper checks in the sealed R1 author and D101 review packets cited in [README](README.md#sealed-review-chain) illustrate finite tables and grammar operands only. They are neither a verified FOEQ kernel nor native evidence for any required control; all controls remain NOT RUN.
