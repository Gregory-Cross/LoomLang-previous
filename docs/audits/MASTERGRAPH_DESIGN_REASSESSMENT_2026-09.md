# MasterGraph design reassessment

9 September 2026 · Initial assessment and proposed design decisions

The recommendation is to review MasterGraph now, concentrating on the validation,
identity, transaction, and query boundaries needed by the next language profiles.
Retain the useful MG1–MG4 foundations and revise the parts whose pilot shape would
make broader use fragile. There is enough concrete source evidence to justify
that review; a wholesale replacement or a new database has no demonstrated need.

This is a design assessment, not an adopted semantic amendment or a repair report.
The observations below come from static source inspection. Proposed negative tests
and performance measurements have not run. Implementation continues to follow its
existing contracts and gates.

## 1. What has changed since the original design

MasterGraph is no longer only the original mathematical-database sketch. The
[W0-C integration record](MASTERGRAPH_W0C_INTEGRATION.md) describes 24 semantic
commits imported into the compiler checkout. The current Git history records
model and checked-evidence development on 28 July 2026, followed by extensions,
reducts, and the controlled Bool Monoid example on 29 July. The final integration
commit for this sequence is `503889b`.

There are now three relevant layers of history:

| Layer | What it supplies | How to read it |
| --- | --- | --- |
| Older `docs/specifications` material | Motivation, examples, and the earlier graph/pipeline vision | Historical design and presentation material |
| Schema/storage v1.2 and implemented MG1–MG4 | Stable identity, canonical bytes, snapshots, transactions, and controlled algebra/evidence examples | A working but deliberately narrow predecessor substrate |
| Foundation-1-R1 schema/storage and local-algebra addenda | Partial operations, exact domains, contexts, finite interpretation, certification, realization, and use applicability | Routed documentary successor design; production implementation remains separately gated |

The base schema still says the crate is a placeholder and its graph alias is `()`.
That description is stale: [snapshot.rs](../../tools/master_graph_types/src/snapshot.rs)
defines `Graph = MasterGraphSnapshot`. Legacy `Dummy` compatibility exports remain
in [lib.rs](../../tools/master_graph_types/src/lib.rs), alongside the implemented
modules. This mixed presentation can easily make the design appear unchanged.

The W0-C record's 67 passing MasterGraph tests are historical integration evidence.
They are not a fresh test run for this assessment or evidence that every later
schema facility exists.

## 2. Organize the design around five responsibilities

The public explanation can describe MasterGraph as a semantic knowledge graph.
The implementation should give its distinct responsibilities explicit interfaces:

| Responsibility | Owns | Consumers |
| --- | --- | --- |
| Semantic records and identity | Declarations, theory presentations, contexts, interpretations, exact semantic dependencies | Local compiler semantics and global knowledge |
| Checked authorization | Evidence, checker/policy applicability, admitted model claims, realized operations, valid uses | Queries, model selection, specialization, transformations |
| Immutable storage and transactions | Record lifetime, private staging, canonical persistence, atomic publication | Readers and writers of supported profiles |
| Queries, indexes, and compiler overlays | Lookup, candidate selection, support policy, complete dependency views | Local resolution first; global resolution/import later |
| Explanation and diagnostics | Read-only accounts of subjects, obligations, evidence, policy, and outcomes | Developers, reviewers, future UI tools |

These are ownership boundaries, not a demand for five new crates or five databases.
The schema already distinguishes many of them. The improvement is to carry those
distinctions consistently through construction, persistence, and public APIs.

A compiler-local overlay should reuse the semantic identity machinery without
requiring every local declaration to be published into a global graph. Physical
compiler storage remains a separate concern under TARGET-STORE-001.

## 3. Foundations worth retaining

The identity design distinguishes declarations from normalized content, uses
structured provenance, and gives owned members and recursive declaration groups
explicit identities. It avoids using arena positions or machine layouts as
mathematical identity. Existing encoding domains and bytes provide compatibility
anchors worth preserving.

Transactions publish an immutable `Arc<MasterGraphSnapshot>` after validation and
check the expected base root and artifact hash. Existing readers keep their
snapshot. Typed theory, model, extension, and monoid validation reconstructs
records and derived relationships. The controlled Boolean evidence checker binds
the actual subject and compares complete tables and replay results.

The semantic crate is also isolated from target layouts, native execution, and
Lean process invocation. Support and resolution overlays have their own roots.
These choices support the current target well and should be evaluated component
by component before any replacement.

## 4. Findings and design improvements

### MGR-01 — Give “validated” one explicit meaning at each boundary

