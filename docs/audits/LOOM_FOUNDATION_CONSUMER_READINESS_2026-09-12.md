# Foundation consumer readiness — September 12

Scope: source-bound W0-RT0 applicability and four semantic-to-physical interface
questions. This is an implementation evidence account, not another development
plan, a new ABI, W1-UL implementation, or a gate acceptance. The
[live roadmap](../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md) owns sequencing.

## Runtime baseline is present; successor acceptance is separate

The existing [W0-RT0 reconciliation](RUNTIME_ABI_W0RT0.md) and
[runtime contract](../compiler/RUNTIME_FFI_SPEC.md) identify
`NativeJitBaselineV1`, `ThreadConfinedNonAtomicRcV1`, and
`SynchronousSameThreadDescriptorReentryNoHostReentryV1`. Git records the baseline
in `3ac2355` and its conformance bookkeeping in `dd94bfc`; the later W0-D profile
is `CheckedDefaultExplicitIntegerFamiliesV2`, not a new runtime ABI. This is not
an unmade runtime-design decision.

The current `src/compiler/runtime_contract.rs` is byte-identical to both retained
baseline commits. This is a useful reuse fact for that file, not proof that all
callers, later target signing, tests or the complete native boundary are unchanged.

The historical conformance matrix records RT-001–004, RT-008 and RT-010 against
that baseline. The Draft.5 successor assessment separately labels its RT-010
source observation lower-level/test-only and requires new evidence or reuse
review. Those records are not contradictory: a historical baseline and a later
scope's applicability/acceptance are different claims. Neither is rewritten here.

Current decisive source:

| Obligation | Existing source and observed boundary |
|---|---|
| Exact ABI identity | `src/compiler/runtime_contract.rs`, `RuntimeAbiIdentity` and `canonical_runtime_abi`: entry convention, status map, microkernel and lifetime strings, threading and callback profile |
| Target binding | `src/compiler/target_layout.rs`, `SelectedTarget::new_with_execution_contract` and `native_target_identity`: validated runtime identity and primitive policy enter full target bytes; a layout fingerprint alone is insufficient |
| Entry/results | `src/codegen/native_jit/abi.rs::function_abi` and `emitter.rs::emit_export_wrapper`: private status/result storage is distinct from success-only host publication |
| Public output | `src/codegen/native_jit/artifact.rs::invoke_into`: argument/result shape checks precede entry; nonzero status returns before reading/copying logical values into the caller slice |
| Produced callable | `artifact.rs::create_closure`, `create_closure_with_arguments`, `closure_from_output`: only successful status reaches host adoption; a produced-environment guard and the retained artifact handle govern cleanup/lifetime |
| Thread/lifetime | `artifact.rs` and `runtime.rs`: non-atomic runtime/RC state and Rc-based negative auto-trait markers; the handle retains artifact ownership. Compiler job count does not authorize runtime sharing or reentrant host calls |

A caller-slice sentinel test directly checks that public slice, not every write
to the export wrapper's separate raw output area. Source/witness checks own that
additional boundary. Internal result storage may be initialized on failure;
it is not the published host result. Managed callable ownership cannot be
inferred from the scalar result API.

Current scope remains the selected existing native regression interface. The
ordinary `CompilerPipeline::lower_to_lir` still returns the exact UL-unavailable
error after EA. Its `#[cfg(test)]` backend regression path is not W1-TARGET or
W1-NATIVE completion. Before those gates rely on this ABI, bind their actual
managed/host-result workload and exact target identity to applicable execution
and reuse/acceptance evidence. No new ABI is needed merely to start that work.

## Four concrete obligation-to-consumer correspondences

The producer meanings below come from the frozen
[UL contract](../compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md). Its semantic
lineages/obligations are not presently emitted by the production compiler.
The existing LIR consumers establish physical invariants, not missing semantic
permissions. Each row therefore names reusable machinery **and** the missing
binding; none claims a completed UL-to-LIR translation.

