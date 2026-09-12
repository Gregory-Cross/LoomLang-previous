# MasterGraph schema v1.3 — local-algebra proposal.1 addendum

Package revision: Foundation-1-R1; no change to old schema bytes or admission.

Status: PROPOSED, NOT ADOPTED. Base D03, schema v1.2, SHA-256
`60a8672e1556653b85a6437eeba5cff9d8e19cf0f303e5bbde8e5f5bdb9a5ad9`.
This addendum supplies the complete selected semantic-record delta to §§5–8 and
the associated §§1, 10–11 identity/transaction references. Other sections remain
unchanged. These record names are proposed typed semantic schemas, not implemented
Rust types or allocated IDs. Exact persisted numeric tags/widths/wire format are
DEFERRED; affected encoders, decoders and publication are blocked until W2-ID's
separate encoding contract is reviewed. No old record changes meaning.

## S-01 — reference and collection laws

Each reference has a declared target kind, semantic schema/profile version, exact
owner/content authority and resolution lifetime. Identity uses canonical semantic
content and full-content equality on digest matches. Process/arena IDs may serve
only as validated lookup handles. Distinguish declaration identity from content
identity. Recursive definitions use the base's group/member scheme, not recursive
hash expansion. No universal content database is selected.

Argument, context, product/conjunction and substitution sequences retain order.
Theory members retain owner-relative declaration ordinals. Mathematical finite
carrier/graph/extension collections reject duplicates and are canonically ordered
by exact semantic element/tuple keys; this order is a representation convention,
not a user ordering relation. Required obligations order by effective declaration
origin/member then claim kind (law, domain sufficiency, domain necessity), with
direction included even if propositions coincide. Witness collections use exact
evidence identity and reject duplicates; they do not union fragments.

## S-02 — selected successor record inventory

Required means nonoptional after formation. References below resolve to the exact
corresponding record, not an untyped digest. Optional runtime/physical fields are
not implicitly permitted by their absence from the table.

| Record | Required semantic fields | Validation / ownership |
| --- | --- | --- |
| LogicProfileRef | exact grammar/rule/domain-semantics version | Resolves under selected profile; unknown rejects. |
| ContextRef | authoritative binder owner, ordered sort sequence or validated view of it | Laws use their sole ForAll owner; domains use operation formal arguments; no second binder authority. |
| PartialOperationDeclaration | declaration origin, ordered TheorySortRef arguments/result, source-application convention, LogicProfileRef, exact domain formula, ContextRef | F01–F05 signature profile only; no TheoryParameter/universe/composite/Concrete/Unit signature variant; domain has exactly the argument context; nullary is zero arguments. |
| PartialLawDeclaration | law origin, closed ordered binders, exact premise and conclusion, LogicProfileRef | Positive well-sorted sequent; context view reconstructs from these binders. |
| LocalTheoryPresentation | declaration identity, local sort declarations/operations/relations/laws, exact parent inclusions, profile | Complete authoritative graph; effective view derived; no TheoryParameter or universe parameter in this increment. |
| FiniteSemanticCarrier | exact ValueSpace interpretation/content and finite semantic element identities | Bool alternatives are semantic identities, not Rust bits or arbitrary Python integers; abstract empty allowed. |
| FiniteCarrierCorrespondence | carrier ref, source ValueSpace ref, enumerator implementation/traversal contract, forward/inverse mapping, completeness witness/uniqueness/coverage evidence and checker policy | Owns enumeration-mechanism authority outside ModelCore; storing this record does not prove it. |
| PartialOperationInterpretation | operation ref, ordered argument/result carrier refs, complete partial-function graph | Sorted, exact arity, unique tuple, one in-carrier result; omitted tuple means undefined only after completeness. |
| RelationInterpretation | relation ref, ordered carrier refs, complete tuple extension | Proper arity, no duplicate or foreign tuple; complement is relative to exact finite product. |
| LocalModelCore | exact theory/presentation ref; complete sort, operation and relation interpretations | Excludes enumerator implementation, traversal procedure, completeness witness, evidence, policy, source execution state and physical representation. |
| InstantiatedObligation | core ref, origin/member ref, claim kind/direction, formal context, exact semantic substitution, instantiated premise/conclusion | Reconstructed independently from presentation/core; never caller inventory authority. |
| FiniteExactWitness | complete obligation ref, complete correspondence refs, versioned method/checker contract, policy, named semantic trust dependencies and empty external assumptions, complete replay material | One whole obligation; actual host/process/run environment is ValidationReceipt data, not an undifferentiated witness field. New trust assumptions need admitted policy; naming alone does not admit them. Row method includes every ordered valuation/result; future direct method separately specified. |
| ObligationDisposition | exact obligation, accepted complete witness references | At least one acceptable complete witness; no fragment union. |
| CertifiedLocalModelAuthority | finalized core, complete obligation inventory, complete dispositions, admitted policy/trust/checker authority | Noncircular; atomically created only after independent checks. |
| FixedInterpretationQueryResult | tagged CandidateInterpretation or AdmittedModel subject; exact theory/core, ordered context, queried formula, valuation and mathematical result; admitted subject additionally binds validated current CertifiedLocalModelAuthority, exact policy and lifetime | Full model recertification per query is a method choice, not universal semantics; no candidate-to-admitted relabeling, stale authority or different-query reuse. A sequent counterexample also binds premise/conclusion and proves premise true; it does not assert global inconsistency. |
| ValidationReceipt | exact checked input/authorization, checker implementation/version, relevant environment, complete outcome | Run evidence only, not ModelCore or stand-alone certification. |
| ExecutionReceipt | operation/request, input/policy identities, root-attempt limits/work, completion/interruption | No semantic authority from elapsed time or success Boolean. |
| BoundedTheoryInclusion | exact parent/child, total sort/operation/relation/law maps, inherited origins, profile | Single-parent successor path; exact signatures/laws/domains, no equivalence substitution. |
| DerivedParentModelView | child authority, exact inclusion path and parent, projected canonical core, fresh parent certification | Created only on explicit reduct authorization request; not a prerequisite to ordinary child certification; no named declaration or implicit registration. |
| CheckedOperationRealization | model/op/table, carrier correspondence, exact source/primitive behavior identity, checker and effect/failure/termination/usage/resource/call-domain obligations | Separate authority, not inferred from finite mathematical satisfaction. |
| SelectedLocalUse | requested capability; exact certified model/declaration or explicit reduct path and semantic subject; Executable additionally binds operation, actual arguments, domain fact, realization and operational authorities | SemanticOnly may stop at certified model/query authority without realization; Executable requires live-context/branch/state validation before specialization/erasure; no implicit ambiguity resolution. Candidate-interpretation queries remain separately tagged and do not acquire certification. |

