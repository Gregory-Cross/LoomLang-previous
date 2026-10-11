# H1-NL1 source/host/runtime addendum V1 and paired agreement

## H1-NL1-ADDENDUM

**PROPOSED / UNADOPTED, A0195. All controls NOT RUN.** Intended repository path: docs/compiler/host/H1_NL1_ADDENDUM_V1.md. This is an additive private experimental profile, not an in-place replacement of the installed target, semantic, Runtime/FFI, store or CW contracts. This file and H1_NL1_CONTRACT.md require independent review and exact owner adoption before a writer card. A matching route hash is not adoption.

The referenced contract supplies object/custody/entry semantics. This addendum supplies the closed schema catalog, source/host/runtime obligations, failure placement and paired text. Concrete accepted S1/S2 postimages, implementation declarations, numerical/resource amounts and nonzero executable profile remain entry inputs. No changes to ordinary compiler limits or semantics are proposed.

## H1-NL1-SCHEMA

### Closed catalog and full field semantics

H1-CANON-1 uses the 14-byte object prefix and 12-byte field headers from the contract. The U16 schema ordinal identifies one of the fixed rows below; version is 1. Nested records use domain H1REG001 plus their exact schema ordinal. Left-to-right component order below gives consecutive field ordinals starting at 1. Fields carrying compiler/source/checker identities use shape8 **complete canonical object relation**, never an arbitrary string or bare hash. Exact opaque existing canonical bytes retain their own supplied version, and are not reinterpreted by this protocol.

| Schema ordinal | Domain / ordered fields | Shape and fixed requirements |
| ---: | --- | --- |
| 1 | H1ORIG01: model_identity, decoder_identity, objective, units, ordered_cities, packed_costs | First four are exact relations/enums; city array has 4 labelled canonical identities; costs have 6 I64, nonnegative; complete symmetric original |
| 2 | H1CERT01: kind, original, root, scale, potentials, nonroot_tree, root_pair, carried_weights, carried_W, carried_correction, claimed_value, tour | Kind ROOT_ONE_TREE_LOWER or TOUR_UPPER; family rules below; endpoints/neighbors exact U16 labels |
| 3 | H1CORE01: Q01 through Q27 | Each is a fixed nested group 101 through127 below; every group has a presence encoding |
| 4 | H1IMAG01: schema_catalog, source_registration, original, receiver, payload_kind, frozen_payload, payload_binding, cells, interpretation, old_fact, upper_fact, incoming_relation, profile, logical_generation | All identity/objects exact; kind REQUEST or RESULT; exactly16 I64 cells; all interpretation/dependency objects included; no self-image/envelope digest |
| 5 | H1ENV001: envelope_kind, frozen_payload, payload_binding, image_binding, image_version, delivery_schema | REQUEST contains C/dC/dI0; RESULT contains K1/dK1/dI1; no self digest; exact matching payload-kind |
| 6 | H1RPLY01: response_schema, echoed_core, echoed_bindings, attempt, checker_registration, outcome, fact, reason, partial_work, completion_relation, witness | Full C/Q echo; dC/dI0/dE0 and pending version; 3 outcome tags; outcome-dependent explicit ABSENT fields |
| 7 | H1FACT01: fact_variant, preparation_schema, allowed_origin, preparation_request, original, certificate, checker_registration, outcome, scope, value, proof_label, evidence, completion_relation | CHECKER_RECEIPT or ORIGINAL_ZERO_JUSTIFICATION; exact variant rules below; no fabricated image/ticket for preparation |
| 8 | H1RSLT01: completed_exchange, source_transition, original, old_fact, incoming_relation, selected_fact, upper_fact, disposition, validity, profile_lineage | Keeps C/I0/E0/R historical association, preserves old price label if selected; no extra request |
| 9 | H1REG001: source_registration, checker_registration, operation_catalog, accepted_origins, profile_catalog | Descriptor content snapshot, not the runtime credential/registration object |
| 10 | H1REG001: numerator, denominator | I128 numerator and positive I128 denominator; actual source uses fits/conversion and denominator1 |
| 11 | H1REG001: schema, task, source, receiver, version, cursors, fact_labels, validity | Complete image interpretation; no pointer/ticket self-authentication |
| 12 | H1REG001: core, old_image, old_envelope, reply, trio_bindings, attempt | Full completed-exchange relationship |
| 13 | H1REG001: operation, occurrence, preconditions, postconditions, generation | Exact source transition relation |
| 14 | H1REG001: original, code, configuration, runtime, mathematical_profile, resource_profile, allowed_origin, scope, certificate, proof_state | Proof label and registered lineage; no reuse across foreign original/config/profile |
| 15 | H1REG001: declaration, occurrence, protocol, source_identity, artifact_identity, target_identity, runtime_identity, family_identity, state_schema | Exact source/entry registration snapshot |
| 16 | H1REG001: artifact, configuration, runtime, mathematical_profile, resource_profile, permissions, origins, kinds | Checker registration snapshot joined to actual protected registered executable |
| 17 | H1REG001: compiler_profile, runtime_profile, checker_profile, transport_profile, observer_profile, cleanup_profile, cumulative_account_identity | Exact frozen profile objects; all amounts/rates non-HELD before run |
| 18 | H1REG001: identity_domain, interpretation, canonical_bytes | All byte strings; complete exact existing canonical identity plus its registered domain/normalization version, opaque to the generic codec; no rewriting of baseline bytes |
| 19 | H1REG001: preparation_kind, preparation_identity, attempt, original, certificate, checker_registration, profiles, origin, scope, retained_upper, live_receiver, live_image, live_ticket | Genuine preparation request, TOUR_UPPER or ROOT; PREPARED_ORIGINAL_FACT; live_receiver/image/ticket explicitly ABSENT; retained_upper is full prior U or ABSENT |
| 20 | H1REG001: checked_request, attempt, checker_registration, result_evidence, reached_checks, outcome, debit_prefix, clock_relation | Checker completion record; binds frozen evidence, never its own final F/R digest |
| 21 | H1REG001: original, certificate, checked_components, scope, permitted_kind, outcome, reason, partial_work | Frozen bounded checker result evidence; no completion/F/R self-reference; exact I128 components or explicit ABSENT for no fact |
| 22 | H1REG001: selected_weights, W, correction, numerator, denominator, scope, permitted_kind | ROOT: four I128 weights, I128 W/correction/N and denominator1; TOUR: weights/W/correction ABSENT and U/1; no fact: all numeric fields ABSENT |

