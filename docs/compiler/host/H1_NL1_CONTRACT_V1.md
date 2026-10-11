# H1-NL1-V1 — straight-line receiving contract and entry design

## H1-NL1-CONTRACT

**PROPOSED, paper only, A0195. Independent contract/math/source/account review pending. Every admission, checker, interpreter, native, replay and resource control is NOT RUN. No implementation entry or complete-fit clearance.**

This specifies one initial Loom invocation and at most one entered receiving invocation in one thread-confined, trusted-custodian run. Both enter exact declarations from one previously frozen textual module and artifact. Loom proposes a root-one-tree certificate, returns its complete pending image, receives a separately protected checker reply, checks associations and computes a same-original lower maximum. The host transports, accounts, pins, publishes and disposes; it does not choose the bound or write an acceptance bit.

The owner condition and B0162/C0200 clear the paper step only. The H1 addendum, paired agreement and amended pinned brief remain proposed owner-approval objects. The inherited 8–12-hour estimate is a planning allowance, not work already measured or a requirement to keep running after seal. Stop after this package.

### 1. Bounded subject and responsibility

The calibration admits exactly four labelled cities in order 0,1,2,3, every unordered edge once in order 01,02,03,12,13,23, symmetric nonnegative original I64 costs and explicit integer-cost units. Original metric/triangle inequality is not assumed. Bound root is 0 and scale is 1. Current proposal prices are four zeros; the historical stronger-old control uses 0,1,-1,0. Other cardinalities, root/scale interpretations, inequality contributors, auxiliary proofs and conditional consequences are unsupported in this profile, rather than silently defaulted.

Mathematics and field recipes reside in the Loom fixture/metaprogram and external checker. Compiler/runtime additions carry typed records, views, canonical bindings and affine publication plans. They contain no TSP minimum rule, accepted-bound update, LoomLab controller, required SRE objective, branch cutoff or discovery rule. Optional compilation profiles remain optional.

Required implementation dependencies are accepted actual S1 **including its selected native/runtime realization**, accepted S2 READ/WRITE/immutable import, the separately checked no-loop store control and fresh exact interface/account/profile reviews. Interpreter-only S1, a reported test count, old paper pins or a hand-built LIR program cannot satisfy these dependencies. Contract work may proceed alongside S2.

No L1 full loop exit, C1 generic capture, L2 backedge, A05 general FREEZE, pilot comparison, asynchronous callback, public source feature, production cutover, cross-process state, file save, recovery, pruning or complete search is selected.

### 2. Runtime object graph

All names here designate **new proposed types**, not fields that exist in current NativeArgument.

| Object | Exact contents and authority | Custody |
| --- | --- | --- |
| Original | Complete labelled original, decoder/units/model identity and immutable canonical bytes | Run-owned backing outside JIT write access; checker and source get scoped read views |
| Program registration | Exact source/declaration/occurrence, Signature/CM/profile, target, private family, runtime canonical identity, artifact and drop-code relationship; initial and receiving entries separately identified | Frozen before entry and core emission; no target recovery by display name |
| Checker registration | Actual independent executable/code, configuration, runtime and numerical/resource profile; allowed request/preparation origins and result kinds | Custodian-issued registration; JIT cannot issue, edit or advertise itself into it |
| Prepared facts | Genuine original-tour U receipt; either a checked nonnegative-original zero justification or genuine historical root-one-tree L receipt, proof and price label | Separate immutable preparation objects and registered lineage; not a seed integer |
| Initial frame | Owning initialized 16-cell arena plus scoped views of original, prepared facts, immutable source/receiver/registry/resource descriptors | Callee owns arena after initial commit; view backings are pinned and unwriteable |
| Pending core C | Every applicable request group, source-generated certificate and pre-existing child bindings; excludes all advertisements of dC/dI/dE | Constructed by source through a typed builder, frozen by source operation |
| Pending image I0 | Every arena cell, interpretation/phase/cursor metadata, complete mathematical fact references, source/task/receiver association and C/dC relationship | Immutable materialized backing; no dI or dE field, raw native pointer or saved closure |
| Envelope E0 | Exact C, dC, dI, image version and immutable delivery association | Deterministic packaging from source-frozen C/I0; no semantic patching |
| Protected reply R | Complete echoed relation, registered checker output, outcome, permitted evidence/reason and completion/account relationship | Produced outside Loom compilation; immutable separate backing, explicit new receiver input |
| Ticket T0 | Strong issuer guard plus logical issue ordinal; pins/associations are in issuer-owned slot | Runtime-issued after successful initial publication; source cannot mint or copy it |
| Receive frame | Fresh owning initialized arena imported from I0, scoped protected original/C/I0/E0/R/preparation views and expected source/receiver descriptors | Prepared while T0 active; P2 transfers callee ownership and consumes T0 |
| Successor I1/result/T1 | All cells, old/incoming receipt relations, selected maximum label, bounded disposition and fresh complete image/ticket | Prepared by source; usable only after P4 atomic publication |

