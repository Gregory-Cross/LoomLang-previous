# EI80 declared-function recursion and residual transport

Status: **EI80's named `forward_call` capacity hold is closed by the bounded EI84
source-review acceptance, 2026-09-30**; see the [accepted successor](LOOM_EI84_SOURCE_BINDING_V4.md).
This does not newly review every EI80 semantic change. The original failed
comparison below remains historical evidence; the separate upstream borrowed-record
nonpass and remaining capacity/cutover obligations stay open.

At the original checkpoint the owner selected declared-function self-reference and
narrow residual-stage/generated-Let transport together. Full-only staging was
not selected. The five required execution subjects work through the existing
test-only backend route; this does not erase the historical failed forward-call
comparison or establish completed-route capacity.

Entry inventory: `bae4565a96b75a1abbe7fe5b81cecce82aeadb603534c16110ed33f6a79f24f3`.
Executed inventory: `12a97952a804f154c0ee6cc99ca2bae4c7751c882c900f910de3ff05247f08ef`.
The external delivery binds the complete final inventory and its exact
documentation-only delta from this execution. These are working-tree identities,
not commits. The [selected contract](../compiler/DECLARED_RECURSION_AND_RESIDUAL_STAGE_AUTHORITY.md)
records semantics; the following receipt records implementation and limits.

## Implementation and accounting

Elaboration selects source-authorized named roots with nonempty parameter lists, including ordinary named functions without an actual recursive call (`categorical_elaboration.rs::elaborate`, around 187–210). A selected root with an outer lexical environment refuses. Previously supplied parameters captured by generated stages are application state; declared reapplication receives fresh actuals. Internal `CurrentClosure` retains its exact-helper meaning. Multi-parameter entries keep their unary Curry spine. Only the checked saturated unary realization uses Iterate; `tco_detector::self_call_is_saturated` and `has_only_saturated_tail_self_calls` prevent a proper prefix, mixed use or remaining continuation from being treated as a complete backedge. Both Structure and handbuilt Apply inputs receive the selected boundary treatment; textual product syntax `{10,2}` remains one whole argument.

## Six raw tables and checked authority

`pcg/source_entry.rs` defines raw generic producer records, stored in CatGraph and MonoCatModule. `categorical_elaboration::{source_application,record_source_entry,abstract_node_with_tail}` issues them while source identity is present; `monomorphization::transport_source_entries` translates exact nodes/helpers and preserves root argument-count metadata.

| Table | Retained relationship |
| --- | --- |
| `source_root_binders` | Every source-authorized root, including nonrecursive main, to its source binder. |
| `source_entries` | Declared root, ordered parameter binders, selected realization and actual Curry construction/helper/captured-prefix stages. |
| `source_entry_references` | Exact static reference occurrence to its declaration root. |
| `source_applications` | Reference, complete ordered whole actuals and generated unary call occurrences; zero actuals has zero generated calls. |
| `generated_let_bindings` | Initializer value, actual construction/invocation, parameter ordinal and exact generated body-use occurrences. |
| `source_tail_transfers` | Selected saturated unary transfer and its complete actual state. |

These rows alone grant no candidate authority. `source_entry_transport::reconstruct` first runs `require_source_entry_presence` against declaration origins and static targets, before the empty fast path. It independently walks actual graph occurrences and incoming relationships, validates unique source ownership, exact stage Curry/captures and residual signatures, checks declared-reference targets, and derives complete selected-tail and generated-helper ingress/use censuses. `check_present_let_rows` validates even present nonselected Let rows; noncallable initializers grant no closed origin. Applications beyond the declared prefix remain typed result-callable continuations and receive no invented target. Final graph census rejects omitted selected invocations.

The checked output contains `declared_references`, `calls`, `results`, `inputs` and `uses`; each residual records its actual construction owner/node/helper/protocol and declared stage. No topology or candidate table is an input. Semantic derivation calls this checker before publishing its typed program. Raw diagnostic BoundIds do not independently prove original syntax once BoundGraph is gone: graph occurrences, source declaration identities, stage/capture relationships and complete ingress provide the retained authority.

