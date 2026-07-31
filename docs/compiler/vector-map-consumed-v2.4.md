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
