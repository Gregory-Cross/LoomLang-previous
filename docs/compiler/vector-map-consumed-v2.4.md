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

## V2.4B2 retained managed outputs

V2.4B2 admits one complementary ownership direction:

```text
Vector<I64>
    + trivial code mapper
    + borrowed factory EnvironmentRef
    ->
Vector<Callable<I64, I64>>
```

The code mapper produces only a trivial `FunctionRef` component. It cannot
return, allocate, borrow, own, or select an `EnvironmentRef`. The retained-
output map operator obtains the environment exclusively from one prepared
external factory projection, structurally assembles the callable candidate,
and explicitly promotes the borrowed environment.

This is an internal compiler contract. V2.4B2 does not introduce a public
source-language `FunctionRef` carrier.

## Structural callable assembly

The exact per-element order is:

```text
load source I64
evaluate code mapper
validate trivial FunctionRef result
obtain prepared factory EnvironmentRef
assemble non-owned callable candidate
validate factory lineage
Retain environment and publish destination ownership
advance source, destination, and retained-output prefixes
```

The code-mapper result contains zero managed components, borrowed components,
ownership atoms, and cleanup obligations. Factory lineage is never inferred
from pointer equality, ABI shape, mapper identity, or destination offset.

The commit performs exactly one `RetainEnvironmentV1`, creates one fresh
owned atom, and registers one `ReleaseOwnedEnvironmentV1` cleanup obligation.
These become visible on one semantic success edge with the destination stores
and prefix advancement. There is no recoverable edge after Retain begins.

Equal environment pointer bits in multiple output elements still produce one
Retain, one distinct logical ownership atom, and one later Release per
element. Source destruction emits no Release because the source is trivial.
The managed destination uses the existing V2.3 ownership-plan and drop-glue
identities.

## Factory projection transaction lease

Preparation acquires a non-owning semantic lease over an already live factory
borrow rooted at `BorrowRoot::OwnedAtom`. The lease binds the factory logical
owner, borrow and region, projection protocol, component path, and map
transaction. It emits no RC operation and creates no cleanup obligation.

The lease remains active through preflight, empty-vector processing, every
mapper call and promotion, destination publication, or internal abort cleanup.
While active, borrow end, factory destruction or consumption, incompatible
mutation, and projection substitution are rejected.

Success and abort terminals release only the map transaction's dependency.
They do not end the caller's borrow. The caller may end that borrow after the
terminal. Path-sensitive validation admits distinct success and abort exits,
so it does not rely on one physical post-dominator or a fake runtime use.

Stable plan and trace identities exclude live borrow-region IDs, ownership
arena IDs, raw pointer bits, addresses, blocks, and transaction-local atoms.
Diagnostic events may retain such data, but stable trace identity uses the
factory logical identity and destination element/ownership ordinals.

## Retained-output preflight and publication

Before consuming source element zero, preparation validates:

```text
unique Published trivial source with no interior borrow or operation
exact I64 source and callable destination layouts
exact V2.3 destination ownership and drop identities
live borrowed factory projection with no cleanup obligation
total, pure, deterministic, status-free and allocation-free code mapper
complete destination allocation and initialized-prefix capacity
disjoint source and destination ranges
complete source and destination component address domains
pre-resolved Retain, Release, and abort contracts
```

Every recoverable preflight failure preserves source authority and the caller's
factory borrow and performs zero Retains.

During mapping:

```text
source_consumed_prefix
    ==
destination_initialized_prefix
    ==
retained_output_count
```

After the final commit, the source allocation is freed once, the complete
managed destination is published, and the transaction lease is released.
The empty path acquires and releases the lease around publication while
invoking the mapper zero times and retaining zero environments.

Abstract ownership execution and legalized LIR use the same structural event
sequence. LIR validation rejects Retain before lineage validation, managed
mapper results, missing or duplicate Retains/obligations, factory cleanup,
prefix mismatch, early source free, or lease-shortening control flow. Native
execution remains deferred to V2.4C.

## Retained-output abort cleanup

If element preparation fails at index `k`, exactly the destination prefix
`[0, k)` is initialized and owns retained environments. The trivial source
has no managed cleanup domain, and destination index `k` is uninitialized.

The statically derived abort plan preflights:

```text
all three prefixes/counts equal k
exactly k live destination obligations at indexes 0..k-1
complete classifier-derived release addresses and alignments
exact V2.3 ownership/drop identities
valid source and destination allocation frees
factory projection excluded from cleanup
strict loop condition index < k
```

Only after the complete release ledger validates does cleanup begin. It
releases destination indexes `0, 1, ..., k-1`, frees the destination
allocation, frees the source allocation, and releases the transaction lease.
It never loads index `k`, inspects the destination suffix, releases a source
element, ends the caller borrow, or invokes ordinary published-vector drop on
the partial destination.

