# Lean import and memory: preserve meaning, then realize a selected use

September 12, 2026. Informative recovery synthesis and proposed library contracts;
not language adoption, an implemented importer or memory manager, or a new
Foundation/W2-PREVIEW prerequisite. This companion extends the
[Regina account](regina-second-pass-constructive-contracts.md), not its raw records.

## 1. Exact sources and three useful responsibilities

The supplied [Draft9 ledger](LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.9.md)
has SHA-256 `0236aa75e4df81d21986750581642960508523b0216cf321856b4bba7424982f`.
Its [Lean/MM additions](LEAN_TRANSPILER_AND_MEMORY_RECOVERY_2026-09-12.md),
SHA-256 `e3d7b2fab08a5697d0d566eea3289febf1bbdc5fe978bd764a76cb6261148030`,
contain the same §§56–63 and RC-455–502. Draft8/Regina and earlier source pins
remain unchanged. The accompanying cross-connection review is a proposal, not
authority to create Draft10 or rewrite historical dispositions.

The useful progression is to retain a mathematical subject, establish a selected
Loom interpretation, and establish any executable realization that a consumer
needs. These are responsibilities, not three compulsory IRs or a universal
`Imported → Verified → Executable` status ladder. An exact foreign theorem can
remain useful for inspection while unsupported by a Loom bridge. A supported
semantic query need not execute its mathematical objects. Native or foreign
execution needs further operational authority.

The source reports 24 miniature Python groups under normal, `-O` and `-OO`
execution. Those are supplied contract-model results, not reruns here, authentic
Lean exports, compiled Rust sketches, Loom execution or performance evidence.
The historical parser modules and `CraneliftCodegenState` refactor remain
source-recovery leads; their old success reports are not current conformance.

### September 12 Draft10 continuation

The separately selected [Draft10 ledger](LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.10.md),
SHA-256 `9f273eec5e57df794d9e0816a18620660b94851047587a943540fd4f694441fb`,
and [cross-ledger synthesis](LOOM_CROSS_LEDGER_SYNTHESIS_2026-09-12.md),
SHA-256 `c9b424202b6ea4b5a376639e6ea63c117ee6d7607cc929e415335e2405f1e979`,
supply the same new §§64–73. The dated reassessments below preserve the Draft9
account above; its earlier review did not itself authorize this successor.
RC-503–506 are new to this recovery inventory, not claims of novel mathematics.
The two new reviews also refine the first experiment and partial-traversal work.

The synthesis reports 14 Python reference groups in three interpreter modes.
Its cited controls ZIP was not supplied for this integration. Neither its source,
receipts nor outputs were inspected or rerun here. Those reports do not establish
an authentic Lean bridge, compiler execution, general theorem or measured gain.

<a id="authentic-import"></a>
## 2. Keep the terms that determine the selected meaning

