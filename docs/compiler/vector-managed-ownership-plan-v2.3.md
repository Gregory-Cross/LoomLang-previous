# Managed vector element ownership plan V2.3

## Checkpoint boundary

V2.3A admits ownership planning for one fixed-size, direct vector element with
exactly one owned managed component. The proof carrier is the existing callable
protocol:

```text
Callable<I64, I64>
    FunctionRef       trivial
    EnvironmentRef    managed
```

V2.3B implements checked allocation, strict-prefix construction, the linear
semantic commit, prefix-exact construction failure cleanup, and final
publication. The commit emits no Retain and the construction cleanup releases
only vector-owned `EnvironmentRef` components. V2.3C implements exact
descriptor-backed destruction of published vectors. V2.3D implements borrowed
callable projection, path-sensitive interior-borrow liveness, and explicit
non-consuming promotion. Native interpreter/LIR/JIT RC trace agreement remains
deferred to V2.3E.

## Existing implementation audit

| Concern | Existing authority | V2.3A use |
| --- | --- | --- |
| Element geometry | `VectorElementLayout` in `src/compiler/vector_element_layout.rs` | Extended from trivial layouts to one `ManagedDirect` profile. Its stable encoding excludes `RepresentationId` and `LirFunctionId`. |
| Physical fields | `RepresentationMemoryComponent` in `src/lir/module.rs` | Supplies semantic path, scalar representation, machine type, offset, and alignment. Padding has no component record and cannot enter the ownership plan. |
| Classification | `RepresentationClassifier` and `RepresentationTable` | Remains the only source of size, alignment, passing mode, ownership, and callable protocol geometry. `direct_memory_components` centralizes the existing callable protocol; the vector planner carries no pointer-pair table. |
| SSA bundles | `ValueBundle` in `src/compiler/ssa_lowerer.rs` and `ValueBundleRecord` in `src/lir/provenance.rs` | Preparation validates the source bundle representation and its exact owned atoms. No new value carrier is introduced. |
| Ownership atoms | `OwnershipAtom`, `OwnershipAtomState`, and `OwnershipFrame` in `src/lir/provenance.rs` | Preparation accepts only existing `Owned` atoms. `OwnershipAtomId` remains local provenance and never enters a stable plan fingerprint. |
| Cleanup set | `OwnershipFrame.active_cleanup` plus `CleanupPlanTable` in `src/lir/provenance.rs` | This is the current implementation of the requested `CleanupSet` boundary. Preparation requires exactly one active `ReleaseAtom` obligation per transferred source atom. No parallel cleanup collection is introduced. |
| Interior borrows | `BorrowRoot`, `BorrowRegion`, and provenance liveness validation in `src/lir/provenance.rs` | The V2.3A firewall requires a unique vector root and zero live interior regions rooted at `BorrowRoot::OwnedAtom(vector_atom)` before destruction or replacement. |
| Initialized prefix | `HeapTraversalConstruction` and `HeapTraversalDestinationState` in `src/compiler/heap_traversal.rs` | Preparation validates the exact raw destination and current prefix. The future commit is the sole semantic prefix-advance boundary. |
| Drop descriptors | closure `DropPlan`, dictionary cleanup plans, `RcAllocationDescriptor`, and `drop_glue_by_layout` | These establish descriptor-backed destruction patterns. V2.3A creates a stable vector element drop identity only; it does not allocate an `LirFunctionId` or descriptor. |
| LIR building | `LirFunctionBuilder` in `src/lir/builder.rs` | No builder method is added in V2.3A. V2.3B must add one indivisible semantic commit operation rather than a public sequence of stores and ownership edits. |
| Native handles | `NativeVectorHandle`, `VectorArtifact`, and pair-vector artifact handles | Existing handles keep artifacts alive and return owned inspection data. V2.3A adds no raw managed pointer or native inspection API. |

The audit found no standalone `CleanupSet` record. Its semantic responsibilities
are already split correctly between immutable cleanup plans and path-local
`OwnershipFrame` state. Creating another cleanup collection would create two
authorities and is forbidden.

## Managed component plan