Backings and descriptors are distinct. Several views may share one backing but each holder/pin counts. Core, certificate, proof and registry data may dwarf 128 arena bytes. No compact hash, handle bit pattern or pointer comparison substitutes for complete canonical identity or protected custody.

The selected trust model excludes malicious host/native memory corruption. It does not claim OS process isolation or a cryptographic capability safe against arbitrary JIT writes. Within the admitted typed program, no raw address, writable protected-view operation, transmute or unregistered callback is available. That admission and runtime enforcement still need independent review.

### 3. Concrete typed interface design

Use two unary entry declarations, **InitialEntry** and **ReceiveEntry**, resolved from exact bound declaration authority and structural occurrence before materialization. Their printed names are documentary labels only. One owning private **H1Frame<Phase,Schema>** is each entry's semantic input. One owning **H1BoundaryPlan<Schema>** is its output. Native lowering may use an opaque descriptor pointer internally, but its semantic carrier, ABI authority, ownership and drop plan are explicit; it is never an I64 address or an omitted scalar/unit signature.

An H1Frame has exactly one arena owner and scoped immutable source views. It is affine, not duplicable or discardable by a new callable guarantee. Its failure/drop paths explicitly dispose the arena and release borrowed-view leases. It is not a generic source product or generic closure-capture permission. Every actual Let/Curry/helper/call site and field path must be censused before source admission. Unsupported aggregate capture or borrowing still refuses at its actual first consumer.

Proposed generic operations:

| Operation identity | Inputs → result | Required effect |
| --- | --- | --- |
| H1BorrowField | Borrow current frame; exact schema-issued field path → scoped read view | Validate schema/root/live lease and complete path; immutable, nonescaping loan |
| H1Presence | Borrow exact field → ABSENT/PRESENT enum | No fabricated default; source checks applicability |
| H1ReadI64 / H1ReadTag | Borrow present, exactly typed field → scalar | Bounded checked access; wrong type/absence is an explicit status |
| H1FitsI64 / H1ConvertI128 | Borrow canonical I128 → Bool / checked I64 | Fits is only a range predicate; conversion rejects outside range and never truncates |
| H1ExactEqual | Borrow two same-schema canonical views → Bool | Length and full byte/interpretation comparison, metered before traversal; no digest-only equality |
| H1CanonicalBind | Consume typed builder → frozen object plus binding view | Complete ordered canonical framing and SHA-256; actual content, not caller-supplied digest |
| H1CheckBinding | Borrow object and advertised binding → Bool | Independently re-encode/recompute/compare actual object; not an acceptance or scope check |
| H1StoreRead / H1StoreWrite | Borrow arena or consume current arena/frame → scalar or fresh successor owner | Accepted S2 indexing/mode/init/root rules; end loans before exclusive update |
| H1PrepareBoundary | Consume frame and source-built result/core → owning boundary plan | Materialize all logical cells/metadata and frozen child associations under funded export; no token issued yet |
| H1WithdrawPublication | Borrow frame's exact own-run publication lease → unit | Irreversibly withdraw implicated published fact authority before further reliance; reserved fixed metadata, no image/proof edit or new fact |
| H1Dispose | Consume unpublished frame/plan → unit | Exact terminal cleanup under prepaid reserve; no new semantic result |

The functions do not take unchecked string paths, producer digests or a verifier-success parameter. Field selectors are schema declarations resolved to stable semantic IDs **before BoundGraph**. Later passes consume those IDs, exact modes and complete paths. Same-spelled user declarations remain user declarations.

Pre-entry bounded decoding constructs an immutable checked access plan for each actual canonical backing: schema/path, presence, scalar/child type, offset/extent, initialization and root lease. The compiler-retained selector joins to this plan by its complete schema/field identity. Every plan allocation/lookup and source access is charged. An unknown/malformed extent refuses safely; a structurally safe field whose value or family-presence is semantically wrong still reaches the source predicate. This plan is a proposed explicit carrier/index, not post-BoundGraph declaration rediscovery or evidence that existing scalar arguments implement it.

