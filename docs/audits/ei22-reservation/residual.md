# EI22 residual and leaf bounds

PARTIAL: replay residual/return classifications and the B/C envelopes below are source-supported; no complete reservation candidate, implementation or acceptance. EI21-v2 is preserved, but its replay residual omitted the validator session. Here U excludes borrowed inputs, includes owned return and every rejecting prefix; r is a conservative inclusive returned-footprint bound. Bounds may overcount explicitly identified records; they are not replacement canonical readiness values.

## 1. Complete replay residual and returned classification

D:11457 creates validator-local I1Session; D:12229 invokes reverse native construction; D:12266 reuses that session for witness sealing. I1:363 defines its fields. Count **one owning session**. Collision-index values are canonical byte buffers indexed by digests for collision checking, not independently retained owner/relation projections. Its limits/counters and observation callback add no logical authority records. The nested N session is another owner inside U_N, not this one.

At reverse replay entry the full nonborrowed validator residual is reconstructed assembly, RegistrySpec, EligibilitySpec, and this session. Core, predecessor, eligibility_profile and stored_blockers are borrows; budget is scalar counters. Earlier reconstructed predecessor/profile/graph/SCC/blocker locals ended in the EI19 scopes. Later families/witness have not been built. Thus:

`L_V,replay <= a + s_spec + 1`, and `U_V >= max(v_pre, L_V,replay + U_N, v_post)`.

Default-P specifications have four producer entries and no adapters. A closed conservative spec allowance is `s_spec=2+4=6`: two spec aggregates and four entries. This intentionally also covers the scalar-only specification aggregates; it is an admission upper allowance, not an assertion that canonical readiness must charge exactly six. Hence the default replay term is **a+7+U_N**. For arbitrary stored profiles use actual producer counts; defaults cannot be substituted.

| Returned owner | Inclusive logical classification |
|---|---|
| V4CorrespondenceReportV1 (D:2168) | `r_T=1`: correspondence record; identity embedded, work scalar. |
| IndependentReconstructionReportV1 (2174) | `r_V=2+b`: report and owned reconstruction witness, plus b independent blocker-identity projections. |
| Witness family_payloads (2063;12834;12947) | Serialized family byte arrays: zero additional typed logical records. Their encoded contents are not another materialized authority population. |
| Witness blocker_identities | One retained projection per blocker, independently cloned before sorting; not embedded identities of the already borrowed blockers. |
| PrivateProspectiveCallableTopologyV5Outcome (2180) | `r_W <= r_N+r_V+r_T+1 = r_N+b+4`; one explicit validation-wrapper allowance beyond its three inclusive fields. |

The wrapper allowance removes v2's unknown remainder without assuming it zero. During its final construction the same allowance applies. Before that, its fields and their workspace are counted by the terms below.

`U_W = max(U_N, r_N+U_V, r_N+r_V+U_T, r_W)` is sufficient after its leaves close. Later independent private reconstruction I retains its local V report through T and both local reports through reverse W, so its corresponding terms are `r_V+U_T` and `r_V+r_T+s_spec+U_W`; its tail retains reverse r_W as well. P retains the original r_W across I. Instantiate `a+7` at **each V call**, including initial W validation, I's first validation, and reverse W validation; do not append one global session allowance.

Historical82 and source-only86 remain lower subsets. The four-report increment in86 counts aggregates only; witnesses, blocker projections, wrappers, sessions and other residents were omitted. Neither number is a repair target.

## 2. B: source-dimensional all-prefix envelope

Let the potential requirement multiset Q_B enumerate all direct definitions, each non-current construction relation, each inherited origin of a current relation, and each inherited origin for each V4 current-construction structural path. Count attempted iterations even if their next guard rejects. For each q use its helper arity l_q, bounded by semantic-object count o after successful I1 acyclicity/tuple splitting. Let m_T,m_U bound the two input replay origin populations, separately, and p_T<=m_T bound traversal declarations/projections. Define:

`B = 1 + sum(q in Q_B)(3+l_q) + m_T+m_U+p_T`.

