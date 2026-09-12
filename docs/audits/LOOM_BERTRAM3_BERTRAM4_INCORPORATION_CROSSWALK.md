# Loom Bertram3/Bertram4 incorporation crosswalk

**Status:** proposed traceability and acceptance-planning note; not adopted
authority, implementation evidence, test evidence, gate completion, or permission
to change source, routing, frozen contracts, or current repair scope.

**Scope:** bounded incorporation of the Bertram3/Bertram4 recovery implications
into the existing Foundation-1-R1 local-static-algebra direction. This note does
not reopen the architecture. If this note conflicts with routed authority, the
routed authority controls.

## Bound inputs

| Input | SHA-256 | Use here |
| --- | --- | --- |
| `LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER(1).md` | `e214fe042412e52c56f4bd3c3e918b133f175818b1ff71c46071abfd38a508f5` | Historical recovery record, including RC-073--RC-122; not present authority |
| `BERTRAM4_NEAR_TERM_DESIGN_IMPLICATIONS.md` | `e769c9f6738c3bf9af11719cd46b06e76ded2f907c229e1fb3cc443a470c8425` | Reviewer proposal being cross-walked; not present authority |
| `docs/compiler/LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md` | `33e809537aca9376ad02854e79ec313152f465f52548d47c620c3eb468b28928` | Routed Foundation-1-R1 documentary execution contract |
| `docs/compiler/mastergraph-schema-v1.3-local-algebra-proposal.1.md` | `1ca063cb2b33146953418265f04d5cf57d1a6db67bdf8b75e3e81bded1b755ca` | Routed Foundation-1-R1 documentary schema contract |
| `docs/compiler/mastergraph-storage-v1.3-local-algebra-proposal.1.md` | `ba2368ebff1c16f5d0ce8b75cb10bf0bc04f56f3cff77241de8be9ff7c6da38d` | Routed Foundation-1-R1 documentary storage contract |
| `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md` | `bcff14deaec6fe81cd6391e0d2369a2576c1b65b988787bdcf1e909be4fbc66b` | Current target meaning |
| `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md` | `73e5fc0bd9bc28a9381a9f8a0ad1130e55c78274205d9e4a5454fe537fa68704` | Current sequencing and stop rules |
| `docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv` | `c831834409e2958f12fcfad97b63f04e6d0b249bc2aa6e5249849f0bc3a83284` | Existing gate ownership |
| `docs/audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json` | `9d0b7610d88ca5d8c72c6f5614fa0d01d6257acc2bcc545a3ecd11758b708eab` | Exact Foundation-1-R1 routing |

The three supplied Foundation documents are exact byte matches for the routed
repository copies above. The route binds them as
`DOCUMENTARY_SUCCESSOR_AUTHORITY_ONLY`; their internal `PROPOSED, NOT ADOPTED`
status remains, `implementation_authorized` remains false, no conformance or gate
completion is claimed, and they are not replaced or edited by this pass.

## Coverage dispositions

`ALREADY_COVERED` means the controlling rule is already explicit; it does not
claim that production code or a required test exists. `TEST_OR_IMPLEMENTATION_DETAIL_NEEDED`
means the architecture is already selected but a falsifying control or concrete
boundary still belongs in the named future work. `PROPOSED_NORMATIVE_DELTA` is
reserved here for one narrow identity-dependency clarification.
`DEFERRED_RESEARCH` preserves the direction without making it a current
prerequisite.

