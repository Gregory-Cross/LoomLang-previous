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

This checkpoint defines stable plan records, validates classifier geometry,
specifies a linear semantic commit token, and locks the alias/drop-load
contracts. It emits no stores, retains, releases, vector drop loop, or native
managed-vector code. Those effects remain deferred to V2.3B through V2.3E.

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

V2.3B may legalize that record to stores followed by prefix publication, but
may introduce no recoverable failure edge, cleanup landing pad, observer, or
ordinary successor between the first component store and prefix publication.
Source consumption is a semantic state transition on the success edge, not a
standalone machine instruction before or after publication. A hardware memory
fault inside the proven store region is fatal, not a recoverable partial move.

The V2.3A state space therefore contains no observable state where source and
vector both own the component, neither owns it, the source is consumed before
prefix publication, or the prefix advances while the source remains owned.

## Mutable-aliasing firewall

Any operation that destroys a vector or replaces/drops an element requires:

```text
VectorRootAccess::UniqueOwned
active interior borrow count == 0
```

A projection returned by future managed `VectorGet` must be rooted at
`BorrowRoot::OwnedAtom(vector_atom)`. Destruction or replacement while such a
region is live is rejected. Explicit promotion will later retain the managed
field into a fresh owned atom; only that promoted value may outlive the vector.
V2.3A adds no `VectorSet` and no promotion lowering.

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

V2.3B legalizer (future)
    owns indivisible physical store/prefix publication

V2.3C descriptor/drop glue (future)
    owns exact length-bounded release iteration

Native artifact (future)
    owns executable code lifetime and copied test inspection
```

No phase may infer managed ownership from pointer shape or reconstruct field
geometry independently from the classifier.

## Focused crucibles

V2.3A tests prove:

- callable planning selects exactly `EnvironmentRef`, never `FunctionRef`;
- base, offset, and stride alignment failures are independently rejected;
- indirect, unsized, and dynamic-evidence elements fail closed;
- layout, ownership-plan, and drop identities are identical across deliberately
  different structure and representation arena IDs;
- plan cache digest matches are confirmed with complete canonical bytes;
- preparation failure mutates neither ownership/cleanup nor prefix inputs;
- a prepared token produces one `k -> k + 1` commit record and is not cloneable;
- destructive access requires a unique root and zero live interior borrows.
