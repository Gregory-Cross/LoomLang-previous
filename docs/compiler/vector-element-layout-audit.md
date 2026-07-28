# Vector element layout audit

This audit records the `Vector<I64>` assumptions present at checkpoint
`343065d` and classifies them before the representation-parametric vector
substrate is introduced.

## Semantic carrier assumptions

- `VectorSemanticIdentity` already separates the `Vector` constructor, its
  concrete carrier application, and the element `StructureId`. Uniqueness is
  ownership evidence and is not part of the carrier identity.
- `register_vector_i64` currently creates the element structure and the
  pointer-shaped carrier application together. The operation is not
  transactional if representation construction fails.
- `register_vector_functor_model` intentionally names the accepted pilot
  model `Functor<Vector<I64>>`. V2.1 does not generalize map semantics or alter
  that model, operation, evidence, or certificate identity.

## Physical representation assumptions

- `VectorI64RepresentationPlan` records an element fingerprint, target,
  stride, alignment, and header/payload version, but the stride and alignment
  are filled from the constants `VECTOR_I64_STRIDE` and
  `VECTOR_I64_ALIGNMENT` rather than the classified element representation.
- `VectorI64RuntimeDescriptor` repeats the element stride and alignment. Its
  validator compares them with the same I64 constants.
- The pilot artifact stores payloads as `Vec<i64>` and exposes only copied
  inspection data. The native consumed-map kernel receives that allocation as
  `*mut i64`.
- The native kernel computes `index * 8`, then emits one I64 load and store.
  This is valid for the preserved I64 map operation but is not a generic
  element-address contract.
- `RepresentationClassifier` and `RepresentationTable::push_aggregate` are
  already the source of truth for scalar and product size, alignment, field
  placement, tail padding, passing mode, ownership, and semantic component
  paths. Aggregate memory components are stored in semantic-path order even
  when whole fields were physically reordered for alignment.
- `ValueBundle` and `NativeValueBundle` already carry multiple scalar SSA
  components plus one concrete `RepresentationId`; they are not opaque tuple
  registers.

## Temporary pilot restrictions

- The live consumed-map operation and its fusion authorization remain
  monomorphic over I64.
- Generic vector elements admitted by V2.1 are fixed-size, concrete, direct,
  non-managed, and trivially droppable. Managed, indirect, unsized, and
  dynamic-evidence elements fail closed; no implicit boxing or flattening is
  permitted.
- V2.2 proves the substrate with the existing product value-space equivalent
  of `Pair<I64, I64>`. It does not add source syntax, generic map/fold/filter,
  new traversal evidence, or optimizer alternatives.
- The native product inspection API returns owned Rust tuples assembled from
  semantic component paths. Rust tuple layout is never used as the Loom
  memory ABI.

## Required invariants

- Element layouts are derived from a concrete classifier result. A parallel
  handwritten element-layout table is forbidden.
- Stable layout fingerprints contain semantic structure content, concrete
  representation content, target-correct geometry, ordered component
  descriptors, ownership, and drop semantics. Arena indices, SSA/LIR IDs,
  pointers, and iteration-order-dependent values are excluded.
- Element base calculation uses checked widened `index * stride` arithmetic.
  Component operations use classifier-provided offsets and machine types and
  never access padding.
- Allocation validation checks payload multiplication, header addition,
  alignment, and the selected target/allocator ceiling before allocation,
  ownership transfer, publication, or stores. Access arithmetic remains
  independently checked.
- Ordinary `VectorGet` remains bounds checked. The existing consumed traversal
  may omit per-element checks only under its certified zero-to-length,
  monotone-loop capability.
- Layout cache publication, carrier registration, and instruction emission are
  transactional. Failure publishes no partial plan, carrier, root, or LIR
  sequence.
- For I64, classifier-derived size, alignment, stride, component type, and
  component offset must equal the historical 8/8/8/I64/0 contract. Its public
  ABI, status behavior, native results, capability threading, fusion
  certificates, and optimizer fingerprints remain unchanged.

## Traceability locations

- Semantic carrier and runtime pilot: `src/compiler/vector_i64.rs`
- Classifier and aggregate construction:
  `src/compiler/representation_classifier.rs`, `src/lir/module.rs`
- SSA value bundles: `src/compiler/ssa_lowerer.rs`
- Backend value bundles and native ABI: `src/codegen/native_jit/abi.rs`
- Consumed-map native loop: `src/codegen/native_jit/vector_kernel.rs`
- Unique-reuse and bounds evidence: `src/compiler/unique_traversal.rs`
- Fusion authorization and certificates: `src/compiler/vector_fusion.rs`
- Requirements and test inventory: `docs/requirements.toml`,
  `docs/test-inventory.txt`
