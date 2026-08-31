# Usage and Linearity Audit Contract

Status: frozen Wave 1 umbrella implementation contract after the final bounded
UL-C2 lineage-binding correction; derived from Loom target v0.3.2 and roadmap
v0.2.2.

## Boundary

`UsageLinearityAudit` consumes `EffectAuditedMonoCatProgram` and publishes sealed
`UsageAuditedMonoCatProgram`, the final target-independent operational authority.
It emits semantic obligations only. Retain, release, cleanup blocks, storage,
and ABI ownership belong to later physical planning.

## Capability lattice

`UsageCapability { duplicable: bool, discardable: bool }` yields unrestricted,
affine, relevant, or linear behavior. Capabilities derive from semantic models,
finite AVS structure, and callable protocols—not pointer shape, RC handles, Rust
traits, or machine copyability.

Finite products/coproducts use componentwise conjunction. Callable fields use
their `CallableProtocolRequirement`; domain/codomain alone is insufficient. Wave 1
freezes recursive capability equation syntax, guardedness/variance,
monotonicity, and rejection. It does not claim the Wave-3 greatest-fixed-point
solver is implemented.

## Obligations and operations

Stable immutable `UsageObligation` records bind the exact
`SemanticValueLineageIdentity`, capability evidence, creation site, exact
authorized consumers, and required discharge paths. Any retained readable
value origin must equal the origin committed by that lineage. Initial values
use the canonical zero-predecessor lineage; duplicate and promotion results
bind the exact successor lineage published by their producing transition.
Region/outcome-scoped `UsageStateRecord` and `UsageTransition` records carry
path-sensitive state; mutable path results do not enter obligation identity.
Supported semantic actions are consume, borrow, promote, duplicate, and
discard. A no-op sink is not a consumer. Physical RC traffic cannot create
duplication/discard authority.

Every normal and recoverable reachable terminal must satisfy its obligations.
`ProvenUnreachable` has no dynamic obligation. Process-fatal execution is a
terminal cut, not a consumer or recoverable-cleanup promise. Divergence is
neither path elimination nor discharge; every finite transition remains valid.
Caller-constructible bare `Unreachable` is rejected.

## Borrow provenance

```text
BorrowRootExpr =
    Concrete(SemanticBorrowRootId)
  | Static(StableDeclarationKey)
  | Phi(ordered predecessor -> BorrowRootExpr)
```

Every borrow stores the ultimate lifetime-owning root plus exact semantic
projection path. Nested projection extends the path and never substitutes an
unboxed intermediate container as root. Differing-root joins preserve a
predecessor-sensitive `Phi`, promote to independent ownership, remain inside the
branch, or fail closed. They never select one incoming root silently.

`SemanticBorrowRootId` is target-independent usage authority and is distinct
from the physical/LIR `BorrowRootId`. Representation and ownership elaboration
map semantic roots to physical borrow roots; physical IDs never flow backward.

## Calls, captures, and loops

After UL-CM-HANDOFF reconciles its producer, call validation consumes a pre-UL
`CallableProtocolRequirement` and publishes an
`AuditedCallableUsageContract` for each construction containing exact capture
capabilities, intrinsic and protocol-exposed authority, permitted invocation
multiplicity, and effective escape policy. Pre-UL closed-set guarantees use
only pre-UL source/builtin/generated protocol guarantees; capture-derived
intrinsic capability is post-UL and cannot define its own predecessor.

Exact capture paths and modes live in a construction-local capture contract,
not protocol compatibility. The complete argument vector is validated
atomically: one semantic obligation cannot be both consumed and borrowed at the
same call. Multiple borrowed results from the same source retain the same root
and region.

The audited candidate must satisfy every protocol guarantee. Candidate-intrinsic
capability may be stronger than the protocol guarantee, but values exposed
through the protocol may advertise only the protocol guarantee. Protocol false
means “not guaranteed,” not “prohibited.” Audited callable authority retains
capture lifetime and proves its construction-local capture contract. One
concrete admission record is not universal open-runtime admission policy;
genuinely open protocols remain fail-closed without both authorities.

The proposed versioned handoff is specified in
`docs/compiler/USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md`; it is documentation-only
and does not make the current blanket CM requirement authoritative.
Dictionary method escape is validated, but the dynamic dictionary reachability
firewall remains in force: source-reachable
allocation/publication/lifecycle fails closed until its full execution contract
exists.

Tail iteration emits `LoopBackedgeUsagePlan` with current obligations,
next-iteration obligations, borrows, promotions, transfers, and required
discharges. These are finite static recurrence slots, never identities minted
per runtime iteration. Preparation is nonpublishing; commit is parallel and
atomic. No old and new owner may be simultaneously authoritative. Physical
`LoopBackedgeOwnershipPlan` is derived only after target/representation choice.

## Structural regions

Branch and case refinements, obligations, and borrow facts are region-scoped.
Joins validate all incoming paths. Arm-entry consuming-pattern transfer is one
atomic semantic boundary; a failed arm preparation publishes no partial
ownership. Evaluation order remains the order audited by `EffectAudit`.

## Required diagnostics and tests

Reject duplicate affine/linear use, abandoned relevant/linear values, fake
sinks, use-after-consume, unauthorized discard, borrow escape, incompatible or
unrepresented borrow joins, partial loop transfer, RC-copy-as-duplication,
wrong ultimate root, callable/capture mismatch, invalid terminal witnesses, and
dynamic dictionary lifecycle reachability. Also reject a successor obligation
bound to the wrong lineage even when origin/capability-shaped data agree, or a
duplicate/promotion transition whose result lineage and successor obligation
do not bind one another exactly.

Crucibles cover captured managed closures, affine callable duplication,
relevant/linear branch omission, same/different-root joins, nested borrow roots,
loop rotation, checked-failure cleanup paths, and protocol-constrained indirect
calls.

## Exit gate

All currently enabled, production-reachable supported managed closure,
dictionary, vector, and sum paths carry semantic usage proofs; finite
nonrecursive AVS derivation is complete; recursive authority is honestly
deferred; and every emitted obligation can be traced into later LIR ownership
validation without being erased or fabricated. Unsupported dynamic dictionary
lifecycle remains fail-closed rather than satisfying this exit gate by omission.
