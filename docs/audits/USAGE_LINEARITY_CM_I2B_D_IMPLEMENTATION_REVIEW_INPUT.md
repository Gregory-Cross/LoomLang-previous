# UL-CM-I2B-D-R3 Private Prospective Topology Implementation Review Input

Status: bounded R3 conformance repair approved and frozen after immutable
source-package review. This record does not authorize production V5 publication.

## 1. Authority and implementation lineage

| Authority | Commit / tag |
| --- | --- |
| Frozen I2B-C conformance | `ea3071dee4727c952273092d25318f64390188b7` / `loom-v0.3.2-ul-cm-i2b-c` |
| Frozen I2B-D-C4 contract | `1ec873e` / `loom-v0.3.2-ul-cm-i2b-d-c4` |
| Initial private I2B-D implementation | `c21443d3978af67956ebfc7b1d07ba03cc0c6729` |
| R1 entry / adversarial disposition | `fce1ed74b9eb6487c6778feefe28ce0795e453c1` |
| Bounded R1 implementation | `77ec5e36f7f16a791971d0e1d36ab918b93e345b` (parent `fce1ed74b9eb6487c6778feefe28ce0795e453c1`) |
| R1 source-package binding | `538a937678cc78e276c570aa7f6d9dce39383a77` |
| Bounded R2 source implementation | `a0efa20ac5b620d58c75df41c931215b0220c7ef` (parent `538a937678cc78e276c570aa7f6d9dce39383a77`) |
| R2 package/source binding | `4175d034315b0ae854fca2de8180e72e2ee10a6e` |
| Bounded R3 source implementation | `153872cfe63d703a75f664dc4e3ba2a022da4b6c` (parent `4175d034315b0ae854fca2de8180e72e2ee10a6e`) |
| R3 source-bound review record | `bfe465e232438a3b1442d1e5f74585c23e3efa9c` |
| Final freeze record | `docs/audits/USAGE_LINEARITY_CM_I2B_D_R3_FREEZE.md` |

Normative contract:

```text
docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md
docs/audits/USAGE_LINEARITY_CM_I2B_D_CONTRACT_REVIEW_INPUT.md
```

Implementation:

```text
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/
    i2b_candidate_protocol_meet.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/
    i2b_candidate_protocol_meet/i2b_prospective_topology.rs
```

The implementation is deliberately a child of the private I2B-C module. It may
consume the complete private A/B/C authority without widening those records or
making a prospective topology observable by production callers.

## 2. Exact boundary

The private validation route now derives and independently reconstructs:

```text
complete sealed A/B/C predecessor bundle
    -> sealed producer registries and implemented-V1 derivation profile
    -> seven-way language-call occurrence census
    -> independently derived actual call-site argument authority
    -> exact actual/formal comparison
    -> direct, candidate, and open behavior authority
    -> declaration-producer bridge, direct application, and total rule outcome
    -> behavior-only graph identity
    -> iterative typed SCC records with external entry ordinals
    -> deterministic condensation authority
    -> one exact nineteen-family blocker-free common assembly core
    -> blockers derived from that sealed core
    -> complete native Eligible or Blocked identity
    -> independent semantic reconstruction report
    -> terminal exact bidirectional V4 projection correspondence
```

The production route remains exactly:

```text
CallableTopology V4
    -> EffectAudit
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

No I2B-D type is public or `pub(crate)`. The only parent-visible function is a
`pub(super)` shadow validator returning `Result<(), String>`. It publishes no
topology, identity, report, or successor typestate. The existing test-only
materialized-program validation invokes it before comparing the original V4
bytes and fingerprint.

## 3. Implemented authority inventory

The implementation retains distinct domain-separated identities for semantic
authority and validation adjuncts. Semantic identities cover occurrences, three
behavior-edge kinds, graph, SCC records, condensation, final SCC authority,
direct code target and invocation subject, call-site application boundaries,
argument coordinates and relations, adapter requests, applications, rule and
adapter producers/registries, derivation profile, complete producer census,
direct outcomes/relations, cross-relations, iteration, common core, eligibility
profile, blockers, final eligible/blocked roots, the exact I1-to-D declaration
bridge, the complete predecessor bundle, and V4 correspondence. Separate
domains identify the retained derived-index bundle, readiness record, and
reconstruction witness.

The common core owns the complete cloned A/B/C predecessor authority through one
sealed `PrivateCallableTopologyV5PredecessorBundle`. R2 does not use that
bundle's composite identity as a substitute for the frozen semantic grammar.
The core encodes the exact nineteen C4 families in their fixed typed order,
including ordered pre-condensation SCC-record identities in family 17,
condensation authority in family 18, and cross-relations in family 19. The
retained final SCC authority is independently rederived and deliberately does
not enter core bytes. R3 completes family 3 with definition, construction,
ordinary-use, and traversal-use declaration/reference roles, and family 4 with
the corresponding declaration, requirement, capture, code-target, and
ordinary/traversal producer roles. Every one of the nineteen families is
independently enumerated and compared without invoking the production family
constructor. Readiness, reconstruction, derived indexes, and V4 comparison
remain validation adjuncts outside semantic core bytes.

The retained adjunct bundle is nevertheless inseparable from the private
artifact. Independent validation rebuilds every typed index, re-encodes and
re-mints readiness, and reconstructs the witness from the semantic authority.
Changing only an index or readiness/witness record leaves core bytes unchanged
but makes stored-artifact validation fail closed.

Important dependency directions are enforced in construction and replay:

```text
independent producer identity
    -> immutable registry membership
    -> registry identity
    -> derivation profile
    -> request-relative complete census
    -> total direct outcome
    -> common core

common core + eligibility profile
    -> exact canonical blocker sequence
    -> Eligible or Blocked private root