Then `r_B<=B`, `U_B<=B+3`. The three extra allowances cover its I1Session and the current-construction loop's retained produced-owner/reference temporaries. A pending subject/profile is covered by its potential requirement slot, including failure before the requirement charge. Requirements, bindings and projections are produced monotonically; no whole-output clone occurs. Declaration lookup vectors/maps contain borrowed requirements and canonical keys; no second requirement population. Sorts move records. Reverse B reconstruction owns one new B and subsequently compares/scans it, with no new typed population: its additional peak is also <=B+3, excluding the borrowed stored B.

For a source-only coarse Q_B catalogue, let k_d count non-current construction occurrences producing helper d and t_d count current-closure occurrences producing d. A safe number of attempted requirements targeting d is `R_d=1+k_d+2*t_d*k_d`: the factor two covers both current-relation paths in B:848–1112 without relying on their mutual exclusion. Set `R=sum R_d`, replace the sum by `sum R_d(3+l_d)`. Shared construction occurrences and definitions remain tied to the same source inventory. Bounds for m_T and m_U require separate applications of the A history result; two separately budgeted replay constructions cannot silently share one M.

B:686 calls requirement/cross-field guards before profile cloning; its subject already exists. B:1219 guards binding before construction; B:1399 guards projection before mint/push. Therefore successful counters alone would miss the subject-before-denial prefix; Q_B avoids that mistake.

## 3. C: two outcome generations and rejecting observation prefixes

Use a source-side superset of possible arms for each prospective use i. Let a_i be its arm count, z_ij bound distinct subject contributors for arm j, Z_i=sum z_ij, and L_i bound their arities. Universally z_ij<=R_target(j); thus Z_i<=R when candidate helpers are distinct. A's source catalogue can narrow this superset. For each arm define:

`e_ij=max(5+l_j+3*z_ij, 7+7*z_ij)`.

The first branch counts arm/outcome/subject/fields/profile, parameters, and three contributor/declaration projection lists. The second counts arm/outcome/subject, at most four mismatch facts, their <=4z observations, and the same three lists. Counting these independently owned identity-only projection lists is conservative under section15.2; the existing P retained census does not enumerate them, so that census alone is not their exclusion proof.

Set `c_i=5+2*sum e_ij+max(2+L_i+a_i,4+4Z_i)` for potentially closed uses; use c_i=4 for definitely Open uses. Then `C=1+sum c_i` bounds the native C return. C:3325 clones outcomes into closed_protocol_outcome; the original list survives. The NoCommon return owns that second list; the Requirement path eventually destroys it. Four mismatch fields bound grouped observations by4Z_i, including those built **before** mint_mismatch_fact checks their count (1699). No full-generation duplication occurs when grouped observations move into facts.

A conservative native/public C prefix bound is:

`U_C <= C+1+max_i(1+3a_i+2*max_j z_ij)` (empty maximum zero).

The1 outside the maximum is its session. The inner1 covers the caller's extra site clone; a_i covers a protocol contributor-ID list surviving a NoCommon branch; 2a_i additionally covers both terminal V4 correspondence lookup sets; 2z covers contributor lookup/projection staging. Pending records/facts fit the complete potential populations already counted in C. Field exactness/satisfaction helpers borrow fields; they do not clone another full field population. Pure canonical producer/payload buffers are bytes, not typed populations.

Reverse C validation retains reconstructed C and then checks borrowed stored outcomes. Candidate NoCommon checking (2377) forms two z-sized ID lists, <=4 facts/4z observations, one session and up to three expected identity projections. Closed-use checking (2609) forms <=4 facts/4Z observations and one session. Therefore its additional peak is bounded by:

`U_Cv <= max(U_C, C + indicator(any use)*(8+6R))`.

These are P-derived input bounds, not validators for arbitrary forged dimensions. All input supersets must be fixed before applying them. NoCommon observation guards are not used retrospectively; finite loop dimensions cover denied prefixes. A zero-use direct chain/cycle has C=1 and U_C=2, not a global mismatch maximum.

