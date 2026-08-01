# Native-JIT Contract Reconciliation at `d7d050e`

## Scope and outcome

P0.75 reconciled the twelve native-JIT failures exposed after the LIR golden baseline was restored. P0.8 repaired the callable-representation cluster. P0.9 repairs the dictionary-schema cluster and removes the final characterization gate. The original failures were not stale hand-authored fixtures. They were two production contract mismatches between already-authoritative compiler phases:

- six modules contained a classifier-produced two-component generic aggregate with `PassingMode::Indirect`, while native preflight derived passing mode solely from component count and required `DirectPair` for every two-component representation;
- six dictionary consumers reached native preflight through values whose legalized `BackendValueKind` had lost the schema authority required by `LoadDictionaryMethod` preflight.

P0.8 removes the blanket component-count reconstruction from native preflight and validates classifier-declared representations by kind. P0.9 adds schema-specific representation identity and propagates it through LIR, storage legalization, backend values, ABI/CFG boundaries, and native preflight. All twelve original tests now compile and execute their complete native assertions without a characterization bypass.

## Environment

| Item | Value |
| --- | --- |
| P0.8 starting commit | `1f7face` (`Reconcile native JIT contract fixtures`) |
| P0.9 starting commit | `a023e71` (`Respect classifier passing modes in native preflight`) |
| Worktree | `C:\Users\gregg\Loom-compiler` |
| Toolchain | `stable-x86_64-pc-windows-msvc`; `rustc 1.96.1 (31fca3adb 2026-06-26)`; `cargo 1.96.1 (356927216 2026-06-26)` |
| Target directory | `C:\Users\gregg\Loom-target-compiler-msvc` |
| Build jobs | `2` |
| Entry worktree state | only the pre-existing unstaged `src/lib.rs` edit |
| Preserved `src/lib.rs` SHA-256 | `466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C` |

The P0.5 entry gate was independently rechecked from the committed Git object. `d7d050e:tests/lir_golden.rs` contains CRLF-to-LF normalization, two independent `LirPrinter::print` calls, and validation plus semantic execution before golden replacement.

## Callable representation identity

The failing callable modules are constructed through `UnclassifiedMonoCatModule`, semantic callable-signature declarations, `RepresentationClassifier::classify`, `SSALowerer::lower`, ownership validation, and storage legalization. They do not hand-author representation 21.

The classifier permits a generic aggregate with two flattened physical components to remain indirect. Native preflight's global representation-table audit instead computes:

```text
0 components -> ZeroSized
1 component  -> Direct
2 components -> DirectPair
3+ components -> Indirect
```

That rule predates the classifier's representation-sensitive passing classification and is applied to every table entry, not only callable SSA values. Callable value preflight separately and correctly requires semantic callable identity, `[FunctionRef, EnvironmentRef]`, and `DirectPair`. The defect is therefore the earlier blanket component-count rule, not missing callable identity in these fixtures.

| Test | Original rejection | Earliest rejecting layer | Classification | Repaired authority | P0.8 result |
| --- | --- | --- | --- | --- | --- |
| `jit_borrowed_callable_join_retains_only_the_selected_edge` | representation 21 is `Indirect` for two components; preflight expected `DirectPair` | native-JIT representation preflight | production classifier/preflight contract mismatch | kind-specific preflight accepts the classifier-owned table entry while preserving callable `DirectPair` validation | full native assertions passed |
| `jit_same_region_callable_join_has_no_rc_traffic` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | full native assertions passed |
| `jit_shared_callable_oom_precedes_retain_and_preserves_caller_roots` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | full native assertions passed |
| `jit_borrow_escape_retains_the_returned_callable` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | full native assertions passed |
| `jit_large_cleanup_pad_releases_eight_dynamic_operands_in_order` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | full native assertions passed |
| `jit_loop_owned_callable_has_zero_reference_count_drift` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | full native assertions passed |

P0.8 repair: native representation preflight now validates the classifier's kind-specific protocol rather than reconstructing a universal protocol from component count. A classifier-declared indirect aggregate may remain table-resident, while materialized indirect SSA values are still rejected. Callable identity, exact `[FunctionRef, EnvironmentRef]` components, managed ownership, and `DirectPair` passing remain strict.

Focused production crucibles cover a table-resident classifier-declared indirect aggregate, an actually materialized indirect backend value, four callable-protocol corruptions, and a `DirectPair` aggregate without the required direct memory plan.

## Dictionary schema authority

The dictionary fixtures publish an authoritative `DictionaryLayout`, a matching static dictionary record where applicable, exact method offsets, callable representation, storage lifecycle, cleanup plan, and memory guarantee. Before P0.9, raw heap/stack and published dictionary capabilities retained schema authority, but `StaticDictionaryRef`, function parameters, and block parameters were represented as the schema-free `BackendValueKind::DictionaryRef`. Native preflight therefore could not validate an externally supplied or joined dictionary without either guessing from pointer geometry or weakening the load contract.