A future experiment selects an authentic producer/decoder pair: Lean and exporter
revisions, package/environment closure, format version, options, declaration roots
and resulting bytes. The [official exporter](https://github.com/leanprover/lean4export)
documents a separate executable and structured export. A historical indexed
adapter and a newer NDJSON adapter can coexist under their own selected schemas;
recognizing a version header does not establish compatibility. No exporter
version or toolchain is selected by this document.

Losslessness is relative to that interface. Retaining the exact exported graph
does not reconstruct omitted tactic scripts, elaborator annotations or source
formatting. Preserve raw export and provenance alongside the interpreted content.
A readable `.loom` view is useful for inspection/restart; it is not an independently
editable second authority. An actual ordinary-source projection needs its own
binding and correspondence checks.

Meaning-bearing fields include each constant occurrence's universe application;
bound-variable references and dependent codomains; exact projection receiver,
structure and field; constructor parameters, indices and proof/data roles; and
declaration kind, body availability, reducibility, safety and assumptions as
separate facts. Alpha-renaming display binders need not change meaning; changing
which binder a reference denotes does. Classifying a telescope precedes deciding
runtime fields. An implicit binder is not automatically erasable.

The continuing Boolean example supplies two models on one carrier:

| Selected receiver | `combine(False,True)` | `unit()` |
|---|---|---|
| BoolAndMonoid | False | True |
| BoolOrMonoid | True | False |

`project(unit, BoolAndMonoid)` and `project(unit, BoolOrMonoid)` therefore cannot
collapse to one field label. A model member may reduce to a lambda or inherited
projection, not necessarily a global function name. Preserve its exact term,
substitutions and origins. A candidate directory can index both models, and a
short-name index can find several `combine` operations; neither selects a meaning.

[Instance registration](https://lean-lang.org/doc/reference/latest/Type-Classes/Instance-Declarations/)
is distinct from a definition merely inhabiting a class. For already elaborated
terms, retain the selected implicit arguments; reproducing source-level search
instead requires its registration/scope/policy context. Discovery order cannot
overwrite the witness already bound into a theorem. Namespaces, visibility,
module provenance and emitted filesystem placement likewise remain distinct.

<a id="correspondence"></a>
## 3. Admit a dependency closure and check its interpretation

Continue decoding independent components when useful, but admit a relying root
only with its required validated closure. Missing constructors, universe entries,
selected models or assumptions cannot be replaced by plausible placeholders.
Mutual declarations reserve a complete group privately and publish together after
validation; that mechanism neither permits circular proof justification nor
establishes support for every recursor. Quarantined records remain recoverable.
Report requested, decoded, formed, interpreted and consumed declarations with
separate denominators, not a percentage of parseable files called correctness.

A small proposed correspondence checker can consume a derivation of
`Γ ; J ⊢ e ↦ t`, where J binds the exact source/target environments and selected
interpretation. Its selected grammar might include constants with universe
substitutions, applications, supported binders, receiver-bound projections and
the chosen proposition/model operations. Each rule checks its premises, context,
substitution and result; unsupported forms have no derivation in that bridge.
The importer proposes the derivation and an independently specified checker
validates it. This is not a universal proof IR or an admitted F01–F05 method.

Source proof validity and target correspondence are different obligations.
`True AND x = x` is valid; changing only AND to OR yields a false target at
`x=False`. Parsing, roundtripping and checking the original proof can all succeed
while that translation fails. This finite independent oracle complements the
syntax-directed bridge; it does not establish its soundness for arbitrary terms.
Intended-statement matching also binds the trusted environment and assumptions,
not just a same-spelled theorem. [Lean proof-validation guidance](https://lean-lang.org/doc/reference/latest/ValidatingProofs/)
is supporting precedent, not a Lean-to-Loom correctness result.

Carrier equality, proposition equivalence, Boolean decision and temporal
invariance have different interpretations. A theorem is not automatically a
boxed trace assertion. Mathematical integer associativity does not permit
reassociation of checked i64 addition: with M the maximum i64, `(M+1)+(-1)`
fails while `M+(1+(-1))` succeeds. A domain restriction or outcome-aware bridge
has to establish the exact claim the executable consumer uses.

### Draft10 reassessment: substitution preserves correlated selections

Make the source and target contexts explicit: `Γ ; Δ ; J ⊢ e ↦ t ▷ d`.
For the chosen fragment, accepted d must establish the intended interpretation,
not merely obey a derivation-tree grammar. J's entries themselves need justified
meanings; a producer-selected axiom that AND means OR defeats an otherwise
independent checker. State the rule-soundness argument and its assumptions.
Interpreting the selected target fragment back into a trusted checking environment
is another possible validation route, not a second mandatory implementation.

The reusable obligation is substitution preservation:
`translate_J(e[σ]) ≃ translate_J(e)[translate_J(σ)]`, for well-formed paired
substitutions. Here ≃ is the declared semantic relationship, not byte equality.
An induction over the admitted syntax must handle paired binder extension,
capture avoidance, each constant's universe arguments, model-sort selections,
projection receivers and retained domain premises. Preserving general dependent
Pi syntax in the archive does not admit a general dependent translation rule.

For `op_M(unit_M,x)=x`, substituting the conjunction model gives `True AND x=x`;
substituting disjunction gives `False OR x=x`. Each is valid. Mixing OR with
the first model's True unit fails at False. The receiver preserves a correlation
between fields, not just their individual names. Start with these two models,
selected Boolean logic and the function/projection forms actually needed.
Finite mutation controls complement, but do not prove, the substitution theorem.

<a id="representation-relations"></a>
## 4. Useful dependent and quotient interfaces

For finite sequences, use `ρ_A(n,xs) ⇔ xs∈Seq(A) and length(xs)=n`.
The empty constructor establishes index 0; cons maps index n to n+1; append
maps n,m to n+m; a pure total map preserves n. These follow from the selected
sequence operations, not the spelling `Vec` or a phantom field. A deliberately
mismatched length fails the relation. A `Fin n` interface additionally needs
`0≤i<n`; at n=0 there is no valid index. General dependent fibers can have
different payload shapes and are not thereby reduced to one unconstrained list.

For a quotient by `~`, expose an observation f only when
`x~y ⇒ f(x)=f(y)`; multiargument operations respect the relation in each input
and their claimed output relation. Under parity equivalence, parity is a valid
observation, but `x<1` is not: 0 and 2 are equivalent and disagree. A selected
canonical representative can be useful without being universally available.
[Quotient elimination](https://lean-lang.org/doc/reference/latest/The-Type-System/Quotients/)
provides this respectfulness precedent, not automatic executable equality or
permission for arbitrary representative inspection.

These are scoped representation relations: state formation, admitted operations,
preservation, observations and failure behavior separately. The same pattern can
describe an abstract enclosure or a foreign-runtime realization, but their
relations and checking methods need not coincide. In particular, existence of
one concrete run matching each successful semantic step does not prove that
every concrete execution is allowed. An executable claim must cover every
behavior admitted by its implementation/policy, including relevant failure,
divergence, interference and cleanup, with the required simulation/refinement
direction. A successful-step diagram alone supplies neither safety nor liveness.

### Draft10 reassessment: a finite quotient can finish exactly

RC-505 supplies a constructive endpoint for some empirical groupings. Fix a
closed finite state set X, finite action alphabet A, complete deterministic
total transition table δ and observation o. Refine the observation partition
by successor-class signatures for every action, never merging an earlier split.
There can be at most `|X|−1` strict refinements when X is nonempty. A separate
checker validates complete state/action coverage and, for every proposed class,
equal observations and class-equal successors. Induction on action words then
establishes equal observations after every finite word and well-defined quotient
transitions. This is a restricted instance of
[stable partition refinement](https://arxiv.org/abs/cs/0612120v2), not a general
program-equivalence algorithm.

For one action `tick`, this complete illustrative table gives a small control:

| State | Observation | tick successor |
|---|---|---|
| p | 0 | r |
| q | 0 | s |
| r | 0 | r |
| s | 1 | s |

The initial class `{p,q,r}` is not stable: tick distinguishes q. The partition
`{p,r}`, `{q}`, `{s}` is stable for this exact table. Changing r's successor to
s invalidates that old partition. No table was executed for this explanation.

When enabled actions, failure, termination or resource bounds are observed,
encode their distinctions explicitly, for example as terminal/failure states
and action outcomes under a justified totalization. Equal returned values alone
do not establish those claims. A timeout does not make an unbounded program
closed and finite. Applying the quotient to a program needs a separate relation
to that machine, and class identifiers remain local to its exact contract.

<a id="memory-realization"></a>
## 5. Semantic ownership before allocation

The source contract first distinguishes move, borrow and permitted duplication.
A move transfers an existing ownership token; a borrow uses an owner that stays
live; an admitted duplicate creates another owner. An RC-backed allocation does
not make a nonduplicable closure duplicable. An escaping uniquely owned closure
can have surviving storage without requiring shared ownership.

The [Lean FFI](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Foreign-Function-Interface/)
makes the separation concrete: borrowed annotations affect compiled/runtime
calling behavior without changing logical type. Offline mathematical ingestion
does not therefore choose a runtime. A native Loom realization and an explicitly
selected Lean-linked realization each need exact argument modes, capture use,
result/borrow roots, initialization, symbols, target/ABI, failure and cleanup.
Failure of the native bridge cannot silently activate the foreign alternative.

A uniqueness-guided candidate may reuse unshared storage while the shared case
preserves an observable retained alias. [Lean's reference-counting account](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/)
provides a precedent for this distinction, not a universal RC mandate. Compare
the two cases for one unchanged operation before measuring allocations or time.
An estimated likelihood of uniqueness is not the required guard.

Separate resource questions remain visible:

| Question | Decisive proposed control |
|---|---|
| Storage reset versus finalization | A region owns a nested resource; resetting bytes alone does not release it. Transfer or discharge remaining obligations exactly once before reclaiming backing storage. |
| Transitive escape and completion | A returned container hides an interior borrow, or a callback retains it after task completion. Check actual last access, joins and adopted/caller-owned regions. |
| Allocation contract | A 16-byte header before 32-byte-aligned payload needs a suitably aligned offset, not blindly base+16; size arithmetic, allocator and finalizer agree. No universal header is selected. |
| Partial construction | Fail after acquiring one owning child: release only acquired ownership, preserve borrowed fields, reclaim raw storage, publish no incomplete object. |
| Destruction and count bounds | Deep linear-tail destruction, branching worklist failure and count overflow have separate contracts; a fallible worklist does not implement an unconditional no-fail drop. |
| Sharing capabilities | Thread-local versus cross-thread ownership and acyclic DAGs versus cyclic objects require their own formation/FFI restrictions. Immutable syntax alone proves none of them. |

Safety, discharge on completed exits, eventual cleanup, bounded retention and
latency are distinct guarantees. Nontermination can retain a safely accessed
resource. An interrupted observation is not completed cleanup or proof of
divergence. A region, RC or tracing choice is judged against the selected
guarantees, not universal zero-cost, leak-free or globally optimal claims.
Rank only admissible allocation candidates under a declared workload/cost model.

### Draft10 reassessment: a traversal owns its partial state

A datatype dissection distinguishes already transformed B values from remaining
A values. [McBride's dissection account](https://pureportal.strath.ac.uk/en/publications/clowns-to-the-left-of-me-jokers-to-the-right-pearl-dissecting-dat/)
provides the polynomial map/fold and tail-recursive precedent. For a consuming
tree traversal, a frame can retain a completed left B subtree while the right A
subtree is still unprocessed. A callback failure must account for both under
their different ownership contracts, as well as any current callback-owned
resource. It cannot publish a whole B tree or assert restoration of consumed A.

This gives a precise future control: stop after the first successful child,
fail the next callback, and check the exact produced, retained, transferred and
released obligations. A borrowed traversal has a different contract. Explicit
frames can support a stack-safe implementation but do not prove constant space,
infallible worklist allocation, effect-order preservation or automatic rollback.

<a id="memory-planes"></a>
## 6. Three memory problems within the existing scopes

Archive memory retains immutable terms, evidence and exact identities. Session
working memory holds decoded DAGs, indexes, candidate sets and recomputable
search state. Runtime memory holds executable values governed by usage,
representation, ownership and ABI contracts. These planes are not three new
authority graphs or a one-to-one renaming of MG/SSG/PSG.

MG packages retain mathematics; SSG pins availability and policy independently
of residency; PSG binds a program's selected mathematics and justifications.
All can reference archive content. A reasoning overlay can be evicted without
changing a mathematical subject, while rechecking still needs exact recoverable
evidence and applicable context. A dependency index helps retrieval but is not
the proof. Backing storage remains live for borrowed views. Digests identify
candidates for comparison, not a substitute for complete collision handling.

The shared syntax family `T₀=leaf; Tₙ₊₁=pair(Tₙ,Tₙ)` has n+1 distinct nodes
and `2^(n+1)−1` unfolded occurrences. Sharing avoids unnecessary archive expansion;
it does not make occurrence-sensitive interpretation free. Cache keys account
for binders, environments and substitutions. Node/occurrence counts, bytes,
normalization work and destruction depth remain independently bounded questions.
No runtime MM redesign is needed merely to retain this DAG faithfully.

Incremental reuse follows immutable subjects and actual support. Moving a
readable declaration to another file need not change its mathematics; replacing
its selected operator does. Adding a competing model can change a new implicit
resolution request without changing the old explicit binding or either model.
Keep the relevant candidate-scope and failed-lookup dependencies when a reuse
claim relies on them. Eviction/recomputation and semantic invalidation are
different events; a cache hit alone reestablishes neither admission nor authority.

### Draft10 reassessment: retain results, not every resident copy

An unpublished session-local theorem may have only one retained derivation.
Dropping that sole copy is not routine eviction of a reconstructible index.
Before discarding it, the selected retention policy needs durable publication,
another accepted recoverable support, or an explicit loss of future availability.
None of those storage events makes the mathematical proposition false. An already
admitted conclusion can be consumed without reloading its proof only when that
consumer's policy allows it; a fresh-check request may need the cold body.
The [evidence-portfolio account](../../spec/drafts/specification-suite/compiler/checking-summaries-and-incremental-answers.md)
keeps exact alternative supports separate from present availability and cost.

A context-independent decoder can share open syntax once. Scope-dependent
checking still keys on its relevant context/support; closed operations may need
less. Requiring the entire session in every key is not the remedy for omitting
a relevant binder. A shared derivation node likewise needs the exact judgment,
not just a matching expression. Sharing storage does not erase semantic uses.

<a id="convergence"></a>
## 7. Preserve current answers to historical failure modes

RC-498's family interface supplies `Layer<A>` and map returning that same
family's `Layer<B>`; a consuming fold need not demand universal Clone. The
historical corrected Rust sketch remains uncompiled. Child order, effects,
finite termination/productivity and stack safety need their own account. Concrete
Option/List/tree descriptions can precede generic constructor-polymorphic syntax.
RC-483 connects naturally to the [one-hole context construction](regina-second-pass-constructive-contracts.md#datatype-contexts).

RC-499's `Nil` parameter is a scoped inference unknown, not a Bottom value.
`Cons(1,Nil)` constrains the tail; independently instantiated empty sequences
can have different element types. Unresolved executable substitutions stay
unresolved rather than acquiring an invented Bottom layout.

RC-461/500 already converge with target `TARGET-GEN-003–004`: exact group and
member reservations, complete substitutions and selected model/operation/behavior
identity, atomic publication, and separate authorization/build/artifact identity.
The [bounded generic contract G-01–G-05](../../compiler/GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md)
retains its limits, including the still-required owning recursive-specialization
contract. This is target convergence, not a claim of implemented source generics.

RC-501 converges with `TARGET-LIR-004–006`: shared validated target-aware lowering
can serve JIT and AOT while retaining distinct code lifetime, symbol, linking and
artifact obligations. The [target](../../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md)
does not require identical emitted bytes or a new native bundle. Recover the
historical shared-lowering insight, not direct PCG backend entry or name fallbacks.

<a id="next-experiment"></a>
## 8. What to do now, and what needs a future consumer

| What | Where / manner | When |
|---|---|---|
| Faithful import, models and selected correspondence | Model chapter pair and §§2–3; informative constructions | Capture now; first separately authorized W4 import experiment |
| Complete keys, atomic groups and shared native lowering | Existing generic/native target owners; convergence, not redesign | Their already registered implementation boundaries |
| Sequences, quotients and structural contexts | §§4/7 and library companions; scoped library experiments | Selected admitted operations/realization, not all dependent syntax |
| Archive/session/runtime distinction | Existing MG/SSG/PSG and §6; storage responsibility clarification | Before the first relying archive/cache/lifetime interface |
| Ownership, regions, reuse and foreign execution | §5 and existing usage/native profiles | One separately selected real resource consumer |
| Legacy parser/Cranelift bodies | RC-481/501 source locators; historical leads | Only if bounded source recovery is selected |
| Name binding, phantom invariants, RC-chosen duplication, PCG bypass | Retain counterexamples; superseded mechanisms | Do not restore as fallbacks |

The first experiment is one authentic pinned Lean dependency closure, two
selectable models, one law and an independent interpretation checker. Include
receiver/universe/binder, wrong-operator, missing-dependency and partial-group
controls. A readable output is useful; no broad corpus percentage substitutes
for the relationship. Later, two ordinary clients and one resource-sensitive
realization can test consumption after its bridge is actually admitted.

Draft10 sharpens that future integration: establish the tiny bridge's meaning
and substitution argument, then reuse the one interpreted law at both exact
models through two ordinary consumers. Name the source-proof validation and
assumption policy as well as the authentic closure. An effectful or fallible
consumer still needs its own realization. The schematic reported controls are
preparation, not completion. Datatype traversal, explicit certificate reduction
and a closed-machine quotient are independently selectable library experiments;
none becomes a prerequisite for this import experiment or current compiler work.

The [live roadmap](../../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md) retains
current compiler priority and exact stops. The versioned W4-LI1–LI5 sequence,
W3 linear-tail versus branching boundary, W7 recursion/FCON separation and
W6-AOT prerequisites remain unchanged. No new gate, experiment execution,
adoption or current compiler completion is claimed here.