Pure generic equality/binding predicates may run in a runtime helper, like integer operations; Loom evaluates each required predicate and owns the enclosing branch, disposition and update. There is deliberately no aggregate h1_accept_reply function or host-returned final L. Issuer/permission authentication is a separate pre-entry duty that Loom cannot manufacture.

These operations need actual semantic signatures, environment schema where applicable, CM source/occurrence association, ordered EA effects, explicit UL obligations, representation/BackendLegal entries and full private runtime/target/artifact consumption. The proposed operation table is not proof of any current implementation.

Static selectors are compile-time schema parameters, not runtime source strings or hidden extra curried arguments. Unary runtime field access takes its admitted borrowed frame/view. H1Presence exposes a Bool present predicate after decoding admits only presence0/1. H1ReadTag exposes an exactly checked U16-enum-to-I64 value for comparison with the registered enum constants; unknown enum codes refuse, rather than becoming arbitrary status integers. These are declared conversions, not a general reinterpretation of LoomStatus or a manufactured frame signature. H1ExactEqual's two-view call and every other actual call still need the full generated caller-owned argument/usage census.

### 4. Canonical grammar and staged bindings

Propose **H1-CANON-1**: a closed binary record grammar, exact LE integers, no float/text-to-number normalization, no implicit values, no duplicates, no ignored trailing bytes. Each object starts with its distinct eight-byte domain marker, U16 schema ordinal, U16 version=1 and U16 schema field count (14 prefix bytes). Each declared field, in ascending schema ordinal, has U16 field ordinal, U8 presence (0 ABSENT, 1 PRESENT), U8 shape and U64 body length; this is 12 header bytes. ABSENT has zero length and no body; PRESENT must have exactly its schema body. Arrays start with U64 count; element encodings follow in exact order. Counts, multiplication, remaining extent and profile bound are checked before allocation/read.

Shape IDs are 1 I64, 2 I128, 3 U64, 4 U16 enum, 5 byte string, 6 fixed-schema record, 7 typed array and 8 canonical object relation. Signed integers use full two's-complement widths; enum values outside their closed registry refuse. A relation includes domain/schema, the complete child's canonical bytes, exact length and derived SHA-256 after the child is frozen. Identity uses actual full objects and interpretation; equal hashes with unequal bytes reject as a collision/ambiguity. Raw descriptors/native addresses are not encoded.

Domain markers are eight ASCII bytes: H1ORIG01, H1CERT01, H1CORE01, H1IMAG01, H1ENV001, H1RPLY01, H1FACT01, H1RSLT01, H1REG001. The schema catalog and complete field ordinals are specified in the addendum. No object contains its own derived digest or an unspecified alias of it.

1. Source derives certificate from runtime original data and freezes child objects.
2. Source constructs C from all common, mathematical, receiver, checker and resource fields, including pending.version. All aliases of dC/dI/dE are absent **from the grammar**, not zero placeholders. Compute dC.
3. Source prepares I0 with complete 16 cells, full interpretation and C/dC association. Materialize every initialized zero too. No dI/dE field. Freeze, then compute dI.
4. Custodian encodes E0 from exact frozen C, dC, dI and image version/delivery association. No dE field. Compute dE and carry it in a separate bounded advertisement descriptor.
5. Checker and source both recompute all three against the actual frozen objects. R echoes them and the complete applicable semantic relationships. Its own digest is likewise external.

The successor is a **completed result**, not a second pending request. Source constructs a fresh result core K1 (H1RSLT01) containing the completed C/I0/E0/R relationship, chosen old/new fact labels and full disposition; compute dK1. I1 binds K1/dK1 with payload-kind RESULT; I0 binds C/dC with payload-kind REQUEST. After I1 freeze compute dI1 and package a result envelope with dK1/dI1. The incoming receipt continues to name original C/I0/E0 and is never retagged as a reply to I1. T1 pins I1 and the fixed receiving entry, with no remaining entered-receiving credit. No new checker request or new mathematical receipt is manufactured.

