# Explicit compatibility relocation check

Status: implemented correspondence tool and candidate paired procedure;
**procedure selection and exact-result acceptance remain outstanding**.
This is the first bounded tooling slice of the September 11 living roadmap.
It does not rewrite the frozen manifest, restore deleted paths, install aliases,
change Foundation routing, adopt newer prose or complete R1-CLOSE.

## Selected inputs and result

The [mapping](../audits/LOOM_COMPATIBILITY_RELOCATIONS_v1.json) pins predecessor
commit `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, the exact original
`docs/requirements.toml`, and the raw whole-document bytes of three relocated
files. Its independently supplied selection digest is:

`48050e8dc59085914d35a2125facf11b0cb8795250a201e4161258981d5a7a2d`

The manifest digest is
`3d0407ae62cf6a71a3eb2f9f3b9d2d0e6460b1ff7fc63bebc4c91b13013244db`.
The original manifest has 240 requirement records. This mapping covers exactly
101 requirement IDs, three documents and 34 distinct original full references:

| Original directory → current directory | File | Requirement IDs | Distinct anchors |
|---|---|---:|---:|
| `docs/specfications/` → `docs/specifications/` | `02_core_semantics.md` | 3 | 2 |
| same | `03_structure_relation.md` | 3 | 2 |
| same | `06_optimization.md` | 95 | 30 |

Each row binds `(requirement ID, original path#anchor, destination path#anchor)`.
Several different IDs legitimately share an anchor. Counts alone, a matching
heading, or a replacement paragraph are insufficient: original and destination
whole-document bytes must match exactly, including line endings and uncited text.
The tool also enumerates every currently missing original reference, failing if
any is unmapped. It does **not** validate the semantics, anchors or conformance of
the other 139 records, nor markers, test inventory or architecture rules.

## Run explicitly

From the actual checkout, with an available Python 3.11+ interpreter:

```text
python -B tools/verify_loom_compatibility_relocations.py --repo . --mapping docs/audits/LOOM_COMPATIBILITY_RELOCATIONS_v1.json --expected-mapping-sha256 48050e8dc59085914d35a2125facf11b0cb8795250a201e4161258981d5a7a2d
python -B -m unittest discover -s tools/tests -p test_loom_compatibility_relocations.py -v
```

The interpreter command above is illustrative; this task's receipts identify the
actual absolute interpreter. Git is used read-only to resolve the exact pinned
original blobs, never floating `HEAD` or a fallback revision. Missing objects fail.
Choose the expected digest from a reviewed source-bound instruction, not by
automatically hashing whatever mapping happens to be supplied. Changing both a
mapping and its expected digest selects a different input; it is not approval.

Exit 0 emits `RELOCATION_CORRESPONDENCE_VERIFIED`, exact input digests and the
full missing-reference identity list, with `authority=CORRESPONDENCE_ONLY`,
`legacy_gate_replaced=false` and `independent_acceptance=false`. Malformed,
unselected, mismatched, incomplete or unavailable inputs fail closed. The checker
does not modify source. Lexical path validation, exact path spelling and resolved
containment checks prevent ordinary path aliases/escapes; this is a local
point-in-time check, not a race-proof filesystem sandbox or an authenticated
reviewer signature. Keep the checkout quiescent and bind checked bytes in receipts.

The focused tests include shared anchors, equal-count substitutions, swapped IDs,
wrong existing anchors, whole-document/line-ending drift, duplicate JSON keys,
incorrect baselines, missing objects, path spellings and a mocked resolved-path
escape that proves rejection before reading. The latter is not a real junction
or concurrent-filesystem attack test. No compiler behavior or resource policy
changes in this slice, and no new full Rust matrix is claimed.

## Paired R1-CLOSE verification procedure

**September 12 disposition:** the owner accepted R1-CLOSE, selecting the exact
reviewed procedure/result identified in the
[owner record](../audits/LOOM_R1_CLOSE_OWNER_ACCEPTANCE_2026-09-12.md).
The legacy nonzero and historical candidate/pending fields remain unchanged.
Descriptions below of the candidate workflow do not imply this owner act is
still missing or select the procedure for another consumer.

The September 11 review accepts the scan repair, not a synthetic successful
legacy invocation. `tools/verify_loom_r1_compatibility.py` is the bounded candidate
procedure for the affected **R1-CLOSE manifest-check obligation**. It is not a
sixtieth registry gate, a general compatibility mode, or new semantic authority.

The procedure takes an externally pinned subject manifest, builds the unchanged
legacy executable with the selected offline/locked toolchain into a fresh target,
runs the pinned relocation checker and that executable with an explicit Python
interpreter, and checks source/HEAD/index identity between operations. The receipt
binds parser, checker, mapping, predecessor, source, actual executable, interpreter,
commands and complete raw output hashes. The expected diagnostic multiset is
derived from the checked correspondence; no literal tolerated error count governs
acceptance. Unknown lines, extra errors, changed roots, different source subjects,
unavailable baseline inputs or any unexpected execution outcome reject.

The success predicate is exactly: relocation correspondence succeeds; the legacy
process completes with exit 1; its complete diagnostic multiset equals the current
mapped missing-reference multiset; no other output/error occurs. The supported
case has nonempty missing references. Restored original paths resulting in no
missing references require a scoped procedure update rather than fallback.

Machine-readable results retain `legacy_result=EXPECTED_NONZERO`,
`relocation_result=VERIFIED`, `reconciliation_result=EXACT_MATCH` and
`technical_composition_result=SATISFIED_BY_COMPOSITION`. Until selected and its
exact result accepted, `obligation_result=PENDING_OWNER_SELECTION_AND_ACCEPTANCE`.
Process exit 0 establishes this candidate computation, not independent approval.

Example invocation (use the actual absolute interpreter and selected digest):

```text
python -B tools/verify_loom_r1_compatibility.py --repo <checkout> --subject <external-subject.json> --expected-subject-sha256 <selected-digest> --artifact-dir <fresh-external-directory>
python -B -m unittest discover -s tools/tests -p test_loom_r1_compatibility.py -v
```

The selection-ready subject and execution receipts belong to the external
`r1-closure-procedure-2026-09-11` checkpoint. Owner decision to prepare:
**select that exact pinned paired procedure/result for R1-CLOSE only, retaining
all other manifest and authority obligations; record the underlying legacy exit
as nonzero.** Other consumers require separate selection. This text prepares the
decision; it does not assert that the owner has already made it.

The legacy checker still owns the other requirements, markers, inventories,
waivers, architecture, conformance and authority checks. Relocation supplies only
the missing correspondence. Neither the frozen manifest nor default gate changes.
The default Python launch limitation remains separately reported; global
permissions, aliases and the frozen checker are not changed.

Reusable accepted-status procedures must use unconditional fail-closed predicates,
not Python `assert`. Their negative controls must reject under `-O` (and here
`-OO`). Historical disposable self-check scripts remain immutable; this is not a
repository-wide cleanup or a claim their correctly reconciled runs were invalid.

## Retained selection requirements and limits

The mandatory legacy `xtask spec-check manifest` remains unchanged and fails on
the 101 exact old references. A successful standalone correspondence check does
not waive that result. An accepted paired procedure must explicitly select this
mapping and retain all other manifest checks and authority checks; it must
reconcile the exact failure identities/categories, not tolerate an error count.
Do not call this tool `spec-check resolved` or route the default check through it.

Pure relocation and semantic replacement are separate decisions. If predecessor
and destination whole-document bytes differ, this narrow tool rejects; that
alone does not classify the difference as semantic. A semantic replacement
requires explicit requirement-level disposition, not a relaxed hash check.
The source-bound review and exact owner selection are now recorded for R1-CLOSE
only. The current default/Foundation pins stay fixed; this scoped composition
does not rewrite them or authorize a general compatibility migration.

## Constraint on future relocation mechanisms

This version verifies the narrower whole-document, one-destination case; it does
not define relocation in general as a one-to-one path alias. A future mechanism
may represent a block split across locations or unchanged blocks consolidated
into one location, but must recover the exact old governing-content closure,
including dependency and applicability bindings, and bind every successor block.
Physical rearrangement alone is not semantic succession; changed governing
content or meaning requires explicit migration/adoption authority. Dependency or
applicability changes cannot be excused by matching isolated block text.

No split/merge implementation or new gate is added in the current 101-reference
repair. Such inputs are unsupported by this version, not automatically semantic
successors merely because its whole-document equality test cannot represent them.