`VectorElementOwnershipPlan` is a stable physical-ownership plan layered on an
already classified `VectorElementLayout`. It contains:

```text
element layout fingerprint
ordered managed component plans
stable vector element drop-glue identity
AtomicInitializedPrefixV1 transfer protocol
canonical encoding and ownership-plan fingerprint
```

Every `ManagedElementComponentPlan` records:

```text
exact semantic component path
classifier-derived physical offset
exact LirType machine type
exact scalar byte size
classifier-required alignment
OwnershipClass::Managed
exact ReleaseOwnedEnvironmentV1 operation identity
```

`FunctionRef` is `OwnershipClass::Trivial`. It is stored as a physical callable
component but never enters `managed_components`, never receives an ownership
atom, and never receives release/drop behavior. Padding likewise has no
semantic path or `RepresentationMemoryComponent` and cannot become managed.

V2.3A accepts only `EnvironmentRef` as a managed component. Indirect,
zero-sized, dynamic-evidence, borrowed/static, unresolved, and multi-managed
layouts fail closed. `DroppingEnvironmentRef` is a destruction capability, not
owned element data.

## Natural alignment proof

Explicit unaligned managed-pointer access is deferred. For each managed
component with classifier-required alignment `a`, plan derivation proves all
three conditions:

```text
layout.alignment >= a
component.offset % a == 0
layout.stride % a == 0
```

The first proves the payload/element-zero base guarantee, the second proves the
field location, and the third proves the same location remains aligned for
every later element. Failures are distinguished as base-alignment,
component-offset, and element-stride diagnostics.

## Stable identity boundary

Three identities remain separate:

```text
StableVectorElementLayoutFingerprint
    physical element geometry and component ownership classes

StableVectorElementOwnershipPlanFingerprint
    layout fingerprint plus managed paths, exact scalar contracts,
    release identities, and transfer protocol

VectorElementDropGlueIdentity
    descriptor-independent stable destruction semantics
```

An eventual `LirFunctionId` is a local compiled artifact binding and is not any
of these identities. Canonical encodings exclude:

```text
StructureId and RepresentationId arena values
ValueId, ValueBundleId, OwnershipAtomId, BlockId, and LirFunctionId
raw pointers and allocation order
HashMap iteration order
hard-coded host pointer geometry
```

Managed components are ordered by semantic path. Matching plan digests are
only lookup hints: the cache compares complete canonical bytes and fails closed
if equal digests name unequal content.

## Prepared element commit

V2.3A defines two semantic operations:

```text
PrepareVectorElementCommit
    -> PreparedVectorElementCommit

PreparedVectorElementCommit::commit()
    -> CommitVectorElement
```

Preparation is fallible and read-only. It validates:

```text
raw/initializing vector capability and exact destination
destination index equals the current initialized prefix
index is within capacity and checked allocation arithmetic
destination slot is proven unowned because it is exactly the strict prefix
source bundle representation matches the element layout
exact source managed-atom count and bundle membership
every source atom is Owned
every source atom has exactly one active cleanup obligation
every managed destination address satisfies classifier alignment
prefix + 1 is representable
```

Because preparation receives shared provenance and prefix state, any error
leaves source atoms owned, cleanup obligations active, the destination
unowned, and the initialized prefix unchanged.

`PreparedVectorElementCommit` has private fields, implements neither `Clone`
nor `Copy`, and exposes only consuming `commit` and `abandon` terminals. The
commit is infallible at this semantic level and produces exactly one record:

```text
before commit
    source owned
    source cleanup active
    destination unowned
    initialized_prefix = k

success successor
    source consumed
    source cleanup removed
    destination owned by vector
    initialized_prefix = k + 1
    prepared token consumed
```

V2.3B legalizes that record to classifier-derived stores followed by prefix
publication and introduces no recoverable failure edge, cleanup landing pad,
observer, or ordinary successor between the first component store and prefix
publication.
Source consumption is a semantic state transition on the success edge, not a
standalone machine instruction before or after publication. A hardware memory
fault inside the proven store region is fatal, not a recoverable partial move.

The V2.3A/V2.3B state space therefore contains no observable state where source and
vector both own the component, neither owns it, the source is consumed before
prefix publication, or the prefix advances while the source remains owned.