## 4. D leaves actually discharged; exact remainder

Profiles: r_profile<=8 and U_profile<=8 excluding the borrowed session: derivation/direct registry/adapter registry/eligibility plus four producers. Producer budget checks follow push, but the fixed four-element default input bounds that rejecting prefix independently.

Semantic lookup: let O owners, F protocol references, R requirements, R_c current requirements, K construction relations, H capture contracts and T recursive authorities. Its nine maps hold at most `L=3O+F+R+R_c+K+H+T` entries. This counts owner/usage/direct-requirement maps separately. `L+1` conservatively includes its aggregate. Insert attempts are bounded by these input loops even where a specialized map insertion has no separate charge.

Retained-index construction: let X direct bundles, D_e direct edges, E_e candidate edges, O_e open dependencies, C_x cross relations, and b blockers. Eleven input loops give at most

`J=2O+X+K+H+T+D_e+E_e+O_e+C_x+b+4`

entry attempts. Grouping can only reduce keys. `r_index<=J+1`, `U_index<=L+J+2` excluding borrowed source/core/session. The map is consumed into entries (12650), not retained alongside a cloned full map; keys/values within an entry are not extra records.

Predecessor construction sequentially runs native A traversal validation, A ordinary validation, B validation and C validation, then clones the five predecessor fields. With inclusive predecessor p, its additional envelope is `1+max(U_Atv,U_Auv,U_Bv,U_Cv,p)`: the extra1 conservatively covers the reconstructed standalone shadow-root projection throughout. The caller's D session/assembly/profile/graph/SCC remain caller residents; no new session is created by this helper.

Not closed: full U_N and v_pre. In particular, D:5930 direct application construction retains code target, current-closure inheritance, arguments and application-match requests across helper calls; those helper prefixes still need a complete source-dimensional inventory, not just the returned bundle formula. D:7129 SCC construction retains owners, indexed adjacency/source maps, raw SCC records, owner_to_scc and condensation work simultaneously; initial owners are cloned before the vertices guard. Validator v_pre additionally retains copied assembly/lookup/profile/reconstructed predecessor generations through independent assembly and SCC checks. These specific simultaneous populations cannot be bounded by the completed core census or the index leaf alone. U_T's workspace is also distinct from its now-closed one-record return.

Sibling history/BOUND.md closes source-sensitive A installation history/copy mass, **not full U_A**: its handoff explicitly leaves identity/index/wrapper generations. Therefore neither its result nor the B/C progress above yields a complete up-front candidate. No staged authorization or lifetime change is selected.

## 5. Arithmetic and admission worksheet

All formulas are integer upper envelopes requiring checked sums/products before protected work. Q_B/C catalogues and the sibling's unfolded Q/G/H source dimensions are not current cumulative readiness counters. A future source-dimension pass must account for its own work and cycle/overflow handling; no such policy is implemented here. Do not saturate a product before a later division without proof.

| Selected corpus | Prediction under a successor |
|---|---|
| Empty private fixture, S1 | Unavailable; old81 fails subset82. Added classifications do not define a full peak. |
| Two-owner chain/cycle; four-owner cycle; disjoint two-cycles | Zero-use C and skipped-A refinements apply where source predicates establish them; full admission unavailable. |
| Chain9/10, cycle8/9 historical sentinels | Unavailable, not permanent brackets; all16 limits remain relevant. |
| normal-source scalar; textual_source_scalar, forward_call, compose_order, make_adder, identity, concrete_identity, compose_reversed, malformed | Unavailable; ingress/semantic rejection cannot be inferred from reservation alone. |

Admission ceiling12,582,912, canonical readiness and all16 limits remain unchanged. No Rust/model/build execution by this worker. Parent owns finite-model receipts and execution. Required skills enforced source/authority separation; D inventory passed but was only a lexical candidate list. Stop at these corrected classifications, closed local envelopes and named residual obligations; full suites remain deferred, not waived.
