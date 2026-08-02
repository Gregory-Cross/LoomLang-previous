# LIR Golden Reconciliation at 2620b9c

## Result

All 22 reported golden failures were caused by platform line-ending handling,
not changed LIR semantics. Checked-in expectations used CRLF while
`LirPrinter` produced LF. The previous comparator trimmed only the ends of the
complete strings, leaving an internal `\r` on every expected line.

For all 22 fixtures:

- old expected output and current output were captured separately;
- replacing CRLF with LF and trimming outer whitespace produced exact equality;
- the generated `LirModule` passed `LirValidator`;
- the interpreter produced the fixture's expected semantic result;
- two consecutive full generations produced identical SHA-256 lists;
- no checked-in `.lir` snapshot was changed.

Classification: **obsolete expected-output encoding/comparator behavior**.
There was no suspected compiler defect and no nondeterministic output.

## Fixture ledger

| Fixture | Meaningful difference | Validation | Interpreter | Deterministic | Snapshot updated |
|---|---|---|---|---|---|
| `compose_order` | CRLF versus LF only | Passed | Expected `13` | Yes | No |
| `constant` | CRLF versus LF only | Passed | Expected `42` | Yes | No |
| `double_plus_one` | CRLF versus LF only | Passed | Expected `11` | Yes | No |
| `fanout_mul` | CRLF versus LF only | Passed | Expected `25` | Yes | No |
| `forward_call` | CRLF versus LF only | Passed | Expected `7` | Yes | No |
| `fst_projection` | CRLF versus LF only | Passed | Expected first projection | Yes | No |
| `identity` | CRLF versus LF only | Passed | Input preserved | Yes | No |
| `iterate_countdown` | CRLF versus LF only | Passed | Expected `0` | Yes | No |
| `iterate_factorial` | CRLF versus LF only | Passed | Expected `120` | Yes | No |
| `iterate_gcd` | CRLF versus LF only | Passed | Expected `6` | Yes | No |
| `lambda_01_id` | CRLF versus LF only | Passed | Expected `8` | Yes | No |
| `lambda_02_fst` | CRLF versus LF only | Passed | Expected `8` | Yes | No |
| `lambda_03_snd` | CRLF versus LF only | Passed | Expected `9` | Yes | No |
| `lambda_04_mid` | CRLF versus LF only | Passed | Expected `9` | Yes | No |
| `lambda_05_reorder` | CRLF versus LF only | Passed | Expected `72` | Yes | No |
| `lambda_06_dup` | CRLF versus LF only | Passed | Expected `64` | Yes | No |
| `lambda_07_nested` | CRLF versus LF only | Passed | Expected `17` | Yes | No |
| `lambda_08_shadow` | CRLF versus LF only | Passed | Expected `9` | Yes | No |
| `lambda_09_mixed` | CRLF versus LF only | Passed | Expected `14` | Yes | No |
| `make_adder` | CRLF/LF plus outer blank line only | Passed | Expected capture-specific closure results | Yes | No |
| `snd_projection` | CRLF versus LF only | Passed | Expected second projection | Yes | No |
| `sum_case` | CRLF versus LF only | Passed | Expected `10` | Yes | No |

## Harness reconciliation

The test-only comparator now normalizes CRLF to LF before comparison. A
regression test proves this does not rewrite the checked-in file. Golden update
mode now installs a snapshot only after:

1. two printer invocations agree exactly;
2. `LirValidator` accepts the module;
3. executable semantic assertions finish successfully.

Process-aborting effects are not executed in-process by this checkpoint.

## Toolchain

```text
base commit: 2620b9c
rustc: 1.96.1 (31fca3adb 2026-06-26)
cargo: 1.96.1 (356927216 2026-06-26)
target: x86_64-pc-windows-msvc
CARGO_BUILD_JOBS=2
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
```

## Validation matrix

| Command | Result |
|---|---|
| `cargo test --lib` | Passed: 183 tests |
| `cargo test --all-targets` | Golden suite passed 24/24; 12 pre-existing `native_jit` failures remain |
| `cargo test --features categorical-egraph-pilot` | Unit 232/232, characterization 5/5, golden 24/24; same 12 native-JIT failures |
| `cargo test --features heap-vector-pilot` | Unit 416/416, characterization 5/5, golden 24/24; same 12 native-JIT failures |
| `cargo test --all-features` | Unit 576/576, characterization 5/5, golden 24/24; same 12 native-JIT failures |

Reconciling the golden comparator exposed, but did not cause, 12 failures that
had previously been masked by the earlier integration-test failure. They fall
outside P0.5 and are not repaired here:

```text
heap_dictionary_uses_descriptor_publication_drop_glue_and_oom_firewall
jit_borrow_escape_retains_the_returned_callable
jit_borrowed_callable_join_retains_only_the_selected_edge
jit_large_cleanup_pad_releases_eight_dynamic_operands_in_order
jit_loop_owned_callable_has_zero_reference_count_drift
jit_same_region_callable_join_has_no_rc_traffic
jit_shared_callable_oom_precedes_retain_and_preserves_caller_roots
promoted_method_and_shared_environment_survive_two_heap_dictionaries
runtime_dictionary_choice_preserves_additive_and_multiplicative_model_identity
stack_dictionary_is_published_dispatched_destroyed_and_ended_once
stack_dictionary_releases_owned_method_environment_and_reuses_slot
static_dictionary_drives_borrowed_dynamic_equality_with_exact_dispatch_shape
```

Six failures reject legacy two-component callable fixtures now classified as
`Indirect` rather than the expected `DirectPair`. Six dictionary fixtures lack
the published schema authority required by hardened preflight. These are
classified as suspected stale fixtures or compiler/test-contract defects. The
directive prohibits repairing them in this checkpoint.

## Later history: P2A and P2A-R

P2A temporarily changed the LIR golden harness from controlled concrete
late-phase fixtures to the public source pipeline. This produced 22 failures,
but they were not a recurrence of the CRLF/LF defect repaired here: ten
fixtures correctly failed closed as underconstrained source programs, while
twelve compiled with different `StructureId` ordinals after the controlled
structure-allocation fixture was removed.

P2A-R restored the layered fixture boundary and routed every fixture through
the sealed P2A transitions. No `.lir` snapshot and no production lowering
behavior changed. The focused golden suite again passes 24/24. Representative
underconstrained source programs are covered separately and remain structured
semantic-signature errors.