## Managed allocation proof

`checked_managed_vector_allocation` proves the complete object layout before
allocation or source consumption:

```text
payload_offset = align_up(56-byte runtime header, allocation alignment)
payload_bytes  = checked_mul(length, classifier stride)
allocation_end = checked_add(payload_offset, payload_bytes)
allocation_size = align_up(allocation_end, allocation alignment)
```

Every multiplication, addition, and alignment operation is checked. The final
size is checked independently against the selected target's signed addressable
object range and an explicit allocator maximum. Managed construction rejects a
zero stride, non-managed element profile, invalid alignment, target overflow,
allocator overflow, and capacity that cannot fit the existing `u32` strict
prefix capability. Length zero has one canonical header-only allocation and
performs no element commit.

The detailed proof delegates its final result to the existing
`checked_vector_allocation` authority and debug-checks that both computations
agree. No source bundle or ownership frame participates in allocation.

## Atomic managed element commit

Preparation now produces a `ManagedVectorCommitRegion` containing exactly one
`Store` per classifier component, in classifier order, followed by exactly one
`PublishInitializedPrefix`. Every store binds:

```text
semantic component path
source ValueId
checked destination offset
exact LirType
classifier alignment
managed/trivial classification
```

The closed region step enum has no form for allocation, callbacks, validation,
Retain, Release, cleanup landing pads, or recoverable branches. The independent
region validator reconstructs checked element addresses and rejects a changed
path, offset, type, alignment, ownership class, store count, store order, or
prefix publication.

`ManagedVectorConstruction::commit_element` validates the complete region and
exact source cleanup before mutation. It then applies prefix advancement and
ownership changes to cloned `HeapTraversalConstruction` and `OwnershipFrame`
values. Only after every operation succeeds are both replacements published.
The success state consumes the source atom at
`OwnershipUseSite::VectorElementCommit`, removes its caller cleanup action, and
records one vector-owned destination obligation. There is no standalone
machine-level consume instruction and no Retain.

Equal native environment pointer values do not coalesce atoms or vector-owned
obligations. Destination ownership is indexed by vector and canonical prefix
index, not pointer equality.

## Managed construction capability

`ManagedVectorConstruction` layers managed semantics over the existing
`HeapTraversalConstruction` authority:

```text
Raw
  -> Initializing { initialized_prefix }
  -> Published

Raw/Initializing
  -> construction prefix cleanup
  -> Destroyed
```

Only the strict current prefix index may prepare and commit. Final publication
requires a consuming proof that descriptor, layout, ownership plan, length,
destination, and complete prefix still match. The publication transition is
performed on a validated clone and then installed atomically.

Raw and Initializing capabilities are rejected as ordinary vector consumers,
return values, call arguments, native handles, borrowed projections, and
published-vector drop inputs. Destroyed storage is also unobservable. Only the
Published state admits those observer categories; V2.3B still implements none
of the deferred managed observers themselves.

The abstract-state validator requires:

```text
initialized_prefix == vector-owned obligation count
initialized_prefix == committed-region count
committed indexes == 0..initialized_prefix
consumed-source trace == vector-owned source identities
Published implies initialized_prefix == length
Destroyed implies no live vector-owned construction obligation
```

## Prefix-exact construction cleanup

Recoverable failures are admitted only before allocation, during allocation,
during element preparation, between completed commits, or during final
publication preparation. Failure within the store/prefix commit region is a
fatal machine fault, not modeled rollback.

On a recoverable failure at prefix `k`, the construction helper delegates to
the descriptor-checked `HeapTraversalConstruction::fail_and_destroy` operation.
It visits only the structural initialized list and therefore:

```text
releases exactly elements [0, k)
releases one managed EnvironmentRef obligation per committed callable
never inspects slot k or later
never releases FunctionRef or padding
frees the raw allocation
enters Destroyed
```

Sources for `[0, k)` remain semantically consumed because their ownership was
moved into and then released from the vector. Sources for `[k, length)` remain
Owned with their caller cleanup obligations active. This bounded helper is not
the general length-bounded published-vector drop loop reserved for V2.3C.