```

Direct-rule and adapter requests use distinct Rust types and distinct identity
domains. Adapter matching cannot manufacture a successful rule relation in V1.
The direct and adapter registries are sealed before behavior assembly; matching
receives immutable profiles and has no callback or mutation path.

Only `ExactRuleClassV1`, eligibility policy V1, and blocker profile V1 are
implemented. Arbitrary version integers fail closed. Producer identity includes
an independent stable seed and rule class: duplicate identities and two distinct
matching producers are separate structured errors.

## 4. Direct-interface source census

The executable source census covers the contract's required owner roles:

| Owner / occurrence role | Executable evidence | Required result |
| --- | --- | --- |
| Source/user function owner | `i2b_d_direct_interface_source_census_covers_every_owner_role` | Exactly one owner-selected definition code interface |
| Global initializer owner | same test, `global_initializer_direct_fixture` | Exactly one owner-selected definition code interface |
| Generated nonclosure helper | same test, generated `Function` fixture | Exactly one owner-selected definition code interface |
| Generated closure helper | same test plus `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets` | Interface retained, but inadmissible as a bare direct code target without callable-value environment authority |
| Tail-self owner | same test plus `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` | Exact caller-owned recurrence interface |
| Tail-call-to-other target | same test plus direct taxonomy test | Exact distinct target owner; mismatched application fails closed |
| Current-closure helper | same test plus direct taxonomy test | Helper interface and construction-bound callable subject retained separately |

The negative census removes an exact declaration, duplicates it, and substitutes
a closure-owned declaration. Selection never falls back to display name, local
signature equality, content equality, or a closed-use declaration.

The D-owned declaration producer no longer merely sits beside an I1 declaration.
`StableDirectProtocolDeclarationBridgeIdentityV1` binds the exact target owner,
the retained I1 declaration and semantic protocol, and the independent D
producer. Independent reconstruction rebuilds this chain before accepting the
code-target authority. CurrentClosure subjects retain the complete
`TopologyBoundCallableProtocolRefV5`, including the local lookup coordinate for
this artifact; only the declaration and semantic identities enter stable bytes.

Categorical elaboration preserves a logical-application boundary for every
source `Apply`, and monomorphization carries it into MonoCat independently of
the callee. The D call-site boundary identity uses only the call occurrence and
ordered argument semantic identities/ordinals. Target owner, target kind,
formal count, and callee domain are not constructor inputs. Missing preservation
fails closed. Consequently zero arguments remain distinct from one explicit
`Unit`, one packed product remains one logical actual, and multiple source
arguments remain multiple actuals even when their semantic product shapes
agree. Retargeting a preserved call site does not remint its actual-convention
subidentity.

The current pre-UL source graph has no borrowed-use marker: trivial actuals are
`Trivial`, while a nontrivial explicit value at the call boundary is
`Consumed`; no mode is copied from the formal profile. Actual and formal
authorities meet only in the later exact/adapter/error comparison.

## 5. Graph and SCC implementation

The behavior graph includes all and only runtime-call possibilities:

```text
concrete direct edges
concrete candidate edges
typed open dependencies
```

Call-site paths and identities remain occurrence-local. Parallel edges remain
distinct even when SCC adjacency deduplicates a source/target pair. Calls below
an Iterate step participate in both graph and SCC authority.

SCC derivation uses iterative postorder and iterative component collection; no
recursive Rust traversal is used. Direct, candidate, and open records are
pre-indexed by source owner before SCC-record assembly, avoiding an
`SCC-count * edge-count` scan. SCC records are minted before condensation.
Kahn ordering uses the complete pre-condensation SCC-record bytes as its ready
tie key. Numeric arena IDs and transient traversal order are not semantic
authority.

Internal, external, and open SCC references are distinct record types. External
references include the exact target owner plus the V1 callable-entry ordinal
`0`; substitution of that ordinal fails independent validation. An open SCC
reference contains only its source-member ordinal and exact open-dependency
identity; it cannot redundantly encode occurrence, kind, or semantic protocol.
Candidate-arm and open-origin provenance is physically absent from graph-native
records and exists only in exact cross-relations.

The 16,384-singleton acyclic-chain crucible passes on a 512 KiB thread. A late
resource failure after SCC-record work also returns and drops on that stack.

## 6. Independent reconstruction and bounded resources

Independent validation starts from the predecessor authority owned by the core.
It invokes the frozen A/B/C semantic reconstruction boundaries before consuming
their records, validates the predecessor-root chain, rebuilds the exact
implemented-V1 registries from producer seeds, independently re-enumerates
complete match censuses, reconstructs call-site actuals without accepting
formals, rebuilds applications and total outcomes, checks typed bidirectional
graph/cross-relation indexes and typed SCC references, independently enumerates
all nineteen core families, independently rederives the retained SCC identity,
and derives the exact blocker multiset and V1 hard floor. A reverse-order
constructor replay remains as a separate ordering check; it is not described as
the sole independent validator.

Every D-owned canonical identity is charged as a record. Twenty-four semantic
work families separately meter definitions/protocols/declarations, registries,
producer memberships, matching/census work, construction/capture authority,
direct targets, invocation subjects, inherited origins, argument relations,
logical values, adapter requests, applications, outcomes/relations,
ordinary/traversal/Iterate records, candidate/origin/requirement memberships,
behavior occurrences, graph records, SCC vertices, SCC adjacency/references,
SCC records/components, condensation work, cross-relations,
blockers/memberships, and derived indexes. Reconstruction and terminal V4
comparison have independent checked meters and reports. Peak live records and
total records minted are separately retained rather than conflated.

Across a bounded fixture family, every semantic work family has nonzero
coverage, exact-limit success, one-under rejection, and checked-overflow
rejection. Reconstruction and V4 comparison both demonstrate nonzero measured
work with exact/one-under gates.

Typed indexes are built once per phase for owner, definition usage, protocol
reference, subject requirement, construction, capture, recursive-current,
occurrence-edge, SCC, blocker, and cross-relation lookups. Duplicate semantic
keys reject during index construction. Direct and adapter matching charge every
producer examined, including nonmatches. Deterministic sorting is precharged by
a checked upper bound, and lookup, traversal, comparison, encoding, and retained
path work is charged before publication. Construction, reconstruction, and V4
projection build independently metered indexes rather than sharing unchecked
transient authority.

Native completion and V4 correspondence are separate functions. R3 threads
checked meters through projection construction, nested candidate/path/SCC
memberships, canonical projection encoding, indexed reconstruction lookups, and
complete-byte comparison. All resource-count composition uses checked addition;
no production resource counter saturates. Native
Eligible or Blocked root exists before V4 is inspected. Terminal comparison
constructs canonical V5 and mapped-V4 projections for the complete definition
universe, exact call occurrences and targets/candidate sets/open protocols,
Iterate sites, constructions, and SCC membership/completeness, then requires
bidirectional equality of records and canonical bytes. Ordinary and traversal
closed candidates are both mapped through exact I2A owner relations, sorted by
complete V5 owner bytes, duplicate-checked, and compared as sets rather than by
V4 arena or sequence order.

The final private artifact retains canonical derived-index, readiness, and
reconstruction-witness adjuncts. They do not enter the semantic core identity.
Their complete bytes and domain-separated identities are independently rebuilt;
digest equality never substitutes for complete canonical-byte equality.

## 7. Mandatory 52-group crucible map

Test names below omit their common Rust module prefixes. Earlier A/B/C tests are
listed where D deliberately consumes already-sealed predecessor authority; D's
independent replay then validates the composed result.

| # | Contract case | Executable assertion(s) |
| ---: | --- | --- |
| 1 | Static versus tail-other direct calls | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; `i2b_d_direct_interface_source_census_covers_every_owner_role` |
| 2 | Tail-self needs no recursive-construction origin | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` |
| 3 | Current-closure retains recursive construction authority | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; I2B-B origin/subject reconstruction tests |
| 4 | Tail-self and current-closure remain distinct | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` |
| 5 | Explicit-expression and current-input arguments cannot substitute; zero, Unit, packed-product, and multi-actual call boundaries remain distinct and callee-independent | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; `i2b_d_explicit_actual_authority_is_independent_of_formal_profile`; `i2b_d_call_site_application_boundary_preserves_zero_unit_product_and_arity` |
| 6 | Origin-only change preserves graph/SCC and changes full authority | `i2b_a_replay_retains_exact_occurrence_local_origins_and_erases_to_v4`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 7 | Usage-guarantee change preserves behavior graph | `i2b_c_successful_two_candidate_meet_uses_exact_algebra_and_disposition`; D composed reconstruction |
| 8 | Open admission/declaration authority is not graph authority | `i2b_c_open_ordinary_and_traversal_uses_are_declaration_free`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 9 | Target/path/callback/call-kind sensitivity | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; `i2b_d_stable_direct_identities_ignore_local_allocation_and_display_metadata`; candidate/open taxonomy test |
| 10 | Eligible/blocked roots are structurally downstream of shared behavior graph, SCC, and core authority | final-root constructor census plus `i2b_d_v1_has_one_valid_eligibility_profile_and_hard_floor_is_authoritative` |
| 11 | Incompatible candidates remain graph edges | `i2b_c_candidate_no_common_is_independent_and_propagates_every_arm`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 12 | Removing a blocked-core edge rejects | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper` |
| 13 | Blocker with foreign graph core rejects | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |
| 14 | Complete unsupported versus missing authority | `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets`; I2B-C unsupported/no-common tests |
| 15 | Nested candidate no-common produces one closed-use blocker | `i2b_c_candidate_no_common_is_independent_and_propagates_every_arm`; D blocker derivation/replay |
| 16 | Duplicate blockers reject; kinds are canonical | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; `i2b_c_records_all_simultaneous_equality_mismatches_in_fixed_order` |
| 17 | Open use produces one typed dependency and open SCC | `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 18 | Parallel edges survive while SCC adjacency deduplicates | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 19 | Iterate-nested calls enter graph and SCC | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 20 | Allocation/worklist/order perturbation stability | `i2b_d_stable_direct_identities_ignore_local_allocation_and_display_metadata`; `i2b_d_v4_is_consulted_only_after_native_authority_seals`; `i2b_d_v4_ordinary_closed_candidates_are_stable_owner_sets`; I2B-A/C ordering tests |
| 21 | Digest collision closes on complete bytes | `i2b_d_digest_collision_requires_complete_canonical_byte_equality`; `i2b_c_digest_collisions_compare_complete_canonical_bytes` |
| 22 | Index/edge/SCC/readiness/witness, predecessor-table, protocol-reference, and external-entry tampering reject | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper`; `i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper`; `i2b_d_inseparable_predecessor_and_current_closure_reference_reject_tamper`; `i2b_d_graph_records_are_pure_and_external_entry_ordinals_are_exact`; `i2b_d_core_uses_exact_c4_families_and_excludes_final_scc_identity` |
| 23 | Exact/one-under/overflow/late resource behavior for every family and nonmatching producer work | `i2b_d_resource_limits_accept_exact_and_reject_each_one_under`; `i2b_d_every_resource_family_has_bounded_coverage_and_checked_overflow`; `i2b_d_large_nonmatching_registry_charges_every_examined_producer`; `i2b_d_v4_comparison_meter_covers_nested_candidate_members`; `i2b_d_indexed_cross_relations_and_deep_paths_are_bounded`; `i2b_d_one_large_scc_meters_members_references_and_comparison`; `i2b_d_large_scc_chain_is_iterative_callee_first_and_late_failure_is_safe` |
| 24 | Native V5 seals before terminal exact V4 comparison, including 512 KiB late failure | `i2b_d_v4_is_consulted_only_after_native_authority_seals`; `i2b_d_v4_projection_is_exact_and_bidirectional_after_native_seal` |
| 25 | V4/EffectAudit/cutoff remain unchanged | `i2b_d_private_firewall_and_v4_terminal_adapter_are_enforced`; materialized shadow non-authority comparison |
| 26 | Exact direct-interface selection | `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets` |
| 27 | Total semantic adapter correspondence | `i2b_d_all_four_adapter_requests_require_total_semantic_correspondence` |
| 28 | Reused argument node gets call-scoped relations | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 29 | Open protocol content versus admission identity | I2B-C open-use identity tests; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 30 | Two-ready-SCC tie uses SCC-record bytes | `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact` |
| 31 | Derived-index tamper cannot change recomputed core and cannot survive stored-artifact validation | `i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper`; `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper`; `i2b_d_indexed_cross_relations_and_deep_paths_are_bounded` |
| 32 | Unavailable/unsupported/malformed/post-UL taxonomy | `i2b_d_registry_census_is_total_and_ambiguity_fails_closed`; `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact`; exact-interface rejection test |
| 33 | Current-closure interface and invocation subject both retained | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; independent replay |
| 34 | Multiple compatible recursive origins remain ordered | `i2b_b_multiple_origins_remain_separate_subject_requirements`; I2B-B reconstruction tamper test; D consumes the complete subject root |
| 35 | Rule-unavailable keeps application/outcome, no success relation | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |
| 36 | Unsupported direct keeps Requirement and relation | `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact` |
| 37 | Captured closure cannot use bare definition protocol | `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets` |
| 38 | Exact, adapter-unavailable, and contradiction outcomes | registry census test; all-four-adapter test; direct taxonomy/application mismatch assertions |
| 39 | Declaration and direct-rule producer domains cannot substitute; D declaration producer is bridged to the retained I1 declaration | `i2b_c_declaration_and_requirement_producer_domains_are_distinct`; D code-target reconstruction in `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` |
| 40 | Eligibility identity is outside core authority | structural core/final-root census; V1 exposes one accepted eligibility profile, so no two-profile production comparison is claimed |
| 41 | Blockers cannot enter common-core cross-relations | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; distinct Rust sums make direct injection unrepresentable |
| 42 | 16,384 SCCs on 512 KiB stack | `i2b_d_large_scc_chain_is_iterative_callee_first_and_late_failure_is_safe` |
| 43 | Zero versus one direct-rule producer | `i2b_d_registry_census_is_total_and_ambiguity_fails_closed` |
| 44 | Stale negative outcome rejects | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject` |
| 45 | Stale positive outcome rejects | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject` |
| 46 | Ambiguous producer set errors | `i2b_d_registry_census_is_total_and_ambiguity_fails_closed` |
| 47 | Empty versus populated adapter census | `i2b_d_all_four_adapter_requests_require_total_semantic_correspondence` |
| 48 | Eligibility fields are absent from graph/SCC/core bytes | `i2b_d_core_uses_exact_c4_families_and_excludes_final_scc_identity`; structural source census only because V1 exposes one valid profile |
| 49 | Hard-floor weakening rejects | `i2b_d_v1_has_one_valid_eligibility_profile_and_hard_floor_is_authoritative` |
| 50 | Registry-domain digest collision rejects unequal bytes | `i2b_d_digest_collision_requires_complete_canonical_byte_equality` |
| 51 | Mixed derivation profiles reject | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject` |
| 52 | RuleUnavailable fact stays in core; blocker stays outside | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |

R3 blocker-specific executable coverage is explicit:

| R3 repair | Executable evidence |
| --- | --- |
| Preserved source call boundary, zero/Unit/product/multiple distinction, callee independence, missing authority | `i2b_d_call_site_application_boundary_preserves_zero_unit_product_and_arity` |
| Complete family-3/4 role census and independent nineteen-family reconstruction | `i2b_d_family_three_and_four_cover_every_frozen_declaration_and_producer_role`; `i2b_d_core_uses_exact_c4_families_and_excludes_final_scc_identity` |
| Matching charges every examined producer and rejects duplicate index keys | `i2b_d_large_nonmatching_registry_charges_every_examined_producer` |
| Retained index/readiness/witness identity and tamper rejection with unchanged semantic core | `i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper` |

The map is intentionally not a claim of 52 separate Rust test functions. The
R3 implementation has 33 focused D tests and 69 focused A-through-D tests;
grouped tests assert related identity and reconstruction consequences together.

The current V1 eligibility grammar has exactly one accepted profile. The test
suite therefore proves the complete hard floor and rejects every weakened or
version-substituted form. It does not claim an executable comparison between two
accepted production eligibility profiles; the placement of eligibility outside
graph/SCC/core bytes and inside both final roots is instead checked by the exact
source/core-family census.

## 8. Validation record

Environment:

```text
host: x86_64-pc-windows-msvc
rustc: 1.96.1 (31fca3adb 2026-06-26)
cargo: 1.96.1 (356927216 2026-06-26)
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