**Observed:** `MasterGraphSnapshot` exposes public fields and derives
`Deserialize`. In `snapshot.rs:526`, snapshot validation checks generic declaration
and content hashes, reconstructed indexes, roots, and typed bundle validators.
The generic record loop at lines 565–575 hashes declaration and content byte
strings separately. It does not decode them there to establish that the declaration
encoding binds the supplied content and its exact dependencies. Group-member
checking at lines 1172–1193 derives keys using the supplied member list; it does
not recover membership by decoding the group's canonical bytes.

The typed bundle reconstruction is stronger. A single API label should not hide
that difference in guarantees. Hash consistency establishes byte integrity, but
does not alone establish the semantic relation between independently supplied
fields.

**Proposed decision:** distinguish raw decoded records, structurally validated
records, and live checked authority in the successor API. Use a private constructor
or sealed wrapper for the exact guarantee a consumer requires. Specify whether
the generic record lane stores opaque identity material or admitted semantic
content. If opaque, its consumers must not infer semantic admission. If admitted,
independent decoding must reconstruct content binding, dependencies, and group
membership before publication.

**Acceptance evidence:** consistently rehash a mismatched declaration/content
pair, alter group membership, and introduce an unresolved external group reference.
Test every admitted build/load/publication entry point. Raw deserialization must
not construct model certification or executable authority.

**Timing:** resolve the contract before W2-ID persistence. Source consequences
remain review findings pending these probes; this assessment does not claim a
demonstrated production exploit.

### MGR-02 — Specify identity dependencies and reference lifetime together

**Observed:** the existing code already separates model core identity from evidence.
The successor's S-01/S-03/S-05 and ST-02/ST-03 require exact owner, kind, version,
content, and lifetime bindings, but the persistent successor encoding is deferred.

**Proposed decision:** adopt a field-dependency matrix for each new identity family.
Distinguish changes to mathematical content, declaration provenance, authorization,
snapshot inventory, and execution provenance. A display label can be irrelevant
to one identity while a qualified declaration name is significant to another.
There is no universal rename rule.

| Change | Relationship that must be specified |
| --- | --- |
| Display label only | Which declared identities exclude it |
| Declaration owner or qualified origin | Which declaration and dependent references change |
| Model interpretation or selected operation | Which semantic subject and specialization change |
| Evidence, checker, trust policy, or live domain fact | Which authorization or use applicability changes |
| Record inventory or serialized evidence | Which snapshot/artifact root changes, even if model meaning is unchanged |

A whole knowledge-snapshot root may legitimately change when its evidence inventory
changes. That does not require the mathematical model's content identity to change.
Documenting both avoids treating every root as the same kind of “semantic hash.”

References should be checked against their snapshot or transaction and expected
kind, owner, and version. Any compact representation needs a complete resolution
and lifetime contract before it substitutes for retained bytes.

**Acceptance evidence:** independent field-edit vectors; wrong-kind, wrong-owner,
foreign, and stale references; equal digest with unequal content; old/new decoding
and explicit migration/rejection vectors.

**Timing:** W2-ID encoding contract, with evidence applicability enforced by the
W2-ALG/W2-GEN consumers. This develops an existing requirement rather than granting
identity construction the power to certify models.

### MGR-03 — Resolve a transaction's dependent records as one private view

**Observed:** `transaction.rs::validate_locally` builds staged theories, then
validates staged models and extensions against `self.base.theory_bundles`.
The locally built theories are not supplied to those validations. Canonicalization
also processes staged monoids before staged extensions. The code therefore does
not provide a general base-plus-staged dependency view for those record families.

**Proposed decision:** define which related records a supported transaction must
accept together. For those families, build one transaction-private resolved view
of base and staged declarations, assign temporary typed references, validate the
whole dependency closure, and publish once. Preserve explicit recursive
group/member rules. The required behavior should not depend on the order in which
callers add records.

**Acceptance evidence:** stage a new theory and its model together, then an
inclusion and its dependent child records. Permute insertion order. Either the
supported batch publishes atomically or an explicit profile restriction rejects
it. Inject failure between each preparation stage and verify the previous snapshot
and indexes survive.

**Timing:** establish the transaction requirement before W2-ID API design; implement
the needed record families at their owning W2 gates. Broader import batching belongs
to W4-MG-BRIDGE and the controlled importer work.

### MGR-04 — Keep profile-specific mathematics out of the generic storage skeleton

**Observed:** the snapshot owns `bool_monoid_bundles`, and transactions, roots,
serialization, edges, and query methods have dedicated Bool Monoid branches.
`model.rs::ValueSpaceKind` contains only Bool; current totality/effect/computability
variants also describe the narrow pilot. This is useful testbed code, but repeating
that pattern for every new algebra would spread storage changes across many paths.

**Proposed decision:** give the selected successor profile common theory,
interpretation, obligation, and admission records, with explicit finite profile
validators. Keep Boolean tables and their known answers in fixtures and supported
checking methods. Separate the small stable identity machinery from profile
admission APIs, initially through modules if that is sufficient.