Host packaging cannot change source fields or attach a binding inside an already frozen image. H1CanonicalBind is an explicit source operation/effect: the source controls when C and I become fixed. Duplicate representations and every encode/hash/read/copy are separately priced. Hash acceleration or deduplicated grammar is a future candidate, not used to infer fit here. This new experimental protocol grammar changes no existing compiler canonical encoding.

### 5. Registered independent preparation

The U7/U13 receipts and NL02-STRONGER-OLD5 old5 receipt need real independent checking **before the single initial invocation**. Supplying numeric values or stamping VERIFIED is invalid.

Propose a separately versioned **PREPARED_ORIGINAL_FACT** preparation origin in the paired addendum. It requests only TOUR_UPPER or ROOT_ONE_TREE_LOWER from the same independently registered checker on an exact immutable original/proof. It has its own genuine preparation request/attempt/output and full original/code/config/profile/scope/price lineage, with no Loom image, receiver or ticket advertised. Absence of live-receiving fields is explicit in its separate grammar. This is not a disguised LOOM_PENDING request, permission to accept all REFERENCE_CONTROL results, or evidence that Loom proposed the historical proof.

The preparation receipt can enter an initial frame only through this newly reviewed allowed origin and complete source-side fact association/numerical checks. It establishes an old original mathematical fact; it grants no resume, discovery, coverage or receiving authority. There is no extra Loom receiving invocation. This is a **proposed paired extension**, not an installed checker capability: without independent agreement and actual registered artifact/profile support the stronger-old and U setup remain BLOCKED.

The zero-old case uses the explicitly checked nonnegative-original premise and the supplied mathematical zero rule, with an original/schema-bound justification record. It does not represent zero as a successful checker receipt. U always has its real TOUR_UPPER receipt. Stronger-old instead reads historical p, selected tree/root pair and checker components, verifies allowed origin/full association, recomputes W−2Σp and compares the actual receipt's value. Any old label remains attached to that historical proof.

### 6. Fixed numerical producer and receiver

All scalar arithmetic is exact checked I64 (the existing CheckedDefaultExplicitIntegerFamiliesV2 identities). Checker results are exact canonical I128; source executes range tests then checked conversion. Denominator must be 1 for this profile; other valid profiles are unsupported, not rounded. An overflow/status inside an entered invocation takes P5 unless the source handles it through a separately admitted ordinary result path; no fabricated mathematical rejection or checkpoint rollback.

The same frozen source processes the two runtime original vectors. It reads all six costs and validates the complete original association. For the three nonroot edges, compare keys (weight, canonical edge ordinal) and select the two least. For three root edges, select the two least distinct neighbors with the same tie rule. This is unrolled finite source code with scalar conditionals, not a host minimum routine. It performs no Iterate, recursion or backedge. Checker minima remain independent.

The receipt consumer reads all four p values and selected edges from actual bound objects, derives each w=c+p_u+p_v, sums four selected edge weights and subtracts twice the sum of p. It compares each advertised W, correction and N/s with that result and exact original costs. It does not copy the returned L. The checker proves complete-domain minimum; the receiver need not duplicate that whole verifier but must validate its protected evidence/association and recompute the registered numerical relation.

Before this arithmetic, source validates all costs as nonnegative and all received I128 values fit I64. Checked operations remain mandatory even if a later frozen numerical envelope proves they cannot overflow; no extra arbitrary cost cap is adopted here. The concrete checker numerical envelope must cover every actual source intermediate, including old-proof preparation, and freeze before execution.

| Case | Actual protected original | Historical state | Incoming state | Required published numeric result |
| --- | --- | --- | --- | --- |
| NL02 | 1,1,4,1,1,4 | Original-justified L0; checked U7 | p=(0,0,0,0), tree12/13, root01/02, W4, correction0 | L4/1, U7/1; incoming lower label |
| NL03 | 2,3,5,1,4,2 | Original-justified L0; independently checked U13 | Same source; tree12/23, root01/02, W8, correction0 | L8/1, U13/1 with new original |
| NL02-STRONGER-OLD5 | 1,1,4,1,1,4 | Genuine prepared p=(0,1,-1,0), w=(2,0,4,1,2,3), W5, correction0; checked U7 | Authentic zero-potential lower4 for the unchanged original | Source max(5,4)=5; preserve historical lower label, retain incoming receipt separately |

The four-city tour is 0,2,1,3 with implicit closing return to0; costs are 7 and13. No optimum claim follows. The supplied tree may be non-Hamiltonian, so this is more than a trivial tour check.