Binding views encode digest as exactly32 bytes plus exact U64 canonical length and full object/schema relation. They are derived, not a credential. Shape8 body is eight-byte expected child domain, U16 child schema, U64 child extent, the complete child bytes, then its32-byte derived SHA-256: 50 bytes plus child extent. Child prefix/interpretation must agree with the relation; digest is independently recomputed. Existing non-H1 canonical identities are wrapped by schema18 without modifying their bytes. The expected registered domain/version and full byte equality remain source/runtime authority, not an arbitrary caller label.

Every byte-string length is separately checked against its frozen profile before allocation. Absent is presence0/body0; empty permitted arrays are PRESENT/count0 and have different bytes. The decoder consumes exactly the declared object extent and rejects duplicates/unknown fields, unsupported schema or inconsistent shape.

### Core crosswalk: fixed Q catalog

All nested groups use H1REG001, schema ordinal100+Q number. The following ordered fields are the complete group layouts; the registered operation catalog carries these exact names, shapes and presence rules. Source loads use this catalog's exact field identities, not a display name. Q groups reference the complete records in the catalog above when available; all other canonical identity/profile fields use shape8.

| Group | Ordered fields and applicable requirement |
| --- | --- |
| Q01 | protocol_schema, canonical_encoding_profile — REQUIRED; H1-NL1-V1/H1-CANON-1 exact identities |
| Q02 | origin, source_emission_occurrence — REQUIRED LOOM_PENDING, genuine initial source operation |
| Q03 | request_identity, experiment_identity, epoch, source_occurrence, task_identity — REQUIRED, fresh issuer-backed exact objects; epoch U64 |
| Q04 | program_identity, policy_identity, state_schema, artifact, target, private_runtime — REQUIRED complete source authority |
| Q05 | pending_version — REQUIRED U64=1; **no dC/dI/dE advertisement field in C**; those are staged envelope/reply fields |
| Q06 | recipient, receiver_occurrence, slot_generation, transition — REQUIRED exact receiving source declaration/protocol, U64 generation0 |
| Q07 | original — REQUIRED full schema1 and binding; no JIT-provided replacement |
| Q08 | numerical_profile — REQUIRED full admitted counts/I64/I128/scale/index envelope |
| Q09 | claim_kind — REQUIRED ROOT_ONE_TREE_LOWER for pending exchange |
| Q10 | scope, permitted_result — REQUIRED GLOBAL_ORIGINAL and SAME_ORIGINAL_LOWER_MAX only |
| Q11 | certificate, certificate_binding — REQUIRED complete schema2, pre-existing certificate digest/relationship |
| Q12 | tour — family-ABSENT for root lower; the retained upper relation is Q22 |
| Q13 | proof_relevant_producer_configuration, trial_identity — REQUIRED exact supplied-calibration provenance; timing stays in side account |
| Q14 | subsets, coefficients, order — family-ABSENT; not empty invented inequality authority |
| Q15 | auxiliary_subject, signatures, populations, city_map, cut_table — family-ABSENT |
| Q16 | threshold, proof_family — family-ABSENT for this no-inequality profile |
| Q17 | fractional_witness — family-ABSENT; no fractional/LP result |
| Q18 | root, scale, potentials, price_state — REQUIRED root0/scale1, four I64 p, complete exact current price state |
| Q19 | inequality_receipts, multipliers — REQUIRED **PRESENT empty arrays**; no contributor/lift is relied on |
| Q20 | nonroot_tree, root_pair — REQUIRED exactly2 nonroot edges and2 distinct root neighbors |
| Q21 | carried_weights, carried_W, carried_correction, claimed_value — REQUIRED in this profile; four selected I128 weights, I128 W/correction, schema10 N/1 |
| Q22 | retained_upper — REQUIRED genuine original TOUR_UPPER fact including value, proof/tour, scope, checker and exact lineage |
| Q23 | consumer_map, receiver_operation, preconditions, postconditions — REQUIRED versioned agreement/schema13; this Markdown hash alone is not runtime registration |
| Q24 | discovery_link, check_obligation, supply_ledger — first two family-ABSENT; supply ledger REQUIRED SUPPLIED_CALIBRATION, with exact source/fixture/runtime operands |
| Q25 | checker_registration — REQUIRED complete schema16 snapshot plus actual protected custody join |
| Q26 | profiles, request_bytes, certificate_bytes, response_bytes, work, workspace, time, cache, transport, acceptance, publication, continuation, cleanup — REQUIRED; all actual frozen finite amounts/rates in schema17; not zero/HELD at run |
| Q27 | pending_limit, preparation_limit, receiving_limit, issue_limit, publication_limit, inspection_limit, boundary_limit, retry_policy — REQUIRED proposed1/3/1/2/2/1/256 and exact no-reset policy, subject to approved full account |

