# Usage-linearity audit: what it must decide, what it needs, and how much of the handoff that is

Cloud session 5, continuation step 2 · 2026-11-05 · branch `cloud/reachability-census-1` (from `mainline/w1-fnd` at `ff10891`).
Companion to `REACHABILITY_CENSUS.md` (section 5) and `CONTINUATION.md`.

**Labels.** SOURCE: read at the cited path and line. INFERENCE: my reasoning. PROPOSED: my suggestion, for the owner to decide.
Abbreviations: TS = `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md`; ULA = `docs/compiler/USAGE_LINEARITY_AUDIT.md`;
ULC = `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md`; HO = `docs/compiler/USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md`;
UL = `src/compiler/callable_materialization/usage_linearity_handoff_v5`. Session 6's prototype is `src/compiler/usage_lattice.rs` and
`cloud-reports/USAGE_LATTICE_PROTOTYPE.md` on `origin/cloud/usage-lattice-prototype-1` (read only, not merged).

## 0. The answer in plain words

The audit decides, for every value a program creates, whether the program uses it the number of times its meaning allows: copies only
what may be copied, drops only what may be dropped, and never uses anything after giving it away. To decide that it needs four things:
each value space's two capabilities (may copy, may drop), each definition's parameter and result modes, each callable's protocol
guarantee and capture contract, and the call graph with its recursion groups. Production already has the call graph (V4
`CallableTopology`) and the effect audit's output. The handoff's real contribution is the per-callable protocol requirements and
guarantees, which production lacks today (every callable gets one uniform record). **My best estimate is that a production audit needs
about 10,000–12,000 of the handoff's 168,246 lines (6–7%), or about 3,500 if it is built the way session 6's prototype was** (section 4).

## 1. What the audit must decide

1. **Two independent capabilities per value space, Duplicable and Discardable, giving four classes** — unrestricted, affine, relevant,
   linear — with an obligation at every reachable normal or recoverable exit: zero or more uses, at most one consumption, at least one
   use, exactly one consumption. SOURCE: TS:975-984; ULC:16-19.
2. **The capabilities come from meaning, not machine shape.** Not pointer size, reference counts, Rust traits or machine-word
   copyability. SOURCE: TS:977; ULC:17-19. Products and closed coproducts take the componentwise conjunction; a callable field takes
   its protocol requirement, not its domain and codomain. SOURCE: ULC:21-22. Recursive value spaces use a greatest fixed point; the
   contract freezes its syntax but does not claim the solver. SOURCE: ULC:22-25.
3. **Five semantic actions, each checked:** consume, borrow, promote, duplicate, discard. One non-duplicable authority must never become
   two. Physical retain is not promotion. SOURCE: TS:990-1000; ULC:37-40.
4. **Path checks:** exact consumption on every normal and recoverable reachable path; no duplication or implicit discard without
   authority; no use after consume; branch obligations and join values; loop-carried obligations with a complete
   `LoopBackedgeUsagePlan`; borrow-root scope; no borrow escape without evidence or promotion. SOURCE: TS:1016-1027; ULC:41-46, 98-110.
   Divergence is not discharge. SOURCE: TS:986; ULC:44-45.
5. **Borrow provenance:** every borrow keeps its ultimate lifetime-owning root and projection path; joins of different roots keep a
   `Phi`, promote, or fail closed. SOURCE: ULC:48-63.
6. **Calls and captures:** the complete argument vector is validated at once (one obligation cannot be both consumed and borrowed at a
   call); each construction gets an `AuditedCallableUsageContract` with capture capabilities, invocation multiplicity and escape policy;
   a protocol's "false" means "not guaranteed", not "prohibited". SOURCE: ULC:66-92.
7. **Boundary:** the audit consumes `EffectAuditedMonoCatProgram` and publishes the sealed `UsageAuditedMonoCatProgram`, emitting
   semantic obligations only; retain, release and storage come later (TS:1884-1886, TARGET-REP-008). SOURCE: ULC:9-12. Until it is
   published, production keeps returning `UsageLinearityAuditUnavailable`. SOURCE: ULA:35-38.
8. **Known prerequisite gap:** `CallableMaterialization` gives every callable protocol one uniform record, so the target's
   `CallableUsageContract` does not exist in Rust; the specification makes this CM→UL checkpoint come first. SOURCE: ULA:89-100
   (and session 6, citing `callable_materialization.rs:675-693`).

## 2. The minimal inputs each decision needs (INFERENCE from section 1)

| Decision (section 1) | Minimal inputs |
|---|---|
| 1–2 Classes of value spaces | The semantic object or structure table of each value space; a builtin registry for scalars; each callable's protocol guarantee. |
| 3–4 Path checks and actions | Each definition's MonoCat body (already published by EffectAudit's predecessor); per definition, parameter modes (Trivial, Borrowed, Consumed) and result mode; the effect audit's ordered failure and exit structure for "every reachable exit". |
| 5 Borrow provenance | Borrow roots and projection paths, derivable inside the audit from the MonoCat body and parameter modes. |
| 6 Calls and captures | Per call site, the callee's usage summary or protocol requirement; per construction, capture paths and modes; the call graph and its recursion groups (SCCs), to solve summaries as a fixed point. |
| 8 Prerequisite | Real per-protocol requirements and guarantees from source, builtin and generated authority, in place of the uniform record. |

