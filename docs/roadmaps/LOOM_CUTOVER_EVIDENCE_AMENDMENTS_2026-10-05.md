# Cutover evidence amendments — 2026-10-05

Status: **owner-selected evidence requirements and timing** for the selected
bounded profile. This record amends the named requirements below. It does not
establish their evidence, admit a capability, complete I3-D, C10/I3-E or formal
W1-UL, or authorize a production switch. All new assurance and positive-execution
work in this record remains **OPEN / NOT RUN by this record**.

Read the frozen [cutover contract](../compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md)
and [UL contract](../compiler/USAGE_LINEARITY_AUDIT.md) with this dated amendment.
Their bytes and the earlier decision records remain unchanged. Only the named
evidence requirements and their timing change; other requirements retain their
existing scope.

## Owner authority

SOURCE: Codex A verified each parent question and answer in Claude A session
`05db4389-6c9f-4205-80ce-f7b1bc844d93`, including the parent chain. The original
log is `C:/Users/grego/.claude/projects/c--Users-grego-Loom-release-repair/05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`.
Hashes below exclude the line terminator.

| Event | Line / UTC / UUID | SHA-256 |
|---|---|---|
| Parent 1: replace M20's pre-switch positive with an independent guard/proof; keep C9's safety property but move its genuine pair | 25020 / `2026-10-05T05:28:25.395Z` / `d29669ae-c4b9-4b29-ad1d-0792cb800632` | `497df7856d0652c527bc543ec83c6bbc6c29a5f9f180818fcf40504f2af42ec2` |
| Answer 1: “yeah I agree with those receommendations doesnt sound like there are any downsides to either” | 25028 / `2026-10-05T05:37:52.916Z` / `c0e8b05c-6584-4b82-ad11-3f5a1fdff369` | `3b4f197dba361c83ad99b3b421a7a327c6baa3a402fec7d4fe19842aedb08b03` |
| Parent 2: apply the same rule to formal UL's Closed-multiple positive, after stating the separation, association-swap and retirement refinements | 25105 / `2026-10-05T05:49:17.415Z` / `ec96b450-0a75-443f-8609-c23ff1e22f92` | `fe15b15cb26c9b1443b6ab52a550ee4f0a1988be121329991eb6b4534811a9dc` |
| Answer 2: “yes” | 25108 / `2026-10-05T05:50:35.660Z` / `ac614894-f369-4e5e-91c9-d19ec88b58ac` | `9f3b00dfe087a3c7046058d00594ac3370d0f3a015c9208ea0afe6845f515876` |

Answer 1 is a queued **human** message, not an assistant recommendation or a
system instruction. The intervening explanation of residual risks is line 25047,
UUID `ad051f6c-73f1-4da5-8d39-b6a018370c30`, UTC
`2026-10-05T05:38:59.379Z`, SHA-256
`1e5f0da6416b3a7ea9d1aead6011ed06444d9bcfa0dcb48e8fcf58844b324682`.

The detailed scope was relayed in
`C:/Users/grego/.codex/reviews/_relay/outbox/codex-a/0090-record-cutover-evidence-amendments.md`.
The Dot and web ChatGPT research are unreviewed ideation inputs; authority comes
from the owner decisions, not those responses.

<a id="d1-m20"></a>
## D1: M20 bounded-profile assurance before I3-E

For the current selected profile, replace the genuine Closed indirect
multiple-candidate positive **before I3-E** with this assurance package. It must
stand independently of the retiring V4 comparison.

1. **Population:** establish the accepted source population and complete native
   candidate derivation at every applicable entrance.
2. **Boundary:** either prove independently of V4 that the selected profile
   cannot produce an admitted multi-target indirect call, or install an explicit
   temporary unsupported-multiplicity boundary. Preserve the `Blocked` and
   custody contract. Never truncate two candidates to one or use an incidental
   budget refusal as the boundary.
3. **Association controls:** cover omission, an extra candidate, a wrong owner,
   repeated origin, candidate order, candidate-to-origin swap, and arm-specific
   endpoints. A second origin of candidate A must not become a third candidate.
   The swap exchanges A←α and B←β while retaining the same candidates, origins,
   cardinality and protocol. Raw internal controls are supporting evidence only;
   they do not establish the accepted source population or a genuine source
   positive.
4. **Enablement:** require the genuine source positive before multi-candidate
   capability is first enabled in **any profile**. The preferred later route is
   an independently justified source-to-V5 positive. If V4 cannot admit the
   subject, report its comparison as **unavailable, not equivalent**; do not
   extend V4 merely to create that comparison.

Accepted residual risk: successful multi-candidate integration remains untested
until the capability is enabled. This timing decision does not itself prove the
selected profile excludes that population. The independent proof or explicit
boundary and the other assurance obligations remain due before cutover.

<a id="d2-ul-closed"></a>
## D2: apply D1 at formal UL

