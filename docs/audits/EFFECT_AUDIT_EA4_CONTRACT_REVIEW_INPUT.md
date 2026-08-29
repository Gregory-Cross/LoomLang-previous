# EA-4-C2 Corrected Contract Adversarial Review Input

Review target: `docs/compiler/EFFECT_AUDIT_EA4_FINALIZATION.md`

Frozen source: `loom-v0.3.2-ea3e` / `7d69eea54301f43cd7b71f96f12397ec9f5011c9`

Contract parent: `5f4214d26b787dfe219380704e29d65976db2619`

Checkpoint type: bounded contract/design correction only; no production Rust
changed and EA-4-A has not begun

Conformance disposition: `TARGET-PIPE-008` remains
`PARTIAL_CURRENT_IMPLEMENTATION`

## 1. Review question

Does the EA-4 contract define a fail-closed, source-backed transition from the
sole provisional `Ea3eReadyOperationalProgram` to a sealed
`EffectAuditedMonoCatProgram`, without turning origin labels into proof,
flattening recursive/control equations into shallow markers, trusting fixture
evidence, or permitting the current materialized-to-optimizer bypass?

Reviewers should answer one of:

```text
GO
GO WITH BOUNDED CONTRACT CORRECTIONS
NO-GO — SOURCE AUTHORITY CONTRADICTION
```

This package does not request implementation review and must not be read as
evidence that EA-4 or UsageLinearityAudit exists.

## 2. Entry evidence

The clean pre-edit gate established:

```text
HEAD/tag: 7d69eea54301f43cd7b71f96f12397ec9f5011c9
branch: codex/w1-cm-t-r2
upstream: loom-private/codex/w1-cm-t-r2
ahead/behind: 0/0
EA-3E-C2 ancestor: 21ff863b42c771e665efd73ff20d7c430b939518
worktrees: C:/Users/gregg/Loom-release-repair only
git diff --check 21ff863..HEAD: passed
git show --check HEAD: passed
```

The EA-4-C1 entry gate subsequently established:

```text
starting HEAD: 903c0c940d85456cff7bb307a91b783341efbab7
ordinary ancestor: 7d69eea54301f43cd7b71f96f12397ec9f5011c9
worktree: clean
remote state: ahead 1, behind 0
starting commit whitespace checks: passed
```

The bounded EA-4-C2 entry gate established:

```text
starting HEAD: 5f4214d26b787dfe219380704e29d65976db2619
ordinary ancestor: 7d69eea54301f43cd7b71f96f12397ec9f5011c9
worktree: clean
remote state: ahead 2, behind 0
core.autocrlf: false
```

The top frozen commits are:

```text
7d69eea Reconcile EA-3E-C freeze evidence
ce9b1c8 Close EA-3E-C freeze verification gates
35b3860 Record EA-3E-C conformance
b7f1e69 Publish provisional EA-3E ready authority
ce10260 Close EA-3E-B pre-freeze gates
```

## 3. Exact frozen-source excerpts

Line ranges below refer to the frozen commit and remain unchanged by this
documentation-only checkpoint.

### 3.1 Every claim-origin variant and retained fields