The admitted profiles should remain explicit and closed. A generic extension hook
that accepts a caller's success flag would defeat the purpose. The full long-term
ontology need not be implemented to support the five selected finite examples.

**Acceptance evidence:** represent F01–F05 through the same supported record
families, retain separate certification and realization, and reject unsupported
records. Preserve v1.2 bytes and tests under their original version; do not
reinterpret old evidence as successor `FiniteExact`.

**Timing:** settle shapes before W2-ID; implement model checking and realization
under W2-ALG. Compatibility and migration need explicit component dispositions.

### MGR-05 — Make resource limits belong to the whole operation

**Observed:** the existing code has useful byte, sequence, depth, and staging
limits. Snapshot decoding allocates vectors from a decoded count; staging pushes
inputs before checking its totals. Several extension/build/validation calls reuse
copies of the same limit configuration. That is not an implementation of ST-04's
single aggregate resource attempt.

**Proposed decision:** before successor persistence, specify pre-allocation checks,
decoder depth, retained and temporary memory, comparisons, canonical bytes,
valuation work, and child reservations under one operation-owned budget. Separate
permission to continue from the mathematical outcome being computed.

**Acceptance evidence:** short payloads declaring large lengths, deep structures,
overflowing counters, and nested child work must stop before the affected resource
event. Exhaustion leaves the prior authority intact and is reported as interruption
or admission failure, never a false mathematical proposition.

**Timing:** ST-04 and the W2-ID decoder contract; the selected implementation's
capacity work belongs to A0-CAPACITY. No numeric threshold is invented here.

### MGR-06 — Seal policy overlays and give typed queries consistent coverage

**Observed:** `ResolutionPolicyOverlay::new` sorts selectors but does not reject
duplicate scope/theory/sort selectors. Resolution uses the first matching record.
Public overlay fields and deserialization permit construction outside the intended
constructor, while the resolver checks the snapshot root without recomputing the
overlay root. Support-record deduplication operates on whole records and can retain
conflicting dispositions for one model.

The generic snapshot indexes cover generic declaration records. Typed lookup
methods scan bundles, and some resolution paths inspect only ordinary theory/model
bundles even though snapshot lookups also expose monoid models. This raises a
coverage question before it establishes a performance problem.

**Proposed decision:** use validated immutable overlays, reject duplicate selectors
or define a single explicit merge rule, include the selected capability version,
and bind queries to current snapshot/policy authority. Provide one typed query
interface for each supported family. Derived indexes may accelerate it after
their result sets are checked against authoritative records.

**Acceptance evidence:** conflicting and duplicate policy records, selector
permutations, tampered roots, stale snapshots, and ordinary/extension-model lookup
coverage. Selection must not change with insertion order, and unsupported capability
must be distinguished from absence or ambiguity.

**Timing:** before the first consumer reuses these overlays. That may be W2-ALG
for local selection; W4-MG-BRIDGE owns later global integration. Deferring the
global bridge does not justify reusing an insufficient local boundary.

### MGR-07 — Offer explanations through a stable read-only view

**Observed:** `diagnostic_json` serializes internal snapshot structure, while many
queries expose compact errors or `Option`. There is no general user-facing object
explaining the exact selected subject, obligations, checking method, assumptions,
dependencies, and permitted consumers.

**Proposed decision:** provide a small textual/explanation data interface derived
from checked records. Begin with “why was this model selected?” and “why was this
operation unavailable?” Include unresolved links honestly. Internal JSON should
not accidentally become a permanent public wire format.

**Acceptance evidence:** explanation contents agree with the underlying selected
snapshot and policy; candidate, certified, executable, unsupported, ambiguous,
rejected, and interrupted states remain distinguishable. Reading an explanation
performs no semantic mutation and creates no additional certification.

**Timing:** after its underlying records and query contracts exist. This is an
optional diagnostics consumer, with no new gate or preview prerequisite. The
[language/compiler guide](../guide/LOOM_LANGUAGE_AND_COMPILER_GUIDE.md) supplies
the introductory vocabulary now.

### MGR-08 — Measure reconstruction before selecting new storage

**Observed:** snapshot extension validates existing content, clones or rebuilds
bundles, reinstalls related structures, and validates again. Each staged addition
also checks the staged collections. These are concrete sources of repeated work;
their impact on intended workloads has not been measured in this assessment.

**Proposed experiment:** measure transaction size, affected dependency closure,
validation replay, lookup count, canonical-byte volume, and peak live storage.
Compare the existing implementation with the smallest compatible improvement:
one preparation view, indexed typed lookup, or shared immutable chunks. Consider
incremental validation only after complete invalidation dependencies are explicit.

**Acceptance evidence:** identical admitted results and rejection behavior, cold
and warm costs, deletion/invalidation cases, collision cases, and old-reader
lifetime under publication. Any new canonical grammar needs a new version and
semantic comparison/migration tests.