## Mutable-aliasing firewall

Any operation that destroys a vector or replaces/drops an element requires:

```text
VectorRootAccess::UniqueOwned
active interior borrow count == 0 on every incoming CFG path
```

Managed `VectorGet` projections are rooted at
`BorrowRoot::OwnedAtom(vector_atom)`. Destruction, root consumption, and future
element replacement are rejected while such a region may remain live. The
V2.3D CFG validator carries borrow identity and liveness through branches and
loops; it does not rely on one syntactic `BorrowEnd` postdominator. A merge of
live and ended states is conservatively maybe-live, so destructive operations,
function exits, and unwind exits reject it. Separate branch-local ends and a
stable live loop-carried borrow are accepted when every exiting path ends the
borrow.

Explicit promotion retains the managed field into a fresh owned atom without
ending or consuming the source borrow. Only that promoted value may outlive the
vector. `VectorSet` remains excluded.

## Exact future drop loads

`managed_drop_loads` exposes descriptor inputs but emits no loop. The contract
for V2.3C is:

```text
payload + index * element_stride
    -> element base

element base + component.physical_offset
    -> managed field address

component.machine_type
    -> exact load width

component.required_alignment
    -> legal backend load flags
```

Stride never determines load width. Alignment never substitutes for the
component offset. Padding and neighboring trivial bytes are never loaded. For
the callable carrier, the only load plan is the exact `EnvironmentRef`; the
adjacent `FunctionRef` is ignored by destruction.

## Phase ownership after V2.3A

```text
RepresentationClassifier / RepresentationTable
    owns component geometry and scalar ownership classes

Vector element layout planner
    owns fixed direct element geometry and checked addressing

Vector ownership planner
    owns stable managed paths, drop semantics, and transfer protocol

OwnershipProvenance / OwnershipFrame
    owns atoms, borrows, consumption, and cleanup liveness

HeapTraversalConstruction
    owns raw allocation state and initialized-prefix capability

V2.3B managed construction legalizer
    owns indivisible physical store/prefix publication

V2.3C descriptor-backed published drop
    owns exact length-bounded release iteration

V2.3D borrowed projection and promotion
    owns target-width checked field projection, path-sensitive borrow liveness,
    and explicit Retain into one fresh independently owned atom

Native artifact (future)
    owns executable code lifetime and copied test inspection
```

No phase may infer managed ownership from pointer shape or reconstruct field
geometry independently from the classifier.

## Focused crucibles

V2.3A/V2.3B tests prove:

- callable planning selects exactly `EnvironmentRef`, never `FunctionRef`;
- base, offset, and stride alignment failures are independently rejected;
- indirect, unsized, and dynamic-evidence elements fail closed;
- layout, ownership-plan, and drop identities are identical across deliberately
  different structure and representation arena IDs;
- plan cache digest matches are confirmed with complete canonical bytes;
- preparation failure mutates neither ownership/cleanup nor prefix inputs;
- a prepared token produces one `k -> k + 1` commit record and is not cloneable;
- destructive access requires a unique root and zero live interior borrows.
- complete header/payload/allocation arithmetic is checked before ownership;
- empty, one-element, and three-element callable vectors publish lawfully;
- component stores follow classifier paths and `FunctionRef` remains trivial;
- equal environment values through distinct atoms never coalesce;
- raw/initializing storage rejects every ordinary observer category;
- allocation, preparation, and tampered-region failures preserve source state;
- prefix cleanup releases exactly committed managed components and no later slot;
- publication-preparation failure cleans the complete initialized prefix;
- stale tokens and inexact cleanup obligations fail closed;
- bounded zero/one/two-element transitions preserve every abstract invariant.

## Published-vector drop descriptor

V2.3C derives `PublishedVectorDropDescriptor` only after construction has
reached `Published` with `initialized_prefix == length`. The descriptor binds:

```text
published vector-layout identity
element-layout fingerprint
element ownership-plan fingerprint
element and vector drop-glue identities
header size and payload offset/alignment
element stride and exact published length
ordered managed-component descriptors
allocation size and alignment
```

