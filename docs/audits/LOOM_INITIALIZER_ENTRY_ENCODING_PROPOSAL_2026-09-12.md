# Initializer code-entry successor: bounded documentary proposal

The supplied EI34 reviews select the coupled private EntryV1 successor. [EI35](LOOM_EI35_INITIALIZER_ENTRY_SUCCESSOR.md) implements that scope for source-bound review, with three prepared source cases and two distinct ordinary-origin blockers. Selection and implementation are not acceptance of the patch, bounds, completed capacity or public V5/UL cutover. Original CM, R1-CLOSE, accepted Closure repair, EI33 baseline and V4-bound EA decisions remain separate. The [early sealed projection](LOOM_EARLY_INITIALIZER_ENTRY_2026-09-12.md) remains its separately tested precursor. Proposal-era line references and hashes below identify their stated snapshots, not the changed EI35 source.

## 1. Existing behavior and authority allocation

Source references use the immutable snapshot and aliases in §7. CM:593–603 sends a static callable-value reference through `static_callable_target` (3560–3579), resolving an initializer's Curry/Fix root to its helper. In contrast, CM:648–663 retains the explicit `CatApplyStatic.callee` or `CatTailRec.func`. D:`direct_kind_and_target_observed` (6235–6288) retains these exact targets, rejects the existing invalid direct Closure cases, and distinguishes self-tail. It does not redirect a direct initializer application to its produced callable/helper.

D:`structural_occurrences_observed` (2966–3012) enumerates owner-relative paths; `assemble_behavior_observed` (6544–6615) classifies each call-bearing occurrence and derives its occurrence, edge, bundle and cross-relation. V4 comparison independently checks the direct target and expands the existing structural paths (10335–10417). Preserve those paths and admission checks, not an inferred schedule. Two independently established call-bearing structural occurrences targeting one initializer require one owner entry and two occurrence-bound records. Two references alone do not imply two calls, and two static records do not imply two executions on every run. Branching, failure, recurrence, initialization timing/frequency/caching and acquisition effects are unchanged.

Retain the implemented private borrowed `ValidatedInitializerEntry` from sealed semantic authority: exact definition/root, Unit input, structurally exact whole output and unchanged source arity. No extra arena/map, callable-entry ID or backward stable-identity dependency. The projection validates against sealed facts, including mandatory result-map presence. EI35 implements the later private owner binding and role-dispatched consumers using the same observed local check on the exact opened module; see its separate source-bound implementation account.

Inside I1, establish the checked local facts and stable owner, then early E/L.
Run the single existing convention/PP/RM and usage population with role dispatch;
only afterward complete the flat owner entry and B H. No placeholder profile or
duplicate permission-bearing usage is introduced. P opens the sealed source
before I1: the observed checker borrows that exact immutable module, with no
clone or certificate republishing. Invalid authority (`Ok(None)`) remains distinct
from observation failure (`Err`). Each GlobalInitializer has one owner entry and
H, including uncalled owners; Function/Closure retains invocation authority.
Dispatch both I1 definition-protocol and definition-usage loops and B's definition
loop. Preserve all legitimate construction loops, including those enclosed by an
initializer; their usage comes from the produced helper, not the enclosing owner.
No wildcard callable fallback or initializer `by_definition` insertion.

The exact owner-entry reference is a typed relationship W/L/E/convention/PP/RM plus local provenance coordinates, not another canonical identity. E alone is extensional input/output content. Preserve the existing context-bound convention: GlobalInitializer kind, u16 source arity, W, Unit, zero logical slots. PP is not a globally interned empty permission. Preserve generated whole-result Trivial/Produced and RM; introduce neither BorrowedFrom nor callable invocation/multiplicity/discard/escape permissions. Absence of those permissions here does not prohibit separately authorized uses of the produced callable.

## 2. New canonical records and independent roles