The same rule applies to the **Closed half of ULA 982**, kept separately by
Q1/E02 in the [October 3 applicability record](LOOM_UL_APPLICABILITY_DECISIONS_2026-10-03.md)
and row 982 of [OWN-4](LOOM_DOWNSTREAM_PROFILE_AND_UL_READINESS_DECISION_2026-10-01.md#4-eight-affected-ul-coverage-requirements-stay-open).
The genuine Closed multiple-candidate positive is due at first enablement. It
is not required at formal UL for a profile that does not admit that capability;
until then, [D1's V5-independent guard or proof](#d1-m20) applies.

This changes neither the Open portion of Q1/E02/ULA 982 nor its separately
required conservative admission authority. It does not waive evidence for an
already enabled path or change formal W1-UL's production-transition exit rule.

<a id="d3-c9"></a>
## D3: C9 separation stays before I3-E; its genuine pair moves

**Keep before I3-E** behavior/source separation and the exact final-source
binding. Show factorization through the permitted inputs over the complete
dependency path:

```text
Operational(s) = F(Behavior(s), AllowedLocalInputs(s), OperationalPolicy)
```

The allowed inputs must be specified independently, not defined circularly from
whatever the implementation reads or produces. Retain overbinding and
underbinding controls and a complete inventory of the admitted
guarantee-producing routes. A fixed producer field or absence of a second
fixture alone does not establish this separation or its exact-source binding.

**Move the genuine behavior-equivalent guarantee pair** to the first admitted
feature that makes guarantee variation lawful, before that variation is relied
on in an enabled profile. This covers crucible 8's genuine witness, branch 49b,
and the corresponding guarantee-variation portions of crucible 21 and matrix
rows M19, M29 and M43. Other provenance, behavior, locality and binding duties
in those rows remain at their existing boundaries.

**Void condition:** if the separation cannot be shown on the actual
implementation, or a qualifying guarantee-varying producer is already enabled,
C9 returns to **before I3-E**. The inventory must check for such a producer;
this record does not claim none exists.

The accepted tradeoff is the absence of that end-to-end two-source witness
before the switch while the conditions hold. This explicitly amends the
[October 1 C9 waiting decision](LOOM_CAPACITY_TIMING_AND_R5_DECISION_2026-10-01.md#c9-wait-with-new-triggers)
and the October 3 applicability record's preservation of its timing, including
its G20 reference. Those historical records retain their exact bytes. This
does not select a carrier, stronger guarantee producer, syntax, identity format
or C8 rule; their designs and unresolved findings remain separately recorded.

<a id="effective-obligations"></a>
## Effective C10 and UL obligation references

The immutable source matrix is Codex C's
`2026-10-04-CODEX-C-C10-READINESS-MATRIX`, HANDOFF SHA-256
`07862da7af29b9139b29002f2ab5488c6a7e698aeded79ff22ce270a664ac1fc`,
OUTPUT_BINDINGS SHA-256
`e55900f1645436f0540df292dc55772ec81fbee0d7ddbbdfe44aaec6d5f6ed97`,
and `MATRIX.json` SHA-256
`acf7531a09626e431e4d0fee131afa2f660616ea4ccaa70d7cc330c7aafe0e92`.
Its 44-row historical assessment remains intact. Use these effective references
when carrying the affected rows into the actual C10 evidence record and UL plan;
do not reinterpret the old matrix as a newly passed assessment.

| Obligation | Controlling amendment | Effective evidence boundary |
|---|---|---|
| C10 matrix M19 / C9 / CUT crucible 8 | [D3](#d3-c9) | Separation, final-source binding, controls and admitted-producer inventory remain OPEN before I3-E; genuine pair is due before first lawful guarantee variation is relied on, subject to D3's void condition. |
| C10 matrix M20 / genuine Closed multiple-candidate positive | [D1](#d1-m20) | Independent population, guard/proof and association assurance remain OPEN before I3-E; genuine source positive is due before first enablement in any profile. |
| CUT 49b and the guarantee-variation portions of 21, M29 and M43 | [D3](#d3-c9) | Apply the same conditional genuine-pair timing, retaining every other local identity, source binding, mutation and control obligation. |
| Formal UL: Q1/E02/ULA 982 Closed portion, OWN-4 row 982 | [D2](#d2-ul-closed) | Apply D1 until enablement; require the genuine positive at first enablement. The Open portion retains its separate applicability ruling. |

## Planning guidance and preserved boundaries

PROPOSED planning notes, **not additional owner semantics**: use a shared
assertion map to reuse exact, applicable evidence. For M24/M27 retirement,
record what each removed V4-dependent check rejects, its V5 replacement,
whether removal admits a formerly rejected source class, and the evidence or
restriction covering that class. Codex D's
`2026-10-05-CODEX-D-I3E-ENTRANCE-CENSUS` is an input, not a proof of closure.

No compiler code, runtime behavior, limit, installed authority pin, historical
test result, large-route timing or production cutoff changes here. Existing
accepted bounded results retain their scopes; outstanding implementation and
review holds remain. These amendments supply no I3-E switch approval or new
implementation result.
