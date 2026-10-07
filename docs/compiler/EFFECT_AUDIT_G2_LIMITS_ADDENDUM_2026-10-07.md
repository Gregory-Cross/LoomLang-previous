# EffectAudit G2 target limit addendum, 2026-10-07

**PROPOSED postimage, G2-LIMITS-01 R1.** Numerical admission policy only. Effective only after
Codex B's independent account review, Codex C's independent contract/source review, and the
repository writer's reviewed application. Delivery supplies neither adoption nor native evidence.

## 1. Authority, target and placement

SOURCE: the owner selected the LoomLab controller once it exists, screened now by the realistic
K = 6 program (six copies of the 20-function demonstration), and authorized raising whichever limits
that target needs with about fourfold measured margin, through a reviewed contract addendum.
The controller is not yet constructed. The subsequent owner answer defers the public LoomLab
demonstration to the SRE era, so the K = 6 screen drives this selection.

The raw owner answer is Claude A session line 39262, SHA-256
64359dbd16831e1b23e1ed117bb670365b558ed3437af987ade61cc3911820b0.
The deferral answer is line 39597, SHA-256
b240260835144d99e31e94878230c47dedc710946e1d769fe7a52df1519c4bae.
The companion [decision record](../roadmaps/LOOM_G2_TARGET_LIMITS_DECISION_2026-10-07.md)
binds both complete copies and their question/answer pairs.

This is a numerical companion to the pinned EA-4 finalization contract, especially §13,
and the EA-3 preparation/routing contract §10. Their exact predecessor bytes remain:

| Predecessor | SHA-256 |
| --- | --- |
| EFFECT_AUDIT_EA4_FINALIZATION.md | 1750c617cc16d569175a6b65975e03ee542ee99aad93d7d0e00b7ea81c2bdd42 |
| EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md | 1d5306104ae68372e9dd3723498c169d997869b381d790092dbc4c84ef861756 |
| EFFECT_AUDIT_EA4_B.md, historical audit | d388cfe6ceb63231a99c8d50666c17b9f5ae7b57ec0e9e5757a923345a5c7847 |
| EFFECT_AUDIT_EA4_C.md, historical audit | b400affc3509e2090024806216e16fd9dedcc457e77fad01d78b0405086fc77e |

The baseline-source inventory and existing authority-route/tool pins continue binding those
predecessors. They are not rewritten to make an old receipt describe this policy. This addendum
supersedes only the named effective default ceilings below; the historical rows and evidence
retain their old subjects. It creates no new encoding domain, resource index, consumer or route.

## 2. Selected defaults

PROPOSED:

| Effective coordinate | Previous | K6 demand (SOURCE) | Four K6 | New default |
| --- | ---: | ---: | ---: | ---: |
| EA-4-B ReconstructionWork | 8,388,608 | 76,658,098 | 306,632,392 | 306,708,480 |
| EA-4-C IndependentReconstructionWork | 8,388,608 | 74,831,396 | 299,325,584 | 299,433,984 |
| EA-4-C WholeEa4AggregateWork | 268,435,456 | 242,820,886 | 971,283,544 | 971,767,808 |
| EA-4-C AggregateWork | 268,435,456 | 149,663,062 | 598,652,248 | 598,933,504 |
| EA-3P max_aggregate_preparation_work | 1,048,576 | 571,383 | 2,285,532 | 2,293,760 |
| EA-4-B SccWork | 8,388,608 | 4,033,876 | 16,135,504 | 16,187,392 |
| EA-4-B AggregateWork | 268,435,456 | 93,156,960 | 372,627,840 | 372,768,768 |
| EA-4-C ProgramIdentityCanonicalBytes | 134,217,728 | 43,434,241 | 173,736,964 | 173,801,472 |

Every other default is unchanged. In particular:

- EvidenceManifestCanonicalBytes remains 134,217,728: four K6 is 125,587,540, leaving
  8,630,188 bytes. K9 uses 63,708,544. A smaller residual margin than the other byte windows
  is a disclosed boundary, not a reason to raise a ninth limit.
- EA-4-A IndependentReconstructionWork and AggregateWork, C ReadinessReconstructionWork,
  transport, private I3 channel/combined/live limits, and outer P/I1/D limits remain separate.
- The two five-entry EA-4-A global semantic censuses remain five. They describe a fixed
  authority population, not a population repeated for each function or copy.

Reconstruction work in the generic §13 row is disambiguated by owner: this change affects
B ReconstructionWork and C IndependentReconstructionWork only. The eight-million readiness
window and A's independent reconstruction window do not inherit this change.

## 3. Exact rounding and aggregate coupling

PROPOSED: let q(x) = 65,536 × ceil(x / 65,536), using checked integer arithmetic.
The quantum has the meter's own unit. Work units are not RAM bytes.
Let d(name) be the complete observed K6 demand. The following is the derivation, not a
fourfold increase of the old placeholder:

1. Program = q(4 d(C.ProgramIdentityCanonicalBytes)).
2. BScc = q(4 d(B.SccWork)); BRecon = q(4 d(B.ReconstructionWork) + BScc − 4 d(B.SccWork)).
3. CRecon = q(4 d(C.IndependentReconstructionWork) + Program − 4 d(C.ProgramIdentityCanonicalBytes)).
4. BAgg = q(4 d(B.AggregateWork) + BRecon − 4 d(B.ReconstructionWork) + BScc − 4 d(B.SccWork)).
5. CAgg = q(4 d(C.AggregateWork) + 2(CRecon − 4 d(C.IndependentReconstructionWork))).
6. Whole = q(BAgg + CAgg + 4 d(A.AggregateWork)).
7. EA3P = q(4 d(EA3P.max_aggregate_preparation_work)).

SOURCE: B's independent replica includes its own SCC work in the complete replica
aggregate, which is charged into the owner's ReconstructionWork (behavior.rs:496–526,
661–679,706–719). Its SCC rounding surplus must therefore enter BRecon before
rounding BRecon; BAgg funds the resulting complete BRecon surplus and the owner's
separate SCC surplus. Whole then funds both rounded stage aggregates. On the recorded
screen B owner reconstruction is 2r+s+o and B aggregate is 2(r+s+o), with
r=30,079,618, s=4,033,876 and o=12,464,986.

SOURCE: on this screen C core work is Program + Manifest + DefinitionBindings;
C total is twice its independently reconstructed core work plus readiness work.
Whole is A + B + C, once each. The integer account checks these identities, including
the whole identity at K9. The rounding allowances flow forward so a rounded inner allowance
is not silently unfunded by an outer one.

INFERENCE: these values cover the recorded complete work/byte windows with at least fourfold
K6 allowance. This is not a proof that every named default may be saturated simultaneously.
Local and whole limits are separate guards; the whole ceiling deliberately remains tighter
than the sum of all installed local maxima, including the unchanged A maximum. No pooling,
refund, transfer or reset is introduced.

## 4. EA-3P derivation replaces the numerical placeholder

SOURCE: the final aggregate comprises structural construction work, structural path ordinals,
occurrences, traversal work, Iterate work, candidate-arm work, retained control-path ordinals,
and source-topology witness bytes. K6's exact operands are:

| Operand | K6 | K9 |
| --- | ---: | ---: |
| Structural construction work | 2,124 | 3,186 |
| Structural path ordinals | 6,516 | 9,774 |
| Occurrences | 2,124 | 3,186 |
| Traversal relation work | 0 | 0 |
| Iterate relation work | 12 | 18 |
| Candidate-arm relation work | 0 | 0 |
| Retained control-path ordinals | 12 | 18 |
| Source-topology witness bytes | 560,595 | 840,741 |
| Total | 571,383 | 856,923 |