Presence rules for whole groups: Q12 and Q14–Q17 are explicitly ABSENT with no child body. Q19 is PRESENT with two empty arrays. Q24 is PRESENT and has ABSENT subfields for discovery/check; this distinguishes a supplied run from discovery. No applicable common group is silently omitted. Individual Q21 components and every reply echo remain present for this finite profile even if a general CW family permits optional advertisement. Carrier width is not reduced by deleting required fields.

Certificate kind ROOT uses present root/scale/p/tree/rootpair/weights/W/correction/value and ABSENT tour. TOUR uses present complete4-city tour/original/value and ABSENT root/scale/p/tree/rootpair/weights/W/correction. A bootstrap lower uses the same mathematical ROOT certificate, its genuine preparation origin and historical p; it is not a pending request with missing image fields.

Fact variant CHECKER_RECEIPT requires genuine preparation/live request, certificate, checker registration, VERIFIED completion and full proof/evidence label. ORIGINAL_ZERO_JUSTIFICATION instead has allowed_origin ORIGINAL_NONNEGATIVE_ZERO, preparation_request/certificate/checker_registration/outcome/completion_relation explicitly ABSENT, value0/1 and a supplied rule/complete-original premise label. Initial source checks every original cost nonnegative. This variant cannot pretend the checker verified zero, cannot carry scalar5, and is never used for U or the stronger-old control.