Source inspection of committed Git objects at both `d7d050e` and `1f7face` confirms the exact historical definitions: `PublishedDictionary { storage, slot, schema }` was already schema-bearing; only `DictionaryRef` lacked the schema. P0.9 changes the latter to `DictionaryRef { schema }` and retains the existing schema-bearing raw and published variants. This checked history is authoritative over the older review wording that described publication as schema-free.

### Compact representation encoding

`RepresentationKind` remains four bytes and `RepresentationKey` remains eight bytes. The two high tag bits now have an exhaustive semantic assignment:

```text
00  plain representation
10  callable(entry signature)
01  collection(carrier)
11  dictionary(schema)
```

`RepresentationTable::push_dictionary` is the checked interner. A dictionary representation has exactly one `EnvironmentRef` component, no aggregate plan, `PassingMode::Direct`, target pointer size/alignment, explicitly selected ownership, and `RepresentationKind::dictionary(schema)`. Physically identical dictionaries from different schemas receive distinct `RepresentationId` values. A generic environment representation is never accepted as dictionary identity.

### Propagation and validation

The schema-specific representation is authoritative for dictionary-valued ABI parameters/results, instruction results, function/block parameters, returns, calls, and CFG edges. Storage legalization requires the instruction or static declaration schema to match the source representation, carries the same representation into backend values, and derives parameter kinds from `RepresentationKind::dictionary(schema)` rather than `EnvironmentRef` shape.

`StaticDictionaryRef`, raw stack/heap construction, stack/heap publication, cleanup, and `LoadDictionaryMethod` now cross-check all available authorities. `BorrowProjection` and `Retain` may legitimately change ownership-specific representation identity, but must retain the same dictionary schema. Calls and returns compare dictionary schema against the ABI. Existing exact CFG representation equality rejects mixed-schema jumps, branches, switches, and joins before backend emission.

`BackendLegalValidator` and native preflight independently compare each schema-bearing backend kind with its representation. Native method-load preflight accepts both `DictionaryRef { schema }` and `PublishedDictionary { schema, ... }`, so a schema-bearing external/function parameter needs no local publication. It still requires the authoritative layout, method ordinal, exact offsets, callable representation, readonly/trusted load policy, ownership contract, cleanup/descriptor integrity, and target identity.

### Negative crucibles and gate removal

Focused tests cover distinct representations for physically equal schemas; exact static-reference identity; external function-parameter dispatch; same-schema joins; cross-schema call and join rejection; instruction/value mismatch; wrong-schema static results; forbidden stack/heap publication changes; and schema preservation across borrow/retain ownership changes.

The dictionary-only characterization helper is removed. These six original tests now call `native_jit::compile` directly and execute every original dispatch, ownership, cleanup, OOM, stack-slot reuse, readonly-memory, model-identity, and lifecycle assertion:

| Test | P0.9 result |
| --- | --- |
| `static_dictionary_drives_borrowed_dynamic_equality_with_exact_dispatch_shape` | full native assertions passed |
| `stack_dictionary_is_published_dispatched_destroyed_and_ended_once` | full native assertions passed |
| `heap_dictionary_uses_descriptor_publication_drop_glue_and_oom_firewall` | full native assertions passed |
| `stack_dictionary_releases_owned_method_environment_and_reuses_slot` | full native assertions passed |
| `promoted_method_and_shared_environment_survive_two_heap_dictionaries` | full native assertions passed |
| `runtime_dictionary_choice_preserves_additive_and_multiplicative_model_identity` | full native assertions passed |

## Remaining test-only reconciliation

None. The callable and dictionary characterization gates are both removed.

## Remaining production defects

Neither of the two P0.75 native-contract clusters remains open. Further MonoCat hardening begins only under the separately reviewed P1A scope.

## Validation

Focused reconciliation command:

```text
cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1
```

P0.9 focused result: `64 passed; 0 failed; 0 ignored`. This includes all twelve original callable/dictionary tests executing their full native assertions plus four dictionary-schema crucibles. The unit suite also includes the compact-representation interning crucible.

The first full `--all-targets` run also exposed a second backend-golden consumer in `tests/storage_legalization.rs` that still compared LF output directly with a CRLF fixture. This was the same test-comparator portability defect reconciled in P0.5, not backend semantic drift. P0.75 applies the same CRLF-to-LF normalization on both comparison operands; it does not rewrite the golden or change `BackendLegalPrinter` output.

Final matrix:

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | passed; 184 library tests |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | passed; 64 native-JIT tests |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | passed |
| `cargo +stable-x86_64-pc-windows-msvc test --features categorical-egraph-pilot -j 2` | passed; 233 library tests plus integration/doc tests |
| `cargo +stable-x86_64-pc-windows-msvc test --features heap-vector-pilot -j 2` | passed; 417 library tests plus integration/doc tests |
| `cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2` | passed on the warmed rerun; 577 library tests plus integration/doc tests. The first run exceeded its command timeout immediately after compilation and closed the test pipe; it exposed no test assertion failure. |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |

Existing compiler warnings are unchanged and are outside this checkpoint.