PROPOSED: 2,293,760 is the rounded fourfold target allowance. It is derived for this screen;
it is not a language limit, automatic scaling rule, performance guarantee, sum of all configured
operand ceilings, or numerical waiver for unexercised traversal/candidate branches.
The existing scan checks and checked final additions remain. The final formula is not a
measurement of total executed preparation or peak memory.

## 5. The unrecorded limits

PROPOSED decision: no additional 42-meter instrumentation round is required before this bounded
patch. These limits are unchanged, and the recorded K6/K9 executions already passed their
admission checks on their own branches. The policy changes only eight measured growing windows.

Their usage is NOT_OBSERVED. This addendum makes **no measured fourfold margin claim** for them.
It also makes none for zero-demand branches, the fixed five-entry censuses, a controller not yet
written, all programs with the same number of functions, or private V5 physical work.
Any broader controller/profile claim needs its own source-bound demand and relevant missing
meters. A future unexpected refusal ends verification; it is not authority for another raise.

## 6. Enforcement, representation and custody

All production checks, arithmetic, charge operands, resource identities and encoders remain
unchanged. C017's fixture is separately updated to use the distinct active A/B/C maxima;
its strict stage predicates and whole-limit-plus-one error stay intact.
The native and shared B arrays must agree at all seventeen indexes; three values change in
each. C's eleven-index shared table supplies native and private consumers; the whole constant
and its array reference remain one policy. EA3P changes one default field.

All selected values and the displayed coupled totals fit unsigned 32-bit integers, and are
represented as usize on the existing x86_64 GNU baseline. Existing checked usize/u64
conversions, u32 coordinate narrowing and structured overflow refusals remain. This supplies
no general 32-bit portability claim for other tables or unchecked hypothetical sums.

Retained predecessor expenditure and prior independent work still reduce each private retry
allowance. The native B replica still checks the owner's remaining reconstruction window
incrementally. Native C still derives its independent core before its final independent debit,
and EA3P still checks its final sum after relational construction. This changes neither
ordering nor refusal semantics, and invents no rollback of already performed work.

Changing a ceiling changes admission and rendered limit/remaining-allowance payloads.
Successful canonical encoders are unmodified. Byte/charge equality controls must still be
rerun; no new-policy equality or identity-version result is claimed from source reading alone.

## 7. Costs, next binder and verification boundary

SOURCE, existing raised scratch policy: K6 took 96.89 s with 787,341,312 peak private bytes
(about 751 MiB); K9 took 209.64 s with 1,460,568,064 (about 1.36 GiB).
They reached UsageLinearityAuditUnavailable, not executable production LIR.

The recorder used a 256 MiB worker stack. These runs supply no 512 KiB lifecycle or
system-wide absence-of-memory-pressure evidence. Requested live-storage observations are
distinct from OS private bytes. This ceiling-only patch changes no retained/temporary/live
storage formula, allocator, cleanup or stack algorithm. Additional admitted inputs can cost more.

INFERENCE: K9 fits every observed window. K10 next binds B SccWork: its observed demand is
18,495,540, above 16,187,392, while earlier recorded transport/preparation/reconstruction
demands fit. That is a prediction under the new defaults, NOT RUN. It is not inferred from
EXP03's superseded stage-order column.

PROPOSED, all NOT RUN: one isolated build, exact selected owning boundary/overflow/window/
custody/encoder controls, then unchanged K6 and K9 sources with no limit switches, and K10
requiring the named SCC refusal. Bind the actual source, absolute paths, compiled executable,
configuration, full active default tables and outcomes. Reaching the UL stop is the screen's
positive; bypassing it is a failure.

Independent reviews precede application. This addendum authorizes no I3-E switch, Foundation
completion, production UsageLinearity, SRE/compiler integration, LoomLab implementation,
parked 16,384-definition routes, or reinterpretation of historical nonpasses.