**Timing:** A0-CAPACITY before a selected M-STORE/M-REUSE mechanism. A general graph
database, Salsa integration, generic ECS, or universal content store is not selected
by this assessment.

## 5. Proposed next design packet

Prepare a single bounded contract packet before successor persistence, with four
concrete outputs:

1. A coverage/disposition map from implemented MG1–MG4 records to the selected
   successor records, including legacy compatibility exports and the stale status
   descriptions.
2. The identity dependency matrix, exact encoding contract, reference lifetime,
   and raw-versus-validated construction boundaries from MGR-01/MGR-02/MGR-05.
3. Supported same-transaction dependency rules and the common profile record
   shapes from MGR-03/MGR-04.
4. A small proposed probe inventory for the suspected generic-validation and
   overlay weaknesses, with exact entry points and expected outcomes.

This packet makes an owner/reviewer decision concrete without moving a compiler
gate. Preserve existing versioned bytes; decide RETAIN/ADAPT/REPLACE/DEFER per
component. Any confirmed defect affecting a present consumer should receive its
own bounded repair, rather than waiting for a broader schema redesign.

Consumer-specific packets can add overlay/query coverage, the explanation interface,
and measured storage improvements as their actual consumers require them. The
current W1-SIG/Q2 repair and compiler phase sequence remain separately governed.

## 6. Documentation recommendation

Use three complementary documents: a readable language/compiler guide, the precise
target and derived contracts, and a dated implementation/evidence ledger. A public
reader should be able to follow values, programs, algebra, compilation, and delivery
without learning the internal gate vocabulary first. Technical review still needs
those exact obligations and source bindings.

The new guide uses the older specifications' helpful progression and examples,
but checks its meaning against the current target and documentary addenda. Future
editing should keep the guide's reading map synchronized with those sources.
Adoption history and execution receipts belong in their technical companions.

## 7. Inspection scope and reproducibility

Checkout: `C:/Users/gregg/Loom-release-repair`.
HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
Git index SHA-256: `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`.
Existing working-tree changes were present. No Rust test, benchmark, semantic
probe, source edit, adoption, or production migration was performed for this assessment.

| Input | SHA-256 |
| --- | --- |
| `tools/master_graph_types/src/snapshot.rs` | `bb02cda39d56fc8803db122c2c3c73356b92daa4a2b348ac1b823f24fd37605c` |
| `tools/master_graph_types/src/transaction.rs` | `83d615e53fe31f405e279f4e54168c15decc87510e18d676c69f44cbad5e6b06` |
| `tools/master_graph_types/src/overlay.rs` | `cb790b927ea407b35050e358282b2c5af2b2ae5ad23c8c3adbc34a4c00d2309e` |
| `tools/master_graph_types/src/model.rs` | `d1759b7d6b5186f1b9d744616245154905fe956e83bf89cbca888e9dea0a419c` |
| `tools/master_graph_types/src/canonical.rs` | `08d43d64c8553c2dd5dd93e232a14227c193adda4f61fe285c5f47e061fd6dea` |
| Base schema v1.2 (`mastergraph-schema-v1.md`) | `60a8672e1556653b85a6437eeba5cff9d8e19cf0f303e5bbde8e5f5bdb9a5ad9` |
| Base storage v1.2 (`mastergraph-storage-v1.md`) | `16e7d8197e21e2b19188f88e7a28cab2e4dd7dcde7e453837317f7845f3e4c66` |
| Successor schema proposal.1 | `1ca063cb2b33146953418265f04d5cf57d1a6db67bdf8b75e3e81bded1b755ca` |
| Successor storage proposal.1 | `ba2368ebff1c16f5d0ce8b75cb10bf0bc04f56f3cff77241de8be9ff7c6da38d` |
| Target v0.5.0-review.2 | `bcff14deaec6fe81cd6391e0d2369a2576c1b65b988787bdcf1e909be4fbc66b` |
| Foundation authority route | `9d0b7610d88ca5d8c72c6f5614fa0d01d6257acc2bcc545a3ecd11758b708eab` |

The 23-file `tools/master_graph_types` inventory has SHA-256
`2626f9eb42dce503deb64e029982a9fa34bf3249c917e01c95a23184834627fa`.
Recipe: sort `rg --files tools/master_graph_types` with PowerShell `Sort-Object`;
encode each returned path, a tab, and its lowercase SHA-256; join with LF and one
final LF; hash UTF-8 without a BOM. Paths retain the separator spelling returned
by that command on this Windows checkout.

The exact [Foundation authority route](LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json)
selects documentary successor authority, with `implementation_authorized=false`,
no conformance claim, and no old-evidence transfer. Preserved documents' internal
proposal wording must be interpreted with that scoped adoption record.