V4 calls the checker independently in `callable_materialization::build_topology_with_analysis_budgets` and closes selected call targets from its checked calls. Native A calls it again under `AuthorityObservationV1` in `replay_raw_origins_observed`; `transport_origin_observed` obtains the exact Curry construction and helper identities from its own shadow, checking owner/node/helper/path/kind. It imports no V4 candidate set and performs no same-signature target search. Unassociated inputs/results remain Open. V4 and P exclude checked declared references only from generated-helper ancestry; reference construction records and their canonical identities remain present. SSA `lower_once` independently reconstructs exact call targets for lowering.

## P custody and canonical binding

The test-only custody oracle `i2p_private_candidate::semantic_authority_parts_preserved_for_test` exhaustively compares all six fields; forward dimension acquisition and the reverse independent source census include their nested operands. The raw-record operand is:

`B + sum_entries(1 + parameters + sum_stages(1 + applied_parameters)) + F + sum_apps(1 + actuals + stage_calls) + sum_lets(1 + uses) + sum_tails(1 + actuals)`.

`i2p_source_transport::source_transport_projection_observed` attaches the live observer before checking, occurrence traversal, indexing, allocation, encoding or sorting. X owns `Option<Box<[u8]>>`: selected transport uses discriminator 2 and a framed versioned six-family projection; absence preserves discriminator 1 and old X bytes. Root-binder rows alone do not select the adjunct, but checker presence validation still precedes that decision.

Canonical rows use stable owner identities and independently observed structural occurrence paths; stage rows include exact construction and helper identities. Arena IDs and diagnostic source-expression BoundIds are not canonical coordinates. Selected ambiguous occurrences or ancestry reject. The focused-06 ancestry correction excludes only checker-validated declared-reference reuse of stage0 from lexical-parent propagation. It retains reference rows and constructions and precharges its new raw-table probes.

Independent provisional validation reconstructs a fresh transport from the original module and shadow, compares complete adjunct bytes, and independently encodes the expected X envelope. A separate source-derived symbolic-row census validates all six families, exact row matching, bijection, strict canonical order, duplicates and complete extent without minting expected row buffers. Stored identity integrity alone is not source correspondence. Existing Y and reconstruction roots bind enlarged X; their existing length-derived root formulas therefore include the enlarged framing/copy/comparison operands.

## Added resource accounting and its precise limits

The P authority contract §15 requires checked pre-effect category and aggregate charging; §15.1 independently applies the fixed terminal-readiness plan to provisional state; §15.2 defines a canonical stage-bound upper bound, not allocator peak. §18 requires independent semantic/readiness reconstruction. These do not explicitly prescribe a separate closed polynomial for every diagnostic named observer ledger. Do not turn absence of such a polynomial into a new semantic refusal gate, or call dynamic observations an independent whole-route cost proof.

The checker has fixed local limits of 8,388,608 Visit/Operation units (`TRANSPORT_WORK_LIMIT`, raised from 1,048,576 on 2026-10-06; see `LOOM_TRANSPORT_LIMIT_DECISION_2026-10-06.md`) and 1,048,576 Reserve units (`TRANSPORT_RESERVE_LIMIT`, unchanged). A meter denial is `TransportError::QuotaExceeded` and names its meter. Its observed entry point maps work into the caller's live policy before effects. `reconstruct_local` still enforces those local caps but has no P outer observer; these source/typing/V4/lowering calls are not falsely counted as P-paid work. P's `source_transport_charge` separately records and charges visits/reservations, reads, writes, ordering, paths and operations. Cumulative reservation work is not relabeled as canonical live peak. Explicit full-byte reads/copies/comparisons remain separate from BTree Operation mechanics.

For each canonical family i, let n_i be its source row count, W_i its total complete row width, P_i its authenticated predecessor bytes, and A_i the sum of adjacent maximum row widths in the independently checked strict order. Let R=sum(n_i), W=sum(W_i), H=versioned-header length and E0=H+8+6*9+8R. One projection has:

* canonical read allowance `sum(P_i + n_i*W_i + A_i)`;
* output writes `E0 + 2W` (temporary row writes and their framed projection copies);
* ordering `sum(sort_work(n_i))`;
* retained projection length `L=E0+W`.

`two_projection_calls` doubles the first three operands. Complete adjunct comparison adds `L+1` reconstruction units, or zero when absent. `validate_transport_encoding_observations` reconciles those four observed columns against the source-derived result. The evaluator's own traversal, symbolic rows, lookups and comparison reads are precharged under the separately named encoding-census account; they are not hidden in the formula they validate.

