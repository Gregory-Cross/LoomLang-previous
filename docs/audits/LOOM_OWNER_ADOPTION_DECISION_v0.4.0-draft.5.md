# Loom owner adoption decision — Draft.5 / Batch A r2-final

**Decision: ADOPTED_BY_REFERENCE**  
Decision ID: `loom-owner-adoption-draft5-2026-09-07-01`  
Owner: Gregory Cross  
Decision date: 2026-09-07 (America/Chicago)

## 1. Actual owner decision

In the current Codex conversation, immediately following the source review and
recommendation to record adoption separately from routing and R1 closure, the
owner stated:

> I explicitly adopt it

This record transcribes that explicit owner decision. It is not an AI-generated
approval, cryptographic signature, independent implementation review, or Git
publication attestation. The adopted subject is the exact accepted Batch A
r2-final proposal below, including its coordinated Draft.5 package and bounded
disposition/triage decisions. No alternate package or later revision is selected.

## 2. Exact subject and one-way bindings

```json
{
  "schema": "loom.owner-adoption-decision.v1",
  "decision_id": "loom-owner-adoption-draft5-2026-09-07-01",
  "decision": "ADOPTED_BY_REFERENCE",
  "owner_identity": "Gregory Cross",
  "decision_date": "2026-09-07",
  "decision_timezone": "America/Chicago",
  "decision_source": "Owner message in this Codex conversation: I explicitly adopt it",
  "proposal_id": "loom-draft5-batch-a",
  "proposal_revision": "batch-a-r2",
  "delivery_revision": "batch-a-r2-final",
  "proposal_record": {
    "path": "docs/audits/LOOM_OWNER_ADOPTION_RECORD_v0.4.0-draft.5.md",
    "bytes": 34719,
    "sha256": "17d799f8e144d950c715e81c0d586525ec83d88e100a77fa9e0fab1e3a898830"
  },
  "delivery_archive": {
    "path": "C:/Users/gregg/Downloads/Loom-Batch-A-r2-final-review.zip",
    "bytes": 747143,
    "sha256": "e2c560bbfd2eb26be8352461fa89e05eac6619ca63bcd1b4b29eedec0fd71772"
  },
  "target": {
    "path": "docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md",
    "version": "0.4.0-draft.5",
    "parser_schema": "loom-requirement-sections-v2",
    "sha256": "8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b"
  },
  "adopted_planning_ledgers": [
    {
      "path": "docs/audits/LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv",
      "revision": "batch-a-r2",
      "sha256": "3ea616867e5adc80dbcf866a973fc74f864df30f139ff9c3a988a22a42a1aa99"
    },
    {
      "path": "docs/audits/LOOM_CONFORMANCE_ASSESSMENT_v0.4.0-draft.5.tsv",
      "revision": "batch-a-r2",
      "sha256": "8422bb77ac688daf4366436fc8c79df85839076a84c654d3473c202c46aa3b48"
    }
  ],
  "effective_boundary": "The explicit owner decision on 2026-09-07",
  "effective_scope": "Successor target selection, future development planning, and the bound conservative contract dispositions and initial conformance triage; existing frozen lanes excluded from reinterpretation",
  "routing_installation": "NOT_AUTHORIZED_NOT_INSTALLED",
  "implementation_authorization": "NONE_FROM_THIS_DECISION",
  "conformance_authority_granted": "NONE",
  "git_publication_authorization": "NONE"
}
```

This decision binds the unchanged proposal record; that record binds the full
12-entry coordinated path/size/hash inventory, base-plus-maintenance-delta
subject, reviewed plan, verifier identity, and immutable ledger snapshots.
The archive additionally supplies the accepted delivery and review evidence.
Neither the proposal nor the ledgers are edited to point back to this decision.
No containing commit, future tag, or self-referential content hash is asserted.

## 3. Effective authority and preserved boundaries

The selection takes effect at the owner's explicit decision for successor
planning and development direction. Within that scope it supersedes the older
v0.3.2 umbrella as the selected destination, and supersedes the selected files'
historical `PROPOSED`, `NOT adopted`, and `PENDING_OWNER_DECISION` labels. Their
bytes and historical status remain preserved; no Draft.6, renaming, or silent
mechanical promotion is performed.

Adoption is not operational installation. W0-A/W0-B routing installation remains
a separately authorized and verified task. Until then, any affected action
requiring missing, conflicting, or incomplete routing remains blocked. No mixed
package or silent fallback to older conflicting authority is permitted.

Existing frozen lanes retain their exact authority. In particular, R1 remains
under its existing I2-P-A/I2B contracts and accounting ceilings; this decision
neither expands its scope nor grants closure. No successor prerequisite is
silently added to R1-CLOSE. I3, production V5 publication, UsageLinearity,
target/backend reopening, and release claims still require their own gates and
explicit authorization.

The adopted scope retains the reviewed distinctions:

- Local static algebra belongs to the Public Language direction.
- Complete runtime dictionaries are separately gated; global/Lean authority is
  separate, and ordinary callable obligations remain applicable independently.
- Foundation is a narrower owner-pinned claim. Its exact subset and thresholds
  must be fixed at the owning gate before release-test selection.
- Conditional capabilities are not activated by this decision.

## 4. Dispositions and conformance are planning decisions

The 18 disposition rows and 205 assessment rows covering 185 requirements are
adopted as the exact conservative planning/triage snapshots, not as proven
implementation facts. Source-dependent observations remain pending independent
source adjudication. D08/D09/D11 retain their proposed successor migration
boundaries as the operative minimum: affected consumers remain blocked until
the required amendments/reconciliation and evidence are independently established.
A later relaxation or replacement requires a newly identified ledger revision
and review.

All assessment outcomes remain `NOT_RUN`; all generated migration statuses
remain `REVALIDATION_REQUIRED`. No evidence reuse or successor conformance pass
is granted. Historical approval-reference cells stay blank in the immutable
triage snapshots; this separate decision is their owner planning-approval
reference. Future evidence decisions require separate identified records.

Status-only reconciliation uses versioned successor overlays/addenda; frozen
contracts are not rewritten in place. Adoption does not accept every current
source observation as true or repair any implementation mismatch.

## 5. Recording checks and limits

Recording context: repository `C:/Users/gregg/Loom-release-repair`, branch
`codex/w1-cm-t-r2`, HEAD `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
This is contextual HEAD, not a claim that this decision is contained in that
commit. The existing worktree is dirty.

The recording checks verify the exact ZIP, its 65 manifest-covered entries,
the proposal and ledger bytes, all 12 coordinated inventory inputs, decision
bindings, and preservation of pre-existing work and the real index.
Documentary checks are not compiler or independent-review results.

The `rust-change-gates` planner has no `successor-docs/edit` profile and returns
`BLOCKED` for that request. Its policy is not changed or bypassed to manufacture
a compiler gate result; bounded document/hash/preservation checks are used for
this documentary decision. No Cargo matrix, compiler repair, routing change,
commit, push, tag, or new review package is authorized or performed here.

Only this separate decision record is added. The accepted proposal, target,
roadmap, tables, evidence tools, frozen contracts, compiler files, and earlier
archive remain unchanged. The next separately authorized task is bounded
W0-A/W0-B routing installation; R1 closure remains an independent work item.