`F(x)=u64LE(length)||complete canonical bytes`; `S(xs)=u64LE(count)||F(x)...`, sorted by complete identity and duplicate-rejected. Ordered vectors retain semantic order. Integers have the shown widths; tags are u8. I1 stores domain||payload and digests under its existing convention (I1:454); frame each complete child once, without prepending its domain again.

New domain `I(NAME)=b"LOOM\0INITIALIZER_"||ASCII(NAME)||b"\0V1"`. W/O are existing owner/occurrence V5; U/R semantic-object V1; PP/RM existing profile/result V1. Π denotes the successor derivation profile; B0 its exact existing base, not B subject authority.

| Record / domain suffix | Payload order |
|---|---|
| E / CODE_ENTRY | F(U), F(R); U is Unit |
| G / ENTRY_DERIVATION | u32LE(1), fixed sealed-entry derivation rule |
| L / ENTRY_DECLARATION | F(W), F(E), u16LE(source_arity), F(G) |
| H / ENTRY_REQUIREMENT | **F(L), F(PP), F(RM)** |
| J / DECLARATION_BRIDGE | **F(L)** |
| T / CODE_TARGET | **F(J)** |
| X / EXECUTION_PREMISE | static1:F(T); tail2:F(caller_input_V1); self3:F(caller_input_V1),F(recurrence_V1) |
| A / APPLICATION | F(O), call_kind_tag, F(T), F(X), F(H), F(PP), F(RM), F(arguments_V1), match |
| Z / RULE_PRODUCER | class_tag, u64LE(stable_seed), u32LE(1) |
| K / RULE_REGISTRY | u32LE(1), matching_tag1, S(Z) |
| Q / RULE_REQUEST | class_tag, F(A) |
| N / PRODUCER_CENSUS | F(Π), registry_tag,F(registry), request_tag,F(request), S(matching producer identities) |
| Y / OUTCOME | checked1:F(A),F(Π),F(Q),F(Z),F(N),F(H),F(RM); unavailable2:stage_tag,F(A),F(Π),F(N) |
| V / SUCCESS_RELATION | F(O),F(A),F(Y),F(Z),F(H),F(RM) |
| Cx / BEHAVIOR_CROSS_RELATION | F(existing direct edge V5),F(A),F(Y),optional_success |
| Blocker / TOPOLOGY_BLOCKER | stage_tag,F(Y); unavailable only |

`match` retains exact1 or adapter-required2+F(adapter_request_V1); optional-success is 0 or 1+F(V). H/J/T remove repeated transitive W/E/G/L fields, not authority obligations. H saves `(8+|W|)+(8+|E|)+(8+|G|)` payload bytes versus the prior proposal; J/T have the corresponding omitted framed-field savings. This is encoding arithmetic, not measured capacity. Other new records retain their explicit joins; no globally minimal encoding claim or frozen-leaf rewrite is made.

J remains a declaration-to-D authority bridge, and T remains the independently consumed code-target role: predecessor D:999–1005 retains both; the premise and application consume target identity (4293–4309, 1122–1131). Domain-separated wrappers preserve those distinctions without copying every ancestor into their payloads. Typed redundant fields are validated against the committed child, never unchecked metadata.

G forms entries; Z/K/Q/N justify registry-relative occurrence applications. Retain the bounded private registry, default seed1 producer for each existing class 1=static, 2=tail-definition, 3=self-tail. Class4=current-closure is not initializer authority. This preserves classification, not admission of malformed fixtures. Removing K in favor of a fixed application rule would change availability policy, not merely simplify G.

Exact-class matching is complete and sorted: zero matches yields stage1 unavailable; one yields checked; multiple matches yield construction Error `AmbiguousProducerMatch`, not a blocker or success (D:5621–5672). Duplicate identities/entries are construction errors (3693–3699; frozen D contract:542–548). Adapter stage2 uses the existing request: empty census is unavailable; a matching adapter is `InvalidAdapterExecutionAuthority` (5842), not executable authority. Preserve semantic argument correspondence and Unit-elision checks. No extra unavailable/error variants are invented.

## 3. Role-selected profiles and complete consistency

