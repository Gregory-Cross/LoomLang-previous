# Representation-parametric consumed vector map V2.4

## V2.4A boundary

V2.4A generalizes consumed vector mapping across two independently classified
direct, fixed-size, trivially owned element representations. It proves:

```text
Vector<A> + (A -> B)
    -> distinct checked Vector<B> allocation
    -> ascending source load / mapper / destination store
    -> equal source-consumed and destination-initialized prefixes
    -> source free
    -> destination publication
```

The proof matrix is:

```text
I64              -> I64
Pair<I64, I64>   -> I64
I64              -> Pair<I64, I64>
Pair<I64, I64>   -> Pair<I64, I64>
```

Managed inputs or outputs, dynamic layouts, fallible mappers, in-place reuse,
map fusion, general callable dispatch, and source syntax are excluded. Managed
map ownership is V2.4B.

## Stable plan and concrete boundary

`ConsumedVectorMapPlan` binds separate source and destination
`TrivialVectorMapElementPlan` records. Each record contains its own classifier
layout fingerprint, size, stride, alignment, and path-ordered scalar
components. Plan derivation requires both layouts to be concrete and the
mapper contract to be total, pure, status-free, trap-free, allocation-free,
ownership-trivial, and deterministic.

The stable plan encoding includes semantic carrier, layout, mapper, signature,
and protocol identities. It excludes `RepresentationId`, arena allocation
order, pointers, and map iteration order. A plan-cache digest match is only a
lookup hint: unequal canonical bytes fail closed.

## Complete allocation and consumption preflight

Before source consumption, `checked_destination_map_allocation` proves:

```text
payload_bytes  = length * destination_stride
payload_offset = align_up(runtime_header, allocation_alignment)
object_end     = payload_offset + payload_bytes
allocation     = align_up(object_end, allocation_alignment)
```

Every operation is checked against the selected target's addressable object
limit, an explicit allocator limit, and the initialized-prefix capacity.
`prepare_consumed_vector_map` then proves unique source ownership, zero
interior borrows, matching source layout, a fresh destination allocation, and
non-overlapping live source/destination ranges. It performs no source state
change. Equal bases, partial overlap, range overflow, or stale authority fail
closed.

## Strict per-element dataflow

`LegalizedConsumedVectorMap` encodes, for every ascending index:

```text
load every source semantic component
evaluate the mapper exactly once
store every destination semantic component
advance both prefixes exactly once
```

After the final index it encodes:

```text
free source allocation
publish destination
```

This is a semantic LIR dataflow contract, not a demand that a final machine
scheduler preserve textual adjacency of independent address arithmetic.
`validate_legalized_consumed_vector_map` independently reconstructs the entire
schedule and rejects omitted, duplicated, reordered, or early phases.

Source and destination components use their own classifier-derived strides,
offsets, types, and alignments. Padding is never represented as a component.
V2.4A mappers produce no `Retain` or `Release`.

## Dual-prefix and publication invariant

At every completed iteration:

```text
source_consumed_prefix
    ==
destination_initialized_prefix
    ==
completed_element_count
```

No destination slot outside the initialized prefix is semantic data. The
source remains unobservable once semantic consumption begins, is destroyed
after its final read, and can never be published again. The destination is
published only after its initialized prefix equals the source length. Empty
maps perform no component access but still preserve source-free-before-
destination-publication ordering.

## Native direct-trivial kernel

`NativeConsumedVectorMapKernel` owns its Cranelift module and one concrete map
plan. The generated function accepts distinct source and destination payload
pointers plus length. It uses independent source and destination strides,
loads exact `I64` components, evaluates one admitted mapper, and stores exact
destination components.

The host harness allocates independent aligned word buffers, validates their
concrete live ranges do not overlap, copies values using semantic component
paths and offsets, executes the JIT function, and returns owned values. It
exposes no borrowed native memory.

The native audit records exact per-element scalar load/store counts, one mapper
evaluation, one destination allocation, one source free, one destination
publication, zero padding accesses, and zero RC operations. The four proof
pairs and the empty case have identical abstract, legalized, and native
semantic event streams.