The bounded crucible covers `k = 0`, `1`, `length - 1`, and `length`.
Inclusive-loop, count, factory, descriptor, address-range, stale-ledger, and
free-order tampering fail before the first Release.

## V2.4B2 exclusions

V2.4B2 excludes managed sources, mapper-owned environments, fresh managed
allocation inside the mapper, multiple managed output components, arbitrary
managed products, fallible mapping, in-place reuse, fusion, fold, source
syntax, native managed-map execution, MasterGraph, Lean, and LoomLab.

## V2.4C contract-specific native kernels

V2.4C compiles the three bounded V2.4 ownership contracts as separate closed
Cranelift kernels:

```text
MoveThrough:
    Callable -> Callable
    map RC = 0 Retain / 0 Release

ConsumeToTrivial:
    Callable -> I64
    map RC = 0 Retain / one Release per source element

RetainedOutput:
    I64 + borrowed factory EnvironmentRef -> Callable
    map RC = one Retain per destination element / 0 Release
```

The ownership contract is selected while constructing the native plan. It is
not a runtime tag, dictionary, vtable, pointer-shape test, or descriptor
branch. Moved-source and retained-output destination releases use distinct
native callbacks, so their RC ledger selection is also compile-time
specialized.

Stable kernel identity binds the source and destination layout fingerprints,
applicable ownership-plan fingerprints and drop identities, mapper identity
and operand, B1/B2 plan bytes, ownership contract, factory-preservation
strategy, trace protocol, target identity, pointer width, and pointer
alignment. It excludes JIT addresses, payload pointers, environment pointer
bits, local representation and LIR IDs, allocation order, and process state.
Compilation reconstructs and byte-compares the complete canonical plan.

Native source and destination buffers are independently allocated from the
classifier strides. Every load and store records its semantic component path,
offset, stride, exact machine type and width, and proven alignment. Abort
cleanup uses separate access kinds for destination-prefix and source-suffix
loads; it never infers ownership side from pointer equality or prior stores.

## V2.4C invocation context and ABI boundaries

Every invocation receives one explicit pinned context containing its
fixed-capacity trace sink, RC ledger, logical ownership registry, factory
projection and lease state, failure injection, prefix state, and latched
observer status. The context is forwarded explicitly to every mapper, RC, and
trace callback. No global, `static mut`, thread-local authority, or
process-global pointer registry exists.

All imports use signatures built from the selected Cranelift target
configuration and the default target calling convention. Source and
destination pointers, index, length, factory state, and trace state remain
valid SSA values across mapper and RC calls. Loom assigns no physical
registers and assumes no caller-saved register survives. Test callbacks create
register pressure; correctness is checked from returned values and traces,
not disassembly.

Retained output has two validated lowerings:

```text
factory EnvironmentRef live as SSA across the mapper call
factory EnvironmentRef reloaded from the exact invocation context afterward
```

They produce identical destination values and canonical semantic trace bytes.
The callbacks are non-unwinding `extern "C"` functions and report failures
only through preallocated status fields. Observer overflow or callback failure
does not alter lifecycle execution; terminal ownership state is checked before
the harness reports the observer error. Independent concurrent invocations use
separate artifacts, contexts, trace sinks, ledgers, allocations, and leases.

## V2.4C-R transaction and post-map lifecycle boundary

A successful native map returns an artifact-tethered invocation session. The
map transaction stops after source destruction, destination publication, and
transaction-lease release. It does not end the caller's factory borrow,
release the factory owner, destroy destination elements, or free the
destination allocation.

The session keeps the JIT artifact, invocation backing, RC ledger, logical
identity records, and published destination alive. Safe APIs return owned
copies of destination values, explicitly end the retained-output caller borrow
and release its owner, and destroy the published destination exactly once.
Explicit `finish` is the authoritative proof path and returns a separate final
lifecycle report. A `Drop` implementation is only panic-safety fallback: it is
idempotent, non-panicking, allocation-free, lock-free, and invokes no user
code.

For retained output the required successful sequence is:

```text
map transaction returns Published destination
    -> caller ends factory borrow
    -> caller releases factory owner
    -> destination remains inspectable
    -> destination releases each retained EnvironmentRef
    -> destination allocation is freed
```

The canonical map trace ends at destination publication and transaction-lease
release. Caller lifecycle and destination destruction are recorded only in the
final lifecycle report, so lawful cleanup timing cannot retroactively change
the map's semantic bytes.

## V2.4C native abort and RC balance

Failure injection occurs before source loads for index `k`. Native crucibles
cover `k = 0`, `1`, and `length`:

```text
MoveThrough:
    release destination [0, k)
    release source [k, length)

ConsumeToTrivial:
    prefix [0, k) was released during mapping
    release source [k, length)
    release no destination component

RetainedOutput:
    release destination [0, k)
    release no source component
    release only the map transaction lease
```

Every abort frees destination once, frees source once, publishes neither
partial vector, balances all transaction-owned references, and preserves the
caller's original factory borrow and owner. The caller may finalize that
authority after inspecting the abort terminal. The failure at `k = length`
remains an abort before final publication; it does not silently fall through
to success. Published managed destinations are later destroyed by the
artifact-tethered session through the V2.3 component plan, producing one
post-map Release per owned destination environment.

## V2.4C-R logical callable trace identity

Canonical trace protocol version 2 separates three channels:

```text
semantic ownership/lifecycle:
    logical ownership and logical function identities only

semantic value/result:
    owned I64 values and callable values with logical function identities

physical/diagnostic:
    raw FunctionRef and EnvironmentRef bits, component geometry, and access data
```

`LogicalFunctionIdentity` is a strong Rust type whose domain-separated
fingerprint is only an index hint. Complete length-prefixed canonical identity
bytes are authoritative. Equal fingerprints with unequal canonical bytes fail
closed. Native code addresses, raw callable bits, arena IDs, and payload
addresses never enter canonical map trace bytes.

Source callable fixtures receive stable logical identities. Identity mapping
preserves them; callable XOR mapping derives a new identity from the source
identity, exact mapper identity, mask, and protocol; retained I64 mapping
derives one from the canonical I64 input, mapper identity, mask, and protocol.
Element ordinals locate events and enter a function identity only when the
fixture intentionally defines position-specific semantic functions.

Version-1 trace bytes remain historical V2.4C artifacts and are not accepted
as version 2.

## V2.4C cross-tier differential boundary

One canonical semantic protocol projects the B1 managed-source and B2
retained-output abstract/legalized events into the native event vocabulary.
The projection preserves actual event order and inserts component-store
publication only where the validated LIR schedule places it. It does not sort
events or derive ownership from physical access records.

For successful and injected-abort fixtures:

```text
abstract destination values
    ==
legalized-LIR destination values
    ==
native destination values

abstract canonical semantic bytes
    ==
legalized-LIR canonical semantic bytes
    ==
native canonical semantic bytes
```

The independent native verifier reconstructs exact event order, mapper
results, logical source and destination atoms, prefix transitions, RC counts,
cleanup ranges, free/publication terminals, and the complete physical access
sequence. It distrusts stored counters and rejects semantic or physical
tampering even when trace bytes and their digest are recomputed.

The supported claim is deliberately bounded:

> For the three recorded concrete managed-map contracts on the selected
> target runtime, the abstract interpreter, legalized LIR, and native
> Cranelift execution produced equal destination results and identical
> canonical semantic ownership traces with balanced RC obligations.

This is strong differential evidence for those fixtures. It is not a proof of
the whole compiler, arbitrary managed products, fallible or concurrent user
maps, all targets, source syntax, fusion, or generic fold.

## V2.3–V2.4 substrate hardening checkpoint

The bounded hardening pass makes canonical bytes, not digests or arena IDs,
the authority for target, representation, layout, ownership, and native
kernel plans. Target construction distinguishes data-layout identity from
native triple/calling-convention identity. Representation construction is
target-bound, freezing preserves every `RepresentationId`, and native
emission accepts only an immutable validated backend-legal module.

Destructive map execution is split into recoverable preparation and an
infallible terminal region. Managed-source and retained-output preparations
construct at most one O(N) abort domain before `Mapping`. Failure index `k`
then selects immutable ranges:

```text
managed move-through:
    destination [0,k), source [k,length)

managed consume-to-trivial:
    source [k,length)

retained output:
    destination [0,k)
```

Range selection moves the existing ledger without address recomputation,
allocation, hash insertion, or capacity growth. Every atom, address,
component geometry, counter, successor version, and final balance is checked
before the first release. Cleanup then reaches its terminal state without an
ordinary recoverable exit.

Optimizer authorization now includes complete stable callable identity,
terminates deterministically on recursive physical structures, and rejects a
static-function model until a content-addressed definition identity exists.
The direct-product LIR interpreter executes the checked store/publication/load
plan and rejects path, offset, type, representation, or order tampering.

Native evidence distinguishes observed JIT operations, host lifecycle
operations, derived audit facts, and expected semantic events. Invocation-
local sequence ordinals preserve interleaved order without global or
thread-local trace state. These results are bounded conformance evidence, not
a formal proof or a claim about V2.5.