| Historical reference / implication | Current controlling clause | Coverage disposition | Concrete acceptance test or implementation detail | Owning existing gate | Trigger |
| --- | --- | --- | --- | --- | --- |
| RC-083--RC-090, RC-108--RC-110: metadata, names, tags, mock imports, build output and receipts are not checked authority | LA-01, LA-06, LA-10, LA-12 (especially LA-T15/LA-T17); schema S-02; storage ST-01/ST-03; TARGET-ENTITY-007, TARGET-CHECK-001--003 and TARGET-DIAG-004 | `TEST_OR_IMPLEMENTATION_DETAIL_NEEDED` | At the real admission constructor, reject unchanged metadata attached to a modified subject, wrong model/operation/context evidence, unsupported method identity, fake success flags, receipt-only reload, and an incomplete obligation inventory. The test must reach the checked constructor; tag parsing or fixture construction alone does not count. | W2-ALG; W2-GEN only for a consuming specialization | Before the first model-admission or evidence-erasure API is accepted |
| RC-087: a lawful operation can still be the wrong realization of the selected operation | LA-09; schema S-02 `CheckedOperationRealization`; TARGET-ENTITY-006, TARGET-ALG-002--004 and TARGET-CHECK-008 | `TEST_OR_IMPLEMENTATION_DETAIL_NEEDED` | Keep a correctly certified BoolAnd model, replace only its selected executable behavior with BoolOr, and require rejection at the real code/table realization comparison. Separately test zero-argument `one()` against the exact selected unit and preserve F05's False-only application domain even if a body can return True on both inputs. | W2-ALG for realization; W2-GEN for executable consumption | Specify in A07/LA-09 acceptance planning before a realization mechanism is chosen; execute when that mechanism exists |
| RC-095--RC-096, RC-109, RC-116: semantic identity, body/presentation identity and evidence applicability have different dependency inputs | LA-03, LA-04, LA-08, LA-10, LA-14; schema S-01, S-03, S-05; storage ST-01--ST-03; TARGET-GEN-008, TARGET-MG-004, TARGET-MG-007, TARGET-CHECK-001--002 and TARGET-STORE-001 | `PROPOSED_NORMATIVE_DELTA` | Each persistent identity family must declare included semantic dependencies and excluded presentation fields. A display-label-only change may preserve an identity only under that declared grammar. Owner, declaration, model, operation, exact domain/context/substitution, or other meaning-changing changes invalidate every dependent identity or authorization. Do not assume universal rename invariance, and do not merge result/subject identity with evidence applicability. | W2-ID for identity encodings; W2-ALG/W2-GEN for applicability consumers | Close before any W2-ID persistent encoding or migration is implemented |
| RC-097--RC-102: relation semantics, functionality, injectivity, converse and physical indexes are distinct | LA-05, LA-10, LA-13; schema S-02/S-04; storage ST-01, ST-02, ST-05; TARGET-ENTITY-004 and TARGET-STORE-001--002 | `ALREADY_COVERED` | When a relation form or store is actually selected, include a nonfunctional relation, a converse that is not single-valued, digest-collision/full-content comparison, and failure between private forward/reverse index construction. The old snapshot must survive and no staged index may publish. No `HashRelation` representation is selected here. | W2-ALG for admitted relation meaning; W7-COLLECTIONS or M-STORE for a selected physical store | Only when the corresponding relation form or storage experiment enters an authorized profile |
| RC-079--RC-080: an optional optimizer failure after mutation must retain the exact validated predecessor | TARGET-SEM-010, TARGET-PIPE-011, TARGET-PIPE-018, TARGET-OPT-004 and TARGET-CHECK-008; roadmap Wave-1 obligations; registry W1-O0/W1-OPT distinction | `TEST_OR_IMPLEMENTATION_DETAIL_NEEDED` | Inject failure after mutation of the actual private candidate boundary. Verify the exact validated predecessor remains available and no candidate, stale authorization, partial result, or successor is published. Distinguish disabled search, no accepted improvement, rejected candidate, resource interruption, and accepted transformation. | W1-OPT, not W1-O0 | Before the first mutating optional candidate path is admitted |
| RC-089, RC-091, RC-095--RC-096: read-only explanation and dependency navigation | LA-06, LA-08, LA-10; schema S-02/S-03; TARGET-MG-004, TARGET-DIAG-001 and TARGET-CHECK-001 | `DEFERRED_RESEARCH` | If selected, render an existing authority's exact subject, obligations, method, assumptions, dependencies and applicable consumers. The view is derived and read-only: it mints no truth, edits no evidence, and is never an execution prerequisite. Snapshot/occurrence focus and write-through editing require separate validation contracts. | W2-ALG supplies records; no new gate for an optional diagnostics consumer | Only after the underlying authority records exist and an explanation consumer is separately authorized |
| RC-103--RC-107: explicit absence and carrier fidelity in future maps/sets | LA-04/LA-05; schema S-01; registry W7-COLLECTIONS | `DEFERRED_RESEARCH` | Future collection tests distinguish absent from stored zero, reject full-table probe exhaustion, preserve entries across rehash, and bind equality/order/model authority. Pure algorithms require an explicit representation bridge. | W7-COLLECTIONS | If persistent collections enter the extended profile |
| RC-112--RC-118: multiple semantic views, importers and alternate emitters | LA-01/LA-10; schema S-03; TARGET-MG-007 and the Lean/import boundaries | `DEFERRED_RESEARCH` | Preserve unsupported content or reject it under an explicit importer profile; never infer semantic equivalence from a filename/family tag. A routing regression may cover the historical Stack/Imperative mismatch. No new Logos/Weft frontend or ATLAS requirement is created. | W4-LI1--W4-LI5 for Lean; W6-AOT for an alternate artifact path | Only after a particular importer or emitter is separately authorized |
| RC-119--RC-122: human-guided search, games and distributed reasoning | TARGET-CHECK-008 future fixed-instance boundary; research ledger | `DEFERRED_RESEARCH` | A future experiment must separate exact instance identity, feasible assignment, refutation, bound/optimality evidence, branch hint, resource receipt and reward. None is a compiler solver or Foundation/W2 prerequisite. | No current compiler gate | Only under a separately approved research profile |