Completion/receipt framing is also acyclic. Checker first freezes result evidence (schema21) from the already frozen original/request/proof and actual checked components. It then freezes completion (schema20) naming that evidence and actual work/check outcome. Fact (schema7) and reply (schema6) contain these prior frozen objects; completion never hashes the final fact or reply that contains it. Their derived IDs/digests are carried externally after freeze, not inserted into their own proof_label/evidence fields. Source publication leases and issuer slots are runtime metadata, not serialized self-references. Historical prepared-U/L graphs cannot depend on a later pending C/I/R.

Reply echoed_core repeats the entire Q catalog C (including explicit absence); echoed_bindings contains all three computed bindings and image version. The source compares complete relations and bindings; content repetition is real encoded/copy cost. Semantically false safe echoes may pass structural decode to reach P3. Unknown kind/version/shape, impossible extent or writable forged delivery backing fail the P1 safety/custody gate.

### Outcome and reason registry

Wire outcome enum: 1 VERIFIED, 2 REJECTED, 3 INCONCLUSIVE. For VERIFIED require fact/permitted kind/scope/value/evidence and completed checks; reason/partial_work/witness are ABSENT. REJECTED requires a fixed reason and genuine completed reached-obligation relation, fact ABSENT. INCONCLUSIVE requires a fixed operational reason and partial-work/reached-obligation identity, fact ABSENT. A witness is ABSENT in this first slice: this is a bounded choice, not an unpriced optional dump.

Reason enum1–12 preserves: MALFORMED, SUBJECT_MISMATCH, TOUR_INVALID, CLAIM_VALUE_MISMATCH, LIFT_PREMISE, ATOM_THRESHOLD_FALSE, NONMINIMAL_TREE, NONMINIMAL_ROOT_PAIR, SCOPE_MISMATCH, STALE_RESPONSE, ARITHMETIC_OVERFLOW, INCONSISTENT_U_L. Operational reasons13–18 are UNSUPPORTED_PROFILE, BUDGET, WORKSPACE, TIMEOUT, INTERRUPTED, OPERATIONAL_FAILURE. The encoded inventory must be jointly adopted; it does not mutate any existing public enum.

Source handling codes are a **separate** H1 disposition enum: NO_REPLY0, ACCEPTED_MAX1, CHECKER_REJECTED2, CHECKER_INCONCLUSIVE3, ASSOCIATION_REFUSED4, UNSUPPORTED_CONSEQUENCE5, NUMERIC_REFUSED6, QUARANTINED7. A source no-new-fact result is not a fabricated checker REJECTED response. Local missing transport has its own fixed bounded record and cannot pretend the checker signed it.

If malformed input cannot identify a full request, retain a bounded local failure record with the successfully checked prefix, reached operation, exact input binding and debit prefix. Do not fill missing fields with trusted defaults or a matched response. Planned error record contains fixed code/stage, request or explicit ABSENT, attempt ID, input binding, resource-window ID and first-denial identity; no unbounded error text.

## H1-NL1-SOURCE

H1Frame/H1BoundaryPlan/protected view types and operations are private schema-indexed declarations. Only frontend-authorized stable operation/schema IDs are carried downstream; no post-BoundGraph string matching. Their complete signature, source/occurrence association, effect ordering, owner/borrow modes and success/failure cleanup are required. A borrowed field view ends before the consuming write/plan export; it cannot escape or acquire a resumable ticket. An opaque plan cannot conceal a wider/nested product-capture assumption.

The concrete source to write next must have two exact unary declared entries and an unrolled source body. It reads runtime costs, checks full prepared U/old-L, computes proposal/receiving scalars and emits typed plans. The exact textual source is **not delivered or claimed admitted here**: actual private operation spelling/declaration authority and accepted S1/S2 carrier signatures have not been implemented. A later author may not substitute scalar flags, host minimum/update helpers or hand-built LIR for the named textual controls.

Before fixture coding, inventory every primitive, fixed source field path, generated helper/construction/call kind and operation borrow/consume result. If the first source-acquisition test needs C1, a generalized tuple selector, extra loop entry or missing signature, stop and reprice scope; do not silently widen this addendum.