`Π = F(B0),F(K)`. B0 retains the exact existing direct/adapter profile and its old meaning; it is not retroactively renamed invocation-only. The successor expressly replaces the single-core-profile rule in the frozen D contract:550–553 and D:11044/11048,11116/11118,11182/11184:

| Bundle role | Required exact profile relationships |
|---|---|
| Invocation | outcome.profile = census.profile = Π.base = B0; direct/adapter registry selected from that exact B0 |
| Initializer, exact | outcome.profile = census.profile = Π; N tags1/1 select Π.initializer K and Q; Q.application=A |
| Initializer, adapter | outcome.profile = census.profile = Π; N tags2/2 select **Π.base.adapters** and the exact A adapter request |

Reject mixed tags, equal-looking foreign profiles, wrong components, stale bases and unknown combinations. A valid child alone does not establish this relationship. Changing only K preserves unaffected invocation leaves but changes Π/core and initializer evidence; changing B0 invalidates old-base invocation outcomes even if classes/counts match. Apply the replacement in authoritative dispatch, final core checks and independent reconstruction—not just aggregate retagging.

Reconstruct the following closed mapping from the actual source occurrence:

| Kind/class | Exact premise and argument relationship |
|---|---|
| ApplyStatic / 1 | X::static targets A.T; explicit arguments belong to O and its actual argument expression |
| TailCallToDefinition / 2 | X::tail and current-input arguments share caller-input(Wsource, PPsource); target requirement belongs to the distinct callee |
| TailSelfRecurrence / 3 | Wsource=Wtarget; recurrence binds Wsource, this O and the same caller-input used by X/arguments |

Caller input already binds W+PP (D:4226–4255); recurrence binds owner+O+input (4344–4386). Reuse these leaf grammars, including initializer→Function/Closure caller-input lookup. Reject wrong kind/premise/class, foreign valid occurrence, wrong caller input, target, argument relation, H or RM. Require T→J→L→W/E/G, H→that L/PP/RM, PP's exact convention and RM's whole R to agree. Numeric local coordinates never select canonical authority by themselves.

Independent reconstruction must enumerate source call-bearing paths and compare complete sets, not merely iterate supplied bundles: every initializer-targeting direct occurrence has exactly one A/Y bundle, its exact edge and Cx; every supplied initializer bundle has that source occurrence. Use `Invocation(existing_bundle)|Initializer(new_bundle)` and reject duplicates, omissions, extras and role substitutions. Checked iff exactly its matching V exists; unavailable has no V and retains O/edge/Cx. Cx must join the same occurrence, target, A, Y, H, RM and role-selected profile. No edge/bundle is synthesized from owner completeness alone.

## 4. Minimal affected envelopes

`R(X)=existing domain X||b"\0ENTRY_V1"`; only listed envelopes change. Predecessor constructors reject successors; successor constructors accept only prescribed children. These are proposed contract successors, not compliance with P's existing frozen §4.