At P3 the source separately checks, in fixed declared order:

1. Actual view/schema/encoding interpretation, explicit field presence and full original/units/domain association.
2. Origin, request/run/epoch/task/source/artifact/policy/state, recipient/occurrence/generation and transition identity.
3. Recomputed C/I/E bindings and every reply echo; complete certificate and current price/tree/correction objects.
4. Registered checker/evidence lineage as exposed through protected views; exact expected independent registration and permitted consequence GLOBAL_ORIGINAL/ROOT_ONE_TREE_LOWER.
5. Complete retained-U and old-L lineage/price labels; explicit absence of all auxiliary/inequality/discovery consequences.
6. Outcome and complete evidence for VERIFIED, or bounded reason/partial-check identity for REJECTED/INCONCLUSIVE.
7. Exact numeric relation for a valid incoming lower, then source max(old,new). On ties preserve the old receipt label deterministically. Compare selected lower to genuinely checked U.

An authenticated but foreign/stale/unsupported reply enters the same fixed receiver if P1 shape/custody permits and produces a normal no-new-fact disposition. It is not moved into P1 merely to preserve T0. An invalid U fails lineage before a supposed L>U contradiction. If validated accepted-state evidence contradicts, quarantine all implicated publications, retain immutable evidence and costs, and publish a bounded integrity disposition only if P4 succeeds. Do not clamp or advertise implicated old numbers as checked.

Quarantine cannot wait for fallible successor publication: after the source establishes the accepted-state contradiction, it invokes H1WithdrawPublication on the exact old publication leases before any further relying action. A fixed prepaid validity record revokes authority without changing I0/proof bytes and survives P5. It is not a new mathematical fact or a successor ticket. Only the source chooses which of its registered publications is implicated; the generic runtime enforces lease/run association and recorded irreversible withdrawal, not TSP mathematics. Space/work for this mandatory revocation and evidence belongs in P2's suffix reserve. Raw retained old image cells remain inspection evidence with withdrawn validity, never checked public claims after a failed P4.

### 7. Complete arena interpretation

The 16 cells are:

| Index | Meaning |
| ---: | --- |
| 0 | logical phase: INITIAL, PENDING, RECEIVED, NO_NEW_FACT or QUARANTINED |
| 1 | logical source cursor |
| 2,3 | bound root, scale |
| 4–7 | current proposal's four signed potentials |
| 8,9 | old trusted L numerator/denominator |
| 10,11 | trusted U numerator/denominator |
| 12 | reply disposition (NO_REPLY before receiving; not a verification bit) |
| 13,14 | source-selected new L numerator/denominator |
| 15 | transition cursor |

Interpretation metadata additionally binds the whole H1 schema/catalog, exact original, source/entries/runtime/target, core/certificate, old/current proof labels, U receipt, incoming receipt if present, quarantine validity and admitted profile/lineage. Logical cursors/phase changes come from source; runtime spent-credit metadata is separate issuer account data that is never reset or hidden as a zero image cell.

All 16 cells and full metadata are materialized at each publication. Pending R does not alter I0/cell12. Source derives cell12 after entry from the protected new input. A successor preserves historical lower label when old5 wins, while retaining the authentic incoming4 receipt as a separate reviewed result relation. The ticket and allocator addresses remain outside logical image equality.

### 8. Issuer and affine entry

Select a **thread-confined, non-reentrant issuer guard with exactly two never-reused issue slots** for the finite run. This is a proposed bounded implementation design, not the adopted runtime baseline.

The run owns one strong guard. Each admitted ticket descriptor owns one guard reference and a private immutable issue ordinal 0 or1. No public constructor/serialization exists; descriptor duplication, if needed solely for the stale-token control, is a counted terminal test handle with no independent resume authority. A slot stores issuance state, exact image/request/receiver relationship and the actual active pins. A consumed slot retains only terminal guard data; clear its data-root locator after transferring or releasing those pins. Ticket validity is obtained from this retained guard/slot, never from a freeable arena pointer.

States: UNUSED → RESERVED → ACTIVE → CONSUMED or ABANDONED; failed issuance becomes ABORTED. Logical IDs never recycle, including aborted IDs. Active→consumed is only at P2. Reservation of a slot during P1 need not burn its issue ID; burning occurs only at the declared funded issuance/commit point. A later design cannot allocate hidden retry slots.

