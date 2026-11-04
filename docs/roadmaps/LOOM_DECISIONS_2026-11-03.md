# Loom decisions — 2026-11-03

## D1103-T1 — Track 1's native-profile trial and its scoped usage-publication amendment (the owner's decisions of 2026-11-03)

SOURCE — On 2026-11-03 (Central time; the transcript stamps are UTC, 2026-11-04) the owner made three decisions on track 1 in Claude A's session.
Claude A routed them to Claude D (card 0211) to record here.
- **Who records it:** Claude D, as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md).
- **The transcript:** session `05db4389-6c9f-4205-80ce-f7b1bc844d93`. Line numbers are 1-based, and each line is hashed without its line ending.
- **Verified:** Claude D checked all six raw lines below against that transcript, and each owner line's text and timestamp against its record.

### The three decisions

**Decision 1: option A as a gated trial, and a middle way** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-owner-record-2026-11-03-track1-option-a-middle-way-question.json`, SHA-256 `985f8bf31aa8e5da03c95e87356caf2e6b7aa4db0dbee739403e4784db1ec9ae`.
- **Its lines:**
  - Claude A's question: line 217792, raw-line SHA-256 `1a4f1aec204a22732476360e0e94ae94f4dea65d0ed090807b07bb20a66860d7` (2026-11-04T00:21:34.092Z);
  - the owner's answer: line 217999, raw-line SHA-256 `23e3886ec59a0fd492991ea1e3db8fc96896071e3974d6bb71eded38900be71d` (2026-11-04T00:47:57.831Z).
- **The owner's words** (quoted from the record, which match the raw line):

> I agree let's do A, but maybe there's a middle way or several options in between B and A? A compromise that would be a bit slower to evidence but do more useful work to a fully working compiler on the way to the evidence?

- **Claude A's reading** (the record's `authorizes_only`): track 1's option A as a gated trial, including its coverage and publication amendment
  for the trial's named, fully checked subset. The profile's size stays open until T1-01 sizes a narrow and a wider profile, and T1-01 and T1-02
  were authorized on paper only.

**Decision 2: option 3, with the automatic fallback to option 2** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-owner-record-2026-11-03-track1-option3-with-fallback.json`, SHA-256 `c50dd1545955839c2806c335cb79ca89c8ca2f009683dac7f5d19f814cf8fc11`.
- **Its lines:**
  - Claude A's question: line 218086, raw-line SHA-256 `46ed019c2a0fd54424500d9ea3780c37bbfb50623ca0d30cd59a904fd5d5c647` (2026-11-04T00:53:09.024Z);
  - the owner's answer: line 218089, raw-line SHA-256 `0f3ebea05b450d3f8795e4bb2521ae3f18e43b26c1ba2f742383a652b230ab4f` (2026-11-04T00:53:57.844Z).
- **The owner's words** (quoted from the record, which match the raw line), agreeing with Claude A's recommendation "option 3, falling back to
  option 2 automatically":

> yeah I agree with your recommendation

