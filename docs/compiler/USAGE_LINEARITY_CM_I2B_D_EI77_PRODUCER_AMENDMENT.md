# I2B-D EI77 producer amendment — separate addendum

Status: accepted EI77 text relocated under the owner's October 1 **S-1 = R-A**
decision. The owner explicitly confirmed that this placement is consistent with
the September 30 approval. No semantic change, re-adoption, new implementation
claim, routing-record addition or production cutover is made here.

## Exact bindings

| Input | SHA-256 / identity |
|---|---|
| Restored [pinned I2B-D predecessor](USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md), exact `ed36b970` bytes, 47,662 B | `9dee984937f9c9e848afa2575b9cbf0765f0b03ab6ee87084779b154f44dbe57` |
| EI77-amended extraction source, 48,769 B | `4835a7287495106f540b9a9c67004ff9631811b93c7f8377239d1b8b382de97c` |
| September 30 `OWNER-AR2-AR3.txt` approval | `ea7c7c1a204a4a2f1e0ec7e54d6d732ec7a742ab0456767d65e151833b63cf03` |
| [EI77 audit](../audits/LOOM_EI77_SOURCE_ARGUMENT_AUTHORITY_AND_INLINE_ACCOUNT.md) | `09fa6d2934a960d9046debc9f887aa2439ddb9516544a58d08261570923029dd` |
| Accepted EI77 source inventory | `155561b95d6d576ae58cdb2d5d34fc4183fb71f7a10500e85fca89b7d54cd7bf` |
| October 1 owner decision relay | `aed5853701ec2f969e1d48e65de7d9aa298fd6b8efc31a609f5e45c204586308` |

The approval and relay are preserved respectively under
`C:\Users\grego\.codex\reviews\2026-09-29-EI77-HARNESS-AND-INLINE-ACCOUNT\authority\`
and `2026-10-01-CLAUDE-A-S1-CHECKPOINT-DECISION-RELAY\`.
The dated [placement record](../audits/LOOM_S1_P38_DOCUMENT_PLACEMENT_2026-10-01.md)
carries this addendum's authority without adding it to the 41-record route.

## H1 — insertion after §3.3 heading and its blank line

Insert the following verbatim after `### 3.3 Direct-call actual/formal authority`
and its following blank line (pinned lines 215–216). Include the trailing blank
line: 1,003 B, SHA-256
`a9b02b6e7c35a6ef63717f95257f8e2ab4f120aff64a93a4f38104c0545a252f`.
Without that final blank line: 1,002 B,
`abb0faf15a1d7b9982e1f590fffcc32c2e548cf569ee5c7768343fda8514bd84`.

```text
EI77 bounded producer amendment (owner approved 2026-09-30): Structure syntax
records its actual Eval source-argument count before wrapping; counts never come
from the callee. For EntryV1 explicit arguments, an omitted full node signature
may be supplied only by the existing semantic producer's exact owner/root/arity
and reachable-node result record classified from an environment-free **unprojected
solved output**. Projection erasure alone does not establish source-result
authority. Full-signature omission for Environment inputs, indexed-capture
exclusion, and Baseline's missing-signature error remain. Reuse the retained
semantic object and meter body/owner/result lookup work before reading it.
The inline classification is included in source equality and the existing logical
record census. This selects neither a new formal convention nor a curried-self
adapter; actual/formal disagreement still fails closed. See
[EI77](../audits/LOOM_EI77_SOURCE_ARGUMENT_AUTHORITY_AND_INLINE_ACCOUNT.md).

```

## H2 — replacement of the missing-signatures sentence

Replace this exact 69-byte line at pinned line 957 (including its LF), SHA-256
`f25d2fca848e6b9ef509c7f64472d17fed41577a7a2fd584ea0900948ed7cf60`:

```text
Missing semantic signatures, foreign callee owners, missing argument
```

with these exact 173 bytes (including their final LF), SHA-256
`b3a7a1afe284b1414c7fe4417b48360269941a46296e2c32dc2025c349d0452b`:

```text
Missing semantic signatures (and, for the bounded EntryV1 argument case above,
missing genuine owner-bound source-result authority), foreign callee owners, missing argument
```

Applying only H1 and H2 to the restored predecessor reproduces the complete
`4835a728…` image byte for byte. The accepted EI77 inventories and native receipts
continue to identify their original subjects; none is relabelled by this move.
No route/verifier/policy pin or historical inventory is amended. Read the
predecessor with this addendum for the accepted EI77 producer text.
