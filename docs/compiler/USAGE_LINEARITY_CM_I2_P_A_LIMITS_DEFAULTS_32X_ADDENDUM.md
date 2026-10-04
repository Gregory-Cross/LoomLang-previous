# I2-P-A limits-defaults addendum (LIMITS-DEFAULTS-32X)

Status: limits-defaults companion, October 3, 2026. This separate addendum
records new default values for four I2-P-A resource limits and for one field of
P's own I1 identity session, without editing the pinned contract. It changes
which inputs are admitted, not the semantics, identity or encoding of any
admitted input: no limit enters a P, D or I3-A identity, readiness or
eligibility encoding. It grants no v0.5 installation, conformance, I3-E or
phase-advancement authority.

## Decision and placement

On October 3, 2026 the owner decided to raise only the default admission limits
that block programs of the measured shape, each by 32 times. The relayed record
is `C:\Users\grego\.codex\reviews\2026-10-03-CLAUDE-A-LIMITS-DEFAULTS-32X-DECISION-RELAY\OWNER_DECISION.md`
(SHA-256 `975875951747fa04eb8639fc048704945d860972a90f891ec312ec856ca1d2a3`).

As in the S-1 and P38 placements
([record](../audits/LOOM_S1_P38_DOCUMENT_PLACEMENT_2026-10-01.md)), the pinned
[predecessor](USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md) stays
byte for byte at
`a75405e0f24be026b9ff4b80ec79ee86cf5fb1a41f4888c4074c990c20e4e2a8` (40,414 bytes),
and the new values live here. The
[C2 grammar addendum](USAGE_LINEARITY_CM_I2_P_A_C2_GRAMMAR_ADDENDUM.md) is
unaffected: its replacement and the replacements below touch disjoint text.

## Superseded section 15 rows

PROPOSED (LIMITS-SWEEP-01): the values below are provisional defaults set by
measurement at 32 times their former values, not derived bounds.

| Section 15 resource | Pinned value | Value now |
| --- | ---: | ---: |
| source canonical bytes visited | `134_217_728` | `4_294_967_296` |
| canonical output bytes | `134_217_728` | `4_294_967_296` |
| independent reconstruction work | `134_217_728` | `4_294_967_296` |
| aggregate work | `536_870_912` | `17_179_869_184` |

Every other section 15 row is unchanged. As exact replacements, each of these
whole lines occurs once in the pinned predecessor:

```text
| source canonical bytes visited | `134_217_728` |
| canonical output bytes | `134_217_728` |
| independent reconstruction work | `134_217_728` |
| aggregate work | `536_870_912` |
```

and becomes, in the same order:

```text
| source canonical bytes visited | `4_294_967_296` |
| canonical output bytes | `4_294_967_296` |
| independent reconstruction work | `4_294_967_296` |
| aggregate work | `17_179_869_184` |
```

Applying them to the pinned predecessor reproduces a complete image of
40,423 bytes, SHA-256
`f4af79ac83a0ac4bb7c2c36a04f0949700165c90526f21ff6aea1190ad82b5bf`.
Applying them to the C2-amended image
(`d33956f3aaead2ceeedd73df81ae1f5c857fb38ba0d660be1f343c69609f38a9`,
42,127 bytes) reproduces 42,136 bytes, SHA-256
`b8a5ba9142ff5813fbae9f8ef9fff8b605a0ef3f07a9decb1fb2c431472f7d13`.

## P's own I1 identity session

Section 15 does not list the limits of P's own I1 identity session
(`i2pa_identity_session` in `i2p_private_candidate.rs`). Its canonical bytes go
from `134_217_728` to `4_294_967_296`, under the same PROPOSED qualification.
Its other fields are unchanged. That includes aggregate work `67_108_864`: the
session's five individual work ceilings cap a successful aggregate at
22,020,096, so that ceiling never refuses first and is not raised.

## Measurements

The evidence for each value, including which ones refused directly in a run, is
in `C:\Users\grego\.codex\reviews\2026-10-03-CLAUDE-B-LIMITS-SWEEP-01` (HANDOFF
`8593533e102f49406d6150816f7dcb06d2dc6944608aefde3997953e6e285360`) and
`C:\Users\grego\.codex\reviews\2026-10-03-CLAUDE-B-CB-WRITE-06-LIMITS-DEFAULTS-32X-R2`
(HANDOFF `1d910f27b3776aae8f1a6e110c2da6efcf8d603da42a888a5b454e2d5b481230`).
With these defaults, the measured chain and cycle recipes complete through I3-A
up to 731 and 460 definitions, and are refused at P's canonical output bytes
from 732 and 461. Those runs are evidence for their own study builds; they are
not relabelled as current-tree runs.

## Related changes outside this contract

The same patch raises I2B-D's aggregate work and canonical bytes, and the
canonical bytes of D's own I1 identity sessions; the I2B-D contract lists no
numeric values for them. It also raises five I3-A work lanes, I3-A's combined
work and its live-payload guard, which the unpinned I3-A contract records in
place.

## Routing and remaining stops

This file adds no forty-second routed record and changes no route, verifier,
lane pin, historical inventory, installation record or owner adoption record.
The installation record names the C2 grammar addendum as the I2-P-A carrier.
Naming this addendum as well needs a reviewed installation transaction with
owner approval. User-set limits, and a hard ceiling on them, wait for W2.