| Envelope | Proposed encoding/children |
|---|---|
| I1 R(StableShadowAuthorityIdentityV1) | Sections0–7 retain grammars, populated by role-aware derivation without a fabricated initializer callable-protocol reference; initializer usage joins the existing usage collection. Section8 = F(G),S(L); count9. Each L transitively binds E; typed owner entries retain provenance. |
| B R(StablePrivateSubjectRequirementDerivationIdentityV1) | Existing traversal/ordinary roots and invocation-role callable sequences; append S(H). H replaces the inappropriate initializer callable requirement, not an extra callable variant. |
| C R(StablePrivateCandidateProtocolMeetIdentityV1) | B successor plus unchanged ordinary/traversal use sequences; no initializer candidate meet. |
| D R(StableCallableTopologyDerivationProfileIdentityV1) | F(B0),F(K) under §3 equations |
| D R(StablePrivateCallableTopologyV5PredecessorBundleIdentityV1) | Fixed slots1–5: I1 successor, traversal V1, ordinary V1, B successor, C successor |
| D R(StablePrivateCallableTopologyV5AssemblyCoreIdentityV1) | Same19 families/framing. Family3 adds tag5:F(L); 4 adds tag11:F(G); 7 binds Π; 8 adds tag2:F(A),F(Y),optional-success; 12 adds tag9:F(H); 19 adds tag4:F(Cx). Other tags unchanged. |
| D R(StablePrivateCallableTopologyV5DerivedIndexesIdentityV1) | u8 header2; kinds1–11 unchanged except kind7 admits Cx. Add12 W→F(H) (transitively L/E/PP/RM),13 class→Z identities,14 O→F(A),F(Y),optional-success. Unique mappings; sorted values. |
| StableCallableTopologyEligibilityProfileIdentityV1, existing domain/layout | u32 policy1,u32 blocker-profile2,four u8 true booleans. Six old blocker forms plus initializer unavailable stages1/2. Strict predecessor1/successor2; unknown/mixed profiles reject. |
| R(StableProspectiveCallableTopologyIdentityV5) / R(StableBlockedAssemblyIdentityV5) | Exact eligibility profile2 + core successor; blocked retains old field order and exact extended blocker set |
| D R(StableCallableTopologyReconstructionWitnessIdentityV1) | u8 header2; predecessor/core/index successors, graph/SCC V5, revised19 families, exact blockers,u64 work |
| R(StableV4CorrespondenceIdentityV1) | Existing eligible/blocked tag and corresponding successor; unchanged comparison projection and original V4 bytes |
| P R(StableExactCallableTopologyV5SourceWitnessIdentityV1) | u32 schema2,u32 topology5,marker1,eligible successor; independently recompose exact profile2+core successor |
| P R(StableCallableSourceBehaviorBindingIdentityV1) | u32 schema2,exact successor,behavior V1 |
| P R(StablePrivateI2paReconstructionWitnessIdentityV1) | u32 schema2,source/exact/binding successors,behavior/P-index V1,D reconstruction/V4-comparison successors |

Eligibility's version field already enters canonical bytes; this is explicit compatibility under a new contract, not a claim that old validators permit2 (D:3649,3893–3902,10917,11583). P behavior/nine-section indexes and owner/O/edge/iteration/graph/SCC leaf grammars remain unchanged; their actual values follow source behavior. D/P readiness contain counters, not these children (D:12662; P:3578), so retain grammar while updating censuses/precharges. All successor aggregates and K/G are unconditional, even without initializers. No module-dependent fallback or automatic topology-schema6.

## 5. Retained representation and EI33 component-resource rebase

This section supersedes the older global three-generation expression. The
[historical preconstruction account](LOOM_INITIALIZER_PRECONSTRUCTION_BOUND_2026-09-12.md)
retains its original evidence; it is not the current baseline work order. EI33
installed the checked source-dimensional composition. Do not reopen unchanged
baseline terms or restore the removed reverse whole-wrapper cycle.

### 5.1 Ownership and replacement policy

Keep flat new records: one I1 owner entry owns identity fields/provenance; the
existing definition-usage record owns PP. One B H owns L/PP/RM identities, not
duplicate full entry/profile records. For initializer owners H **replaces** the
inapplicable ordinary callable requirement; it is not an extra permission-bearing
requirement. Function/Closure requirements and candidate semantics remain unchanged.
I1 role-dispatch replaces the callable lookup for initializer usage; it does not
add a second usage/PP population. Thus the former `4I` is not an established
incremental count. Existing all-owner baseline allowances may remain as explicit
unused slack; they do not imply a second semantic record or callable-map entry.

D's initializer bundle owns application, flat target, premise, expected PP,
arguments, outcome/census/request and optional success. J/G/L/H identities inside
it are fields, not nested full authority records. No full registry/profile is
cloned into an outcome; copied canonical bytes still incur their own charges.
The role variant replaces an invocation bundle at that occurrence, never adds a
second edge. Conservative baseline bundle allowances may remain without
subtraction; every extra actual owner still needs a bound at its live stage.