| Selected semantic producer obligation | Existing downstream representation and actual validator | Unresolved mapping / discriminator |
|---|---|---|
| Transfer an exact lineage obligation without duplicating its authority; duplication/promotion needs its own authorized successor | `src/compiler/ownership.rs::OwnershipPlanning::analyze` distinguishes transfer from retained aliases. `src/lir/provenance.rs` separates immutable atoms/tokens from path state. `ownership_validator.rs::validate_call_ownership` rejects repeated consume and same-root consume/borrow; CFG transfer consumes the atom | Bind the UL obligation/transition and permitted consumer to the chosen atom/token and physical transfer. A Retain-created token cannot create semantic duplication authority. Preserve behavior-invariant permission changes for the later UL verdict |
| Borrow a particular ultimate semantic root/projection on the current predecessor/region | LIR `BorrowRegion { root, parent, origin }`, `BorrowRoot`, and field atoms; `ultimate_value_root`, `borrow_region_root_at_use`, `validate_borrow_root_live`, call/return borrow resolution and `validate_edge_borrow_root` check root consistency and live-frame authority | Map semantic root/projection/ordered predecessor to the corresponding physical region/root. Current ownership-phi/edge promotion machinery is not automatically the semantic BorrowRootExpr Phi. Reject swapped root/live-owner associations even when root sets and counts match |
| Discharge exactly the obligations remaining at the reached failure exit | Ordered `CleanupPlan` actions and `ValidatedFailureCleanupSite`; `derive_failure_cleanup_site` distinguishes BeforeEffects from AfterConsumedCallArguments, applying `transfer_consumed_call_arguments` before deriving call-failure cleanup | Bind each semantic exit and authorized discharge to this exact physical failure site/action. Before-entry argument failure must retain its caller prefix; after-entry failure must not reclaim consumed arguments. Raw Release/Destroy cannot prove semantic resource-protocol completion |
| Rotate finite recurrence slots atomically, never keeping old/new owners simultaneously authoritative | `CfgEdgeId`, `OwnershipPhiIncoming`, `ProvenanceEdgePlan`, `MoveOwnedIntoPhi`; `transfer_semantic_ownership_edge` clones/validates the input, rejects duplicate/missing transfers and checks destination owners. `merge_canonical_entry` validates owner, cleanup order and active-root convergence | Derive these physical edge/backedge plans from the selected semantic recurrence slots and LoopBackedgeUsagePlan after representation choice. Do not mint lineages per runtime iteration or infer a completed general recursive-capability solver from CFG loops |

`src/compiler/lowering_plan.rs::OwnershipElaborator` is currently a stub, not
evidence that this semantic correspondence already exists. The concrete
ownership planner, SSA edge machinery and LIR validator above are the useful
implementation interfaces. No substitute UsageAudited artifact, target address
in a semantic lineage, or physical ID flowing backward is introduced.

Before fixing UL output interfaces, choose the smallest exact mapping for these
families and exercise a real call/capture transition with correlated path state.
Check declared pre-UL guarantees first; stronger inference is optional only
where a selected supported case requires it. A CM/EA-accepted source may still
fail UL legitimately. Intended successful Foundation examples need their actual
invocation/capture/escape/duplication authority identified, not inferred from
this physical inventory.

## Fixed source corpus: admission is not yet equivalent

Eight inputs were named before either route's outcome. They use fresh identical
source-identity contexts for V4 EA and ordinary linking/evidence validation/
typing into transaction-private V5 preparation. No fixture authority is installed
and no preparation is committed. The first execution observed:

| Fixed input(s) | Source-aware V4 | Private V5 preparation |
|---|---|---|
| `textual_source_scalar` | EA accepted | Eligible |
| `forward_call`, `compose_order`, `compose_reversed`, `make_adder` | EA accepted | FrozenSourceDerivation / SourceAuthority(MissingDefinitionProtocol(def0)) |
| `concrete_identity` | SourceIdentityUnsupportedRoot before EA | Same earlier source-identity rejection |
| unconstrained `identity` | SemanticSignatureDerivation rejection | Same unconstrained signature before preparation |
| `malformed` | Parse rejection | Parse rejection |

The four mismatches are an **early source-authority admission gap**, not an
eligibility-blocker verdict, resource denial, or proof that these programs are
semantically invalid. `monomorphization.rs` classifies their source root as a
GlobalInitializer. `semantic_signature.rs::build_callable_signatures` deliberately
records its output type without assigning the initializer a callable-definition
protocol; its postcondition requires such protocols only for Function/Closure.
By contrast, V5 `derive_protocol_relations_observed` requires a definition protocol
for every definition. `derive_definition_usage_observed` contains the same
unconditional lookup later; the first derivation already stops these cases.