Canonical peak uses source operands N=structural occurrences, C=child occurrence edges, G=stored graph nodes, D=definitions, B=root rows, S=stages, K=declared parameters, F=reference rows, Q=application stage calls, Lb=Let rows, U=Let uses, M=construction relations, E=entry rows, A=application rows, T=tail rows and R=B+E+F+A+Lb+T:

* checker bound `Hc=N+2C+3G+B+S+K+2F+3Q+4Lb+3U`;
* projector bound `Hp=2N+2B+D+2M+K+E+F+A+Lb+T`;
* encoding-census bound `He=2N+B+M+2R`.

Boundary 4 adds max(Hc,Hp); boundary 8 adds max(Hc,Hp,He). Checker output drops before projector scratch, and encoding census runs after projector scratch drops. Only byte buffers overlap, excluded separately by §15.2. Owned logical map/index/projection entries count once; embedded keys/values, containers, scalar counters and nonowning frames do not. The source-only peak operand walk runs twice and independently reconciles its own counts: selected per-run source records `2D+N+2C+E+A+Lb`, reconstruction work `14+2E+A+Lb`; absent per-run counts are 0 and 14. Historical eleven base boundaries remain unchanged except these two added reservations.

Two new native-A checked-map probes were found without distinct precharges: `source_transports.uses.get` and `.results.get`. The integrated correction adds checked `map.len()+1` Operation authorization before each lookup, including misses, and replaces the existing owner-lookup `saturating_add(1)` with checked overflow. It introduces no retained record or byte-copy term. Exact/one-short controls prove observer denial precedes the key comparator; empty-miss and overflow controls are supplied. The correction and its two owning controls pass on the executed source below.

The code does not independently reconcile every checker/projector traversal/reservation ledger or every evaluator self-work ledger to a closed source polynomial. Their actual work is dynamically precharged and included in P category/aggregate readiness. This is the limit of the stronger accounting claim, not evidence that those correctly observed effects are free. The independent EI79 descriptor/whole-route capacity total remains Unknown; EI80 supplies neither its missing total nor B12 savings.

## Executed results

The final focused-08 build and enumerated selections record **204 distinct
passing tests and one failed test**, across 76 test commands (205 pass executions
because one selected test overlaps). All **39 EI80 controls pass**. The failed
test remains the existing `i3d68_genuine_textual_entry_pairs_reach_full_comparison`;
its scalar case compares successfully, but its forward_call case cannot reach
the comparison consumer. A successful observation inside this failed test is
not counted as another passing test.

One GNU 1.96.1 locked/offline build used four jobs, opt1/debug0, assertions and
overflow checks, nonincremental outputs, and Cargo timings. Build capture took
323.1 seconds; tests ran serially. Both broad suites are **NOT RUN** under the
owner's targeted default. Formatting checks pass for all 36 changed Rust paths.

| Textual subject | Initial 10 / 20 results | Private P result | Existing test-only backend |
| --- | --- | --- | --- |
| Full tail reapplication | 12 / 22 | Finite-profile Prepared | Interpreter and native pass |
| Full non-tail reapplication | 14 / 24 | Finite-profile Prepared | Interpreter and native pass |
| Mixed reapplication | 13 / 23 | Fixed-reservation refusal | Interpreter and native pass |
| External Let residual then actual second invocation | 12 / 22 | Finite-profile Prepared | Interpreter and native pass |
| Internal Let residual then actual second invocation | 14 / 24 | Finite-profile Prepared | Interpreter and native pass |

Default tail/non-tail/Let subjects refuse SourceCanonicalBytes at
FrozenSourceDerivation. Mixed refuses the unchanged 12,582,912 fixed predecessor
reservation. Exact boundaries and complete source custody are checked. The
finite semantic-test profile uses 1,073,741,824 for source/output/ordering/
reconstruction and 4,294,967,296 aggregate; defaults remain 134,217,728 and
536,870,912. Record/peak/fixed-admission ceilings are unchanged. Neither this
profile nor its preparation positives establishes final comparison or capacity.

Proper-prefix scalar misuse and whole-product spreading fail their precise
typing boundaries with valid-source counterparts. Zero actuals produce no
invented invocation. Omission, coherent corruption, exact stage/Let associations,
tail census, encoding, peak and native-A pre-effect controls pass. All production
backend requests still stop at UsageLinearityAuditUnavailable.

