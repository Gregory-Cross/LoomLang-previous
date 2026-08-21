# Callable Materialization Contract

Status: Wave 1 implementation contract derived from Loom target v0.3.2 and roadmap v0.2.2.

The base W1-CM pass is implemented. Exact occurrence-sensitive traversal
candidate recovery is the pending W1-CM-T amendment specified by
`CALLABLE_MATERIALIZATION_W1_CM_T_TRAVERSAL_CANDIDATE_RECOVERY.md`; EA-3D is
blocked until that amendment and the affected SCC authority are implemented
and regenerated.

## Boundary

`CallableMaterialization` consumes `SemanticallyTypedMonoCatProgram` and produces
sealed `CallableMaterializedMonoCatProgram`. Existing Curry, Uncurry, Fix, and
Iterate helper construction may remain in monomorphization. This pass is the sole
authority for callable topology; it does not choose representation, ABI, storage,
or ownership instructions.

The pass consumes the complete module/structure pair. Publication is atomic: on
failure no successor typestate or partial topology is observable.

## Authoritative records

The artifact contains deterministic, arena-indexed records with stable semantic
fingerprints:

```text
CallableProtocolId
CallableTopologyId
CallableConstruction {
    value_node
    helper_definition
    protocol
    ordered logical captures
}
CallableEdge =
    Direct(DefinitionId)
  | RecursiveCurrent(DefinitionId)
  | Indirect { protocol, optional ordered closed candidate set }
CallableProtocolRequirement {
    invocation multiplicity
    environment consumption
    capture mode requirements
    capture lifetime class
    escape policy
    required duplicable capability
    required discardable capability
}
RecursionScc
```

Logical capture paths are semantic paths rooted in bound values. They never
contain offsets, pointer widths, registers, stack slots, environment layout, or
representation IDs. Display names do not define identity.

Categorical elaboration assigns every Curry capture exact relative source
authority: either `LocalLexicalBinder { lexical_ordinal }` or
`CurrentEnvironmentSlot { capture_ordinal }`. Monomorphization preserves that
authority. Missing authority fails closed; CM never reconstructs it from raw
`BoundId` order. Raw `BoundId` values remain diagnostic/runtime-local and never
enter canonical topology. CM does not manufacture one helper-global ultimate
capture root. W1-UL composes environment lineage per construction occurrence.

The semantic `CallableEntrySignatureId` established and validated by W1-SIG is
the existing callable protocol identity. W1-CM preserves it and publishes the
authoritative protocol-to-construction and protocol-to-invocation mapping; it
does not renumber protocols merely to create a new phase artifact.

Every callable construction has exactly one helper/code identity and protocol.
Every invocation has exactly one edge category. Closed indirect candidate sets
are canonically ordered by definition identity and use the conservative meet of
candidate interface requirements. Open protocols declare a conservative
interface requirement and every
admitted candidate must conform.

Traversal primitives that invoke a callable implicitly are language-call
topology too. For every structural occurrence of `OptionMap` or `VectorMap`, CM
publishes a `CallableTraversalInvocation` containing the primitive identity,
the exact callable protocol supplied by W1-SIG, and closed candidates when
authoritatively known. An unresolved candidate set remains explicitly open;
EffectAudit may consume that authority but may not infer a callback protocol
from traversal argument types. Open traversal invocations make their owning
call SCC `ContainsOpenIndirect`.

The current producer conservatively emits every traversal occurrence as open.
W1-CM-T replaces that limitation with a separate occurrence-sensitive
candidate-flow lattice, nonempty canonical closed sets, a cycle-safe
pre-SCC definition-identity prepass, and candidate edges added before the one
authoritative SCC construction. Candidate flow is reconstructed independently;
it is never inferred from names, type similarity, representation, EffectAudit,
or backend behavior.

W1-CM does not derive a construction's final duplicable/discardable capability
from its captures. W1-UL publishes `AuditedCallableUsageContract`, containing
capture capabilities and effective usage/escape authority, and proves that the
construction conforms to the protocol requirement. This avoids a CM/UL cycle.

## Language calls and runtime callbacks

Callable topology contains Loom-language invocation only. Artifact descriptor
drop re-entry and runtime machinery are represented separately:

```text
RuntimeControlEdge =
    DescriptorDropCallback
  | RuntimePrimitive
  | FatalBoundary
```

The `SynchronousSameThreadDescriptorReentryNoHostReentryV1` runtime callback is
not an indirect Loom callable and cannot inherit callable effects, recursion, or
usage authority.

## Recursion