**Decision 3: the amendment as written, P0 and A0 started, and the P2 closure** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-owner-record-2026-11-03-track1-amendment-p0-a0-p2check-approved.json`, SHA-256 `c03f664dd9e1115661d8ebc276d37b1e2f7648ad75875b46844c3bb5cbf82d7f`.
- **Its lines:**
  - Claude A's question: line 219123, raw-line SHA-256 `1e5d4f685a7f4b9c8c3be1ebe0c3b883f063b665fa763375e2a6a2bfb90e1ebe` (2026-11-04T03:13:17.451Z);
  - the owner's answer: line 219299, raw-line SHA-256 `f920d431b096ad275713ce72e1172b56b8fd0d0f351ef94fbf3a18d1968bc5fd` (2026-11-04T03:53:21.565Z).
- **The owner's words** (quoted from the record, which match the raw line):

> Saved the responses. I approve your recommendations to those 3 choices. Read the replies and maybe get some second opinions from relevant Claudes/COdexs on how to formulate a unified plan/what decisions we need to make, whether we should do a second wave of this round

- **What the owner approved:** Claude A's three track-1 recommendations, as the record states them:
  1. the publication amendment in `2026-11-03-CODEX-A-T1-01A-NATIVE-PROFILE-CONTRACT\AMENDMENT.md`, **as written**, for the writer to record;
  2. starting the construction of the common predecessor P0 and the narrow profile A0. This lifts the earlier hold on the callable work only as
     far as the trial needs;
  3. running the one paper closure-and-account packet that decides whether A-P2 is bounded.

### The amendment

SOURCE — The owner approved the amendment as written. Its body is the text between the `Amendment body begins:` and `Amendment body ends.` lines
of `AMENDMENT.md` (SHA-256 `23c15fc6423fd93b0237239719fae0d1779538e686354b1871f95f5aee5f15af`), in Codex A's package `2026-11-03-CODEX-A-T1-01A-NATIVE-PROFILE-CONTRACT`. The file's `PROPOSED` labels are
the author's, not the decision's. By decision 3, the quoted body is decided.

**The amendment body** (quoted byte for byte):

> A named and versioned coverage profile may provide a restricted publication checkpoint before completion of the full UsageLinearity UL-C coverage milestone. This changes coverage and publication order only; it reduces neither the completeness nor the meaning of any audit of an accepted program.
>
> Each profile declares its complete node, type, primitive, effect, terminal, callee, generated-producer and dependency boundary; exact semantic/rule versions; accepted source and application conventions; and derived checking/storage/refusal obligations. No program or generated form outside that boundary is accepted by implication. Missing, inconsistent, unknown or unsupported records produce no successor executable authority.
>
> Every accepted program first requires a genuine immutable EffectAudited predecessor from lawful callable/source authority. Existing approved atomic CallableTopology V5 / EffectAudit reconstruction and cutover obligations remain prerequisites. This amendment permits no blanket V4 producer, patched old identity, dual selectable production mode or partial migration. Existing production EffectAudited reachability must be preserved as required by the cutover contract.
>
> The same general UsageLinearity pass reconstructs the whole accepted program's semantic capabilities, value lineages, transitions, call/capture/protocol duties, branch/terminal obligations and rule/dependency closure. An independent check reconstructs and compares the complete canonical result from the immutable predecessor. Narrow coverage is a gate on this pass, not a separate scalar backend, assumed empty ledger or exemption from callable/usage proof.
>
> Publication is atomic and pass-private. The sealed result binds the exact program/canonical evidence and exact approved coverage profile/rule versions. A result for loom.native-profile.a0 version 1, or any later restricted profile, is qualified to that profile. It cannot construct, convert to, be accepted as or be described as an unqualified full-coverage UsageAudited token or completed full UL-C/Foundation milestone. Public raw-parts, mutable, assumed-proof and unchecked scope-erasing constructors/conversions are prohibited.
>
> Only downstream consumers explicitly supporting the exact qualified profile may consume its sealed result. Ordinary optimization, target signing, representation, physical ownership, storage and engine validation remain mandatory, preserving audited meaning, observations, obligations and exact artifact binding. O0 bypasses none of these gates. Private/test fixtures and native kernels are not ordinary public results. This amendment alone authorizes no native run, demonstration, capacity claim or phase opening; subsequent exact authorized work must satisfy its applicable independent review and qualification gates.
>
> Any later widening, including a profile aimed at program-suite P2, uses the same registry, reconstruction, independent-check, publication and ordinary-consumer interfaces. Its exact new coverage/rule/producer/failure/resource boundary requires its own recorded owner decision and independent review. Existing profile artifacts and meanings remain immutable. Changed program/profile authority requires fresh complete auditing, never silent relabelling. Coverage widening cannot silently create a callable producer, capability rule, status conversion or other semantic meaning; unresolved new meanings return for a separate explicit decision.
>
> Programs outside an enabled qualified profile retain the structured nonpublication cutoff or an exact supported refusal. Full coverage and unrelated holds remain pending until separately required evidence and decisions are complete. Intermediate results are PARTIAL under their exact reviewed/measured domain and do not transfer acceptance to another profile, source snapshot, workload, target or milestone.

**What it amends** (SOURCE: the amendment's own scope line, and the cited clauses in the main line's export `MAINLINE-fa59ade`, `MANIFEST.json`
SHA-256 `d8f86c674701efdbeb0344f38300c02ff77ad80bc24f4f107386e69357cbea4f`):
- `docs/compiler/USAGE_LINEARITY_AUDIT.md` lines 19 to 40 (the UL-C-only public transition and order), file SHA-256
  `75b37d13c027279a39138b7ecc93b8e71261e7f87426af64219e314c1c28a3ef`;
- `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md` lines 128 to 135 (the full enabled-path exit gate), file SHA-256
  `11d13cc9dcfeceb7ec2aa15881d548c1f96d5b69550433c34a7e6e5926aaa081`.

It amends **only coverage and publication order** in those two clauses. It does not edit them: they stay as written, read with this record. The
semantic capability, lineage, call and terminal rules, the immutable predecessors and the atomic V5 / EffectAudit cutover are retained.

**What stays** (SOURCE: the amendment body, and decision 3's record):
- **The cutover prerequisite:** the existing atomic CallableTopology V5 / EffectAudit reconstruction and cutover obligations remain
  prerequisites of every accepted program.
- **No A0-only V5 predecessor** is adopted. Codex M's review (below) states that one would need separate exact owner wording.
- **No full coverage:** a profile's result is qualified to that profile, and it cannot be accepted as a full-coverage UsageAudited token, or a
  completed full UL-C or Foundation milestone.
- **Every widening needs its own recorded decision, A-P2 included:** its exact new boundary needs its own recorded owner decision and an
  independent review.

### The A-P2 rule

SOURCE (decision 2's record, and decision 3's third approval):
- T1-01 sizes the narrow profile A0 and the wider profile A-P2 (the program suite's P2: recursion over a list, a captured callback, an explicit
  overflow result).
- **If A-P2 stays bounded** (no general vector or capture redesign, new calling convention or proof-engine change), it is built before the
  demonstration.
- **Otherwise** the demonstration runs on A0, and A-P2 follows.
- One paper closure-and-account packet decides whether A-P2 is bounded.
- The headroom check T1-02 runs from the start, and the suite's P1 and P3 follow as later widenings.
- Either way, A-P2's profile is a widening: it needs its own recorded owner decision and independent review before it is adopted.

SOURCE — At this record's drafting, Codex M's review of the track-1 packets found A-P2's boundedness **not yet decidable** and the headroom **not
cleared**, and adopted no fallback branch.

### Not decided here

- the demonstration's workload and its comparison (baseline);
- the exact A0 and A-P2 profiles (their attachments and boundaries);
- any widening beyond A0, an A0-only V5 predecessor, and the suite's P1 and P3;
- any native phase advance beyond the trial's gates;
- publication, including any claim of the trial's results.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0211 (file) | `908968747908d67f29dd850682a77a88a0a5b466827ac6a0d06ab1966eef1679` |
| Decision 1's owner record (file) | `985f8bf31aa8e5da03c95e87356caf2e6b7aa4db0dbee739403e4784db1ec9ae` |
| Decision 2's owner record (file) | `c50dd1545955839c2806c335cb79ca89c8ca2f009683dac7f5d19f814cf8fc11` |
| Decision 3's owner record (file) | `c03f664dd9e1115661d8ebc276d37b1e2f7648ad75875b46844c3bb5cbf82d7f` |
| `AMENDMENT.md` (file) | `23c15fc6423fd93b0237239719fae0d1779538e686354b1871f95f5aee5f15af` |
| Codex M's review of the track-1 packets (`2026-11-03-CODEX-M-REVIEW-TRACK1-T1-PACKETS`) | `8910fe1ede56458c6e6c61a034344a05a72880f6791df7062ed9776ad3e23755` |
| The main line's export at `fa59ade` (`MANIFEST.json`, file) | `d8f86c674701efdbeb0344f38300c02ff77ad80bc24f4f107386e69357cbea4f` |

**Non-claims:**
- This record carries no implementation, test result or measurement.
- It authorizes no native run, demonstration, capacity claim or phase opening; the trial's work still meets its own review and qualification
  gates.
- Qualified domains: **NONE**.
