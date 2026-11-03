# Loom decisions — 2026-11-02 (E)

## D1102-L1 — the Lean two-model theory: the owner adopts option (b), the two genuine core `Std.Associative` instances for Bool AND and OR, under the bounded contract reading

SOURCE — On 2026-11-02 (the transcript's UTC timestamp is 2026-11-03T01:06:40Z) the owner answered the question "Lean two-model theory: which
choice?" through the session's question tool with "(b) Lean core instances (Recommended)". That option's stated meaning was: "Use Lean's two
genuine built-in associativity facts for AND and OR, with a narrow contract note accepting their class form. No extra build." Claude A routed it
to Claude D (card 0203) to record here. Claude D records it as the repository writer, who records semantic decisions (the owner's decision of
2026-10-28; AGENTS.md).
- **The owner record:** `owner-record-2026-11-02-decisions-lean-b-codex-d-thread-measurer-targets.jsonl`, SHA-256
  `32669fb2594f9c65e3e86b16b31ef076792261105c6a819dae223075d10153b2`, in `C:\Users\grego\.codex\reviews\_relay\inputs\`. Its answer line is transcript line 210287 of session
  `05db4389-6c9f-4205-80ce-f7b1bc844d93`, with raw-line SHA-256 `0ebc5c3875815be62f28654aca020be9ce79d0a6b6c07879089fd7eed5d91c1b`. Claude D recomputed that hash from the transcript's bytes, and it matches.
- **What the record authorizes for this question** (quoting its `authorizes_only`): "(1) the Lean two-model theory uses the two genuine core
  associativity instances for AND and OR with the bounded contract clarification for their operation-parameterized class (Codex A's brief,
  option b), no Mathlib build". The same record's two other answers (a Codex D thread; measurers' own targets) are outside this record.
- **Codex A's brief:** `2026-11-02-CODEX-A-BRIEF-LEAN-TWO-MODEL-THEORY-CHOICE`, OUTPUT_BINDINGS SHA-256
  `cc9846ebac796a1cd2f49296aa1f267e3157a125e2dad3947c7242dff1277792`. Its bounded reading is `BOUNDED_B_READING.json`, SHA-256
  `e08876f76311d55f96a9d7d7aaa1be8ed94b0ec31ff7ca98494ab57200f0c363`.

**The decision.** The Lean two-model theory uses option (b): the two genuine core `Std.Associative` instances, `instAssociativeBoolAnd` and
`instAssociativeBoolOr`, for Bool AND and OR, under the bounded contract reading quoted below. No Mathlib build is part of it.

**The bounded reading** (`BOUNDED_B_READING.json`, quoted byte for byte):

```json
{
  "label": "PROPOSED",
  "owner_decision_pending": true,
  "adopted": false,
  "source_theory": "Std.Associative",
  "source_specialization": {
    "u": 1
  },
  "source_carrier": {
    "declaration": "Bool",
    "lean_carrier_sort": "Sort (Succ Zero)",
    "lean_carrier_type_universe": 0
  },
  "native_theory": {
    "reference_domain": "Structure",
    "sort_slots": 1,
    "operation_slots": 1,
    "operation_signature": "(s0,s0)->s0",
    "law": "op(op(a,b),c)=op(a,op(b,c))",
    "universe_parameters": 0,
    "sort_universe": "Zero"
  },
  "native_models": {
    "carrier": "existing BoolCarrier",
    "universe_actuals": [],
    "tables": {
      "AND": [
        0,
        0,
        0,
        1
      ],
      "OR": [
        0,
        1,
        1,
        1
      ]
    }
  },
  "source_instances": [
    {
      "instance": "instAssociativeBoolAnd",
      "actual_type_head": "Std.Associative",
      "source_level": 1,
      "carrier": "Bool",
      "operation": "Bool.and",
      "operation_argument": 1433,
      "line": 1769,
      "line_sha256": "7da2749a7b8849392971802b79713c8d934d8a96de86abf58b55103d5eb8a7b8",
      "kind": "thm"
    },
    {
      "instance": "instAssociativeBoolOr",
      "actual_type_head": "Std.Associative",
      "source_level": 1,
      "carrier": "Bool",
      "operation": "Bool.or",
      "operation_argument": 1441,
      "line": 1785,
      "line_sha256": "c27c05e96af22d6eaa1b90cadffee7f9c9cd899c647fa2f20ed4e155ff220f58",
      "kind": "thm"
    }
  ],
  "checked_correspondences": [
    "class parameter op to formal native operation slot; not a field",
    "actual instance type and operation argument AST",
    "source Sort-1/Type-0 to existing native Bool universe Zero; no generic predecessor-of-u rule",
    "original export/occurrence identities and complete closure",
    "finite exhaustive law obligations and independent source semantics"
  ],
  "nonclaims": [
    "no direct raw Prop/instance term as ModelCore theory reference",
    "no arbitrary Prop/class/dependent-operation support",
    "no kernel theorem verification or proof irrelevance across different operation-indexed propositions",
    "no imported Semigroup Bool instance pair",
    "no new canonical eta/extensional equality",
    "no ordinary execution/phase/capacity approval"
  ]
}
```

**How to read the quoted fields.** The owner's record adopts this reading. Its `"label": "PROPOSED"`, `"owner_decision_pending": true` and
`"adopted": false` fields are the brief's, written before the decision. They do not describe the decision's state: by the owner's answer the
reading is adopted, and it is no longer pending.

**What it does not decide.** This record grants none of the following:
- an implementation;
- an admission;
- a Mathlib build;
- ordinary execution;
- a phase;
- a capacity claim.

The reading's own `nonclaims` stand. INFERENCE (Claude A's card): Codex A's brief requires this reading to be recorded before any stage-2
authorship.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0203 (file) | `4a6fe340f231c94785a1d9345e5e63f019c7af410cd0dda29c274ba16261bbe5` |
| The owner record (file) | `32669fb2594f9c65e3e86b16b31ef076792261105c6a819dae223075d10153b2` |
| Its answer line (raw-line SHA-256) | `0ebc5c3875815be62f28654aca020be9ce79d0a6b6c07879089fd7eed5d91c1b` |
| `BOUNDED_B_READING.json` (file) | `e08876f76311d55f96a9d7d7aaa1be8ed94b0ec31ff7ca98494ab57200f0c363` |
| Codex A's brief | `cc9846ebac796a1cd2f49296aa1f267e3157a125e2dad3947c7242dff1277792` |
| Claude Q's stage-1 bindings | `cd484973a7e6e4f2dc55afb8f25c2b94a0c9ed1df01360068e7f3302fd0f6b68` |

**Non-claims:**
- This record carries no Lean build, proof check or measurement.
- Qualified domains: **NONE**.
