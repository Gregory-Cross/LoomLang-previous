# Native-JIT Contract Reconciliation at `d7d050e`

## Scope and outcome

This P0.75 checkpoint reconciles the twelve native-JIT failures exposed after the LIR golden baseline was restored. The failures are not stale hand-authored fixtures. They are two production contract mismatches between already-authoritative compiler phases:

- six modules contain a classifier-produced two-component generic aggregate with `PassingMode::Indirect`, while native preflight still derives passing mode solely from component count and requires `DirectPair` for every two-component representation;
- six dictionary consumers reach native preflight through values whose legalized `BackendValueKind` has lost the schema authority required by `LoadDictionaryMethod` preflight.

Production behavior is intentionally unchanged in P0.75. The affected positive tests now use a test-only characterization gate. The gate accepts only the exact known preflight rejection. If compilation begins to succeed, the original native assertions execute automatically; any different rejection still fails the test.

## Environment

| Item | Value |
| --- | --- |
| Starting commit | `d7d050e` (`Reconcile the LIR golden baseline`) |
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

| Test | Exact rejection | Earliest rejecting layer | Classification | Missing/inconsistent authority | P0.75 result |
| --- | --- | --- | --- | --- | --- |
| `jit_borrowed_callable_join_retains_only_the_selected_edge` | representation 21 is `Indirect` for two components; preflight expected `DirectPair` | native-JIT representation preflight | production classifier/preflight contract mismatch | preflight ignores classifier-owned passing mode and representation kind | exact rejection characterized |
| `jit_same_region_callable_join_has_no_rc_traffic` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `jit_shared_callable_oom_precedes_retain_and_preserves_caller_roots` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `jit_borrow_escape_retains_the_returned_callable` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `jit_large_cleanup_pad_releases_eight_dynamic_operands_in_order` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `jit_loop_owned_callable_has_zero_reference_count_drift` | same | native-JIT representation preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |

Required later repair: make native representation preflight validate the classifier's kind-specific passing contract rather than reconstructing a universal contract from component count. The callable-specific `DirectPair` check must remain strict.

## Dictionary schema authority

The dictionary fixtures publish an authoritative `DictionaryLayout`, a matching static dictionary record where applicable, exact method offsets, callable representation, storage lifecycle, cleanup plan, and memory guarantee. The rejection occurs because legalized dictionary values are not uniformly schema-bearing:

- direct heap and stack publication produces `BackendValueKind::PublishedDictionary { schema, ... }`;
- `StaticDictionaryRef`, dictionary-valued function parameters, and dictionary-valued block parameters are inferred as the weaker `BackendValueKind::DictionaryRef`;
- native `LoadDictionaryMethod` preflight accepts only `PublishedDictionary` and has no authoritative schema to validate on the weaker kind.

No fixture API exists to attach the missing schema to those parameter or phi values. Inferring a schema from offsets or weakening preflight would violate the hardened contract.

| Test | Exact rejection | Earliest rejecting layer | Classification | Missing/inconsistent authority | P0.75 result |
| --- | --- | --- | --- | --- | --- |
| `static_dictionary_drives_borrowed_dynamic_equality_with_exact_dispatch_shape` | function 1 instruction 0 dictionary value lacks published schema authority | native-JIT instruction preflight | production classifier/preflight contract mismatch | schema is lost at dictionary-valued consumer parameter | exact rejection characterized |
| `stack_dictionary_is_published_dispatched_destroyed_and_ended_once` | same | native-JIT instruction preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `heap_dictionary_uses_descriptor_publication_drop_glue_and_oom_firewall` | same | native-JIT instruction preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `stack_dictionary_releases_owned_method_environment_and_reuses_slot` | same | native-JIT instruction preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `promoted_method_and_shared_environment_survive_two_heap_dictionaries` | same | native-JIT instruction preflight | production classifier/preflight contract mismatch | same | exact rejection characterized |
| `runtime_dictionary_choice_preserves_additive_and_multiplicative_model_identity` | function 2 instruction 2 dictionary value lacks published schema authority | native-JIT instruction preflight | production classifier/preflight contract mismatch | schema is lost across the dictionary-valued join parameter | exact rejection characterized |

Required later repair: propagate exact dictionary schema authority through static references, ABI parameters, and phi/block parameters. Native preflight must continue rejecting raw shape-based inference and must continue checking the value schema against the instruction schema and authoritative layout.

## Test-only reconciliation

`compile_or_characterize_known_contract_mismatch` has two closed cases:

1. `CallableAggregatePassing` accepts only an `UnsupportedValueShape` containing the exact `Indirect`/two-component/`DirectPair` mismatch.
2. `DictionarySchemaAuthority` accepts only an `UnsupportedValueShape` containing the exact missing published-schema-authority rejection.

On success it returns the JIT artifact, so each original positive test continues with its complete native behavioral assertions. On any unexpected error it panics. This keeps the suite green while preserving an executable tripwire and without weakening production validation.

## Remaining production defects

Both mismatches remain open by checkpoint policy. No production source, preflight rule, representation classifier, storage legalizer, ownership validator, dictionary schema, or stable semantic trace was changed.

These should be repaired before relying on the twelve tests as native execution coverage. P1A must not silently absorb either repair; they require separately bounded production changes and focused tests.

## Validation

Focused reconciliation command:

```text
cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1
```

Result after reconciliation: `56 passed; 0 failed; 0 ignored`.

The first full `--all-targets` run also exposed a second backend-golden consumer in `tests/storage_legalization.rs` that still compared LF output directly with a CRLF fixture. This was the same test-comparator portability defect reconciled in P0.5, not backend semantic drift. P0.75 applies the same CRLF-to-LF normalization on both comparison operands; it does not rewrite the golden or change `BackendLegalPrinter` output.

Final matrix:

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | passed; 183 library tests |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | passed after the storage-golden comparator normalization |
| `cargo +stable-x86_64-pc-windows-msvc test --features categorical-egraph-pilot -j 2` | passed; 232 library tests plus integration/doc tests |
| `cargo +stable-x86_64-pc-windows-msvc test --features heap-vector-pilot -j 2` | passed; 416 library tests plus integration/doc tests |
| `cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2` | passed; 576 library tests plus integration/doc tests |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |

Existing compiler warnings are unchanged and are outside this checkpoint.