Let I count initializer owners and M count initializer-targeting direct
**structural occurrences**. Neither arity zero nor the number of source nodes
determines these counts. For each occurrence, v counts argument-value records,
a marks adapter-required, s/t count adapter source/target values, h marks checked
and u marks unavailable. A completed bundle has h+u=1; rejecting prefixes still
need peak coverage. Under the proposed flat representation its owning population
includes nine bundle/application/target/premise/PP/arguments/outcome/census/request
records, v values, `a(1+s+t)` application-request records/values,
**`a(s+t)` separately owned census-request values**, a separate Q and V when
checked, and one Cx. The census-request aggregate is already among the nine;
counting equal values in two owning arrays is not double-counting one owner.
Unavailable blockers belong to the separate blocker stage. These are population
descriptions, not a closed whole-interval formula or a proof of prefix peaks.

### 5.2 Current composition and the changed leaves

The current evaluator uses `Stage { returned, peak }`: peak includes that
operation's returned objects and local temporaries, while parents add other
simultaneously retained owners. Let f/U_F be frozen-source return/peak, U_Fv its
validator peak, r_W/U_W wrapper return/peak and U_I independent-reconstruction
peak. The installed outer composition is:

```text
resident = source_records + original_V4_resident + fresh_V4_resident + 16 + fixture_ordinals
reservation = resident + max(U_F, f + U_Fv, f + s_spec + U_W,
                             f + r_W, r_W + U_I, r_W)
```

EI33 has s_spec=6. U_I retains the conservative expression:
`max(U_Dv, r_Dv + U_terminal, r_Dv + r_terminal + s_spec + U_W)`.
Its third term is retained slack for the outer wrapper replay removed by EI31,
not actual coexistence or work. Preserve that distinction and do not recreate
or charge the removed replay. Rederive the real initial spec overlap and the
native validator's retained assembly/specification/session residue against the
selected implementation; neither 6 nor a global initializer delta is automatically
valid. Original/fresh V4 owners stay independently counted.

| Proposed owning population | Current component(s) to extend and propagate |
|---|---|
| Fixed G, I1 owner entries and changed role-dispatched usage | `shadow.returned`, `shadow.workspace`, `shadow.peak`, `shadow.validator`; then frozen-source and D predecessor stages |
| B H replacing initializer callable requirements | `b.returned`, `b.peak`, `b.validator`; then frozen/predecessor stages. No H contribution to ordinary candidate meets |
| Unconditional Π/K and p=3 producers | `d.profile`, profile/spec residues in native/pre-validator peaks and both s_spec overlaps; class-index keys c=3 even when I=M=0 |
| Initializer bundle owners and each adapter-value copy | Per-direct bundle/prefix/copy/local bounds, `d.assembly`, `d.c_copy`, `d.v_pre`; then native/validator/wrapper/independent stages |
| Unavailable outcome blockers | `d.blocker` return/peak and its retained/reconstructed copies |
| Two typed owner→entry/H maps | Lookup/copy workspace (`d.L` and dependent peaks), not retained-index return |
| Retained index kinds12/13/14 | `d.J`/`d.index` return/peak; I+c+M new key entries under the proposed representation |
| Independent reconstructions and collision/rejection workspace | Exact validator/wrapper/independent overlaps, not a uniform multiplier |

Do not silently change source/graph/SCC leaf semantics or tighten unaffected
conservative terms. Replacing a record changes its canonical bytes/work even when
its logical-record allowance is already covered. A borrowed semantic view avoids
a persistent owner, not necessarily scratch allocation or validation work:
`validated_initializer_entry` currently traverses semantic objects. Its successor
consumer must cover that work before effects through the applicable observer.

### 5.3 Acquisition, profile binding and remaining implementation obligations

EI34 proposes exact scalar role discriminators in the **existing keyed scans**:
definition kind distinguishes I; each path-expanded direct key's actual target
kind distinguishes M. Extend reverse requery/equality and requested-payload
accounting together. Keep source-declaration arity distinct from zero-logical-
argument initializer execution. No extra owning identity catalogue or semantic
analyzer is required. An explicitly justified all-owner/all-direct conservative
substitution remains an alternative for a resource term, not semantic authority.