## 3. Which handoff layer produces each input today, and whether something smaller would do

Line counts are the census's, outside test code (SOURCE: `REACHABILITY_CENSUS.md` 5.1); none of these layers has a production caller.

| Input | Handoff layer today | Smaller alternative |
|---|---|---|
| Value-space capabilities | None. Nothing in the handoff derives Duplicable/Discardable; `Duplicable` appears nowhere in `src/` (session 1). | Session 6's `derive_value_space_capabilities` and `derive_structure_capabilities`: a few hundred lines (SOURCE: prototype report §2.2). |
| Parameter and result modes, captures, recursion | I1 shadow: `usage_linearity_handoff_v5.rs`, `initializer_entry.rs` (about 3,600 lines; modes at `usage_linearity_handoff_v5.rs:2011-2015`). | Session 6 derives per-definition summaries (Consumed, Borrowed, Copied, Dropped, result class) inside one pass, `DefinitionUsageSummary` (SOURCE: prototype §2.3). The I1 layer's canonical identities and byte encodings are not needed by the decision itself (INFERENCE). |
| Per-protocol requirement of each call subject | I2B-B `i2b_subject_requirement.rs` (about 2,200 lines). | Still needed in some form: it closes the gap in 1.8 (INFERENCE). One implementation without the independent reconstruction (PROPOSED). |
| Candidate meets each use site's protocol | I2B-C `i2b_candidate_protocol_meet.rs` (about 5,300 lines). | Needed for closed-candidate guarantees (HO §8, :484-518). Keep one of its three implementations (PROPOSED). |
| Which candidates reach each call site | I2B-A origin replay, `c4_source_scan.rs` (about 4,700 lines). | V4 candidate flow already recovers this in production (`callable_materialization.rs:1667`, `CandidateFlowTree`); add origins there rather than replay (PROPOSED). |
| Call graph and recursion groups | D layer and I2P-A: a private V5 topology (about 17,000 + 9,400 lines). | Production V4 `CallableTopology` has the call graph and SCCs. V5 is needed only if the owner keeps the V5 grammar and identity layering of HO §11 (:558-650). |
| Effect-audit facts per callable | I3A–I3C: a private re-run of EA-1 to EA-4 over V5 (about 11,400 lines). | Read the production effect audit's sealed output; session 6 does (`usage_predecessor` view, prototype §2). |
| Proof that each build fits fixed caps | Self-metering and measurement (about 64,000 lines, 47,000 of them test code). | Not an audit input. Ordinary fallible allocation under one budget (PROPOSED). |
| V4/V5 comparison | I3D (14,357 lines, all test code). | Not needed once one topology is chosen. |

## 4. How much of the handoff a production audit needs (best estimate)

**Estimate: about 10,000–12,000 of 168,246 lines (6–7%); about 3,500 lines (2%) on the prototype's route.** INFERENCE, for these reasons:

- **What is clearly needed is small.** I2B-B and one implementation of I2B-C carry the per-protocol requirements and meets that close
  the prerequisite gap (1.8): about 7,500 lines outside tests, perhaps 4,000–5,000 once their second and third implementations, observed
  wrappers and canonical-byte layers go. The I1 modes and capture facts add about 3,600, perhaps 2,000 after the same trimming. Their
  tests should come along in proportion.
- **What is needed only under one design choice:** the V5 topology (D layer and I2P-A, about 26,000 lines outside tests). If the audit
  reads V4 `CallableTopology`, none of it is needed; if the owner keeps V5 identities, add the D layer's core graph and SCC derivation,
  perhaps 8,000–10,000 lines, which would raise the estimate to about 20,000 (12%).
- **What is not needed by any design:** the self-metering and measurement stack, I3D, the independent re-derivations and the private
  re-run of the effect audit; together well over 100,000 lines.
- **The prototype is evidence of scale, not of completeness.** Session 6 built the lattice, derivations, per-definition summaries and
  refusals in 1,879 lines without the handoff, and it accepts 36 of the 46 fixtures that reach the audit; all 9 genuine refusals are
  callable values, the gap the handoff's I2B-B/C targets (SOURCE: prototype §0, §3.1). It omits borrow-root `Phi` joins, promotion and
  the full 40 rejection list (ULA:920-972), so a production audit would be larger than 1,879 lines (INFERENCE). That is why the low end
  of the estimate is about 3,500 handoff lines (the trimmed I2B-B/C requirements and meets), not zero.

## 5. Non-claims

Documents and source read only; nothing built or run in this step. No source changes. This summary is not a review, adoption or phase
decision; the choices of V4 versus V5 topology and of the metering design are the owner's.