`src/compiler/effect_preparation.rs:71-86`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationalBoundClaimOriginKind {
    DeclaredProtocolContract,
    VerifiedCertificate,
    TrustedPrimitiveContract(PrimitiveId),
    ImportedVerifiedContract,
    ExplicitAdmission,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OperationalBoundClaimOrigin {
    kind: OperationalBoundClaimOriginKind,
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
    related_protocol: CanonicalCallableProtocolIdentity,
}
```

There is no certificate/admission/declaration key in the record.

### 3.2 Origin schema and constructor

`src/compiler/effect_preparation.rs:588-636`

```rust
bytes.extend_from_slice(
    b"declared;verified-certificate;trusted-primitive;imported-verified;admission",
);

match kind {
    OperationalBoundClaimOriginKind::DeclaredProtocolContract => bytes.push(0x01),
    OperationalBoundClaimOriginKind::VerifiedCertificate => bytes.push(0x02),
    OperationalBoundClaimOriginKind::TrustedPrimitiveContract(primitive) => {
        bytes.push(0x03);
        bytes.push(primitive_tag(primitive));
    }
    OperationalBoundClaimOriginKind::ImportedVerifiedContract => bytes.push(0x04),
    OperationalBoundClaimOriginKind::ExplicitAdmission => bytes.push(0x05),
}
```

The only relation check is complete protocol-identity equality. Encoding a tag
does not validate the proposition suggested by its name.

### 3.3 Production insertion surface

`src/compiler/effect_preparation.rs:1962-1984`

```rust
pub(crate) fn insert_declared_contract(
    &mut self,
    local: CallableEntrySignatureId,
    supplied_canonical: &CanonicalCallableProtocolIdentity,
    summary: &OperationalSummary,
) -> Result<TopologyBoundOperationalBoundId, EffectPreparationError> {
    self.insert(
        local,
        supplied_canonical,
        summary,
        OperationalBoundClaimOriginKind::DeclaredProtocolContract,
    )
}

pub(crate) fn insert(
    &mut self,
    local: CallableEntrySignatureId,
    supplied_canonical: &CanonicalCallableProtocolIdentity,
    summary: &OperationalSummary,
    origin_kind: OperationalBoundClaimOriginKind,
) -> Result<TopologyBoundOperationalBoundId, EffectPreparationError> {
```

Repository search finds named production callers only for
`insert_declared_contract`; the other origin values occur in tests or in the
exhaustive encoding match.

EA-4-C2 classifies this as a frozen-source producer census, not proof authority.
EA-4-A must exhaustively check non-test insertion callers and fail on census
drift. The preferred final surface makes the generic insertion helper
module-private or fixture-only; otherwise an architecture guard must prove that
no new non-test origin path exists. A new caller cannot silently make an origin
supported.

### 3.4 Production-verifiable primitive authority

`src/compiler/effect_preparation.rs:484-511`

```rust
fn reconstruct_from(entries: &[PrimitiveId]) -> Result<Self, EffectPreparationError> {
    let mut seen = std::collections::BTreeSet::new();
    let mut bytes = authority_header(PRIMITIVE_REGISTRY_DOMAIN);
    put_len(&mut bytes, entries.len());
    for primitive in entries.iter().copied() {
        if !seen.insert(primitive) {
            return Err(EffectPreparationError::DuplicatePrimitive(primitive));
        }
        bytes.push(primitive_tag(primitive));
        bytes.extend_from_slice(&(primitive.semantic_arity() as u64).to_le_bytes());
        let facts = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive,
            arity: primitive.semantic_arity(),
        })
        .map_err(|_| EffectPreparationError::ExecutableRuleIdentityDrift)?;
        encode_local_facts(&facts, &mut bytes, OperationalEncodingLimits::default())?;
    }
```

This is real local primitive-fact authority. It is neither open-protocol
admission nor origin proof. The frozen origin record lacks a sealed relation
from primitive and registry identity to the exact declaration and callable
protocol. EA-4-C2 therefore permits an isolated fact checker but forbids it from
producing origin proof, discharge, or a production successor.

### 3.5 Import validation preserves content, not external truth

`src/compiler/effect_preparation.rs:845-918` reconstructs every imported record,
canonical summary, origin, ordering, index, aggregate bytes, and fingerprint.
The decisive origin step is:

```rust
let origin = OperationalBoundClaimOrigin::from_sealed_source(
    record.origin.kind,
    &protocol.canonical,
    self.budgets.max_origin_bytes,
)?;
if origin != record.origin || !origin.validates_relation(&protocol) {
    return Err(EffectPreparationError::ImportedAuthorityMismatch);
}
```

No external checker contract or proof is called.

### 3.6 V1 grammar and comparison limit

`src/compiler/effect_preparation.rs:2202-2259`

```rust
pub(crate) fn explicit_contract(
    summary: &OperationalSummary,
    limits: OperationalEncodingLimits,
) -> Result<Self, EffectPreparationError> {
    reject_recursive_scc(summary)?;
    // canonical encoding follows
}

pub(crate) fn accepts(
    self,
    claim: &OperationalSummary,
    observed: &OperationalSummary,
) -> Result<(), EffectPreparationError> {
    let effect_ok = matches!(claim.effects, SemanticEffectExpr::UnknownOrdered)
        || claim.effects == observed.effects;
    // failure, resource, and totality comparisons follow
}
```

The bound grammar has no component or equation-entry reference. This prevents a
component-sensitive recursive/control V1 claim. It does not prevent an existing
claim whose three ordered dimensions are all `UnknownOrdered`; that private
component-insensitive classification still checks `Totality` independently and
still requires origin proof before any discharge.

The current iterative canonical summary encoding is visible at
`effect_preparation.rs:2542-2599`:

```rust
fn encode_summary(
    summary: &OperationalSummary,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    bytes.push(0xb0);
    encode_effect_expr(&summary.effects, bytes, limits)?;
    bytes.push(totality_tag(summary.failure.totality));
    encode_failure_expr(&summary.failure.ordered_failures, bytes, limits)?;
    encode_resource_expr(&summary.resources, bytes, limits)?;
    bytes.push(0x0b);
    if bytes.len() > limits.max_canonical_bytes {
        return Err(EffectPreparationError::CanonicalByteBudgetExceeded {
            limit: limits.max_canonical_bytes,
        });
    }
    Ok(())
}
```

The effect, failure, and resource tree encoders use explicit worklists, preserve
child order, length-frame n-ary nodes, and encode `RecursiveScc` only as the
existing expression marker. EA-4 completion must retain these refined trees
while adding a separate finite component authority; it must not rewrite this
V1 claim grammar in place.

### 3.7 EA-3E declaration, use, decision, and publication records

`src/compiler/effect_resolution/effect_endpoint/propagation/applicability.rs:32-180`
defines:

```text
ExplicitBoundDeclaration
ExplicitBoundUse
PendingObligationSemanticCore
ApplicablePendingObligation
ProvenInapplicableExplicitUse
EndpointAwareBoundUseDecision
Ea3eReadyOperationalProgram
```

The declaration/use/pending/inapplicability/decision shapes are:

```rust
struct ExplicitBoundDeclaration {
    id: ExplicitBoundDeclarationId,
    local_bound: TopologyBoundOperationalBoundId,
    protocol: TopologyBoundProtocolRef,
    contract: OperationalSummary,
    contract_bytes: Box<[u8]>,
    claim_origin: Box<[u8]>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

struct ExplicitBoundUse {
    id: ExplicitBoundUseId,
    kind: ExplicitBoundUseKind,
    coordinate: PropagatedCoordinateId,
    stable_coordinate: StableEndpointCoordinate,
    invocation: super::super::super::InvocationRegionIdentity,
    protocol: TopologyBoundProtocolRef,
    declaration: ExplicitBoundDeclarationId,
    candidate_definition: Option<DefId>,
    candidate_identity: Option<crate::pcg::callable_topology::CanonicalDefinitionIdentity>,
    candidate_summary: Option<super::super::super::DefinitionOperationalSummaryId>,
    traversal: Option<TraversalUseContext>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

enum PendingObligationSemanticCore {
    KnownCandidateConformance {
        originating_invocation: super::super::super::InvocationRegionIdentity,
        traversal: Option<super::super::super::TraversalOperationalObligationContext>,
        candidate_definition: DefId,
        candidate: crate::pcg::callable_topology::CanonicalDefinitionIdentity,
        current_summary: OperationalSummary,
        required_equation_entries: Box<[super::super::super::OperationalEquationEntry]>,
        required_control_equations: Box<[ResolvedControlEquationId]>,
        explicit_bound: TopologyBoundOperationalBoundId,
    },
    OpenProtocolProvenance {
        originating_invocation: super::super::super::InvocationRegionIdentity,
        traversal: Option<super::super::super::TraversalOperationalObligationContext>,
        protocol: TopologyBoundProtocolRef,
        explicit_bound: TopologyBoundOperationalBoundId,
        claim_origin: Box<[u8]>,
    },
}

struct ApplicablePendingObligation {
    use_id: ExplicitBoundUseId,
    core: PendingObligationSemanticCore,
    canonical_core_bytes: Box<[u8]>,
}

struct ProvenInapplicableExplicitUse {
    use_id: ExplicitBoundUseId,
    conclusion: EndpointConclusionKey,
    proof_bytes: Box<[u8]>,
    coordinate: StableEndpointCoordinate,
}

enum EndpointAwareBoundUseDecision {
    ApplicableCompleteMatched { use_id: ExplicitBoundUseId },
    ApplicableEquationDependent { use_id: ExplicitBoundUseId },
    ApplicableOpenProtocol { use_id: ExplicitBoundUseId },
    ProvenInapplicable { use_id: ExplicitBoundUseId },
}
```

The exact final provisional fields are:

```rust
pub(crate) struct Ea3eReadyOperationalProgram {
    propagation: EndpointPropagationTransaction,
    bound_declarations: ExplicitBoundDeclarationSet,
    bound_uses: ExplicitBoundUseSet,
    bound_use_decisions: EndpointAwareBoundUseDecisions,
    applicable_pending_obligations: ApplicablePendingObligations,
    inapplicable_uses: ProvenInapplicableExplicitUses,
    complete_matches: Box<[ExplicitBoundUseId]>,
    unused_declarations: Box<[ExplicitBoundDeclarationId]>,
    readiness: Ea3eReadinessWitness,
}
```

`applicability.rs:1046-1272` independently classifies exact uses as complete,
equation-dependent, open, or proven inapplicable. Equation-dependent records
retain required callable entries and control equations; open records retain
provenance only. EA-4 must not erase that distinction.

The sole production constructor is `resolve_ea3e` and the private `finish`
transaction at `applicability.rs:421-482`. It validates retained production
authority, reconstructs all C records twice, compares both reconstructions and
readiness, then alone assembles the private fields and returns the sealed
provisional artifact. The constructor rejects `production == false`; fixture
construction is a separate `#[cfg(test)]` route.

```rust
pub(crate) fn resolve_ea3e(
    input: super::super::super::Ea3dReadyOperationalProgram,
) -> Result<Ea3eReadyOperationalProgram, EndpointApplicabilityError> {
    let propagation = EndpointPropagationTransaction::production(
        input,
        EndpointAnalysisBudgets::default(),
        PropagationBudgets::default(),
    )
    .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    finish(propagation, ApplicabilityBudgets::default(), None, true)
}

let ready = Ea3eReadyOperationalProgram {
    propagation,
    bound_declarations: authority.declarations,
    bound_uses: authority.uses,
    bound_use_decisions: authority.decisions,
    applicable_pending_obligations: authority.pending,
    inapplicable_uses: authority.inapplicable,
    complete_matches: authority.complete_matches,
    unused_declarations: authority.unused_declarations,
    readiness,
};
```

### 3.8 Endpoint proof authority and fixture firewall

`src/compiler/effect_resolution/effect_endpoint.rs:291-320`

```rust
struct EndpointWitnessRegistry {
    profile: EndpointSemanticsProfileIdentity,
    source: EndpointSourceAuthorityIdentity,
    records: PrimaryMap<EndpointWitnessId, EndpointWitness>,
    canonical_order: Box<[EndpointWitnessId]>,
}

fn production(...) -> Result<Self, EndpointAnalysisError> {
    profile.validate_production()?;
    Ok(Self {
        profile,
        source,
        records: PrimaryMap::new(),
        canonical_order: Box::new([]),
    })
}

#[cfg(test)]
fn fixture(..., witnesses: Vec<EndpointWitness>, ...) -> Result<Self, ...> { ... }
```

The proof record format and independent validation are implemented, but the
frozen production registry deliberately contains no positive witness. A
fixture-only endpoint proof can test the EA-4 validation algorithm; it cannot
enter a production evidence manifest or construct the production successor
typestate.

### 3.9 Callable and control equation representations

`src/compiler/effect_resolution.rs:192-246` retains the callable side:

```rust
pub enum DefinitionOperationalBody {
    Acyclic { root: ResolvedOperationalExprId },
    RecursiveEntry {
        scc: OperationalSccId,
        equation_set: OperationalSccEquationSetId,
        entry_member: u32,
    },
}

pub enum OperationalProjectionCompleteness {
    ExactAcyclic,
    RecursiveEquationBacked {
        required_entries: Box<[OperationalEquationEntry]>,
        required_control_equations: Box<[ResolvedControlEquationId]>,
        contains_conservative_unknown: bool,
    },
    ConservativeUnknown,
}

pub struct OperationalSccEquationSet {
    pub scc: OperationalSccId,
    pub members: Box<[OperationalMemberEquation]>,
}
```

`src/compiler/effect_control.rs:92-175` retains the control side as exact
`OptionMap`, `VectorMap`, and `Iterate` equations. The records carry stable
control coordinates, callback bindings, occurrence/region/outcome identities,
recurrence backedges, and resource observations. For example:

```rust
enum ResolvedControlEquation {
    OptionMap(ResolvedOptionTraversal),
    VectorMap(ResolvedVectorTraversalRecurrence),
    Iterate(ResolvedIterateRecurrence),
}
```

`effect_control.rs:243-386` joins both namespaces explicitly:

```rust
pub(crate) enum DefinitionOperationalSummaryCompleteness {
    Complete,
    EquationDependent {
        required_equations: Box<[OperationalEquationRequirement]>,
        contains_conservative_unknown: bool,
    },
    ConservativeUnknown,
}

pub(crate) enum CurrentOperationalEquationRequirement {
    Callable(OperationalEquationEntry),
    Control(ResolvedControlEquationId),
}
```

These are real finite equation authorities. Their process-local IDs are useful
for lookup but cannot enter completed canonical bytes. EA-4 therefore needs one
combined, stable-coordinate component decomposition rather than separate
recursive digests for callable and control records.

### 3.10 Current production pipeline bypass

`src/compiler/pipeline.rs:507-530` currently performs:

```rust
let materialized = CallableMaterialization::run(typed)?;
let optimized = optimize_categorical_module_for_target(
    materialized,
    self.session.selected_target().clone(),
    self.session.categorical_egraph_config(),
)?;
let signed = TargetSignedMonoCatProgram::validate(optimized)?;
let classified = RepresentationClassifier::classify(signed)?;
let lir = SSALowerer::lower(classified)?;
```

`src/compiler/mono_cat_phase.rs:222-227` supplies the consuming opening:

```rust
pub(crate) fn open_for_optimization(
    self,
    _access: OptimizationPassAccess,
) -> (MonoCatModule, StructureGraph) {
    (self.artifact.module, self.artifact.structures)
}
```

No production `UsageLinearityAudit` implementation exists. The current driver
does not run EA-1 through EA-3E. EA-4-C must seal this bypass; it must not invent
a nominal usage-audited state simply to retain backend access.

`pipeline.rs:547-568` shows that both `compile_to_backend_legal` and
`compile_jit` delegate to this same bypass. `src/compiler/linker.rs:105-130`
publishes LIR through `link`, `link_for_target`, and `link_compilation`, while
`src/compiler/layout_translator.rs:9-15` is another public compatibility route.
Source search also finds materialized optimizer entry use in LIR golden,
native-JIT, storage-legalization, characterization, and example-benchmark
harnesses.

The existing source-backed empty-bound route is already mechanically possible:
`EffectAuditPreparationSession::begin` reconstructs EA-1 and retained schemas;
`seal_bounds` seals the staged record list even when empty; and
`prepare_control_route` seals automatically before the existing EA-3 chain.
The corrected pipeline contract selects that empty explicit-declaration
snapshot and invents no proof or bound producer.

### 3.11 Legacy and fixture routes

`src/compiler/effect_resolution.rs:774-823` exposes public analysis entry
points from `CallableMaterializedMonoCatProgram`:

```rust
pub struct CallableResolution;
pub struct RecursiveCallableResolution;

impl CallableResolution {
    pub fn resolve(...) -> Result<CallResolvedOperationalProgram, ...> { ... }
}

impl RecursiveCallableResolution {
    pub fn resolve(...) -> Result<LegacyEa3cFixtureProgram, ...> { ... }
}
```

These routes produce analysis or explicitly legacy fixture artifacts. They do
not construct `EffectAuditedMonoCatProgram`, and EA-4 must not reinterpret them
as proof-minting successor transitions. EA-4-C must keep every production
successor route consuming and private even if these diagnostic/fixture APIs
remain available.

### 3.12 Other apparent evidence is not EffectAudit proof

`src/pcg/dictionary.rs:20-35` stores a theory ID, sort mappings, methods, and
values. It has no operational-bound proof or admission checker:

```rust
pub struct DictionarySchema {
    pub theory: AlgebraicTheoryId,
    pub sort_mapping: Box<[StructureId]>,
    pub methods: Box<[DictionaryMethodField]>,
    pub values: Box<[DictionaryValueField]>,
}
```

MasterGraph/model evidence, optimizer certificates, callable protocol
requirements, and closed-candidate sets exist in the repository, but no frozen
bridge binds any of them to an `OperationalBoundClaimOrigin` and independently
checks an EffectAudit claim. They remain separate authorities, not convenient
substitutes.

## 4. Corrected source-backed origin/discharge decision

| Exact origin | Frozen producer reachability/source | Origin verifier | Completed-profile support | Current V1 result |
| --- | --- | --- | --- | --- |
| `DeclaredProtocolContract` | Reachable through the only named non-test insertion API | Unsupported: declaration binding is provenance, not proof | Irrelevant after origin failure | Applicable use fails `UnsupportedInEa4V1` |
| `VerifiedCertificate` | Unreachable; encoding/tests only | Unsupported | Irrelevant | No production discharge |
| `TrustedPrimitiveContract(PrimitiveId)` | Unreachable; encoding/tests only | Unsupported: primitive facts do not prove primitive-to-protocol/declaration origin | Isolated profile comparison may be meaningful where the corrected V1 matrix permits it, but never repairs provenance | No origin proof, discharge, or successor |
| `ImportedVerifiedContract` | Unreachable as a new producer; import preserves an existing tag | Unsupported | Irrelevant | No production discharge |
| `ExplicitAdmission` | Unreachable; encoding/tests only | Unsupported | Open admission unsupported | No production discharge |

The isolated primitive-fact checker reconstructs complete EA-1 registry bytes,
arity, and local facts and can compare a claim. It cannot validate provenance.
Even this adversarial combination fails origin validation:

```text
TrustedPrimitiveContract(p)
+ unrelated protocol P
+ a contract containing p's local facts
+ a closed candidate satisfying that contract
    -> no validated origin
```

No current production origin can discharge an applicable explicit claim. A
program with no applicable explicit claim remains eligible after finite
component closure and every other gate. Maximal unknown creates no claim;
unused declarations create no discharge.

## 5. Frozen final dispositions and V1 comparison surface

EA-4 reconstructs the full use inventory from source topology rather than from
pending records, then proves exactly one of:

```text
ApplicableCompleteMatched
ApplicableKnownCandidateConformance
ApplicableOpenProtocolProvenance
ProvenInapplicable
```

It separately inventories maximal-unknown sites and unused declarations. They
create no synthetic discharge.

The exact cardinality model is not a declaration/use bijection:

```text
D = ExplicitBoundDeclarationSet
U = ExplicitBoundUseSet

use_to_declaration:
    U -> D
    total and single-valued
    not necessarily injective or surjective

declaration_to_uses(d):
    finite preimage of d
    zero-to-many

unused_declarations:
    D \ image(use_to_declaration)
```

One declaration may govern several occurrence-sensitive uses. In a successfully
published artifact, each use partition has a one-to-one correspondence with its
matching final record family:

```text
ApplicableCompleteMatched
    <-> CompleteMatchDischarge
ApplicableKnownCandidateConformance
    <-> CandidateConformanceDischarge
ApplicableOpenProtocolProvenance
    <-> OpenProtocolAdmissionDischarge
ProvenInapplicable
    <-> InapplicableUseValidation
```

An unsupported use aborts finalization and publishes no artifact or partial
record. Every zero-use declaration gets one unused record; every used
declaration gets none. `MaximalUnknownObservation` is outside
`ExplicitBoundUse` and creates no declaration, proof, or discharge.

`ComponentInsensitiveV1Claim` is a private classification of an existing V1
claim, not new syntax:

```text
effects          = UnknownOrdered
ordered_failures = UnknownOrdered
resources        = UnknownOrdered
totality         = any ordinary V1 totality bound
```

The corrected V1 comparison matrix is deliberately asymmetric:

| Completed behavior | V1 explicit comparison |
| --- | --- |
| Exact acyclic summary | Any canonical V1 explicit claim |
| Recursive callable entry | `ComponentInsensitiveV1Claim` only |
| Control-dependent entry | `ComponentInsensitiveV1Claim` only |
| Combined callable/control component | `ComponentInsensitiveV1Claim` only |
| Conservative unknown with explicit claim | `ComponentInsensitiveV1Claim` only; observed `Totality::Unknown` requires a claim accepting `Unknown` |
| Maximal unknown without explicit claim | No discharge; conservatively publishable |

Any nonmaximal ordered dimension over recursive/control completed behavior is
`UnsupportedCompletedContractProfile`. Totality remains independently checked
through the existing scalar partial order. The component-insensitive claim is a
real provenance-bearing declaration; comparator support never substitutes for
origin proof. Consequently, current production still has no successful
explicit discharge.

Finite completion still matters for recursive/control programs that have no
applicable explicit claim. It closes references and creates stable semantic
identity. The private classification does not pretend the V1 claim grammar can
name that identity, and it does not rewrite an explicit all-unknown claim as
`MaximalUnknown`.

### 5.1 Deterministic validation precedence

EA-4 first validates source authority and structure: exact EA-3E identity,
declaration/use reconstruction, the total use-to-declaration relation,
canonical ordering, and component-graph structure required by the current
gate. Structural failure cannot be hidden by a policy diagnostic.

Policy checks process complete canonical `ExplicitBoundUse` bytes in order. If
several uses fail, the first failing use in that order supplies the diagnostic;
`DefId`, arena ID, map iteration, worklist discovery, and scheduling cannot
select it.

Within a use, precedence is:

```text
ProvenInapplicable:
    structure -> endpoint conclusion/proof -> inapplicable validation
    no origin or conformance check

ApplicableOpenProtocolProvenance:
    coordinates -> admission authority -> origin -> remaining conditions
    missing admission -> UnsupportedOpenProtocolAdmission

ApplicableCompleteMatched / ApplicableKnownCandidateConformance:
    coordinates -> origin -> completed-profile support -> V1 comparison
    unsupported origin -> UnsupportedInEa4V1(origin)
    unsupported profile -> UnsupportedCompletedContractProfile
```

No final record is constructed until every gate for that use succeeds. Worklist,
map, and execution-order perturbation must preserve the diagnostic.

## 6. Proposed completed-component grammar

The contract proposes one finite combined graph:

```text
CompletedOperationalComponent {
    semantic_schema_identity,
    members: [CompletedOperationalMember],
    direct_external_dependencies: [CompletedExternalDependency],
    canonical_bytes,
    collision_checked_fingerprint,
}

CompletedOperationalMember {
    ordinal,
    stable_coordinate,
    kind: Callable | Control,
    refined_operational_summary,
    endpoint_outcome_view,
    completed_completeness,
    may_failure_index,
    body_references,
    direct_dependency_manifest,
}

CompletedOperationalReference =
    Internal { edge_kind, target_member_ordinal, occurrence }
  | External { edge_kind, component_identity, target_entry_ordinal, occurrence }
  | OpenProtocol { canonical_protocol, disposition, occurrence }
```

The algorithm is iterative: reconstruct exact source edges, visit successors in
stable encoded order, compute SCCs, sort members by complete semantic
coordinates, assign dense local ordinals, and process the condensation graph
dependency-first. Internal references use local ordinals; external references
use component identity plus entry ordinal. Raw arena IDs and recursive
self-digests are forbidden.

The component semantic-schema identity covers the completed-component,
operational-summary, endpoint-outcome/profile, reference, may-failure, and
direct-manifest grammars. Claim origin and discharge evidence are excluded.
Changing any included schema version changes component and behavior identity.

Every component must be reachable from a retained definition binding or the
exact direct dependency closure of one. Independent reconstruction accounts for
every source callable/control vertex and rejects extra, omitted, or orphan
components/members, including an unreferenced staged control equation.

## 7. Proposed identity and record layers

The contract keeps these bytes-first identities distinct:

```text
CompletedOperationalComponentIdentity
CompletedOperationalBehaviorIdentity
EffectAuditEvidenceManifestIdentity
EffectAuditedProgramIdentity
```

Evidence-only changes preserve behavior identity but change the evidence
manifest and program identity. Operational, endpoint, dependency, component,
stable-member-coordinate, semantic-schema, or entry changes alter behavior
identity. Digest matches are always checked against complete canonical bytes.

`CompletedOperationalBehaviorIdentity` is entry-bound completed authority, not
an extensional quotient across definitions. The exact final program payload
contains:

```text
ordered_completed_components
ordered_definition_bindings: [
    {
        canonical_definition_identity,
        completed_component_identity,
        component_entry_ordinal,
        completed_operational_behavior_identity,
    }
]
evidence_manifest_identity
```

Components are identity-sorted after dependency-first construction. Definition
bindings are sorted by complete canonical definition identity, include every
definition exactly once, and reject substitution, omission, duplication,
foreign definitions, or a wrong entry ordinal. The same behavior multiset under
a different definition assignment produces different final bytes.

Exactly one `CompletedDefinitionOperationalSummary` binds each definition to
its refined summary, endpoint outcome, completed component/entry, direct-only
dependency manifest, may-failure index, and behavior identity.

Final record variants are:

```text
CompleteMatchDischarge
CandidateConformanceDischarge
OpenProtocolAdmissionDischarge
InapplicableUseValidation
```

The open variant is part of the complete final schema but is not constructible
from current production authority. Inapplicability is validation of nonuse, not
proof of the declaration's truth.

## 8. Publication, budgets, and lifecycle boundary

Only `EffectAuditFinalization::run(Ea3eReadyOperationalProgram)` may publish the
sealed `EffectAuditedMonoCatProgram`. The artifact retains the exact EA-3E
source, completed components and summaries, behavior identities, evidence
manifest, final program identity, and readiness/resource witness. There is no
raw-parts, deserialization, mutable-table, detached-manifest, fixture, or
proof-minting clone route.

The future `UsageLinearityAudit` consumes only this artifact. Because that pass
does not yet exist, EA-4-C freezes the production pipeline at
`EffectAuditedMonoCatProgram`.

The exact canonical driver is `EffectAuditPipeline::run` over the
`MonomorphizedMonoCatProgram`. It performs evidence/signature/materialization,
begins the existing preparation session, seals an empty explicit-declaration
snapshot, executes EA-2 through EA-3E, executes EA-4, and returns only
`EffectAuditedCompilation`. It is target-independent and retains no selected
target or optimization configuration.

`lower_to_lir`, backend-legal compilation, and JIT remain as fail-closed shims:
they delegate through that route and return `UsageLinearityAuditUnavailable`
carrying the completed EffectAudited result. They publish no downstream
artifact. `Linker::link_effect_audited` becomes canonical;
old LIR-producing Linker methods and `layout_translator::translate` leave the
production surface. Materialized `open_for_optimization` and raw optimizer
entry are unavailable in non-test builds.

Source-to-backend regression cases move from integration tests into in-crate
`#[cfg(test)]` modules; the e-graph example benchmark becomes an ignored
in-crate fixture. Test helpers cannot mint production typestates and cannot be
enabled through a public feature.

The implementation ownership remains fixed:

```text
EA-4-A:
    reconstruct declaration/use cardinality and producer census
    classify origin and existing V1 claim shape
    stage deterministic policy outcomes
    publish no completed behavior, discharge, or typestate

EA-4-B:
    construct completed callable/control components and definition behavior
    publish no origin discharge or typestate

EA-4-C:
    combine A and B
    apply profile support, comparison, and deterministic precedence
    construct final records and identities
    solely publish EffectAuditedMonoCatProgram
```

The contract gives separate checked limits to proof/admission records,
components, members, references, canonical bytes, summaries, identities,
discharges, reconstruction, and aggregate work. All graph work, encoding,
reconstruction, cleanup, and destruction is iterative and must pass on a
512 KiB stack. Fifteen failure-injection points must publish no partial record,
identity, or typestate.

## 9. Authority-status legend

| Label in this review package | Meaning |
| --- | --- |
| Current source fact | Directly present at `7d69ee`; not an EA-4 implementation claim |
| Supported EA-4 V1 authority | Implementable using a frozen production authority and exact validation algorithm |
| Unsupported current origin/profile | Current source lacks the required verifier, admission authority, or lawful claim shape; publication must fail closed |
| Future profile/bridge | Requires its own versioned contract and review; excluded from EA-4 |
| Fixture-only proof source | May test validation logic but cannot publish production authority |

No production EA-4 code, `UsageLinearityAudit`, new proof source, new endpoint
producer, new bound profile, target/representation/ownership authority, or
backend behavior is claimed by this package.

## 10. Adversarial questions for review

1. Does the corrected matrix now make clear that the EA-1 registry proves local
   primitive facts but not `TrustedPrimitiveContract` provenance?
2. Is a separately reviewed primitive-to-protocol/declaration authority the
   minimum future bridge required before any trusted-primitive discharge?
3. Is it correct to reject every currently representable applicable origin,
   including trusted-primitive, rather than inventing a verifier?
4. Can any existing imported/MasterGraph/dictionary path prove external truth,
   contrary to the source findings above?
5. Does the total use-to-declaration relation preserve zero-to-many declaration
   use cardinality while the disjoint use partitions cover every explicit use?
6. Can one source site be represented twice under local and canonical protocol
   identities without the proposed mismatch check catching it?
7. Does the combined callable/control graph include every callback,
   `Iterate` recurrence, and cross-namespace requirement?
8. Are stable coordinates complete enough to distinguish occurrence, region,
   arm, callback component path, recurrence role, and member entry?
9. Can external component identity plus entry ordinal ever be ambiguous under
   insertion-order or arena perturbation?
10. Does any canonical field indirectly retain a local arena ID, pointer,
    display name, target fact, or hash-map order?
11. Does the component-insensitive classification preserve the existing V1
    grammar while rejecting every nonmaximal ordered recursive/control claim?
12. Is `Totality` checked independently for a component-insensitive
    `ConservativeUnknown` claim, while maximal unknown without a claim remains
    declaration- and discharge-free?
13. Can endpoint inapplicability ever be published from the fixture registry or
    treated as proof that an unused declaration is true?
14. Does the evidence/behavior identity split prevent provenance changes from
    rewriting semantic behavior while still changing final program authority?
15. Is a direct-only dependency manifest sufficient for reconstruction without
    smuggling transitive closure into behavior identity?
16. Does independent reconstruction avoid trusting pending lists, local indexes,
    staged components, or stored fingerprints?
17. Are the exact resource limits separately charged, overflow-checked, and
    tested at exact success and one-below failure?
18. Are SCC decomposition, canonicalization, cleanup, and destruction fully
    iterative under the 512 KiB stack requirement?
19. Does EA-4-C actually remove the materialized-to-optimizer authority without
    fabricating a nominal UsageLinearity proof?
20. Can any public, fixture, legacy, deserialization, or raw-parts route mint or
    bypass `EffectAuditedMonoCatProgram`?

The corrected contract now requires 90 executable crucibles. Cases 66–70 cover
producer reachability and the primitive-fact/provenance firewall; 71–75 cover
the exact definition-to-behavior mapping; and 76–81 cover the canonical
EffectAudited cutoff and nonproduction backend harness. Cases 82–90 cover
many-to-one declaration/use cardinality, component-insensitive V1 comparison,
independent totality, and deterministic per-use and cross-use diagnostics.

## 11. Requested review disposition

Please classify the contract as one of:

```text
GO
GO WITH BOUNDED CONTRACT CORRECTIONS
NO-GO — source authority is insufficient or the boundary is unsound
```

The review should distinguish a contract defect from an intentionally
fail-closed result. An unsupported current origin, open admission, or completed
V1 profile is not by itself a reason to weaken EA-4 or add a new authority.
