# Initializer preconstruction bound: historical counts and current successor route

## Current route after EI33 acceptance

The account below preserves the EI14–EI17 evidence and limitations at those
subjects. Its global Q/T_extra formulation and then-unresolved baseline live-owner
work are **historical**, not the current implementation plan. EI31 changed the
validation schedule and [EI33](LOOM_EI33_BASELINE_RESERVATION_INSTALLATION.md)
installed the accepted component reservation on ordinary private entry.

Use [proposal §5](LOOM_INITIALIZER_ENTRY_ENCODING_PROPOSAL_2026-09-12.md#5-retained-representation-and-ei33-component-resource-rebase)
and [EI34](LOOM_EI34_INITIALIZER_PROFILE_RESOURCE_REBASE.md) for the initializer
successor. They assign new owners, both adapter-value copies, workspace and profile
residues to actual returned/peak components. Existing usage/PP and replaced B
requirements are not wholly new populations. Select that exact profile/resource
scope before resource-sensitive successor Rust; implement its incremental bounds
without reopening the accepted baseline. Later witness/readiness costs remain
separate. None of this adopts the historical candidate formulas below.

## Historical result and authority (EI14–EI17)

The candidate envelope below is corrected for current private initializer fixtures and separately owned adapter requests. **It does not close the whole reservation:** the original invocation-only H/B/lookup terms undercounted initializer-bearing fixtures; the old W argument followed a census that omitted one owned adapter-value array. [EI17](LOOM_EI17_ADAPTER_CENSUS_AND_VERIFICATION.md) now implements symmetric counting of those separately owned values in both P traversals, retaining the existing logical-record units and representation. This is bounded implementation, not independent acceptance of the complete envelope. `T_extra=0` remains unsupported. No replacement admission formula, capacity claim, initializer successor acceptance or resource-ceiling change is delivered. These equations are working review material, not a verified complete capacity bound.

Original source was the 746-file `ei14/source.json`, SHA256 `07b669a07ceffd4ddfd2e38e5277805cd50e8460a1b17757eb16e5de62c6e929`. EI16's follow-up traces use the unchanged compiler preimages in `ei15/final-source.json`, SHA256 `9ecfb4edddb561e19d18c4ff7727e7a94379088071369ddbebd02979cf51096f`. The original equation author performed the follow-up source audit; this is not independent-author acceptance. Exact reports remain in external `ei14/bound-closure.md` and `ei16/bound-review.md`. Root adds actual-constructor discriminator tests and the separately scoped earlier-input-release patch; execution results are recorded in the EI16 receipt, not inferred from this account. Inventory and matching arithmetic are not coverage proofs.

Source aliases below resolve inside the immutable snapshot:

- [CM](../../src/compiler/callable_materialization.rs); [I1](../../src/compiler/callable_materialization/usage_linearity_handoff_v5.rs).
- [A](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs); [B](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_subject_requirement.rs); [C](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet.rs).
- [D](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs); [P](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs).

## 1. Countable inputs before new authority

P:5291–5294 already builds and installs V4 topology; reservation precedes A–D authority at P:5344–5363, **not** that V4 construction. Its structural index retains every `(owner,node,path)` (CM:956–1054,863). CM tracks active ancestry, not a global visited set; a shared child contributes once per distinct path. D:2891 delegates to the same `visit_children`; D:2966 enumerates the same paths. Exact duplicate-path deduplication in CM does not collapse distinct DAG paths.

A non-owning preflight can iterate definition IDs and node IDs and borrow `structural_occurrences().at(owner,node)`, visiting each retained path. The accessor exists at `src/pcg/callable_topology.rs:74–85`; no new public map exposure is needed. Alternatively, a count-only traversal must use the same child ordinals and active-cycle rejection. The scan itself needs existing work/path/overflow precharges; this is not permission for unmetered quadratic scanning.

Compute these checked integers from that corpus and existing semantic/source tables, never from subsequently minted authority:

| Symbol | Exact source collection/count |
|---|---|
| O, n, I | All definitions; invocation-bearing Function/Closure definitions; initializer definitions. O=n+I. |
| o, e | Semantic object and entry table lengths. |
| K; k_d | Non-CurrentClosure construction **paths**; their count producing helper d. |
| r_d; r; R_o | Fix/recursive-Curry construction paths producing d; number of helpers with nonempty such set; sum of r_d. |
| C_p | Sum of `ordered_logical_captures.len()` over K, including repeated structural occurrences. |
| l_d; L | Logical parameter count of invocation definition d; maximum of these counts, or zero. I1:1668 uses `user_parameter_count`; initializer count is zero. Tuple-shape validation remains mandatory. |
| U, T, V | Possible ordinary indirect-eval paths; OptionMap/VectorMap callback paths; V=U+T. Direct CurrentClosure eval is excluded from U. Count possible sites even if replay later has no closed flow. |
| X, J | All direct language-call paths, including initializer targets; CatIterate paths. Use D's direct-kind classification, not unique targets. |
| v_j | Explicit call's `application_argument_counts[node]`, or caller l_d for tail/current-input forms; absent/malformed authority rejects. |
| p_0, c_D, c_A | Existing direct+adapter producer entries; nonempty rule-class keys in their respective registry specs. |

The initializer proposal's I/M/p/c counts remain separate. All direct occurrences stay in X so unchanged occurrence/edge/SCC collections are covered even when initializer bundle representation replaces invocation representation.

## 2. Candidate retained-record envelope

These candidate equations use **P's logical-record units**, not bytes or allocation count (P:2678–2849,3038), with the adapter-ownership qualification below. Empty aggregate records still count. An eventual implementation must use checked arithmetic for every sum/product/addition and reject before protected authority construction on overflow or admission excess. The equations are not yet an implemented preflight or an accepted successor bound.

For invocation candidate d put `z_d=1+k_d`, `Z=Σd z_d`. The extra one permits a direct-definition origin even where today's flow does not produce it. A:840–913 produces either the exact non-current construction origin or inherited recursive origins; CurrentClosure introduces no new origin class. Origins belong to their produced candidate, so total origin memberships at one closed use are at most Z, not nZ. No initializer candidate is introduced.

The B requirement descriptor multiset contains:

1. one descriptor for each of the O current definitions, including a zero-arity initializer when the existing private fixture supplies its legacy entry;
2. one of arity l_helper for each of K construction paths;
3. r_helper descriptors of that same arity for every CurrentClosure construction path.

Let R be this **current all-definition** multiset's size and `B_req=Σdescriptor(3+arity)`. Compared with the original invocation-only notation, R increases by I and B_req by 3I. This follows B:848–1108. It does not authorize production initializer invocation entries or describe the proposed distinct code-entry successor. I1 excludes CurrentClosure from its relation array at 1388, so B's earlier current-relation branch does not add another set on the actual producer path. Invalid duplicates still reject; counting them before rejection cannot reduce the bound.

Define:

```text
H = o+e+(O+K)+2K+2O+Σinvocation d l_d+K+C_p+r+R_o
A_rec = V(1+n+Z)
B_rec = B_req+VZ+TZ
a_d = max(5+l_d, 7+4z_d)
C_rec = V[5+2Σd a_d+max(2+L, 4+4Z)]
E = V max(n,1)
w_j = 13+3l_target(j)+3v_j+2r_target(j)*current_closure(j)
W = 3X+V+J+2E+Σdirect j w_j
Q_core = 16+H+A_rec+B_rec+C_rec+p_0+O+W+(O+X+E)
```

For a current private legacy initializer direct target use `l_target=0`, `r_target=0` in w_j. The existing successful constructor is counted as it actually stands; a hypothetical future Δhat cannot excuse omitted current records. A distinct initializer-entry successor must explicitly replace the affected descriptor/bundle terms and prove its delta against that postimage. No initializer callable candidate is added to A/C's invocation universe by this documentary correction.

Constructor justification:

- **H:** semantic maps; separate protocol-reference array; construction relation plus its owned reference; definition usage plus PP and logical entries; capture contracts/paths; recursive records/origins (I1:663,1340,1716,1923). Owners are the separate O in Q_core.
- **A_rec:** invocation, candidate-arm records, origin records. Both traversal and ordinary roots are among the fixed sixteen aggregates (A:614–708,2371,2687). This does not count their transient flow maps as retained replay output.
- **B_rec:** one binding per origin, and at most one traversal projection per originating declaration; B:1293,1367. Projection deduplication only lowers TZ.
- **C_rec:** per arm, Requirement is `2+3+l_d`; NoCommon is `2+1+4+4z_d`. Exactly four mismatch fields exist (C:440); contributors are bounded by arm origins (927). Each candidate mismatch field has one observation per contributor (1831). The aggregate has at most four fields and 4Z observations: lifted candidate observations are grouped by field (2953), or protocol mismatch observations are one per candidate (1889). The factor **2Σa_d** counts both the `Closed.candidates` array and separately owned `NoCommon.candidate_outcomes` array (569,535; P:2786 onward). Aggregate Requirement contributes at most `2+L`. Open use costs four, below the displayed bound.
- **W:** occurrences X+V, direct edges X, candidate/open relations ≤E, iterations J, cross-relations ≤X+E, and whole direct bundles Σw_j (D:6057,6367,6513). Before EI17, P's bundle census was at most `12+l_target+v+2r_current+a(1+s+t)`, but D:5839–5848 clones the full adapter request into the outcome census. EI17 adds the omitted `a(s+t)` value records to both traversals; the census-request aggregate was already counted. With D:5256–5280's s=v and t=l_target, the displayed corrected envelope follows. This repairs the narrow census omission, not the complete ownership bound. A future representation change would require its own review; current owned copies cannot be labeled borrowed. Arguments derive from source counts (D:4790,4940).
- **SCC:** at most O SCC records; each direct/candidate/open relation belongs to its source owner's one SCC, giving at most X+E references. Deduplicated adjacency and condensation pairs are at most direct+candidate edges, not O²; D:7129–7500. Graph, condensation and SCC aggregate identities are included in sixteen. Member/edge identity bytes and scalar order vectors are not extra semantic record trees under P's census.

Q_core bounds the unchanged **semantic** generation. Old indexes cannot silently disappear from a full Q. A conservative explicit extension is:

```text
b = V+(R-O)+X
J_D = O+X+K+K+r+(X+V)+(X+E)+O+b+c_D+c_A
L_D = 4O+3K+2R+r
Q = Q_core+b+J_D+L_D+3
```

b covers one closed/open blocker per protocol use, unsupported non-direct B requirements, and one blocker per direct bundle (D:9322); subtract all O direct requirements from the corrected R. J_D follows retained index kinds1–11 in order (D:12261–12565); grouped keys cannot exceed insertion count. The nine actual lookup counts are `O,O,O+K,O,R_current,R,K,K,r`; `R_current<=R` gives L_D above. The final three count adjunct/index/readiness aggregates as P:3340 does. Q budgets one lookup set, not all concurrent sets. Extra simultaneous sets belong in T_extra. Index-entry value buffers and scalar membership identities retain their existing byte/work treatment.

### Concrete counterexamples to the original draft

`i2b_d_bound_probe_current_initializer_retains_definition_records` uses the existing zero-arity initializer+Function private fixture and real derivation/reconstruction. It enumerates one object, one protocol, two references and two usages with two owned empty parameter profiles: H=8, not 5. Its two direct requirements contribute six records, not three; the nine actual lookup sizes are `[2,2,2,2,0,2,0,0,0]`, totaling ten, not the old envelope's eight. The corrected conservative L_D envelope is12, not the exact ten. This is legacy private-entry behavior, not proposed production initializer admission.

`i2b_d_bound_probe_adapter_census_owns_separate_value_arrays` uses the existing ProductSpread fixture with one actual argument and two logical parameters. It checks the completed Blocked/unavailable outcome and separately owned, equal-content application and census arrays: each has one source and two target values. With symmetric value-record treatment, the whole bundle owns20 versus the old w_j envelope19; the actual W-region count is23 versus the old envelope22. The corrected envelopes are w_j=22 and W=25, deliberately larger than exact20/23. Before EI17, P counted17, omitting the three census-owned values. EI17's additional four-class tests reject that old count and exercise the repaired paired traversal, exact/one-under peak limit, checked stage overflow and returned-source preservation. Clone-byte coverage is separate and is not reported defective here.

A separate bounded source review found no counterexample to the origin-universe,
contributor, nested NoCommon and logical-slot inequalities under these P-record
units and successful authoritative-constructor assumptions. In particular,
`l_d` uses the actual generated definition's metadata: a Curry-over-Iterate helper
can have `state_components` logical parameters even when source-function arity
differs. That review did not check complete H/W/index equations or close Q,
T_extra, bytes, physical memory or admission. Its exact report is retained as
`ei14/q-review.md`, SHA256
`c290202784a66cc1baefca4de7a720457e2912b0c33202be3d02006b9b54f592`.

## 3. Why T_extra is still open

The following are concrete owners in the EI14/EI15 preimage, not merely aliases or long-lived borrows. EI16 moves the explicit input drop before the later source revalidation; the D-internal overlaps remain:

| Lifetime/constructor | Additional retained objects and surviving consumers |
|---|---|
| P:4767–4830,4844–4938 | `inputs` owns source-authority map, shadow, both replays, subjects, meets. `reconstructed` shadow survives comparisons and the A/B/C independent calls. EI16 releases inputs after the unchanged completed-D census/peak observation and before later source revalidation. Source-owner entries (I1:840) are not accounted by naming six Box allocations alone. |
| D:13041–13272 | Native derivation clones all seven BehaviorAssembly vectors into core at 13146–13165. Local assembly remains until return. |
| D:11500–11515 | `reconstructed_predecessor` separately owns cloned shadow/A/B/C. Used again by family construction and core identity at 12048/12084; scope continues across replay12143. Alongside caller inputs, native predecessor and replay predecessor, this defeats the stated three-predecessor rationale. |
| D:11535–11664 | Reconstructed retained indexes, registry specs, profile/eligibility, lookup indexes and copied assembly remain local owners. |
| D:11970–12143 | A second `reconstructed_assembly`, graph, reconstructed SCC and blockers survive while `replayed_native` constructs its own assembly and core. Thus two outer assemblies plus replay's assembly can coexist independently of the replay core. |
| Nested construction/validation | A raw replays own origin-flow Product/Sum trees, per-path input/output maps and transient invocation maps (A:238–385,963). C keeps candidate arrays while constructing/lifting mismatch observations (C:2953–3224). D owns source-occurrence/by-coordinate maps, SCC adjacency/by-source/component/order work arrays and temporary expected direct target/subject/arguments. Reconstruction creates family byte arrays as well as records. |
| P:4979,5426 (preimage) | P still repeats independent frozen validation; EI16 removes caller inputs from this later overlap, not the returned D outcome, reports/adjuncts or independent reconstruction itself. |

Canonical byte arrays, contributor identities, structural path ordinals and scalar graph work arrays must be inventoried under their existing byte/path/work categories; they must not be silently reclassified as free, or indiscriminately counted as semantic records. Owned semantic copies inside them (notably A origin values, C observations and D expected bundles/SCC records) need separate live-instance accounting. The source counts above supply their cardinality inputs, but Q is not a proof of every nested working-set maximum.

**Precise remaining choice:** supply the complete constructor-by-constructor live-instance ledger for the remaining clones, or review additional move/scoped-lifetime changes. Native derivation could consume assembly fields after computing core identity; validation could shorten reconstructed-owner scopes before replay. The later witness uses reconstructed assembly at D:12166: preserve its inputs and independent derivation. No D copy-removal successor is implemented here. New initializer bundle/request/map ownership must attach to the eventual schedule. The earlier P drop is a bounded completed-input lifetime change only; its last-field test sentinel observes actual field destruction, not allocator bytes.

The unresolved deliverable after EI17's narrow census repair is the **complete temporary-owner schedule**, including source-owner entries, nested validation working sets, and original/rebuilt V4 topology, followed by the initializer delta. Production source-owner entries count non-Closure definitions; the fixture map counts supplied ordinals. Each owns buffers and receives its own reservation, distinct from the six Box reservations. P's source census does not include either V4 topology, and Q's V5 records cannot stand in for them. Classify V4 protocol/capture/call/iteration/traversal/value/SCC/index records, scalar memberships, paths and bytes under explicit units, or explicitly limit the proposed reservation claim to new predecessor authority. Earlier input release removes none of this V4 ownership or pre-reservation V4 construction.

Continue with a source-level create/clone/move/drop ledger and discriminating shared-path/multiple-origin/multiple-candidate/NoCommon/direct-SCC fixtures. Independently enumerate raw owners at replay and assembly-to-core coexistence, not merely P's formula. Measure local coexistence and whole-invocation peak/total allocation separately, beginning before input construction and ending after returned authority release. No heap effect has yet been measured. A fixture can refute a coefficient, not prove a universal one.

## 4. Eleven later P boundaries remain distinct

Let S be P's source census, F its retained frozen semantic census, J_f frozen index entries, B_h behavior-record census (including graph/SCC/condensation records), and J_p private P index entries. Set `base=S+F+J_f+7`. Direct algebra of P:3329–3451 gives:

| Boundary | Existing modeled logical count |
|---|---|
| 0 predecessor | Separately justified predecessor peak, including T_extra |
| 1 frozen source | base |
| 2 source validation wrapper | base+1 |
| 3 exact witness | base+2 |
| 4 behavior witness | base+B_h+3 |
| 5 binding | base+B_h+4 |
| 6 P indexes | base+B_h+J_p+5 |
| 7 independent comparison | base+2B_h+2J_p+11 |
| 8 readiness | base+B_h+J_p+6 |
| 9 prepared token | Same as 8: token replaces session |
| 10 committed candidate | Same as 8: candidate replaces session |

P:3454 independently reconstructs these counts, not the missing lifetime argument. Each boundary needs initializer-adjusted F/J_f and exact behavior projection counts. No extra source-owner copy or surviving assembly may be assumed included just because this table has eleven rows. Take the maximum only after each stage's actual owner set is covered; do not add mutually exclusive complete stages or use the table to erase pre-stage temporaries. Keep all existing record, byte, work and admission ceilings unchanged. This is logical accounting, not a claim about allocator bytes or physical peak memory.