Direct self calls and mutually recursive definition edges form deterministic
SCCs. Every SCC is marked `Closed` or `ContainsOpenIndirect`; a nonrecursive
result from an incomplete call graph cannot prove absence of dynamic re-entry.
`CatCurrentClosure` is legal only in the active captured-recursion context
and becomes `RecursiveCurrent`; it never creates a self-retain. Tail iteration is
recorded as loop topology without choosing a physical loop ownership plan.

The current lowering profile has no explicit hidden-environment operand on
`CatApplyStatic`. Direct static calls to `DefinitionKind::Closure` therefore fail
closed. Semantically valid direct closure-helper calls require a future edge form
carrying exact environment authority; W1-CM does not approximate one.

## Dynamic-dictionary reachability firewall

The current source profile cannot reach dynamic dictionary allocation,
publication, or lifecycle operations. Materialization reconstructs and checks
that fact. If any source-reachable path reaches that lifecycle, the pass fails
closed with `DynamicDictionaryLifecycleUnsupported` until canonical LIR,
interpreter, ownership-validation, and native differential contracts all exist.
Static dictionary selection and erased evidence are not dynamic lifecycle.

## Validation algorithm

1. Traverse every definition-reachable executable node in deterministic order.
2. Reject residual evidence and dangling helper/definition/node references.
3. Resolve constructions and invocation sites using semantic signatures, never
   physical callable shape or display-name lookup. Static declarations arrive
   through an exact binding/elaboration/monomorphization side table.
4. Build logical captures and verify every capture path is complete.
5. Preserve W1-SIG protocol identities and attach interface requirements.
6. Under W1-CM-T, reconstruct every reachable traversal occurrence as exact
   Closed(nonempty) or conservative Open candidate knowledge.
7. Build language-call SCCs once, including all closed traversal-candidate
   edges and excluding runtime-control edges.
8. Validate protocol/candidate/signature compatibility and recursion rules.
9. Independently reconstruct all candidate flow and derived indexes before
   publication.

No downstream phase may rediscover direct/indirect targets or capture topology.

Reachability is node-based, but execution multiplicity is occurrence-based. One
shared `StructuralOccurrenceIndex` records all definition-local root-to-node
paths and is consumed by construction, call, iteration, and callable-value
records. Effect and usage auditing must consume this index rather than
rediscovering multiplicity. Expansion is bounded and fails closed before an
adversarial DAG can exhaust compilation resources.

Fallback semantic propagation preserves binary product association in a
`SemanticFlowTree`. `Unit` remains one semantic value even when its physical
representation has no payload. Physical leaf counting is not semantic arity.

Callable protocol identity is structural: semantic domain/codomain, ownership,
pre-audit effect constraint, and interface requirements define the key. Owner
display names do not. Distinct declarations may therefore share one structural
protocol identity while retaining distinct definition identities.

Canonical encoding is a versioned, length-delimited field protocol with manual
tags for every persisted enum. Adjacent variable-length fields do not require
sentinel bytes: their fixed field order and explicit lengths are authoritative.
Rust discriminants and arena IDs are never encoded. In particular,
`SourceAnchor::Derived.old_id` remains diagnostic and is excluded because
current producers populate it from arena-local node IDs.

## Required diagnostics and tests

Reject missing helper identity, missing protocol, dangling direct targets,
incomplete capture paths, erased-evidence captures, invalid CurrentClosure,
protocol/signature mismatch, incompatible closed/open candidates, physical data
in topology, runtime callback misclassification, and source-reachable dynamic
dictionary lifecycle.

Positive crucibles cover direct scalar calls, captured closures, nested captures,
recursive CurrentClosure, tail iteration, and closed indirect candidate sets.
Construction order and arena allocation must not change canonical topology.
Additional crucibles cover Iterate-step mutual recursion, explicit and
traversal-originated open-indirect SCC
completeness, nested-helper capture scoping, lexical-capture mutation sensitivity,
repeated structural occurrences of shared calls/constructions/iterations,
missing capture authority, capture-ordinal collisions across source classes,
structural protocol identity, derived-anchor arena independence, and bounded
occurrence expansion.

W1-CM-T adds closed OptionMap/VectorMap singleton and union cases, open joins,
per-occurrence shared-node flow, canonical-identity ordering under arena
perturbation, owner/callback SCC cycles, mixed internal/external candidates,
empty-set rejection, and transactional candidate-flow budget failures. The
derived W1-CM-T contract is the complete authority for those tests.

Captured `Fix` and `Uncurry` are not claimed by the current node vocabulary:
those forms carry no explicit environment source and therefore fail capture
coverage if their helper reads one. Support requires a future explicit
construction-environment authority rather than copying ambient captures.

## Exit gate

Every first-class callable and call site has authoritative topology, protocol,
logical captures, SCC membership, and conservative interface requirement. The artifact
contains no target, ABI, representation, or ownership decision.