The bounded backend corrections cover the exact borrowed EnvironmentRef carrier
and StackCandidate conversion, complete checked-arithmetic status propagation,
and interpreter cleanup from validated instruction-failure actions. Layout,
kind, origin and atom rejection controls pass. Real overflow and successful
arithmetic finish with balanced ownership. Step/pre-entry recursion limits,
terminal traps, sum-parent and dictionary unwind remain outside that cleanup
correction. A pre-existing general RcHeap/Borrow-plan invariant gap is separately
source-inspected; no executed exploit or general closure is claimed.

The I3-A retained-envelope consumer now handles both X discriminators, including
complete transport framing under the existing meter. Ten correctly sealed bad
encodings, field omission/substitution and absent-tag trailing data reject at
the named retained-root encoding check with custody intact. P's fresh semantic
source reconstruction remains a separate relationship. The inferred-initializer
full comparison and adjoining D, ownership, SSA, storage, interpreter, native
and I3-A selections pass. They do not supply the missing forward-call result.

## Open regression: unchanged inherited EA-4 quota

The source-bound production-source EntryV1/V2 forward_call now finalizes V4 and
reaches V5 EA-4-C, which refuses IndependentReconstructionWork with 26,897,986
remaining. The original A independent cap is 134,217,728. The test's successful-
comparison assertion is unchanged and fails; **comparison is NOT RUN**.

| Completed operand / inferred requirement | Work units |
| --- | ---: |
| A independent work | 43,252,329 |
| B's completed independent entry validation of A | 64,067,413 |
| A cap remaining before C | 26,897,986 |
| Same A validation required at C entry | 64,067,413 |
| A-related independent total through completed C entry | 171,387,155 |
| Deficit against unchanged A cap | 37,169,427 |

The C-entry requirement is inferred from B's completed identical `validate_a`
call over the same retained A, not obtained by running an unlimited route. B/C
windows and live state differ but do not change that successful operation list.
C's own later publication work is not claimed completed. The refusal's partial
C entry expenditure remains retained; nothing is rolled back fictionally.

Transport is 21,543 bytes; endpoint and A-transaction encodings are 1,572,785 and
3,012,362 bytes. Independent source analysis of their actual append/growth
sequences gives 224 work units saved per removed transport byte for this fixed
topology over the entire relevant interval. Even the impossible deletion of the
complete adjunct and eight-byte frame leaves 166,559,731 units, **32,342,003 over
cap**. A complete-owner dictionary plus exact construction tuple would leave
167,606,483. No transport-only encoding refinement can recover this positive.
These are conditional width calculations, not executions or permission to omit
authority. No compaction was implemented and no quota was increased.

The selected implementation makes each whole actual a separate unary CatEval.
The prior ordinary full-call representation kept several ordered actuals in one
Eval and already lowered them through successive unary invocations. A compact
successor is semantically possible, but retaining every new exact intermediate
target/result would require stage-aware CM/native/D occurrence authority,
canonical encoding, reservation, independent reconstruction and coverage. A
producer-only reversal or signature-selected target would lose the new proof.
That broader representation decision, or an owning finite-quota revision, is
not silently folded into this checkpoint. The regression remains unresolved;
EI80 is not presented as accepted or fully verified.

## Preservation and next boundary

The eight-job focused-07 run recorded a sustained low commit-margin warning.
The required focused-08 build therefore used four jobs; no configured memory
warning fired (peak physical load 86%, minimum free physical about 2.20 GB,
minimum commit margin about 785 MB). These samples do not measure paging or UI
responsiveness and are not a controlled speed comparison.

All earlier failed/aborted builds and test attempts remain preserved, including
the focused-05 witness/backend failures, focused-06 retained-X framing refusal,
and focused-07/08 quota refusal. Historical manifest/HEAD-whitespace nonpasses
are not converted into new passes. HEAD, real index, Cargo.lock and prior dirty
work remain unchanged except the explicitly inventoried EI80 delta.

The coherent source may be used for Claude's read-only B12 containment re-check,
with this regression disclosed. Six new pre-acquisition source tables and their
returned-stage/generated-Let origin transport require an actual candidate-
universe argument. No B12 bound, implementation, savings, descriptor Rust, new
Open admission, UL implementation, positive waiver or phase completion follows.
The accepted peer dispatch is not resent; held cards remain held. EI53, both
real large routes, completed-route capacity and I3-E stay separate and open.
No commit, push, freeze, public publication or cutover is authorized here.