Each managed-component descriptor repeats the classifier-derived semantic
path, offset, exact machine type and size, proven alignment, ownership class,
and release identity. For the callable carrier the ordered set contains only
`EnvironmentRef`; `FunctionRef` and padding are unrepresentable as release
components.

The vector drop-glue identity includes the element layout and ownership plan,
ascending traversal protocol, canonical component order, and exact release
operations. Arena IDs, ownership atoms, raw pointers, allocation addresses,
and environment pointer bits do not enter its canonical bytes. A descriptor
cache treats a digest as an index hint and compares complete canonical bytes
on a match.

Independent validation reconstructs the checked allocation, vector-layout
identity, drop-glue identity, canonical descriptor bytes, and stable
fingerprint. Stored values are never repaired. Any disagreement fails before
destruction begins.

## Published-vector destruction preflight

Published destruction has four semantic states:

```text
Published
    -> PreparedPublishedVectorDrop
    -> Dropping
    -> Destroyed
```

Preparation is the last fallible region. It requires a uniquely owned vector,
no live interior `BorrowRoot`, no active construction or mutation token, an
exact owner cleanup obligation, a valid descriptor, complete managed payload
shape, and a fully preflighted instruction sequence. Preparation clones the
successor ownership frame into a linear token; abandoning that token leaves
the published vector, active frame, and cleanup set unchanged. A prepared drop
or promotion is refused as stale if the ownership frame (or, for a promotion,
the provenance) changed after preparation, so its cloned successor never
reverts an interleaved borrow start or end; the caller prepares again.

Before the first release, preflight proves the last address touched by every
managed component:

```text
last_element_base = payload_offset + (length - 1) * stride
component_address = last_element_base + component.offset
component_end = component_address + component.size
component_end <= allocation_size
```

All arithmetic is checked. Zero length is explicit. The address proof is
performed for every managed component, not inferred from the first element.

## Exact published-vector destruction

The descriptor generates one deterministic instruction stream:

```text
for element index in 0..length:
    for managed component in canonical ordinal order:
        load exact machine type at payload + index * stride + offset
        release the vector-owned child obligation once
free the allocation once
```

The load width comes from `machine_type`/`component_size`; classifier alignment
provides the legal alignment proof. Stride locates the element and component
offset locates the field. Destruction never loads padding and never loads or
releases `FunctionRef`.

Equal environment pointer bits do not coalesce releases. Each successfully
constructed element retains a distinct vector-child ownership obligation, and
the event stream releases each obligation independently before one final free.

`Dropping` is an internal infallible region, not an observable program point.
All descriptor lookup, arithmetic, borrow checks, cleanup checks, and event
shape validation occur first. The success successor atomically observes:

```text
vector owner Consumed at PublishedVectorDrop
owner cleanup obligation removed
managed destination obligations discharged
allocation freed exactly once
state Destroyed
```

Destroyed storage rejects observers and a second drop. Published destruction
is separate from V2.3B prefix cleanup: construction failure visits exactly the
initialized prefix, while published destruction visits exactly `length`.

V2.3C records the interpreter/LIR-style load, release, and free event stream.
Native JIT RC trace equivalence remains explicitly deferred to V2.3E.

## V2.3C focused crucibles

V2.3C tests additionally prove:

- descriptor geometry and drop identities are classifier-derived and stable
  across deliberately different local arenas;
- empty vectors perform zero releases and one free;
- one and three callable elements load and release only `EnvironmentRef` in
  ascending element/component order;
- equal pointer bits retain distinct vector-child release obligations;
- shared roots, active operations, and live interior borrows block drop;
- abandoning a prepared drop changes no ownership or cleanup state;
- descriptor identity, allocation geometry, component metadata, and component
  cardinality tampering fail before `Dropping`;
- reordered release plans, stale destinations, and stale cleanup plans fail
  before the first release;
- destroyed vectors reject observation and a second drop;
- preflight rejects overflow and out-of-bounds component addresses;
- bounded zero/one/two-element models expose no stable partially released
  state; and
- forced digest collisions with unequal canonical bytes fail closed.

## Borrowed managed element projection