## H1-NL1-HOST

The custodian admits one run from exact source/artifact/target/runtime/original/checker/profile bindings; owns the immutable backings and actual issue guard; and freezes resource capacity before invoking any source. It resolves entry IDs from retained qualified declaration authority, not by selecting the first similarly named initializer.

It verifies channel origin/permissions independently of echoed registration bytes. Source views expose the genuine checker registry/output relation and expected immutable descriptors, not a host-chosen VERIFIED scalar. Checker runs outside the Loom compilation chain. No shared producer/code shortcut is the independent check.

Original U and historical old L preparation are named, separately metered operations under PREPARED_ORIGINAL_FACT. They retain request, proof, returned receipt, real checker artifact/profile and full completed-check lineage. Old L5 is not a live receiving result and has no fabricated H1 image/ticket. The source's initial preparation accepts only this newly reviewed origin and recomputes the same-original numerical relation. A bootstrap failure prevents the corresponding control; it does not produce an old accepted scalar.

The host may encode envelope bytes from frozen source outputs and check structural equality before adoption. It never adjusts prices, corrects tree edges, clamps a result, edits image/cursors, retags a historical receipt or decides max(old,new). Exact source plans failing host shape/custody validation cause P5 after entered execution, with no output publication.

## H1-NL1-RUNTIME

The private H1 successor runtime identity extends the **actual accepted private S1/S2 runtime**, not a layout fingerprint or the ordinary baseline. It covers frame/view/plan type schemas, canonical grammar/hash, all operation signatures/modes, status/disposition conventions, atomic publication, issuer/guard/slot states, thread-confined non-reentrancy, retain/release/drop code and cleanup. Ordinary artifacts keep their old canonical runtime/target identity. H1 on an incompatible artifact refuses before unsafe native entry.

Each admitted descriptor is an opaque typed capability. Actual representation sizes, alignment, RC/control-block layout, ABI flattening and event wrappers require the target-bound implementation layout probe and full account; this paper does not invent Rust struct sizes. Fixed ledger length2 is an element-count design choice, not a two-byte claim.

The bridge preallocates input/output/staging areas and reserves the full source/publication/terminal suffix. P2 is the only consume/transfer commit. On nonzero native status, caller output remains untouched and one complete failure edge cleanup executes. Normal source rejection/inconclusive returns use an ordinary typed result inside a successful runtime status; they can stage a fresh unchanged-fact I1/T1. P4 publishes the complete bundle in one no-fail-after-swap step. The bridge's adoption failure guard owns unpublished plan/descriptor/image and releases them exactly once.

Ticket issue ordinal0/1 and fixed slot state are checked through a still-owned issuer guard **before data-root access**. Consumed/abandoned slot locators are cleared; retained descriptors keep only the bounded guard alive. Physical reclamation/reuse is tested before stale replay. Run close sets CLOSED, invalidates active authority, then drains admitted pins/backings/descriptors; no global tombstone leak.

No counter reset at source entry, source return, rejected reply, max unchanged, ticket renewal or physical free. Reserved-to-live conversions count one physical allocation, never two. Cumulative actual work remains spent. Terminal disposal has prepaid capacity independent of exhausted normal entry/publication allowance.

Published fact authority additionally has exact own-run publication leases and a fixed prepaid validity-withdrawal record. Source H1WithdrawPublication revokes implicated leases before further reliance on a proved accepted-state contradiction. The revocation survives P5 and does not patch immutable image/proof bytes or publish a new mathematical fact. The actual finite lease/record population, pin fields and live overlap are separate nonzero operands, not hidden in the two replay slots. If a runtime cannot retain/revoke them through failed P4, NL13 entry is blocked. Lease association checks and withdrawal ordering require owning negative/status controls.

## H1-NL1-PAIRED-AGREEMENT

The following is **proposed exact agreement text**, to be bound by the CW3/CW4A/CW4B authors and independent reviewers. Original sealed contract bytes remain unchanged. Their general-N, inequality, prefix/coverage, discovery and reference-only holds remain intact.