## Failure boundary

All recoverable failures occur during plan derivation or preflight, before
source consumption. Once traversal begins, the selected V2.4A mapper and loop
are infallible under the proved target layout. A hardware fault is fatal; it is
not modeled as a recoverable partial map.

Rejected cases include unresolved or managed layouts, mapper signature or
operational mismatch, complete allocation overflow, target or allocator
limits, prefix overflow, aliasing or overlap, malformed value shapes, stale
prepared tokens, plan mismatch, and noncanonical LIR schedules.

## V2.4B1 managed-source boundary

V2.4B1 admits exactly one managed direct source carrier:
`Callable<I64, I64>`, represented by a trivial `FunctionRef` and one owned
`EnvironmentRef`. It proves two explicit ownership contracts:

```text
Callable -> Callable
    move EnvironmentRef lineage into the destination
    zero Retain
    zero Release during successful map

Callable -> I64
    consume EnvironmentRef during mapping
    zero Retain
    exactly one Release per committed source element
```

`ManagedConsumedVectorMapPlan` binds the source layout, source ownership plan,
source drop identity, exact managed component, mapper identity, ownership
contract, and destination profile. A managed destination also binds its V2.3
ownership-plan and drop-glue identities. Canonical plan bytes exclude
snapshot-local representation or ownership IDs. Digest matches are confirmed
by complete canonical-byte equality.

The planner fails closed for incomplete ownership contracts, reversed
component paths, Retain-bearing transfer, unresolved ownership, and any
source or destination profile outside this bounded callable proof carrier.

## Managed map preflight and element commit

Global preparation proves the published source is uniquely owned, has no
interior borrows or active operation, retains its owner cleanup obligation,
and contains one distinct active owned child atom per element. It also proves
the exact source and destination layouts, complete destination allocation,
and disjoint live ranges. Preparation is read-only.

Each element then follows this ownership schedule:

```text
load FunctionRef and EnvironmentRef
move source ownership into mapper authority
evaluate the mapper once
validate the result ownership contract
store destination components
publish the destination element and consume source ownership
advance source-consumed and destination-initialized prefixes together
```

The move-through contract creates a fresh destination logical atom carrying
the exact source lineage and performs no RC operation. Equal native
environment pointer bits never coalesce distinct atoms. The consume-to-trivial
contract releases the source environment exactly once and publishes no
managed destination obligation. `FunctionRef` is always trivial.

After a successful traversal, the source allocation is freed without invoking
ordinary source-vector drop, because every child obligation has already moved
or released. Managed destinations use the exact V2.3 drop descriptor and
ownership-plan identity when they are later destroyed.

## Managed map abort plan and cleanup

V2.4B1 defines two static abort variants:

```text
MoveThrough:
    drop managed destination prefix [0, k)
    drop still-owned source suffix [k, length)

ConsumeToTrivial:
    drop still-owned source suffix [k, length)
    no managed destination-prefix cleanup exists
```

`ManagedMapAbortPlan` is derived solely from the validated map plan. Before the
first abort release, `prepare_managed_map_abort_cleanup` validates the complete
release ledger: prefix state, logical atoms, cleanup obligations, allocation
ranges, descriptor identity, semantic component path, exact machine type and
width, alignment, stride, offset, and release operation.

After preflight, cleanup has no ordinary failure edge. It releases the
destination prefix in ascending order, then the source suffix in ascending
order, frees the destination allocation, and finally frees the source
allocation. It never inspects or releases `FunctionRef`, padding, already
consumed source prefix elements, or uninitialized destination suffix slots.
The source and destination allocations are never exposed as partial vectors.

The bounded injected-failure crucible covers `k = 0`, an interior prefix, and
`k = length` for both ownership contracts. Descriptor, range, variant, and
ledger tampering all fail before the first release.

## V2.4B1 exclusions

V2.4B1 does not provide a native managed-map kernel, a fallible user mapper,
managed-output construction beyond the bounded callable carrier, general
callable dispatch, map fusion, generic fold, source syntax, or in-place reuse.
Native cross-tier execution is V2.4C.
