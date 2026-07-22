# Architecture Decision Ledger

This ledger separates production architecture from research questions and
retired proposals. The machine-readable authority is
`docs/architecture-decisions.toml`; this document records the rationale in a
form suitable for design review.

The checker validates exact decision identities and source references. It does
not ban terminology or scan historical prose: rejected ideas may still be
discussed as history, negative design evidence, or bounded research.

## ADL-ADOPT-001

Bounded typed categorical optimization is the production optimizer model:
typed semantic regions, bounded equality saturation, evidence-authorized
rules, replayable certificates, exact physical planning, and transactional
fallback.

## ADL-ADOPT-002

`ExtensionalSet<A>` is an adopted future algebraic concept requiring explicit
`Equality<A>` and `StableHash<A>` evidence. HAMT storage is one privileged
representation, not a universal runtime ontology.

## ADL-ADOPT-003

The misspelled `docs/specfications/` directory is frozen as a compatibility
path. Renaming it requires a separate atomic migration of requirement anchors,
CI, tooling, and external references; this milestone does not perform a partial
rename.

## ADL-ADOPT-004

Truncated partition-matroid optimization budgets are adopted as a feature-gated
fast path. Each eligible function contributes independently planned alternatives
to one disjoint function partition, at most one alternative may be selected per
function, and rank truncation limits the total optimized functions. Exact
backend-instruction reduction is the initial modular benefit. The emitted
certificate proves only this bounded selection theorem.

## ADL-SUPER-001

The separate LCG/direct-combinator backend is superseded by the typed pipeline
from MonoCat through SSA LIR, ownership validation, storage legalization, and
backend-legal LIR. Categorical semantics do not bypass physical validation.

## ADL-SUPER-002

Section-number comments, grep checking, and source-order inference are
superseded by stable requirements, Loom-owned implementation markers,
executable validators, maintained test identities, and certificate replay.

## ADL-REJECT-001

Universal persistent runtime collections are rejected. Borrowed sources need
persistent or copy-on-write semantics; consumed unique sources may reuse their
physical representation without exposing mutation.

## ADL-REJECT-002

A universal tagged `LoomValue` equality is rejected. Equality remains an
explicit algebraic model selected or derived for a particular value space.

## ADL-RESEARCH-001

Generic greedoid or matroid extraction is research-only. A concrete planning
problem may use those algorithms only after its feasible family is proved to
satisfy the necessary axioms. Certified partition/truncation fast paths are
active precisely because their structure is validated by construction, not
inferred from an arbitrary independence predicate.

## ADL-RESEARCH-002

Thermodynamic descriptions and annealing controls are research-only. Production
saturation terminates through explicit semantic completion or hard resource
limits.