| Existing difference / hold | H1-NL1-V1 agreement |
| --- | --- |
| CW3 X1, CW4A A03, CW4B tags | Use exactly VERIFIED/REJECTED/INCONCLUSIVE. Operational/Interrupted are reasons within INCONCLUSIVE, not extra tags. A local absence record is not a checker response. |
| CW3 X2/Q02 scope/origin | Pending exchange origin is LOOM_PENDING and scope GLOBAL_ORIGINAL. GLOBAL_TSP is documentary alias only. The newly proposed PREPARED_ORIGINAL_FACT origin is allowed solely for independent initialization facts through its separate schema; it cannot impersonate pending receipt or create a ticket. No general REFERENCE_CONTROL acceptance is granted. |
| CW3 X3, CW4A P1–P6 | Pre-entry refusal preserves active old bundle; any entered handling consumes T0. Normal no-new-fact handling can publish fresh I1/T1. Entered trap/failed publication supplies none. Numeric evidence retention is not ticket rollback. |
| CW3 X4/Q05, CW4B staged preimages | Agree H1-CANON-1 field catalog, complete C→I0→E0 preimages and source-owned binding. All three derived advertisements are excluded from C; image contains dC but no dI/dE. Full unchanged objects and echoes checked. |
| CW3 X5/A11 | This slice only publishes max of same-original global lower, retains checked U and handles contradictions. It supplies no optimum/completion/cutoff/exclusion decision, even if L=U. No unsupported request kind is smuggled into ROOT. |
| CW3 X6/Q24 | SUPPLIED_CALIBRATION ledger; discovery link/check explicitly ABSENT. Numerical recipe, historical prices and expected operands are supplied. D3 remains separate and unfinished. |
| Q07–Q22/checker §5 | Same complete four-city original, integer units, root0/scale1, no inequalities; full tree/root-pair minimum independently checked; source recomputes exact corrected relation and max. Historical old5 remains labelled by old proof. |
| Q23/receiving operation | SAME_ORIGINAL_LOWER_MAX source operation: full association, permitted consequence, authentic lineage, checked conversion/arithmetic and successful publication. No host accept/update substitute. |
| Q25/channel | Registered independent artifact/config/runtime/profile; immutable original/proofs/reply beyond admitted JIT writes; source and checker verify actual bindings. Equal self-advertised fields grant no credential. |
| Q26/Q27/cumulative account | Exact independent account and frozen finite profile before entry. No interpreter-step conversion into native/checker/compiler credit, no reset/refund of actual work and no unpriced cleanup. |
| New result/image relationship | K1 is source-owned completed-result core, I1 binds K1, result envelope binds K1/I1. Incoming R remains bound to C/I0/E0; fresh I1/T1 is not a second pending request or retagged receipt. |

Paper selection of these candidate agreements is not joint acceptance. Missing actual checker preparation-origin support, source catalog or runtime/profile consumption blocks the relevant implementation control. The existing fixed tags and proof-kind semantics are preserved, but their new binary mapping, preparation origin and source/host/interface schema are versioned proposals that the owner must adopt.

## H1-NL1-ENTRY

Writer entry is a separate explicit card after contract/source/account review and owner adoption. It names exact paths/functions/preimages and preservation; actual operations, source/checker artifacts/config/fixtures; scope census; complete debit constants and horizons; independent expected values and mutation seams; exact nonzero commands; ordinary/private identity controls and fresh store context/profile receipt.

Only candidate implementation areas are inherited source carrier/primitive/Signature/CM/EA/UL/representation/SSA/LIR/BackendLegal/native artifact/runtime/declaration/cleanup consumers and a private H1 runtime module plus research fixture/harness. No wildcard permission is issued. Current ordinary UsageLinearityAuditUnavailable remains and the private experimental bypass is disclosed afresh.

Review order: independent source/custody/paired math and account review of this design; owner exact approval of documents/routes; accepted native S1/S2 and no-loop inputs; actual source-admission/census plus full implementation account; outside patch peer review; sole writer application/two targeted Loom build batches; independent evidence/replay/custody/account disposition. A separate checker rebuild/qualification may also be necessary and is not hidden in the two Loom builds.

No inherited paper or historical pass grants the next step. All controls and complete fit remain NOT RUN/OPEN. Stop on unsupported capture/schema/ABI, unpriced suffix, wrong identity, observer gap or any first refusal; keep its actual disposition.