The exact descriptor and component scope are selected as specified in
[EI34](LOOM_EI34_INITIALIZER_PROFILE_RESOURCE_REBASE.md). EI35 uses the permitted
all-owner/all-direct upper allowances, without changing catalogue row storage;
these scalars do not replace exact semantic role checks. Utility still requires
actual corpus outcomes, not merely a conservative formula.
Preserve Baseline and its accepted resource applicability; do not widen its
default/checker and inherit acceptance by structural resemblance. Acquisition
must completely validate the selected profile and catalogue before authorization;
the same checked object must feed D and the post-D census.

Before the implementation's resource-sensitive constructors run, derive checked
returned/peak bounds for the chosen owning representation, including all failed
prefixes, then evaluate the existing composition with those successor leaves.
This document maps the obligations; it does **not** supply executed successor
coefficients or establish admission. Independently enumerate actual owners and
both adapter copies without reading stored counters or reusing the bound formula.
Update the later eleven-boundary P census/readiness/witness account separately:
the accepted interval ends before witness construction. The 8 MiB acquisition
policy, all sixteen P limits and D/I1/B limits remain unchanged.

## 6. Combined budgets and discriminating checks

I1 shares declaration/reference limits 1,048,576 each; B shares requirement limit 1,048,576. New identities use canonical-byte/work/aggregate accounting; Unit PP creates zero parameter entries, not zero work. D keeps 4,194,304 records/peak, 134,217,728 bytes, 67,108,864 aggregate/reconstruction/comparison/per-family work. Its 24 resource families are not 19 sections. P keeps 536,870,912 aggregate and separate 12,582,912 peak/admission ceilings.

| Actual new D work | Explicit resource dispatch |
|---|---|
| J; retained I1 E/L/G/owner membership | DefinitionProtocolDeclarationRecords; I1 identities are not fictitiously reminted by D |
| T; X/caller input; A/Q; N | DirectTargets; InvocationSubjects; Applications; MatchingCensusWork |
| Z/K/Π; producer membership | ProducerRegistryRecords; ProducerMemberships |
| Y/V; H retention; Cx; blocker; indexes | OutcomesAndSuccessRelations; CandidateOriginRequirementMemberships; CrossRelations; BlockersAndMemberships; DerivedIndexes |
| Successor predecessor/core/eligible/blocked/reconstruction/V4-comparison; eligibility | Explicit DerivedIndexes entries, preserving corresponding old root categories, not accidental fallback |

Existing argument/logical-value/adapter families remain. Update both P predecessor censuses, D profile/clone/equality bounds, temporary/collision retention, the current compositional validation/replay, indexes, predecessor reservations and terminal readiness arithmetic. Do not restore the removed reverse whole-wrapper cycle. Charge source reads, retained copies, fresh domain/framing/payload writes and digest/collision reads before their respective effects. P mapping remains RecordVisit/Reservation→SourceRecords, ByteRead→SourceCanonicalBytes, ByteWrite→CanonicalOutputBytes, Ordering→CanonicalOrderingWork, Operation/PathMember→ReconstructionWork, plus aggregate. Record savings and byte savings are distinct.

Required future controls, not executed evidence:

- Retain the eight-source corpus. Start with `compose_order` (entry completeness, no call rows), then `forward_call` (one closed ordinary use, no direct rows), then `make_adder` (two closed and one Open ordinary uses, no direct rows). Keep `compose_reversed` and the distinct identity/root/parsing failures. New authority may expose a genuine later blocker; do not label that completed admission or invent an edge to obtain coverage. EI33's reservations 431/1241/3401 stopped before F/D completion and are not successor capacity claims or required unchanged counters.
- Real semantic producer: exact Unit entry and structured/callable whole result; unchanged source arity; missing/foreign/duplicate owner/root/result rejection. Uncalled owner has H but no synthetic edge.
- Two independently established call-bearing paths: one L/H owner pair, two exact bundles/edges; preserve static-reference helper resolution separately. Classification fixtures do not establish production admission.
- Freshly remint valid cross-owner H, valid-but-wrong-occurrence recurrence/arguments/V/Cx; omit a bundle while retaining its edge. Independent source reconstruction rejects each.
- Change only K, then B0; check §3 locality and stale-base rejection. Zero/one/multiple matches, duplicates and adapters retain specified error/outcome distinctions.
- Reject every wrong child-version/profile combination. Invocation-only/empty-initializer subjects still construct unconditional Π/K/G and successor aggregates; test changed charges under shared ceilings.
- Preserve historical D:`global_initializer_direct_fixture` (14578): it manually assigns Unit→Unit callable entries to both initializer and Function caller. It is not a producer oracle. New fixture uses `build_callable_signatures` (semantic:1544), keeps initializer out of `by_definition`, and derives the caller's real complete result rather than copying the old Unit signature. Keep the old initializer substitution as negative evidence.
- Prepared/Rejected restoration preserves the same validated relationship; same-size result/owner-association mutations and map presence/fallback distinctions fail exhaustive source comparison (P:5752). Exact/one-short pre-effect denials cover new allocations, comparisons, clones and terminal reservation; independent readiness and byte-bound checks remain required.

## 7. Exact evidence and scope

The line-numbered semantic/canonical references below remain attached to EI13,
not the later resource implementation. For §5's current source, use EI33 final
inventory `01713d7673d475fad855c8ae6866001135e2d4f0fb70088aea39bf8d9e65bea6`:
in D's same-stem directory, `i2p_reservation_interval.rs` (`evaluate`, `Stage`),
`i2p_reservation_catalogue.rs` (`scan`, `scan_calls`, `definition_arity`),
`i2p_complete_reservation.rs` (`Baseline::check`, `acquire_checked`,
`CheckedReservation::derive`) and P's two predecessor censuses. EI34 verifies
unchanged compiler bytes and pins the reviewed resource inputs separately; it
does not move EI13 semantic inspection or EI33 test execution onto a new patch.

Snapshot root: `C:/Users/gregg/.codex/visualizations/2026/09/09/01a08789-1ad8-7a33-bd8d-b930ac441eb7/ei13/source`. All 744 files verified against source.json SHA256 `5c584b4c94ae128a40ba6fe83b3e557f6ed4101dd3faad5ef7e631124a3adb12`; inputs.json `c3dce63abecb21f22124f6fd085fc7294412d25213bd6711a92151d0b39bc1ff`. Review1 `5e73288301ed991e38ab4483ce590aeef51d8c88d5f9bde3cb33c91e05ea98c6`; review3 `05fdf2f0de21df7d97156ce939f3b300ca1f915a4be62efd9716321c3bc7d33f`. Prior proposal `a0b4226f38eebcc3aaf11875ab95328a151ddb2f0ded56a0bd7a012ab204501b`.

Aliases: CM=`src/compiler/callable_materialization.rs`; I1=`src/compiler/callable_materialization/usage_linearity_handoff_v5.rs`; D=I1's sibling directory `usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs`; P=D's same-stem directory `i2p_private_candidate.rs`; semantic=`src/compiler/semantic_signature.rs`. Frozen D contract=`docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md`; frozen P contract=`docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md`.

Source hashes: CM `e1c9f6b448bb48711989066696e15a790e6ae575a21f75a7db4a7d631de96dfd`; I1 `65bbbb8a17acf340238ee2af9071057c6cc95432f4a4837356d3c75ca6696e34`; D `0313d608728283e26705943d490b8a756bc6f529a1472096781c8cdf65e698b0`; P `2161bb99324f8b80c6bb86d41058297153a2cb8f7c90932d02bf53f84e641f4e`. This bounded source inspection supports the stated distinctions; it is not executable successor validation or independent acceptance.