No row selects dependent sorts, general guarded maps, `HashRelation` storage,
new frontends, proof editors, research solvers, or a new global gate. Positive
directions remain preserved as later consumers. None of these rows changes or
blocks W1-SIG/Q2.

## Only necessary proposed wording

The following text is proposed for later insertion by the named owners. It is
not incorporated into an adopted file by this note.

### A07 / LA-09 acceptance refinement

> Certify the BoolAnd model against its exact graph, then substitute BoolOr only
> for the selected executable realization. The model-certification control must
> still succeed for the unchanged BoolAnd graph and the code/table realization
> check must reject the executable mismatch. Test nullary `one()` as a
> zero-argument binding to the exact selected unit. For F05, a constant-True body
> is eligible only at the admitted input False; source application at True must
> be rejected by the exact-domain boundary.

### W2-ID encoding dependency refinement

> Before persistence, every identity family declares its exact semantic inputs,
> reference/lifetime inputs and explicitly excluded presentation fields. A
> display label may be nonsemantic only under that declared grammar. Changes to
> an owner, declaration, selected model or operation, exact domain, context,
> substitution, or other meaning-changing dependency invalidate the dependent
> identity or authorization. No universal rename invariance is assumed. Result,
> subject and evidence identities remain distinct from evidence applicability.

This wording does not give W2-ID model-satisfaction or evidence-eligibility
authority; W2-ID owns the encodings, while W2-ALG/W2-GEN own the corresponding
semantic and executable checks.

### W1-OPT candidate-failure refinement

> At the actual private candidate boundary, inject a failure after mutation and
> prove that the exact validated predecessor remains safely available. Publish
> no candidate, partial successor, stale authorization or candidate-derived
> index. Record disabled search, no accepted improvement, rejected candidate,
> operational interruption and accepted transformation as distinct outcomes.

This belongs to W1-OPT. It neither strengthens nor delays W1-O0's already
specified checked `OriginalRetained` path.

## Stop and handoff

This pass stops with the crosswalk at review. Adoption, edits to routed
Foundation contracts, persistent W2-ID encoding, realization implementation,
optimizer implementation, new storage, source changes, and gate transitions all
require their existing owners and prerequisites.