V2.3D derives one stable `BorrowedVectorElementProjectionPlan` from the
published-vector descriptor, classifier layout, and ownership plan. The plan
names the callable fields independently:

```text
FunctionRef
    exact classifier path, offset, type, size, and alignment
    copied as a trivial scalar

EnvironmentRef
    exact classifier path, offset, type, size, and alignment
    borrowed from BorrowRoot::OwnedAtom(vector_owner)
```

The plan fingerprint includes semantic component geometry and the element
layout/ownership identities. It excludes arena IDs, ownership atoms, borrow
regions, vector addresses, and loaded pointer bits. Equal digests are checked
against complete canonical plan bytes.

`borrow_callable_element` validates vector publication, bounds, the owner atom
and cleanup obligation, descriptor/layout/plan agreement, exact callable
component types, and every component address before publishing any load or
borrow state. Address arithmetic uses the selected target's object-width limit
and checked `u64` operations; it never narrows through host `usize`.

The success transition records exact component-wise loads, copies
`FunctionRef`, and creates one fresh borrowed environment atom rooted in the
vector. It emits no Retain, Release, allocation, or cleanup obligation. Two
borrows remain distinct even when their native environment bits compare equal.

## Path-sensitive interior borrow liveness

`validate_vector_borrow_cfg` performs forward dataflow over explicit CFG
successors. A borrow identity binds:

```text
vector-root semantic ordinal
managed semantic component path
element-layout fingerprint
ownership-plan fingerprint
lifetime-region identity
```

States are `Live`, `Ended`, or `MaybeLive`. Merging incompatible identities
fails closed. Use and end require the borrow to be definitely live on every
incoming path. Destroying, consuming, or mutating the vector root is rejected
when a matching interior borrow may be live. Function and unwind exits likewise
reject any may-live borrow. This admits branch-specific ends and stable loops
without pretending that one textual end instruction governs every path.

## Explicit non-consuming promotion

Promotion uses two semantic operations:

```text
prepare_borrowed_callable_promotion
    -> PreparedBorrowedCallablePromotion

promote_borrowed_callable(token)
    -> PromotedBorrowedCallable
```

Preparation is read-only against the published state. It proves that the
projection remains live, the layout and callable components match, the borrowed
source carries no owned cleanup action, and the active cleanup plan can accept
one new obligation. It constructs the prospective provenance and frame on
clones, including exactly one fresh owned atom produced through the existing
`OwnershipFrame::retain` authority. The linear prepared token is non-cloneable
and may be committed or abandoned once.

Commit revalidates the vector identity, owner, projection liveness, provenance
cardinalities, region cardinality, and active cleanup identity. It then verifies
that the prospective successor contains exactly one fresh owned atom, one fresh
ownership token, and one exact `ReleaseAtom` obligation. The semantic success
edge publishes these together with exactly one `RetainEnvironmentV1` event.
The source remains borrowed and usable; promotion neither consumes nor ends it.

`PromotedBorrowedCallable` is also non-cloneable. It copies the trivial
`FunctionRef`, owns the retained `EnvironmentRef`, and can outlive destruction
of the source vector after the original borrow ends. Its release operation
validates and removes exactly one cleanup obligation while consuming the owned
atom and publishing one `ReleaseOwnedEnvironmentV1` event. A second release or
use after release fails closed. Repeated promotions create distinct owned atoms
and balanced cleanup obligations even when all native pointer bits are equal.

V2.3D records semantic ownership events but does not claim native RC trace
equivalence. Interpreter/LIR/native agreement, artifact-tethered managed-vector
inspection, and backend retain/release emission remain V2.3E work.

## V2.3D focused crucibles

V2.3D tests additionally prove:

- borrowed get loads exactly `FunctionRef` and `EnvironmentRef`, returns a
  vector-rooted borrow, and emits zero RC operations;
- empty/out-of-bounds, stale owner, layout, plan, component, alignment, and
  target-width failures publish no partial load or borrow state;
- multiple immutable borrows stay distinct and block destruction until ended;
- projection plans are stable across deliberately different local arenas;
- promotion preparation changes no authoritative provenance, cleanup, or event
  state;