Focused gates for R3 source commit
`153872cfe63d703a75f664dc4e3ba2a022da4b6c`:

```text
cargo +stable-x86_64-pc-windows-msvc test --lib i2b_d_ -j 2 -- --test-threads=1
    33 passed; 0 failed

cargo +stable-x86_64-pc-windows-msvc test --lib i2b_ -j 2 -- --test-threads=1
    69 passed; 0 failed

cargo +stable-x86_64-pc-windows-msvc test --lib \
    'compiler::callable_materialization::' -j 2 -- --list
    140 callable-materialization/private-shadow tests enumerated
```

Complete gates for the same R3 source tree:

```text
cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2 -- --test-threads=1
    1303 library passed; 1 binary passed; 2 negative-ABI passed

cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2 -- --test-threads=1
    1701 library passed; 1 ignored manual benchmark
    1 binary passed; 2 negative-ABI passed; 11 doc tests passed

cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2
    passed

cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
    passed

cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
    passed

git diff --check
    passed
```

The earlier R2 source-package SHA-256/Git-blob verification was performed
independently against the external review package. It establishes the R2 review
input's byte identity; it is not counted as a Cargo validation command and is
not presented as R3 execution evidence.

Pre-existing compiler warnings remain unchanged and are outside this bounded
checkpoint.

## 9. Explicit nonclaims and freeze disposition

This checkpoint does not:

```text
publish CallableTopology V5
replace production CallableTopology V4
change EffectAudit's predecessor or identities
implement UsageLinearity
open target selection, representation, ownership, LIR, JIT, AOT, or backends
implement adapter execution
implement generic source syntax or generic monomorphization
```

The immutable source-package review found no surviving source contradiction and
no reason for R4. The approved disposition is:

```text
UL-CM-I2B-D-R3 private implementation: APPROVED / FROZEN
Further I2B-D repair:                   NOT WARRANTED
CallableTopology V5 publication:       NOT AUTHORIZED
EffectAudit V5 migration:              NOT AUTHORIZED
UsageLinearity:                         NOT IMPLEMENTED
Target/backend phases:                 SEALED
```