Before relying on this corpus for I3 compatibility, resolve the initializer's
exact source/owner/protocol/usage representation under the existing admission
contract. Do not invent a callable protocol, skip governing owner/usage records,
weaken eligibility, or silently use V4 as a fallback. This observation identifies
the needed narrow producer/consumer disposition; it does not select a repair or
create another gate. Keep the complete eight-case corpus, not its successful
intersection. The ordinary FND route accepts `concrete_identity`; that does not
make the source-identity-aware entry point accept its top-level call.

A separate local control changes only `source_records` to zero and observes
FrozenSourceDerivation / I2-P-A source records / limit 0, with source retained and
no blocked authority. This discriminates admission resource rejection from the
four missing-protocol observations. Production limits are unchanged.

### Subsequent definition-entry review and actual Rust reproduction

The two subsequent reviews accept original-subject CM but identify two more
source-application defects behind this first census stop: private I1 removes an
already removed environment, and signature production recursively flattens and
regroups nested product arguments. External `entry0912/probe-r1` now executes
seven exact Rust controls: one direct-function control passes, six invariants
fail, including a real MonoCat inference/publication-to-I1 nested-product case.
The preserved exit 101 is pre-repair evidence, not a passing regression suite
or parsed-surface/end-to-end admission proof.

The [separate reconciliation proposal](LOOM_DEFINITION_ENTRY_RECONCILIATION_2026-09-12.md)
binds exact findings, owner/declaration/arity/result roles, the physical
`by_definition` consumers and required canonical-successor treatment. The owner
explicitly requested presentation before implementation; neither the reviews
nor capacity entry selection adopts that signature contract. No production Rust
was changed for the reproduction. Keep these additional findings distinct from
the first initializer error and from the accepted production-V4 CM result.

## Physical failure and publication discriminators

The new source-backed `foundation_host_result_pair` fixture computes two integer
results. Distinct caller-slice sentinels survive a second-result divide-by-zero;
an earlier checked-add overflow wins when the later expression would also fail.
Signed success cases publish both exact values, and a subsequent failure preserves
the previously published pair. Both canonical interpreter and native outcomes
are compared with independent arithmetic/status expectations. This is scalar
public-slice evidence, not managed-result or raw-output-buffer equivalence.

The primary's new ownership-validator unit test gives a call a real produced
managed result and retains another caller-owned value. Pre-entry failure keeps
both caller cleanup obligations; post-entry call failure retains only the
survivor, never the consumed argument or unproduced result. The same call's
success acquires the result, and all sibling derivations preserve the original
frame. This tests physical frame derivation, not an executed semantic UL plan.
It supplements the older zero-result test, whose name alone did not prove the
nonzero-result case.

## Evidence scope

External `fnp0912/before.json` binds the inspected source; exact path inventories
and `root-evidence.json` retain the selected reference set and historical
comparison. Selected source reads resolve the symbols above; lexical inventories
alone are not closure proofs. `additional-evidence.json` binds the initializer
producer/consumer trace and the older zero-result test's bounded provenance
lookup. No candidate subagent delivery was established by that lookup; no blame
or synthetic performance record is assigned.

The final source-bound run is `fnp0912/checks/edit-r2`: formatting, default
`cargo check --tests`, library/integration builds and **91 selected tests pass**.
These are 62 I2PA tests, the new native test, 21 runtime/ownership controls
(including the new managed-result frame test), and the seven FND source-boundary
tests. Eleven tests are new. The manual full-admission capacity probe remains
ignored; full default/all-feature library suites were not rerun for this
test-only preparation. Their future owning gate requirements are not waived.

The first exploratory I2PA run remains separately retained: 58 passed, four
failed on the then-unclassified initializer error, one ignored. The revised
classifier asserts the observed current boundary without repairing or accepting
that production admission restriction. Exact source manifests, binaries, selected
names, stdout/stderr and command arguments are retained with both runs.

Final focused-run summary SHA-256:
`6f9ca0ce959948fbd414da019e12ca759074e4d02ba42add0ae1456ffb0b177f`.

Root evidence SHA-256:
`1621dd9493781638219c77acd250a33bbb81075df41b3866ff70dad8ed640954`.

Additional source/provenance evidence SHA-256:
`b3513eb5dd9a85de0754bfef5b32f9fb1225b54d91c12dcfbdcc815613800eab`.

No full call-graph/capacity audit, future UL verdict, runtime threading extension,
arbitrary open protocol, recursive-datatype solver, or public release readiness
is established. This account identifies implementation inputs and remaining
bindings; the frozen gates and current production cutoff are unchanged.