No strong ownership cycle is permitted: a slot owns data/pins but not its ticket descriptor; the artifact never stores a strong back-reference to this run/guard. Per-invocation issuer context is a scoped borrow. Close clears all active root/drop-code obligations before their pins end; retained consumed descriptors may keep the closed metadata guard alive without retaining freed image/arena/code roots. If actual drop glue requires longer code pinning, that longer real lifetime is priced and retained, never assumed absent.

Issuer/slot/closed/thread/reentrancy/exhausted-entry checks happen before any slot data-root dereference. Only a validated ACTIVE slot may expose its pinned image. In the replay control, retain the consumed descriptor while releasing/reusing old image/arena backing; replay must reject using the still-live guard alone, without reading reused memory. No unbounded global issuer/tombstone map is required: stale descriptors keep the bounded guard alive; after run close they see CLOSED. No weak/raw-token upgrade after final guard release is admitted.

P1 prepares initialized import, view leases, full successful publication and terminal reserves while T0 remains active. P2 atomically checks current slot state, consumes T0 and transfers task/program/drop-code/view pins to the receive frame before source entry. Thread confinement makes this an ordered exclusive commit, not a guessed atomic RC protocol. Callbacks/cross-thread entry refuse.

P4 issues T1 with slot1 and a fresh complete image, even on a normal unchanged/rejected result. T1 is genuine identity/custody authority but the finite lineage has no second receiving credit. Any further enter attempt refuses before root use and preserves still-owned terminal/inspection data; no new credit is supplied by T1. Abandonment/close remain prepaid.

### 9. P1–P5 and publication

| Boundary | Checks/actions | Retained authority |
| --- | --- | --- |
| Initial prepare | Authorize arena, original/fact views, core/image/envelope, issue0 and all terminal work; preserve caller inputs on refusal | No partial image/ticket is usable |
| Initial source/publication | Source checks prepared facts, derives certificate/core, binds pending image; stage complete result; publish bundle atomically after source success and host validation | I0/T0 active; arena released after loans end |
| Pending checker | Exact original/C/I0/E0 to independent checker; R protected immutable new input; missing reply only a local transport record | I0 unchanged; no host acceptance or extra ticket |
| P1 | Safe decode/shape, actual channel/permissions, issuer/entry eligibility and resources; prepare full import/reserves | T0 active, image/output unchanged; dispose only new temporaries; attempts remain spent |
| P2 | Consume T0 and transfer all actual callee roots/pins exactly once | Old image may survive as counted inspection data; no old resume |
| P3 | Source associations, outcome, numerical relation, max and integrity handling | Owned preparation only; not yet usable/public |
| P4 | Stage I1/full result/slot1/envelope; validate exact plan; atomic host publication under reserve | T1/I1 usable; old T0 consumed; all actual release sites counted |
| P5 | Source trap, runtime/host staging failure or failed publication after P2 | No T1; no revival; sentinel unchanged if no publication; prepaid cleanup and immutable evidence only |
| Close | Invalidate active T1 before ending its pins; release admitted inspectors/descriptors and final guard/backings | No resume; exact external baseline after actual last releases |

P1 may reject malformed/unbounded records or untrusted writable backing to prevent unsafe entry. Safe wrong semantic echoes in an authentic correctly shaped response are P3 duties. This placement must be retained in owning controls; an arbitrary earlier failure proves nothing about the named semantic discriminator.

Native status and language result are different. The proposed private bridge stages all external components and owns adoption failure cleanup; native success alone does not publish a checked fact. Publication is one non-reentrant, no-fail-after-commit swap of the complete host bundle. All allocation/encoding/registry validation happens before that swap. A failure before the swap yields P5; no later fallible operation is hidden inside a partial commit. Fatal corruption/allocator abort are uncompleted/fatal observations, not recoverable checkpoints.

### 10. Finite populations, accounting and controls

Inherit the proposed finite calibration caps: two complete image backings, one active plus one pending ticket slot, two total reserved/live terminal slot records, 32 pin/handle holding units, two cumulative successful publications, 256 cumulative boundary attempts, at most three receive preparations, one entered receiving invocation and one inspection attempt. These remain **PROPOSED refusal caps**, not owner-adopted amounts or proof that the real census fits. The fixed two-slot design does not silently increase them.