- abandoning a prepared promotion changes no authoritative state;
- promotion commit publishes exactly one Retain, one fresh owned atom, and one
  cleanup obligation without consuming the source borrow;
- repeated promotion is non-consuming and independently balanced;
- a promoted callable outlives vector destruction and releases exactly once;
- equal environment bits never coalesce borrowed or promoted ownership;
- stale projections and tampered successor cleanup fail before Retain
  publication;
- branch-local borrow ends are accepted while use-before-start, live exits,
  missing ends, and maybe-live uses fail closed;
- stable loop-carried borrows are accepted, while destructive loop backedges
  and incompatible merge identities are rejected; and
- both prepared promotion tokens and promoted owned values are compile-time
  non-cloneable.

## V2.3E canonical cross-tier ownership traces

V2.3E fixes one canonical semantic event protocol for the complete managed
callable-vector lifecycle. Stable logical identities are assigned from the
semantic ownership graph:

```text
source element ownership    SourceElement(element ordinal)
vector child ownership      VectorElement(element ordinal)
promoted ownership          Promoted(promotion ordinal)
borrow identity             Borrow(borrow ordinal)
```

Raw environment pointer bits, arena IDs, JIT addresses, allocation order, and
host process state never enter trace identity. Equal environment pointer bits
therefore remain compatible with distinct linear ownership obligations.

The canonical trace uses a manually tagged, little-endian protocol and records
allocation, construction, atomic element moves, publication, borrow start/end,
Retain plus promoted publication, vector drop, exact element Release, free,
destruction, promoted Release, and construction-prefix cleanup. Physical
loads/stores and rejected-operation diagnostics occupy separate non-semantic
streams. The independent verifier reconstructs ownership state and rejects
missing, duplicate, reordered, wrong-path, early-free, or unbalanced events.

The abstract ownership interpreter and legalized-LIR interpreter independently
produce the same semantic protocol. Legalized physical events bind exact
classifier component path, offset, machine type, width, and alignment. Borrowed
get loads both callable components with zero RC; published and prefix drop load
only `EnvironmentRef`.

This is strong differential evidence over the preregistered bounded lifecycle
crucibles. It is not a claim that testing proves every possible program.

## Native artifact and observer

The native crucible compiles the legalized scenario into a scenario-specific
Cranelift artifact. Native code performs the classifier-derived stores and
loads against fixed payload storage, then reports lifecycle commands through
one invocation-local callback context. The artifact owns its `JITModule`,
layout, ownership plan, drop identity, source program, and legalization; no
trace output exposes a borrowed pointer into JIT storage.

The observer sink is allocated before invocation as a fixed
`Box<[MaybeUninit<NativeTraceRecord>]>`. Its `unsafe extern "C"` callback uses
only checked raw fixed-buffer operations and wrapping counters. It performs no
allocation, formatting, indexing, locking, descriptor lookup, or unwinding.
Overflow and injected observer failures latch flags but do not branch out of
the native lifecycle. The harness checks those flags only after native
destruction finishes and then fails closed.

Native RC bookkeeping is keyed by explicit environment slots and semantic
ownership ordinals, never by pointer bits. Retain increments the selected
environment count; vector and promoted Release decrement the exact obligation.
Post-invocation validation requires one destroyed vector, no live borrow,
vector child, or promotion, the contract-exact surviving source set, and zero
materialized environment balance. Complete native semantic bytes must match
both the abstract and legalized traces exactly.

## V2.3E differential crucibles

V2.3E executes and compares all three tiers for:

- the principal two-element construction, borrow, promotion, vector drop,
  promoted use-after-vector, and final promoted release lifecycle;
- two promotions from one borrowed element with two Retains and two promoted
  Releases;
- equal native environment bits carried by distinct owned atoms;
- recoverable construction failure after element zero with exact prefix
  cleanup;
- the live-interior-borrow destruction firewall followed by lawful drop;
- the empty vector lifecycle;
- independent compiler arenas with different local representation IDs;
- native fixed-sink overflow and injected observer failure, both of which
  preserve completion before failing closed; and
- unknown native channels/tags and classifier physical-access tampering.
