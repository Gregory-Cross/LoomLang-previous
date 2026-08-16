# Callable Materialization Contract

Status: Wave 1 implementation contract derived from Loom target v0.3.2 and roadmap v0.2.2.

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
CallableUsageContract {
    invocation multiplicity
    environment consumption
    duplicable bound
    discardable bound
    capture lifetime class
    escape policy
}
RecursionScc
```

Logical capture paths are semantic paths rooted in bound values. They never
contain offsets, pointer widths, registers, stack slots, environment layout, or
representation IDs. Display names do not define identity.

Every callable construction has exactly one helper/code identity and protocol.
Every invocation has exactly one edge category. Closed indirect candidate sets
are canonically ordered by definition identity and use the conservative meet of
candidate contracts. Open protocols declare a conservative contract and every
admitted candidate must conform.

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
SCCs. `CatCurrentClosure` is legal only in the active captured-recursion context
and becomes `RecursiveCurrent`; it never creates a self-retain. Tail iteration is
recorded as loop topology without choosing a physical loop ownership plan.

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
   physical callable shape.
4. Build logical captures and verify every capture path is complete.
5. Intern protocols by canonical semantic signature plus usage contract.
6. Build language-call SCCs, excluding runtime-control edges.
7. Validate protocol/candidate/signature compatibility and recursion rules.
8. Independently reconstruct all derived indexes before publication.

No downstream phase may rediscover direct/indirect targets or capture topology.

## Required diagnostics and tests

Reject missing helper identity, missing protocol, dangling direct targets,
incomplete capture paths, erased-evidence captures, invalid CurrentClosure,
protocol/signature mismatch, incompatible closed/open candidates, physical data
in topology, runtime callback misclassification, and source-reachable dynamic
dictionary lifecycle.

Positive crucibles cover direct scalar calls, captured closures, nested captures,
recursive CurrentClosure, tail iteration, and closed indirect candidate sets.
Construction order and arena allocation must not change canonical topology.

## Exit gate

Every first-class callable and call site has authoritative topology, protocol,
logical captures, SCC membership, and conservative usage contract. The artifact
contains no target, ABI, representation, or ownership decision.
