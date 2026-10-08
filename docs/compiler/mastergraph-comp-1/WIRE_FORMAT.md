# MG-COMP-1 canonical grammar and reconstruction

**ADOPTED STAGE B TARGET, 2026-10-08.** This is the reviewed first-profile grammar, not a claim of implemented Rust or ordinary-compiler wire authority. Adoption and the all-controls-NOT-RUN boundary are recorded in [README](README.md#adoption-and-scope). It is deliberately separate from current `CanonicalDomain` tags 1–29 and schema 1.2. Existing LE integers, SHA-256, framed bytes, exact comparisons and immutable-storage code are reusable after adaptation; changing old tag meanings is forbidden.

## 1. Primitive bytes, domains and keys

All integers are unsigned little endian of the indicated width. `U8`, `U16`, `U32`, `U64` have no variable-length alternatives. `B(b) = U64(len(b)) || b`. `V(items) = U64(count) || enc(item0) || ...`, using the element grammar stated at that occurrence; never implicit padding. UTF-8 strings use `B`, without Unicode normalization. Names have their own typed segment encoding below; they are not joined strings. Arithmetic is checked before bounds tests and allocation. Decode must consume the entire body; no ignored trailing bytes.

```text
MAGIC = ASCII bytes "LOOM\0COMPOSITION\0"              # 17 bytes
N = SHA256(ASCII bytes "MG-COMP-1/FOEQ-1/ORDERED-1/APP-1")
E(domain, body) = MAGIC || U16(1) || U16(1) || U16(domain) || N || body
                         version    SHA256V1
Key(domain, body) = (domain, SHA256(E(domain, body)))
R(key) = U16(key.domain) || key.digest[32]            # 34 bytes
```

Only the exact `N` above is supported. Its preimage is a profile identifier, not a claim that it hashes this contract document. Reviewed profile semantics must be frozen under that identifier before implementation publication; subsequent semantic changes get another identifier/version. Unknown profile, digest algorithm or version rejects. `R` is a *typed* reference: every field has an explicit allowed domain. Matching 32-byte values from different domains never compare equal. Hashes of full `E` bytes are recomputed on load.

| Domain (hex) | Body grammar | Location / permission |
| --- | --- | --- |
| 0101 | SortTemplate | MG reusable content |
| 0102 | OperationTemplate | MG reusable content |
| 0103 | LawTemplate | MG reusable content |
| 0104 | Structure | MG direct content |
| 0105 | Occurrence | Derived coordinate, not an independently authoritative arena |
| 0106 | Declaration | Catalogue/source binding |
| 0107 | ModelCore | MG interpretation of one structure |
| 0108 | InstantiatedObligation | Model-checking subject |
| 0109 | Admission | Catalogue/permission, separate from core |
| 010A | ObligationEvidence | Checked evidence for one exact instantiated obligation |
| 0201 | Map | Query workspace or consumed certificate only |
| 0202 | EquationalProof | Justification/SRE candidate, never structure content |
| 0203 | Counterexample | Justification/diagnostic candidate, never structure content |
| 0204 | Request | Explicit query context |
| 0205 | Result | Checked query result, never MG relation index |
| 0206 | ConsumedCertificate | PSG justification only |
| 0301 | CoreManifest | Mathematical-content inventory |
| 0302 | CatalogueManifest | Names/admissions/policy inventory |
| 0303 | JustificationBundle | PSG used certificates and availability |
| 0304 | Publication | Atomic snapshot commitment |
| 0305 | Artifact | Exact persisted successor object package |

These are adopted Stage B successor domains in a disjoint magic namespace; no collision with legacy domain numbers is assumed away. The Stage B implementation must recognize only this closed table. Structures/templates cannot reference 0104 through a generic field, nor can they reference any query/certificate/foreign object. A typed graph is not replaced with an unrestricted byte bag.

## 2. Contexts, terms and templates

Indices are zero-based `U32`. Counts use `U64`, but any population addressed by `U32` must have at most `2^32` entries and must fit the platform/request budget. An index must be strictly less than its context count. “Ordered vector” never means sort/deduplicate its contents implicitly.

```text
Universe = U8(0)                                      # Zero
         | U8(1) || Universe                         # Succ
         | U8(2) || U32(parameter_index)              # Param
         | U8(3) || Universe || Universe              # Max, order retained
         | U8(4) || Universe || Universe              # IMax, order retained

AppConvention = U8(1)                                 # Curried
              | U8(2)                               # Tupled

Signature = V(U32 argument_sort_parameter) || U32(result_sort_parameter)
            || AppConvention

Term = U8(0) || U32(variable_index)
     | U8(1) || U32(operation_parameter_index) || V(Term argument)

SortTemplate = U32(universe_parameter_count) || Universe

OperationTemplate = U32(universe_parameter_count)
                    || V(Universe formal_sort_universe) || Signature

LawTemplate = U32(universe_parameter_count)
              || V(Universe formal_sort_universe)
              || V(Signature formal_operation)
              || V(U32 quantified_variable_sort_parameter)
              || Term(left) || Term(right)
```

Universes are exact scoped syntax, not an algorithm for mathematical universe equality. `Max(u,v)` is not silently sorted, reduced or identified with `Max(v,u)`. A sort's universe is its carrier **Type level**: the selected G3 rule checks a Lean carrier binder `Sort(Succ(u))` and emits `u`, retaining that exact checked source association. It does not strip arbitrary successors, identify Prop with a carrier or assume cumulativity. Other source sort shapes need their own checked rule or explicit refusal. This matches the R0 single-carrier rule's existing Type-u convention while changing its structural storage. Independent reconstruction validates every index; there is no unbound name fallback.

Universe-parameter binder mode is fixed to Implicit in this first profile (including synthetic fixtures); the profile identifier binds that rule. An Explicit-mode legacy/source parameter is unsupported here, not silently coerced. The extraction receipt preserves all actual foreign binder modes and checks the selected extraction rule. Universally quantified law variables use the ordered first-order context rather than a source calling convention; no executable callable binder profile is inferred from them.

Algebraic arity and source application convention are independent. Both convention tags are retained even at arity zero; zero arity is the empty argument vector, **not a new Nullary convention that erases Curried versus Tupled**. The selected Lean unit is zero-arity Curried, as in G3 R0. A profile/consumer unable to support another convention must refuse it explicitly.

A signature's sorts address its template's formal-sort vector. A law's formal operations use that same vector. Its term variables address the ordered quantified-variable vector. An application contains precisely its signature arity and every argument must have the declared sort; the result sort is derived, never an advertised independent field. Both equation sides must derive the same sort. All functions here are total. No term variable can denote an operation or structure.

For the law vector, index0 is the **first** declared quantified variable, not the nearest enclosing foreign binder. A G3 adapter converts a source de Bruijn index i under k extracted law binders to `k-1-i`, after separating/checking all receiver/carrier binders. It preserves source binder order and each variable's sort. A foreign index into a receiver/carrier context is not a law variable. The reverse conversion is recorded for source reconstruction; no implicit reversal is left to an encoder's preference.

Every formal sort and operation must be used in the template's body/signatures; every template universe parameter must occur in an indicated universe expression. Reject redundant formal-context padding rather than hide an irrelevant parameter. Quantified-variable entries must all occur in the equation; duplicate same-sort entries are nevertheless distinct variables. No implicit weakening/reordering of contexts. Input tools wanting a different presentation must construct it explicitly. This is a canonical *syntactic* profile, not a canonical form for all equivalent equations.

Do not encode display names, containing-structure identities, source paths or proof records in templates. An operation template contains a signature, not its implementation; two functions with equal signatures remain separate occurrences/interpreted table entries. Definitions and domain formulas need another reviewed typed profile, not an optional unexamined payload.

## 3. Occurrences and structures

```text
SortOccurrence = R(SortTemplate) || V(Universe universe_actual)

OperationOccurrence = R(OperationTemplate) || V(Universe universe_actual)
                      || V(U32 structure_sort_slot)

LawOccurrence = R(LawTemplate) || V(Universe universe_actual)
                || V(U32 structure_sort_slot)
                || V(U32 structure_operation_slot)

Structure = U32(structure_universe_parameter_count)
            || V(SortOccurrence) || V(OperationOccurrence) || V(LawOccurrence)

Occurrence = R(Structure) || U8(kind) || U32(slot)
kind = 0 sort | 1 operation | 2 law
```

Substitute each complete universe-actual vector into the referenced template's formal universe context. Universe actuals are scoped only by the structure's universe-parameter count. The vector length must equal the template context exactly. Resolve each formal-sort binding to its structure sort slot; its instantiated universe must equal that slot's actual universe. Noninjective bindings are allowed if the formal contexts/signatures remain well typed: two formal parameters may deliberately denote the same sort. This does **not** collapse two distinct actual sort slots.

The structure's declared universe context need not be minimal. Unlike a template's formal context, it may contain parameters that occur in none of its occurrence actuals; an empty structure may therefore have a nonzero universe-parameter count. This count remains exact content, and every occurring parameter index must be in range. Formation and reconstruction preserve the declared count and indices. Comparisons may translate indices through their supplied checked maps; they must not silently trim or identify unused parameters. Maps and model specializations still supply the entire declared universe population required by their grammars. A source adapter must independently justify this exact context under its checked extraction rule; it may not pad or trim it merely to obtain a content-key match. This clarification does not widen CONTRACT section 11's selected G3 entrance.

For a law operation binding, instantiate its expected formal signature using the law's sort bindings; independently instantiate the chosen operation occurrence's signature using its own bindings. Compare complete argument sorts, result sort and application convention. Do not identify operations merely by that signature: the law retains the chosen operation **slot**. All bound terms are then typed and their complete incidence checked.

Occurrence vectors declare all slots exactly once by position. Identical bodies at two positions are allowed and remain two occurrences. A binding vector supplies one actual per formal index by position; a decoder cannot accept duplicate indexed keys or missing actuals. No serialized parent, extension, inclusion, inherited origin, equation provenance, structural query map or foreign path is in `Structure`.

For structure-content key `k`, derive occurrence key `Key(0105, R(k)||kind||U32(slot))` only after checking `slot` against the correct completed vector. **No declaration key appears.** The structure body never contains this derived key. Equal-content declarations have equal occurrence keys; provenance-scoped references additionally name the declaration. Do not persist an unchecked occurrence record capable of inventing a slot.

## 4. Declaration and model separation

```text
NameSegment = U8(0) || B(UTF8 string) | U8(1) || U64(number)
Name = V(NameSegment)

SourceAnchor = U8(0) || digest[32] || U64(export_byte_length)   # exact foreign export
             | U8(1) || digest[32] || U64(source_byte_length)   # exact local source artifact
             | U8(2) || digest[32] || U64(fixture_byte_length)  # explicit synthetic declaration

Declaration = SourceAnchor || Name || R(Structure)

BoolCarrier = U8(0)                                          # False=0, True=1
ModelCore = R(Structure) || V(Universe closed_universe_actual)
            || V(BoolCarrier per structure sort slot)
            || V(V(U8 table_result) per operation slot)

InstantiatedObligation = R(ModelCore) || R(Occurrence_of_law)
                         || B(canonical_bound_equation)
```

The source digest here hashes the exact artifact bytes using SHA-256; it is not a fabricated Lean per-declaration source file. Name distinguishes declarations inside the export. Synthetic fixtures must say synthetic. Equal structure content under two names/artifacts is legal. Different source bytes with a colliding digest refuse by full-byte comparison; unavailable bytes prevent a claimed source reconstruction.

Model specialization supplies the exact structure universe-parameter count; expressions must be closed. This first Bool checker supports only resulting sort universe `Zero`. A polymorphic Semigroup can be specialized to zero. It does not claim a finite Bool carrier inhabits every arbitrary universe. Each sort position has its own Bool carrier occurrence, even if the carrier profile is identical. Other carrier tags refuse at this first model checker.

For operation arity `a`, its table length is exactly `2^a` (checked exponentiation/length). Input tuples are lexicographic in argument order with False before True and the last position varying fastest. Each result is 0 or 1. A nullary operation has one table result. Application convention remains the structure's signature; table interpretation flattens only the already specified algebraic arguments, not a new source-language currying rule.

`canonical_bound_equation` uses the LawTemplate term grammar with formal sort/operation parameters replaced by exact structure-local sort/operation slot indices and the explicit quantified-variable sort vector. Its standalone body is `V(U32 variable_sort_slot)||Term(left)||Term(right)` under the selected structure. Reconstruct it from model+law, compare all bytes; a stored equation is never sole authority. One obligation per law occurrence, including duplicate-shaped laws at distinct slots.

```text
CheckerId = B(nonempty ASCII version identifier) || digest[32]
PolicyId  = B(nonempty ASCII version identifier) || digest[32]
ObligationEvidence = R(InstantiatedObligation) || CheckerId || B(typed_checker_certificate)
Admission = R(ModelCore) || U8(mode: 0 Exact, 1 Proof) || PolicyId
            || V(R(ObligationEvidence) in law-slot order)
            || V(R(ConsumedCertificate) actually needed by this admission)
```

Checker/policy hashes bind the exact reviewed specification/build-profile bytes carried in the availability manifest, not arbitrary labels. Their closed approved registry determines certificate grammar. Stage B native Bool evidence is a complete table-based exhaustive check receipt, with the model key, obligation key, ordered valuation population and recorded results reconstructed by the checker. A blob is not admitted by merely naming a checker. Proof entries use only domain0202's exact grammar and the permitted obligation-use rule. Unknown certificates refuse. No Exact admission may contain or transitively depend on Proof-mode evidence/certificates.

Admission dependencies are acyclic. A restriction receipt references its preexisting source admission; it cannot depend on the target admission it is establishing. The target admission then references that checked receipt. The checker verifies this order, rather than trusting digest cycles to be impossible. Model cores themselves have no admission/proof dependencies.

## 5. Exact maps, requests and results

```text
Map = R(offered Structure X) || R(requested Structure Y)
      || V(U32 X_universe_parameter for each Y_universe_parameter)
      || V(U32 X_sort_slot for each Y_sort_slot)
      || V(U32 X_operation_slot for each Y_operation_slot)
      || V(U32 X_law_slot for each Y_law_slot)
      || U8(map_kind: 0 Containment, 1 PresentationBijection, 2 SignatureBijection)
```

For exact containment, all vectors are total and injective, with preserved complete substituted incidence. For presentation equality they are bijective. For proof `SignatureBijection`, the universe/sort/operation vectors are bijective and the law vector is **empty**; law matching is replaced by the complete two-direction obligation census in the proof. Counts/absence are checked. Any use of the wrong map kind is a typed error. No map is stored as an MG structure edge or ordinary relation arena. Several program uses can share the same checked Result, proof and dependency objects outside MG when their complete bindings agree; distinct UseSites require distinct ConsumedCertificate wrappers.

```text
Limits = U64(W) || U64(R) || U64(C) || U64(O) || U64(H)
         || U64(A) || U64(L) || U64(Q)
         || U32(max_depth) || U32(max_term_nodes)
         || U32(max_proof_nodes) || U32(max_search_states)
         || U32(max_counter_carrier) || U32(max_counter_candidates)

Query = 0 ExactContentEqual | 1 ContainsGivenMap | 2 SamePresentationGivenMap
      | 3 LogicalEquivalenceGivenSignatureMap | 4 ExplicitModelView

AttemptPlan = CheckerId(provider version) || U8(schedule: 0 proof-first)
              || Limits(proof_search_share) || Limits(counter_search_share)
              || Limits(final_check_and_cleanup_reserve)

Request = U8(mode) || U8(Query) || R(X) || R(Y)
          || U8(has_map) || [R(Map) if has_map=1]
          || U8(has_model) || [R(ModelCore)||R(Admission) if has_model=1]
          || CheckerId || PolicyId || Limits
          || U8(has_attempt_plan) || [AttemptPlan if has_attempt_plan=1]
          || digest[32](pinned_session_context) || digest[32](pinned_local_context)
```

Optional discriminants are only 0 or 1; their presence is dictated by query kind. Content equality has no map; fixed-map queries require one; only ModelView has a source model/admission. An Exact request has no AttemptPlan; a Proof request that invokes search must have one. A certificate-check-only Proof request has none and is labelled check-only, not a claim of search execution. Subject ordering and model subject must agree throughout. Context digests require typed/context bytes in replay availability; they cannot resolve to arbitrary objects or future PSG roots. For proof queries, search limits and provider identity are provenance; checker logic and policy are authority. Every declared limit is finite; zero explicitly forbids its operation. No optional/unbounded default. AttemptPlan cumulative shares must sum within the parent allowance; each shape bound is at most the parent's. L shares denote ceilings inside the same simultaneous-live account, not additive grants. Final checking and cleanup retain their reserved cumulative credits and peak workspace; no phase resets the parent.

```text
Result = R(Request) || U8(outcome) || U16(reason)
         || V(R(evidence)) || Limits(actual_counter_observations_and_shape_limits)
outcome = 0 Matches | 1 DoesNotMatchGivenMap | 2 ProvedEquivalent
        | 3 Refuted | 4 NotEstablished | 5 CheckedModelView
```

`actual_counter_observations_and_shape_limits` uses the same fixed fields: first eight actual cumulative/peak counters, then the six configured shape limits unchanged; it is explicitly observations, not a new budget. A failure diagnostic additionally carries `(counter_id U8, accepted U64, denied_operand U64, ceiling U64, event_code U16)` in its diagnostic envelope. It is not encoded as positive evidence. Results must obey the mode/query compatibility table in CONTRACT and PROOF_AND_METER. Reason0 is success, 1literal mismatch, 2signature mismatch, 3unsupported profile, 4search bound, 5resource refusal, 6unavailable input, 7invalid candidate evidence, 8ambiguous selection. Other reasons need a successor. Integrity errors use a separate typed error, not a fake mathematical outcome.

The diagnostic envelope is exactly 27 bytes. Its final U16 is an event code, not a phase-only identifier. Before an implementation subject is accepted, its bound checker/profile must provide a closed, immutable registry in which each admitted code resolves unambiguously to one `(stage, operation)` pair. Distinct charged operations within one stage require distinct codes: encoding's sizing-node visit, region reservation and content write are separate, for example. Repeated executions of the same named operation may reuse its code; this field is not an invocation ordinal or a full execution trace. The registry and its version are bound with the checker/profile in the diagnostic's retained context; unknown codes or unavailable/mismatched registries cannot be accepted as attributed refusals. Event selection uses fixed typed data prepared before the charge, without failure-time allocation, strings, graph traversal or an unpriced registry lookup. Freeze the complete registry and review every charging call site in the implementation subject. A changed registry requires a newly bound checker/profile identity; old phase-only diagnostics retain their original interpretation and are never silently read through the new registry. The prepayment, atomic debit order, first-refusal retention and cleanup requirements in PROOF_AND_METER section 5.2 are unchanged.

Positive exact evidence is the fully checked map plus complete source subjects; logical equivalence in Exact mode requires the complete presentation bijection and uses the FOEQ checker identity with an `ExactBijection` certificate variant. Refuted requires the counterexample record. A result's observation counters do not establish the truth of its evidence; replay recomputes that truth.

For `CheckedModelView`, Result evidence contains first the newly constructed **ModelCore**, then one R(ObligationEvidence) per target law in slot order (each resolves its complete InstantiatedObligation), **not the target Admission**. The request binds the preexisting source Admission. Build the use certificate from that result first, then build the target Admission referring to that certificate. An outer return can carry both handles, but the result must never refer back to the target Admission that depends on it. This closes the source-admission→request→result→certificate→target-admission order without a cycle. Every evidence reference's allowed domain and cardinality is checked by outcome: no extra evidence for Matches on ExactContentEqual, exactly the checked map for Matches on a mapped exact query; exactly one complete EquationalProof for ProvedEquivalent; exactly one checked Counterexample for Refuted; no positive evidence for NotEstablished; the full target core/obligation-evidence population for CheckedModelView.

For negative literal Results, the evidence vector is empty; the named occurrence mismatch and typed request/map can be replayed from the subjects. It is not a negative-resolution permission. Fixed-width counter fields are finalized after preauthorizing result encoding/hash and fixed diagnostics, whose lengths are already known; emitting the resource report is not an unpriced recursive append.

## 6. Consumed certificates and replay closure

```text
UseSite = digest[32](program_preparation_subject) || B(nonempty canonical_local_coordinate)
Availability = V(ObjectBinding sorted by typed_id)
ObjectBinding = U16(object_kind) || digest[32] || U64(byte_length)

ConsumedCertificate = R(Result) || UseSite || U8(permitted_use)
                      || V(ObjectBinding semantic_dependencies)
                      || Availability
permitted_use = 0 ExactComparison | 1 EquationalComparison
              | 2 RequestedModelView | 3 ExplicitObligationDischarge
```

The local use coordinate's grammar is the consuming compiler/PSG version's checked coordinate schema; it must be declared in that consumer's bound profile before real integration. Stage B uses a test-only `(U32 request_slot)` coordinate, named `MG-COMP-1-TEST-USE`, not a production-source coordinate. This preserves a precise vertical without inventing an ordinary-compiler integration contract. The outer binding records the coordinate schema/checker in its declared policy.

`ObjectBinding` kinds are closed: 0 canonical successor `E` object (digest is its typed content hash; domain is recoverable and checked from E), 1 exact foreign/local source bytes, 2 approved checker spec/build descriptor, 3 policy/context bytes, 4 versioned source/extraction receipt. Sort by `(kind,digest)` and reject duplicates; same hash with different length/bytes is collision. For successor E objects, availability additionally verifies domain from every referring `R`; contradictory references refuse. Paths are retrieval hints outside these bytes; they cannot supply authority.

The availability list is computed from the actual dependency closure, including full canonical subjects/templates, request/map/proof/results, admissions/source/extraction receipts needed for the permitted use, and exact checker/policy/context bytes. It does **not** include the containing certificate or bundle itself; no self-hash or receipt cycle. Semantic dependencies are the subset that affects selected meaning, independently checked by the consuming rule, not whatever the certificate author calls semantic. The certificate's two structure subjects do not define adjacency in MG.

```text
JustificationBundle = V((UseSite, R(ConsumedCertificate)) sorted by use coordinate)
                      || V(R(ConsumedCertificate) sorted unique, exactly referenced above)
                      || Availability
```

Every use resolves; every retained certificate is used; no incomplete closure or speculative extras. For each outer `(UseSite, R(ConsumedCertificate))` row, resolve the wrapper and compare the complete outer UseSite bytes with its body UseSite, including the program-preparation subject and local coordinate. Any difference rejects as `UseSiteMismatch`, even when the Result and every other field agree. Different UseSites therefore require different wrappers; checked Result, proof and dependency objects may be shared when their complete bindings agree. The single-site body grammar above is unchanged. Bundle availability includes certificate objects and their closures, but not the bundle itself. Source/extraction receipts can share storage but have an external, explicitly versioned schema; until its checker is available a source-derived consumption cannot be admitted. No `B` field is a bypass for executing untrusted data.

## 7. Snapshot roots and package

```text
CoreManifest = V(R(template:0101/0102/0103) sorted unique)
               || V(R(Structure) sorted unique) || V(R(ModelCore) sorted unique)
CatalogueManifest = V(R(Declaration) sorted unique) || V(R(Admission) sorted unique)
                    || Availability(source/evidence/policy bytes actually referenced)
Artifact = V(B(E object) sorted by (domain,digest), unique)
           || V((ObjectBinding, B(external_object_bytes)) sorted unique)
Publication = R(CoreManifest) || R(CatalogueManifest) || R(Artifact)
```

The successor MG artifact contains allowed core/catalogue records and their model obligations/evidence. It **does not** contain general interstructure Map/Result/Certificate/JustificationBundle inventories as graph authority; if admissions need consumed evidence, it is a separately typed availability attachment, not an adjacency/indexed record population. The checker verifies allowed locations and uses, even when storage is physically shared.

Artifact includes CoreManifest and CatalogueManifest but not Publication or Artifact itself. Compute content/catalogue first, then exact Artifact, then Publication. An external transaction receipt can hash Publication after the operation; it does not enter any object it hashes. A proof/provenance change may leave CoreManifest unchanged but changes CatalogueManifest/Artifact/Publication as appropriate. Declaration changes alone do not rename reusable content.

Loading checks every included object, sortedness, uniqueness, allowed domains/locations, exact reference closure and full-byte collisions before constructing the publication handle. Unreferenced artifact entries are rejected for this slice except declared core inventory members; none are silently hidden diagnostics. Publication uses the entire checked base+staged view and a metered atomic replacement. No successful prefix publishes early.

## 8. Independent reconstruction recipe and exact fixtures

Do not derive integrity from the root alone. On replay:

1. Bound and decode all E headers and counts; reconstruct profile/domain-specific bodies without trusting their cached keys.
2. Derive typed template ASTs/signatures and compare re-encoded complete E bytes and digests.
3. Re-form each structure's complete populations/bindings; derive all occurrence identities and indexes independently.
4. Reconstruct each declaration binding and source extraction/migration relation if claimed; unavailable originals prevent that claim.
5. Reconstruct models, their obligations, admission evidence and allowed modes from source records; do not reuse producer-generated obligation lists as the census.
6. Recheck every result/certificate in its permitted use/location; do not invoke search during replay.
7. Rebuild roots and package; verify atomic-publication prerequisites and all budgets before installation.

Shared framing/hash primitives do not compromise independence. Shared derived authority, cached type annotations or precomputed member populations do. The builder and checker can both be wrong: independent review and named mutation tests are required; this paper is not a proof of their future implementation.

Fixture terms use zero-based slots:

```text
Tsort: (uparams=1, Param(0))
Tmul: (uparams=1, sorts=[Param(0)], signature=([0,0],0,Curried))
Tone: (uparams=1, sorts=[Param(0)], signature=([],0,Curried))
Tassoc: uparams=1, sorts=[Param(0)], ops=[([0,0],0,Curried)], vars=[0,0,0]
        o0(o0(v0,v1),v2) = o0(v0,o0(v1,v2))
Tleft:  uparams=1, sorts=[Param(0)], ops=[([0,0],0,Curried),([],0,Curried)], vars=[0]
        o0(o1(),v0) = v0
Tright: same contexts as Tleft; o0(v0,o1()) = v0

SG:  uparams=1; sorts=[Tsort([Param(0)])]; ops=[Tmul([Param(0)],[0])]
     laws=[Tassoc([Param(0)],[0],[0])]
MON: uparams=1; same sort; ops=[Tmul([Param(0)],[0]),Tone([Param(0)],[0])]
     laws=[Tassoc([Param(0)],[0],[0]),Tleft([Param(0)],[0],[0,1]),Tright(...)]
```

`Tright(...)` in this explanatory fixture means exactly `Tright([Param(0)],[0],[0,1])`; no ellipsis exists on the wire. SG and MON share six template definitions overall but have respectively three and six occurrences. MON stores no SG key. The provided independent paper vectors enumerate all actual bytes/keys and this map: offered MON, requested SG, universe `[0]`, sorts `[0]`, operations `[0]`, laws `[0]`. It is a containment map, not a signature bijection. Reverse containment cannot supply MON's complete operation/law population.

The wire examples and digest checks are illustrations of this written grammar, **not tests of Rust, the project decoder or the future reconstruction checker**. All project controls remain NOT RUN.