Every preparation/checker/hash/view/field/lookup/compare/copy/mint/failure/replay/inspection/publication/release is priced. No whole-request work count, compiler-fit result, runtime quota or complete byte/time allowance is frozen by this paper. Independent exact/one-short operands and full successful/failure suffixes must precede launch. Only unused reservations may be released; actual spent credit persists through old5/new4, rejection, retries, terminal retirement and new ticket issue.

NL01–NL24 remain the inherited families, with named NL02-STRONGER-OLD5. The later source mutation assigning newL=checkedL must fail that control after an unchanged funded baseline. A checker-only answer, host equality, seeded lower, expected scalar, preserved image or ticket success alone is not a receiving positive. NL17/18 need physical reclamation/reuse and pre-root guard evidence; NL14/15 need independent operation operands; NL16 needs entered trap and separate failed-publication evidence.

### 11. Entry inventory and no hidden completion

Before an implementation card freezes:

- Joint non-author agreement of this contract, the paired bootstrap origin and canonical field catalog; owner approval of exact addendum/brief/routes.
- Actual S1 native/runtime and S2/no-loop accepted bytes, source/artifact/checker/decoder/profile manifests and ordinary first-stop disclosure.
- Actual textual initial/receiving source, exact stable entry identities, complete generated census, expected field access paths and absence of Iterate/recursion/backedges.
- Full typed consumers and affected exhaustive encodings/callers; no unsupported capture workaround, missing signature or schema-at-runtime lookup.
- Exact representation/drop/guard/threading/runtime status/source result conventions; compiled ordinary/private negative controls.
- Full counters/horizons, numerical profile, independent operation costs, observed allocation/copy coverage and exact cleanup/last-release baseline.
- Nonzero source-owned, independent-checker, replay, wrong-association, stronger-old, R/R−1, ordinary-preservation and status selections in a separately reviewed executable profile.

Nothing in A0195 removes an old hold by supplying a new label. Interface design is concrete; operational binding/source admission/full fit remain OPEN. Paper math and file verification are not compiler, source, checker or native execution.

### 12. Bound source support

Input captures and exact SHA-256 joins are in INPUT_BINDINGS. Fourteen selected committed dependencies retain the A0194 identities; fresh raw tree/blob-ID joins succeed for thirteen, with the historical pair-fixture tree join explicitly reused rather than newly claimed. Current HEAD is 32c82fc539f55fcd8e1cb50f20609199bbbe4dba. No dirty S1/S2 Rust overlay was read.

Relevant bounded sources:

- inputs/A0194/H1_SLICE_SCOPE.md §§2–7, RESOURCE_SCOPE and R1_C199_CONTROL: commission, 16 cells, 24 families, genuine old5 and all full-fit holds.
- inputs/A0194/inputs/A0173/inputs/contracts/cw3/EXCHANGE_SCHEMA.md §§1–5: complete three-object fields/custody and paired differences.
- inputs/A0194/inputs/A0173/inputs/contracts/cw4a-r1/LOGICAL_BINDINGS.md Q01–Q27/A01–A15, CONSUMER_MAP §§3–5 and PHASES_AND_OUTCOMES P1–P6: complete association, source max, old labels, phase/credit separation.
- inputs/A0194/inputs/A0173/inputs/contracts/cw4b-r1/CHECKER_CONTRACT.md §§2,3,5,6 and REQUEST_RESPONSE §§1–5: allowed proof kinds, full original minimum/correction and checker authority.
- inputs/A0194/inputs/A0173/inputs/contracts/store-p0-r2/CONTRACT.md §§6–6.2: image/ticket/terminal populations and lifetime proof.
- inputs/A0194/inputs/c23d754/src/pcg/primitive.rs:9–41,105–135: checked scalar identities, no existing H1 operations; src/compiler/ssa_lowerer.rs:2791–2804: real aggregate-capture refusal.
- inputs/A0194/inputs/c23d754/src/compiler/pipeline.rs:734–779,809–851; src/codegen/native_jit/artifact.rs:29–42,897–952,1399–1458: ordinary UL stop, test-only regression entrance and existing host ABI limits.
- inputs/base target TARGET-AUTH-003/PIPE-006/EFFECT-007/RT-010, semantic SEM-DECLARATION-IDENTITY-001/PARTIALITY-001 and RUNTIME_FFI_SPEC §§1,4,5: versioned change, full signatures, explicit status and exact runtime authority.

The store context attempt is BLOCKED by Git ownership discovery. No trust bypass or current executable lane/profile PASS is asserted. Only this fresh external paper package is written.