W2-ID may implement representational types and structural validation for these
references. It may not construct CertifiedLocalModelAuthority, checked domain
authority, CheckedOperationRealization or executable SelectedLocalUse merely
because their referenced IDs exist. Preserve typestate/construction ownership.

## S-03 — canonical mathematical identity

LocalModelCore binds the complete finite interpretation under stable semantic
element identities. Enumerator implementation, traversal procedure and completeness
witness are outside ModelCore; FiniteCarrierCorrespondence owns them separately.
Enumeration order can be canonicalized only by validating and
reconstructing that exact content; arbitrary carrier relabeling is not quotiented.
The prototype's old ordered-integer model bytes stay unchanged. Authorization binds
the finalized core; a named declaration can bind core plus independent provenance
without inserting its evidence back into the core. A same-digest/different-byte
pair rejects wherever identity equality is asserted.

Context/term/schema/formula tags are distinct. New strict equality/profile envelopes
do not alias old Proposition::Equal. Source sort identity and source-application
convention survive lowered realizations. Proof artifacts, execution limits, timing,
temporary allocation, local IDs and machine addresses are excluded from mathematical
content. Semantically relevant substitutions and assumptions are not erased merely
because proof terms are erased.

## S-04 — domains and model completeness

Generate two domain claims for every effective operation and one instantiated claim
for each effective law. Required mappings are exact: missing, duplicate, extra or
wrong-owner mappings reject. An empty relation extension or partial-function graph
is an explicit complete interpretation, never a missing mapping sentinel. A theory
with two sorts mapped to Bool still has two distinct sorted substitutions.
All persistent law propositions remain closed. Cached instantiated forms, canonical
bytes, derived flattened views and inventories are reconstructed and compared on
independent load; claimed hashes and cached counts are not authoritative.

## S-05 — preservation and open encoding contract

Existing v1.2 evidence qualities, controlled certificates, MG4 inclusion/reduct
records and coherent-diamond validation remain as-is. FiniteExact is a successor
method envelope, not a promotion of Tested. A total-model adapter is optional and
DEFERRED: if later approved it can create only a candidate with ExactDomain(True)
after exact compatibility checks, never reuse old evidence as new certification.

Before persisted W2-ID work, its encoder contract must select exact domain strings
and numeric tags, integer widths/endian/length limits, ordered/set encodings,
context-view validation, group/member treatment, typed reference resolver/lifetimes,
unknown-field/tag policy, collision behavior and complete decoder resource limits.
It must include old/new round-trip and adversarial rejection vectors. These choices
are not implied by the semantic JSON ledgers in this documentary package. Existing
snapshot/canonical-writer mechanisms are the first candidates for reuse; selecting
compact references or a new store requires measured justification and separate scope.
