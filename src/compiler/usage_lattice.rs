//! Prototype of the semantic usage lattice and a per-definition usage summary
//! (cloud session 6; R4 of `cloud-reports/REDESIGN_REVIEW.md`).
//!
//! Throwaway experiment: this module is not an adopted UsageLinearityAudit.
//! Its result is qualified to the named prototype profile
//! [`USAGE_PROFILE_IDENTITY`] and is never a full-coverage UsageAudited token.
//!
//! Specification sources (installed target 0.5.0-review.2 unless noted):
//! - TARGET-EFFECT-004: two independent capabilities, four classes;
//! - TARGET-EFFECT-005: duplicate and discard only when authorized;
//! - TARGET-EFFECT-006: exact consumption on every reachable path, no
//!   duplication or implicit discard without authority, no use after consume;
//! - TARGET-EFFECT-008: structural derivation; a callable is a capability
//!   boundary governed by its protocol; recursion by greatest fixed point;
//! - TARGET-PIPE-009: the audit consumes the effect-audited module;
//! - `docs/compiler/USAGE_LINEARITY_AUDIT.md` sections 3, 6, 9 and 12.
//!
//! The analysis is an abstract interpretation of each point-free MonoCat body.
//! Every value the body handles is a tree of atoms; each atom carries its
//! capability and, on each path, a consumption range over {0, 1, many}. A
//! range that may be 0 demands Discardable; one that may exceed 1 demands
//! Duplicable. The demanded capability must lie below the available one in
//! the lattice order.

use std::collections::{BTreeMap, BTreeSet};

use cranelift_entity::{EntityRef, PrimaryMap};

use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::callable_topology::{CallableEdge, CallableTopology, EnvironmentConsumption};
use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId, SemanticObjectId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

/// The prototype's coverage profile. A result names it; nothing converts it
/// into an unqualified UsageAudited result.
pub const USAGE_PROFILE_IDENTITY: &str = "loom.usage-lattice-prototype";
pub const USAGE_PROFILE_VERSION: u32 = 1;

/// Upper bound on whole-program summary iterations. Each iteration either
/// widens some summary component of a finite lattice or stops, so a converging
/// program needs at most a few passes; the bound only fails closed.
const MAX_SUMMARY_ITERATIONS: usize = 64;

// ---------------------------------------------------------------------------
// The lattice (TARGET-EFFECT-004)
// ---------------------------------------------------------------------------

/// Two independent semantic capabilities. Ordered only by the semantic
/// partial order (`PartialOrd` below); there is no total `Ord`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UsageCapability {
    pub duplicable: bool,
    pub discardable: bool,
}

/// The four usage classes of TARGET-EFFECT-004. Ordered only by the
/// semantic partial order (Affine and Relevant are incomparable); use
/// [`UsageClass::serialization_index`] for a fixed listing order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UsageClass {
    /// Neither capability: exactly one authorized consumption on every path.
    Linear,
    /// Discardable only: at most one consumption.
    Affine,
    /// Duplicable only: at least one authorized use.
    Relevant,
    /// Both: zero or more uses.
    Unrestricted,
}

impl UsageClass {
    pub const ALL: [UsageClass; 4] = [
        UsageClass::Linear,
        UsageClass::Affine,
        UsageClass::Relevant,
        UsageClass::Unrestricted,
    ];

    pub const fn capability(self) -> UsageCapability {
        match self {
            UsageClass::Linear => UsageCapability::LINEAR,
            UsageClass::Affine => UsageCapability::AFFINE,
            UsageClass::Relevant => UsageCapability::RELEVANT,
            UsageClass::Unrestricted => UsageCapability::UNRESTRICTED,
        }
    }

    /// The lattice order on classes (see [`UsageCapability::le`]).
    pub const fn le(self, other: UsageClass) -> bool {
        self.capability().le(other.capability())
    }

    /// The obligation at each reachable normal or recoverable exit.
    pub const fn obligation(self) -> &'static str {
        match self {
            UsageClass::Unrestricted => "zero or more authorized uses",
            UsageClass::Affine => "at most one consumption; authorized discard permitted",
            UsageClass::Relevant => "at least one authorized use/discharge",
            UsageClass::Linear => "exactly one authorized consumption/discharge",
        }
    }

    /// A named, fixed serialization order (Linear, Affine, Relevant,
    /// Unrestricted). It is a listing order, not the lattice order.
    pub const fn serialization_index(self) -> u8 {
        match self {
            UsageClass::Linear => 0,
            UsageClass::Affine => 1,
            UsageClass::Relevant => 2,
            UsageClass::Unrestricted => 3,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            UsageClass::Unrestricted => "unrestricted",
            UsageClass::Affine => "affine",
            UsageClass::Relevant => "relevant",
            UsageClass::Linear => "linear",
        }
    }
}

impl PartialOrd for UsageClass {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.capability().partial_cmp(&other.capability())
    }
}

impl PartialOrd for UsageCapability {
    /// The lattice order: `None` for incomparable capabilities.
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match (UsageCapability::le(*self, *other), UsageCapability::le(*other, *self)) {
            (true, true) => Some(std::cmp::Ordering::Equal),
            (true, false) => Some(std::cmp::Ordering::Less),
            (false, true) => Some(std::cmp::Ordering::Greater),
            (false, false) => None,
        }
    }
}

impl UsageCapability {
    pub const UNRESTRICTED: Self = Self {
        duplicable: true,
        discardable: true,
    };
    pub const AFFINE: Self = Self {
        duplicable: false,
        discardable: true,
    };
    pub const RELEVANT: Self = Self {
        duplicable: true,
        discardable: false,
    };
    pub const LINEAR: Self = Self {
        duplicable: false,
        discardable: false,
    };

    pub const fn class(self) -> UsageClass {
        match (self.duplicable, self.discardable) {
            (true, true) => UsageClass::Unrestricted,
            (false, true) => UsageClass::Affine,
            (true, false) => UsageClass::Relevant,
            (false, false) => UsageClass::Linear,
        }
    }

    /// Greatest lower bound: what a composite of both values supports.
    pub const fn meet(self, other: Self) -> Self {
        Self {
            duplicable: self.duplicable && other.duplicable,
            discardable: self.discardable && other.discardable,
        }
    }

    /// Least upper bound: combines two independent proofs about one value.
    pub const fn join(self, other: Self) -> Self {
        Self {
            duplicable: self.duplicable || other.duplicable,
            discardable: self.discardable || other.discardable,
        }
    }

    /// `self ⊑ other`: every capability `self` has, `other` has too.
    /// Linear is the bottom, Unrestricted the top, and Affine and Relevant are
    /// incomparable.
    pub const fn le(self, other: Self) -> bool {
        (!self.duplicable || other.duplicable) && (!self.discardable || other.discardable)
    }

    /// An available capability satisfies a demand when the demand lies below it.
    pub const fn satisfies(self, demand: Self) -> bool {
        demand.le(self)
    }
}

// ---------------------------------------------------------------------------
// Use counting
// ---------------------------------------------------------------------------

/// How many consuming uses one path makes of one value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Multiplicity {
    Zero,
    One,
    Many,
}

impl Multiplicity {
    pub const fn add(self, other: Self) -> Self {
        match (self, other) {
            (Multiplicity::Zero, value) | (value, Multiplicity::Zero) => value,
            _ => Multiplicity::Many,
        }
    }
}

/// The consumption counts a value may receive across all paths reaching a
/// point: `min` on the least-consuming path, `max` on the most-consuming one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UseRange {
    pub min: Multiplicity,
    pub max: Multiplicity,
}

impl UseRange {
    pub const NONE: Self = Self {
        min: Multiplicity::Zero,
        max: Multiplicity::Zero,
    };
    pub const ONCE: Self = Self {
        min: Multiplicity::One,
        max: Multiplicity::One,
    };

    /// Sequential or parallel uses on one path add.
    pub const fn add(self, other: Self) -> Self {
        Self {
            min: self.min.add(other.min),
            max: self.max.add(other.max),
        }
    }

    /// Alternative paths join.
    pub fn join(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    /// The capability this range demands of the value it counts.
    pub const fn demand(self) -> UsageCapability {
        UsageCapability {
            duplicable: matches!(self.max, Multiplicity::Many),
            discardable: matches!(self.min, Multiplicity::Zero),
        }
    }
}

// ---------------------------------------------------------------------------
// Value-space derivation (TARGET-EFFECT-008)
// ---------------------------------------------------------------------------

/// The rule that fixed a value space's capability. Builtin entries mirror
/// `BuiltinUsageCapabilityRegistryV1` of USAGE_LINEARITY_AUDIT.md section 3.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CapabilityRule {
    BuiltinUnit,
    BuiltinI64,
    BuiltinBool,
    /// An empty product read through Unit authority.
    EmptyProductAsUnit,
    /// Meet of every component (greatest fixed point under recursion).
    Product,
    /// Meet of every alternative (greatest fixed point under recursion).
    Sum,
    /// The protocol's exposed guarantee (PROPOSED reading of the current
    /// `required_*` flags, USAGE_LINEARITY_AUDIT.md section 6).
    CallableProtocolGuarantee,
}

impl CapabilityRule {
    pub const fn identity(self) -> &'static str {
        match self {
            CapabilityRule::BuiltinUnit => "loom.usage.builtin-v1.unit",
            CapabilityRule::BuiltinI64 => "loom.usage.builtin-v1.i64",
            CapabilityRule::BuiltinBool => "loom.usage.builtin-v1.bool",
            CapabilityRule::EmptyProductAsUnit => "loom.usage.prototype-v1.empty-product-as-unit",
            CapabilityRule::Product => "loom.usage.prototype-v1.product-meet",
            CapabilityRule::Sum => "loom.usage.prototype-v1.sum-meet",
            CapabilityRule::CallableProtocolGuarantee => {
                "loom.usage.prototype-v1.callable-protocol-guarantee"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CapabilityDerivationRefusal {
    UnknownObject(SemanticObjectId),
    EmptyCoproduct(SemanticObjectId),
    /// K72-F04: a raw empty product without the constructor's
    /// Unit-equivalence evidence (ULA 219-224, DC-7).
    EmptyProductWithoutUnitEvidence(SemanticObjectId),
    /// Evidence issued for a different object than the one now at its id.
    UnitEvidenceMismatch(SemanticObjectId),
    MissingProtocol {
        object: SemanticObjectId,
        protocol: CallableEntrySignatureId,
    },
}

/// The exposed protocol facts the audit reads for a callable value space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtocolUsageFacts {
    pub guarantee: UsageCapability,
    pub environment: EnvironmentConsumption,
}

impl ProtocolUsageFacts {
    pub fn from_topology(
        topology: &CallableTopology,
        protocol: CallableEntrySignatureId,
    ) -> Option<Self> {
        topology
            .protocol_requirement(protocol)
            .map(|requirement| Self {
                guarantee: UsageCapability {
                    duplicable: requirement.required_duplicable,
                    discardable: requirement.required_discardable,
                },
                environment: requirement.environment_consumption,
            })
    }
}

/// Which protocol guarantee the audit reads for callables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProtocolGuaranteePolicy {
    /// Today's behaviour: the `required_*` flags read as exposed guarantees
    /// (all false in the current uniform record).
    #[default]
    RequiredFlags,
    /// Measurement counterfactual only, never an adopted rule: every protocol
    /// guarantees Unrestricted, and every construction must still satisfy it
    /// (`ProtocolGuaranteeNotSatisfied` otherwise).
    CounterfactualUnrestricted,
    /// Measurement control only: every protocol guarantees this class.
    CounterfactualClass(UsageClass),
}

impl ProtocolGuaranteePolicy {
    pub fn apply(self, facts: ProtocolUsageFacts) -> ProtocolUsageFacts {
        match self {
            ProtocolGuaranteePolicy::RequiredFlags => facts,
            ProtocolGuaranteePolicy::CounterfactualUnrestricted => ProtocolUsageFacts {
                guarantee: UsageCapability::UNRESTRICTED,
                ..facts
            },
            ProtocolGuaranteePolicy::CounterfactualClass(class) => ProtocolUsageFacts {
                guarantee: class.capability(),
                ..facts
            },
        }
    }
}

/// Every value space's derived capability and the rule that fixed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueSpaceCapabilities {
    entries: BTreeMap<SemanticObjectId, (UsageCapability, CapabilityRule)>,
    pub iterations: usize,
}

impl ValueSpaceCapabilities {
    pub fn get(&self, object: SemanticObjectId) -> Option<UsageCapability> {
        self.entries.get(&object).map(|(capability, _)| *capability)
    }

    pub fn rule(&self, object: SemanticObjectId) -> Option<CapabilityRule> {
        self.entries.get(&object).map(|(_, rule)| *rule)
    }

    pub fn entries(&self) -> impl Iterator<Item = (SemanticObjectId, UsageCapability, CapabilityRule)> + '_ {
        self.entries
            .iter()
            .map(|(object, (capability, rule))| (*object, *capability, *rule))
    }
}

/// Upstream evidence that an empty product was constructed as Unit. DC-7:
/// elaboration's product constructor supplies it and the usage audit checks
/// it. No producer exists in the compiler yet, so production passes none and
/// raw empty products are refused in this profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitEquivalenceEvidence {
    /// The exact object each piece of evidence was issued for.
    issued: BTreeMap<SemanticObjectId, SemanticObject>,
}

impl UnitEquivalenceEvidence {
    pub fn issue(&mut self, object: SemanticObjectId, issued_for: SemanticObject) {
        self.issued.insert(object, issued_for);
    }
}

/// Derives every value space's capability as the greatest fixed point of the
/// structural equations: start from Unrestricted and lower until stable. On an
/// acyclic table this is plain structural derivation; on a cyclic one it is
/// the greatest fixed point TARGET-EFFECT-008 names for recursive spaces.
pub fn derive_value_space_capabilities(
    objects: &PrimaryMap<SemanticObjectId, SemanticObject>,
    protocol: impl Fn(CallableEntrySignatureId) -> Option<ProtocolUsageFacts>,
    unit_evidence: &UnitEquivalenceEvidence,
) -> Result<ValueSpaceCapabilities, CapabilityDerivationRefusal> {
    // Evidence must bind exactly the object now at its id.
    for (object, issued_for) in &unit_evidence.issued {
        if objects.get(*object) != Some(issued_for)
            || !matches!(issued_for, SemanticObject::Product(fields) if fields.is_empty())
        {
            return Err(CapabilityDerivationRefusal::UnitEvidenceMismatch(*object));
        }
    }
    let mut rules = BTreeMap::new();
    for (id, object) in objects.iter() {
        let rule = match object {
            SemanticObject::Unit => CapabilityRule::BuiltinUnit,
            SemanticObject::I64 => CapabilityRule::BuiltinI64,
            SemanticObject::Bool => CapabilityRule::BuiltinBool,
            SemanticObject::Callable(signature) => {
                if protocol(*signature).is_none() {
                    return Err(CapabilityDerivationRefusal::MissingProtocol {
                        object: id,
                        protocol: *signature,
                    });
                }
                CapabilityRule::CallableProtocolGuarantee
            }
            SemanticObject::Product(fields) if fields.is_empty() => {
                if !unit_evidence.issued.contains_key(&id) {
                    return Err(CapabilityDerivationRefusal::EmptyProductWithoutUnitEvidence(id));
                }
                CapabilityRule::EmptyProductAsUnit
            }
            SemanticObject::Product(fields) => {
                for field in fields {
                    if objects.get(*field).is_none() {
                        return Err(CapabilityDerivationRefusal::UnknownObject(*field));
                    }
                }
                CapabilityRule::Product
            }
            SemanticObject::Sum(alternatives) if alternatives.is_empty() => {
                return Err(CapabilityDerivationRefusal::EmptyCoproduct(id));
            }
            SemanticObject::Sum(alternatives) => {
                for alternative in alternatives {
                    if objects.get(*alternative).is_none() {
                        return Err(CapabilityDerivationRefusal::UnknownObject(*alternative));
                    }
                }
                CapabilityRule::Sum
            }
        };
        rules.insert(id, rule);
    }

    let mut current: BTreeMap<SemanticObjectId, UsageCapability> = objects
        .keys()
        .map(|id| (id, UsageCapability::UNRESTRICTED))
        .collect();
    let mut iterations = 0;
    loop {
        iterations += 1;
        let mut changed = false;
        for (id, object) in objects.iter() {
            let next = match object {
                SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => {
                    UsageCapability::UNRESTRICTED
                }
                SemanticObject::Callable(signature) => {
                    protocol(*signature)
                        .expect("protocol presence checked above")
                        .guarantee
                }
                SemanticObject::Product(parts) | SemanticObject::Sum(parts) => parts
                    .iter()
                    .fold(UsageCapability::UNRESTRICTED, |acc, part| acc.meet(current[part])),
            };
            if next != current[&id] {
                current.insert(id, next);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Ok(ValueSpaceCapabilities {
        entries: current
            .into_iter()
            .map(|(id, capability)| (id, (capability, rules[&id])))
            .collect(),
        iterations,
    })
}

/// Shape-level capabilities for nodes that carry no semantic signature.
///
/// Prototype shortcut (PROPOSED, not specification authority): inside closure
/// bodies the semantic signature table leaves most nodes unsigned because
/// their input holds the hidden environment, so the analysis reads value
/// shapes from the structure table every reachable node has. Capabilities
/// still come only from semantic rules: the builtin registry for the scalars
/// the semantic universe names (I64, Bool), meets for products and sums, and
/// the protocol guarantee for callables. Physical-only scalars and carriers
/// have no semantic rule here and fail closed when a value of them is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureCapabilityRefusal {
    NonSemanticScalar(StructureId),
    CarrierWithoutRule(StructureId),
    EmptyCoproduct(StructureId),
    UnknownStructure(StructureId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructureCapabilities {
    entries: Vec<Result<UsageCapability, StructureCapabilityRefusal>>,
    pub iterations: usize,
}

impl StructureCapabilities {
    pub fn get(&self, structure: StructureId) -> Result<UsageCapability, StructureCapabilityRefusal> {
        self.entries
            .get(structure.index())
            .copied()
            .unwrap_or(Err(StructureCapabilityRefusal::UnknownStructure(structure)))
    }
}

/// Greatest fixed point over the structure table, as for value spaces.
/// `callable` is the guarantee every closure leaf gets when its exact protocol
/// is not identified at that point: the meet of all protocol guarantees.
pub fn derive_structure_capabilities(
    structures: &StructureGraph,
    callable: UsageCapability,
) -> StructureCapabilities {
    // K72-F02: three phases, each monotone and bounded, so a cycle through
    // several unsupported leaves cannot make first-error witnesses alternate.
    let count = structures.nodes.len();
    let children = |id: StructureId| -> &[StructureId] {
        match &structures.nodes[id] {
            ConcreteStructure::Product { fields: parts }
            | ConcreteStructure::Sum { variants: parts } => parts,
            _ => &[],
        }
    };
    // Phase 1: each shape's own leaf refusal, if any.
    let own: Vec<Option<StructureCapabilityRefusal>> = structures
        .nodes
        .iter()
        .map(|(id, structure)| {
            if structures.carrier_applications.get(id).is_some_and(Option::is_some) {
                return Some(StructureCapabilityRefusal::CarrierWithoutRule(id));
            }
            match structure {
                ConcreteStructure::Scalar(ScalarStructure::I64 | ScalarStructure::Bool)
                | ConcreteStructure::Unit
                | ConcreteStructure::Closure => None,
                ConcreteStructure::Scalar(_) => Some(StructureCapabilityRefusal::NonSemanticScalar(id)),
                ConcreteStructure::Sum { variants } if variants.is_empty() => {
                    Some(StructureCapabilityRefusal::EmptyCoproduct(id))
                }
                ConcreteStructure::Product { fields: parts }
                | ConcreteStructure::Sum { variants: parts } => parts
                    .iter()
                    .find(|part| part.index() >= count)
                    .map(|part| StructureCapabilityRefusal::UnknownStructure(*part)),
            }
        })
        .collect();
    // Phase 2: "unsupported" is absorbing: a least fixed point of
    // own-refusal OR any unsupported child. It only turns false to true, so
    // it stabilizes within `count + 1` sweeps.
    let mut unsupported: Vec<bool> = own.iter().map(Option::is_some).collect();
    let mut iterations = 0;
    loop {
        iterations += 1;
        let mut changed = false;
        for id in structures.nodes.keys() {
            if !unsupported[id.index()]
                && children(id).iter().any(|child| unsupported[child.index()])
            {
                unsupported[id.index()] = true;
                changed = true;
            }
        }
        if !changed || iterations > count + 1 {
            break;
        }
    }
    // Phase 3: capabilities over supported shapes only, as a greatest fixed
    // point lowered from Unrestricted (at most 2 * count + 1 sweeps).
    let mut capabilities = vec![UsageCapability::UNRESTRICTED; count];
    loop {
        iterations += 1;
        let mut changed = false;
        for (id, structure) in structures.nodes.iter() {
            if unsupported[id.index()] {
                continue;
            }
            let next = match structure {
                ConcreteStructure::Closure => callable,
                _ => children(id).iter().fold(UsageCapability::UNRESTRICTED, |acc, child| {
                    acc.meet(capabilities[child.index()])
                }),
            };
            if capabilities[id.index()] != next {
                capabilities[id.index()] = next;
                changed = true;
            }
        }
        if !changed || iterations > 4 * count + 4 {
            break;
        }
    }
    // The diagnostic is chosen separately and deterministically: the first
    // own refusal reached breadth-first in child order.
    let diagnose = |root: StructureId| -> StructureCapabilityRefusal {
        let mut seen = vec![false; count];
        let mut queue = std::collections::VecDeque::from([root]);
        seen[root.index()] = true;
        while let Some(id) = queue.pop_front() {
            if let Some(refusal) = own[id.index()] {
                return refusal;
            }
            for child in children(id) {
                if child.index() < count && !seen[child.index()] && unsupported[child.index()] {
                    seen[child.index()] = true;
                    queue.push_back(*child);
                }
            }
        }
        StructureCapabilityRefusal::UnknownStructure(root)
    };
    let entries = structures
        .nodes
        .keys()
        .map(|id| {
            if unsupported[id.index()] {
                Err(diagnose(id))
            } else {
                Ok(capabilities[id.index()])
            }
        })
        .collect();
    StructureCapabilities {
        entries,
        iterations,
    }
}

// ---------------------------------------------------------------------------
// Summaries and refusals
// ---------------------------------------------------------------------------

/// Where an analysed value came from, for summaries and refusals.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ValueOrigin {
    Parameter { path: Box<[u16]> },
    Capture { path: Box<[u16]> },
    Literal(MonoCatId),
    StaticFunction(DefId),
    GlobalValue(DefId),
    PrimitiveResult(MonoCatId),
    Closure(MonoCatId),
    CallResult(MonoCatId),
    Injection(MonoCatId),
    CasePayload(MonoCatId),
    BranchJoin(MonoCatId),
    LoopState(MonoCatId),
    LoopResult(MonoCatId),
    CurrentClosure(MonoCatId),
}

/// R4's four words for what a definition does with one parameter leaf.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParameterMode {
    /// Consumed exactly once on every path.
    Consumed,
    /// Never consumed, observed at least once; the caller keeps the obligation.
    Borrowed,
    /// May be consumed more than once: needs Duplicable.
    Copied,
    /// May be left unconsumed on some path: needs Discardable.
    Dropped,
}

/// Whether call sites may rely on the inferred borrow mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParameterConvention {
    /// Only called directly: a borrow-only parameter stays with the caller.
    Inferred,
    /// Reachable as a first-class callable, from the host, or a closure body:
    /// the callee owns every parameter (the protocol's uniform convention).
    Exposed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeafUsage {
    pub path: Box<[u16]>,
    /// The leaf's shape (see [`derive_structure_capabilities`]).
    pub structure: StructureId,
    pub capability: UsageCapability,
    pub consumed: UseRange,
    pub borrowed: bool,
    pub mode: ParameterMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionUsageSummary {
    pub definition: DefId,
    pub name: String,
    pub kind: DefinitionKind,
    pub convention: ParameterConvention,
    /// One entry per parameter leaf, in input order.
    pub parameters: Vec<LeafUsage>,
    /// For closures: the borrowed environment's leaves.
    pub captures: Vec<LeafUsage>,
    /// Meet of the capabilities of everything the definition returns.
    pub result_capability: UsageCapability,
}

impl DefinitionUsageSummary {
    fn parameter_mode(&self, path: &[u16]) -> Option<ParameterMode> {
        self.parameters
            .iter()
            .find(|leaf| &*leaf.path == path)
            .map(|leaf| leaf.mode)
    }

    /// Joins two approximations: ranges widen, borrows accumulate, the result
    /// capability lowers. Used only to reach the whole-program fixed point.
    fn widen(&self, newer: &Self) -> Self {
        let merge = |old: &[LeafUsage], new: &[LeafUsage]| -> Vec<LeafUsage> {
            old.iter()
                .zip(new)
                .map(|(old, new)| {
                    let consumed = old.consumed.join(new.consumed);
                    let borrowed = old.borrowed || new.borrowed;
                    LeafUsage {
                        consumed,
                        borrowed,
                        mode: mode_of(consumed, borrowed, self.convention),
                        ..old.clone()
                    }
                })
                .collect()
        };
        Self {
            parameters: merge(&self.parameters, &newer.parameters),
            captures: merge(&self.captures, &newer.captures),
            result_capability: self.result_capability.meet(newer.result_capability),
            ..self.clone()
        }
    }
}

fn mode_of(consumed: UseRange, borrowed: bool, convention: ParameterConvention) -> ParameterMode {
    match (consumed.min, consumed.max) {
        (_, Multiplicity::Many) => ParameterMode::Copied,
        (_, Multiplicity::Zero) if borrowed && convention == ParameterConvention::Inferred => {
            ParameterMode::Borrowed
        }
        (_, Multiplicity::Zero) | (Multiplicity::Zero, _) => ParameterMode::Dropped,
        _ => ParameterMode::Consumed,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsageRefusal {
    CapabilityDerivation(CapabilityDerivationRefusal),
    /// A value consumed more than once where it may not be duplicated.
    DuplicatedWithoutAuthority {
        definition: String,
        value: ValueOrigin,
        capability: UsageCapability,
        consumed: UseRange,
    },
    /// A value left unconsumed where it may not be discarded.
    DiscardedWithoutAuthority {
        definition: String,
        value: ValueOrigin,
        capability: UsageCapability,
        consumed: UseRange,
    },
    /// An observation after a possible consumption of a nonduplicable value.
    UseAfterConsume {
        definition: String,
        value: ValueOrigin,
        capability: UsageCapability,
    },
    /// A borrowed capture or the current closure moved out without Duplicable.
    BorrowedValueConsumed {
        definition: String,
        value: ValueOrigin,
        capability: UsageCapability,
    },
    /// A construction weaker than what its protocol guarantees to clients.
    ProtocolGuaranteeNotSatisfied {
        definition: String,
        node: MonoCatId,
        intrinsic: UsageCapability,
        guarantee: UsageCapability,
    },
    /// Every reference copies the global's value, so it needs Duplicable.
    NonDuplicableGlobalReference {
        definition: String,
        global: DefId,
        capability: UsageCapability,
    },
    /// A node outside the prototype profile or phase-inappropriate here.
    UnsupportedNode {
        definition: String,
        node: MonoCatId,
        reason: &'static str,
    },
    /// Missing semantic signature, protocol or structure the rules need.
    MissingAuthority {
        definition: String,
        node: Option<MonoCatId>,
        what: &'static str,
    },
    FixpointNotReached {
        iterations: usize,
    },
    /// A value of a shape with no semantic capability rule in this profile.
    ValueShapeWithoutRule {
        definition: String,
        refusal: StructureCapabilityRefusal,
    },
}

impl UsageRefusal {
    /// A stable short label, used by the census.
    pub fn kind(&self) -> &'static str {
        match self {
            UsageRefusal::CapabilityDerivation(_) => "capability-derivation",
            UsageRefusal::DuplicatedWithoutAuthority { .. } => "duplicated-without-authority",
            UsageRefusal::DiscardedWithoutAuthority { .. } => "discarded-without-authority",
            UsageRefusal::UseAfterConsume { .. } => "use-after-consume",
            UsageRefusal::BorrowedValueConsumed { .. } => "borrowed-value-consumed",
            UsageRefusal::ProtocolGuaranteeNotSatisfied { .. } => "protocol-guarantee-not-satisfied",
            UsageRefusal::NonDuplicableGlobalReference { .. } => "non-duplicable-global-reference",
            UsageRefusal::UnsupportedNode { .. } => "unsupported-node",
            UsageRefusal::MissingAuthority { .. } => "missing-authority",
            UsageRefusal::FixpointNotReached { .. } => "fixpoint-not-reached",
            UsageRefusal::ValueShapeWithoutRule { .. } => "value-shape-without-rule",
        }
    }
}

/// The accepted result, qualified to the prototype profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageAuditReport {
    pub profile: &'static str,
    pub profile_version: u32,
    pub value_spaces: ValueSpaceCapabilities,
    pub structures: StructureCapabilities,
    pub summaries: Vec<DefinitionUsageSummary>,
    pub summary_iterations: usize,
}

impl UsageAuditReport {
    pub fn summary(&self, name: &str) -> Option<&DefinitionUsageSummary> {
        self.summaries.iter().find(|summary| summary.name == name)
    }
}

/// A refused program: every refusal found, plus whatever summaries exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageLinearityRefusal {
    pub refusals: Vec<UsageRefusal>,
    pub summaries: Vec<DefinitionUsageSummary>,
}

// ---------------------------------------------------------------------------
// The audit
// ---------------------------------------------------------------------------

/// Audits one callable-materialized module (the exact predecessor EffectAudit
/// sealed). Every definition is checked against its own summary; every direct
/// call against its callee's summary.
pub fn audit_module(
    module: &MonoCatModule,
    structures: &StructureGraph,
    topology: &CallableTopology,
    policy: ProtocolGuaranteePolicy,
) -> Result<UsageAuditReport, UsageLinearityRefusal> {
    let protocol = |signature| {
        ProtocolUsageFacts::from_topology(topology, signature).map(|facts| policy.apply(facts))
    };
    // No Unit-equivalence evidence producer exists yet (K72-F04).
    let value_spaces = derive_value_space_capabilities(
        &module.callable_signatures.objects,
        protocol,
        &UnitEquivalenceEvidence::default(),
    )
        .map_err(|refusal| UsageLinearityRefusal {
            refusals: vec![UsageRefusal::CapabilityDerivation(refusal)],
            summaries: Vec::new(),
        })?;
    // The guarantee for a closure whose exact protocol is not identified at
    // that point: the meet over every protocol (Linear if there is none).
    let mut callable = None::<UsageCapability>;
    for signature in module.callable_signatures.entries.keys() {
        if let Some(facts) = protocol(signature) {
            callable = Some(callable.map_or(facts.guarantee, |acc| acc.meet(facts.guarantee)));
        }
    }
    let structure_capabilities =
        derive_structure_capabilities(structures, callable.unwrap_or(UsageCapability::LINEAR));

    let context = AuditContext {
        module,
        structures,
        topology,
        structure_capabilities: &structure_capabilities,
        exposed: exposed_definitions(module),
        policy,
    };

    let definitions: Vec<DefId> = module.definitions.keys().collect();
    let mut summaries: BTreeMap<DefId, DefinitionUsageSummary> = BTreeMap::new();
    // Each closure's environment capability: the meet over its construction
    // sites of what they capture, lowered from Unrestricted (greatest fixed
    // point, solved together with the summaries).
    let mut environments: BTreeMap<DefId, UsageCapability> = BTreeMap::new();
    let mut iterations = 0;
    let mut converged = false;
    while iterations < MAX_SUMMARY_ITERATIONS {
        iterations += 1;
        let mut changed = false;
        for &definition in &definitions {
            let Ok(run) = context.analyze(definition, &summaries, &environments, false) else {
                continue;
            };
            for (closure, capability) in run.environment_contributions {
                let entry = environments.entry(closure).or_insert(UsageCapability::UNRESTRICTED);
                let lowered = entry.meet(capability);
                if lowered != *entry {
                    *entry = lowered;
                    changed = true;
                }
            }
            let Some(newer) = run.summary else {
                continue;
            };
            let next = match summaries.get(&definition) {
                Some(older) => older.widen(&newer),
                None => newer,
            };
            if summaries.get(&definition) != Some(&next) {
                summaries.insert(definition, next);
                changed = true;
            }
        }
        if !changed {
            converged = true;
            break;
        }
    }

    let mut refusals = Vec::new();
    if !converged {
        refusals.push(UsageRefusal::FixpointNotReached { iterations });
    }
    for &definition in &definitions {
        match context.analyze(definition, &summaries, &environments, true) {
            Ok(run) => {
                if run.summary.is_none() {
                    refusals.push(UsageRefusal::MissingAuthority {
                        definition: module.definitions[definition].name.clone(),
                        node: None,
                        what: "no terminating path: the definition never returns on any finite path",
                    });
                }
                refusals.extend(run.refusals);
            }
            Err(refusal) => refusals.push(refusal),
        }
    }

    let summaries: Vec<DefinitionUsageSummary> = summaries.into_values().collect();
    if refusals.is_empty() {
        Ok(UsageAuditReport {
            profile: USAGE_PROFILE_IDENTITY,
            profile_version: USAGE_PROFILE_VERSION,
            value_spaces,
            structures: structure_capabilities,
            summaries,
            summary_iterations: iterations,
        })
    } else {
        Err(UsageLinearityRefusal {
            refusals,
            summaries,
        })
    }
}

/// Definitions whose parameters the callee must own: closures, definitions
/// referenced as first-class callables, the entry point and exports.
fn exposed_definitions(module: &MonoCatModule) -> BTreeSet<DefId> {
    let mut exposed: BTreeSet<DefId> = module.exports.iter().copied().collect();
    exposed.extend(module.entry_point);
    for (definition, data) in module.definitions.iter() {
        if data.kind == DefinitionKind::Closure {
            exposed.insert(definition);
        }
    }
    for (node, value) in module.graph.nodes.iter() {
        match value {
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => {
                exposed.insert(*func);
            }
            MonoCatNode::CatConstant(_) => {
                if let Some(target) = module.static_definition_targets.get(node).and_then(|id| *id) {
                    if module
                        .definitions
                        .get(target)
                        .is_some_and(|data| data.kind != DefinitionKind::GlobalInitializer)
                    {
                        exposed.insert(target);
                    }
                }
            }
            _ => {}
        }
    }
    exposed
}

struct AuditContext<'a> {
    module: &'a MonoCatModule,
    structures: &'a StructureGraph,
    topology: &'a CallableTopology,
    structure_capabilities: &'a StructureCapabilities,
    exposed: BTreeSet<DefId>,
    policy: ProtocolGuaranteePolicy,
}

struct AnalysisRun {
    summary: Option<DefinitionUsageSummary>,
    refusals: Vec<UsageRefusal>,
    environment_contributions: Vec<(DefId, UsageCapability)>,
}

impl AuditContext<'_> {
    fn analyze(
        &self,
        definition: DefId,
        summaries: &BTreeMap<DefId, DefinitionUsageSummary>,
        environments: &BTreeMap<DefId, UsageCapability>,
        record: bool,
    ) -> Result<AnalysisRun, UsageRefusal> {
        let data = &self.module.definitions[definition];
        let mut analysis = Analysis {
            context: self,
            summaries,
            environment_contributions: Vec::new(),
            owner: definition,
            definition: data.name.clone(),
            atoms: Vec::new(),
            retired: Vec::new(),
            refusals: Vec::new(),
            record,
        };
        let input_space = analysis.node_signature(data.root)?.source;
        let mut ledger = Ledger::reachable();
        let input = match data.kind {
            DefinitionKind::Closure => analysis.closure_input(
                input_space,
                usize::from(data.user_parameter_count),
                environments
                    .get(&definition)
                    .copied()
                    .unwrap_or(UsageCapability::UNRESTRICTED),
                &mut ledger,
            )?,
            DefinitionKind::Function | DefinitionKind::GlobalInitializer => analysis.make_value(
                input_space,
                UsageCapability::LINEAR,
                true,
                &mut ledger,
                &mut |path| ValueOrigin::Parameter { path: path.into() },
                &mut Vec::new(),
            )?,
        };
        let parameter_count = analysis.atoms.len();
        let output = analysis.eval(data.root, &input, &mut ledger)?;
        if !ledger.reachable {
            return Ok(AnalysisRun {
                summary: None,
                refusals: analysis.refusals,
                environment_contributions: analysis.environment_contributions,
            });
        }
        let mut result_capability = UsageCapability::UNRESTRICTED;
        output.for_each_atom(&mut |atom| {
            result_capability = result_capability.meet(analysis.atoms[atom].capability);
        });
        analysis.consume(&output, &mut ledger);

        let convention = if self.exposed.contains(&definition) {
            ParameterConvention::Exposed
        } else {
            ParameterConvention::Inferred
        };
        let mut parameters = Vec::new();
        let mut captures: Vec<LeafUsage> = Vec::new();
        // Environment views made by projections later in the body join the
        // capture leaf they read, aggregated by path.
        for atom in parameter_count..analysis.atoms.len().min(ledger.consumed.len()) {
            let info = &analysis.atoms[atom];
            if let ValueOrigin::Capture { path } = &info.origin {
                let consumed = ledger.consumed[atom];
                let borrowed = ledger.borrowed[atom];
                match captures.iter_mut().find(|leaf| leaf.path == *path) {
                    Some(leaf) => {
                        leaf.consumed = leaf.consumed.add(consumed);
                        leaf.borrowed |= borrowed;
                        leaf.mode = mode_of(leaf.consumed, leaf.borrowed, convention);
                    }
                    None => captures.push(LeafUsage {
                        path: path.clone(),
                        structure: info.space,
                        capability: info.capability,
                        consumed,
                        borrowed,
                        mode: mode_of(consumed, borrowed, convention),
                    }),
                }
            }
        }
        for atom in 0..parameter_count {
            let info = &analysis.atoms[atom];
            let consumed = ledger.consumed[atom];
            let borrowed = ledger.borrowed[atom];
            let leaf = |path: &[u16]| LeafUsage {
                path: path.into(),
                structure: info.space,
                capability: info.capability,
                consumed,
                borrowed,
                mode: mode_of(consumed, borrowed, convention),
            };
            match &info.origin {
                ValueOrigin::Parameter { path } => parameters.push(leaf(path)),
                ValueOrigin::Capture { path } => captures.push(leaf(path)),
                _ => {}
            }
        }
        // A borrow-only parameter of an inferred-convention definition stays
        // with its caller; every other live atom is checked here.
        let exempt: BTreeSet<usize> = (0..parameter_count)
            .filter(|&atom| {
                convention == ParameterConvention::Inferred
                    && mode_of(ledger.consumed[atom], ledger.borrowed[atom], convention)
                        == ParameterMode::Borrowed
            })
            .collect();
        let all = 0..analysis.atoms.len();
        analysis.check_atoms(all, &ledger, &exempt);
        Ok(AnalysisRun {
            summary: Some(DefinitionUsageSummary {
                definition,
                name: data.name.clone(),
                kind: data.kind,
                convention,
                parameters,
                captures,
                result_capability,
            }),
            refusals: analysis.refusals,
            environment_contributions: analysis.environment_contributions,
        })
    }
}

/// An abstract value: known product structure over atoms.
#[derive(Clone, Debug)]
enum AbstractValue {
    Atom(usize),
    Tuple(Vec<AbstractValue>),
}

impl AbstractValue {
    fn for_each_atom(&self, visit: &mut impl FnMut(usize)) {
        match self {
            AbstractValue::Atom(atom) => visit(*atom),
            AbstractValue::Tuple(items) => {
                for item in items {
                    item.for_each_atom(visit);
                }
            }
        }
    }

    fn for_each_leaf(&self, path: &mut Vec<u16>, visit: &mut impl FnMut(&[u16], usize)) {
        match self {
            AbstractValue::Atom(atom) => visit(path, *atom),
            AbstractValue::Tuple(items) => {
                for (index, item) in items.iter().enumerate() {
                    path.push(index as u16);
                    item.for_each_leaf(path, visit);
                    path.pop();
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct AtomInfo {
    capability: UsageCapability,
    /// False for a borrowed view (a closure's environment, the current
    /// closure): it carries no obligation, and moving it out is a copy.
    owned: bool,
    origin: ValueOrigin,
    space: StructureId,
}

/// Per-path state. Atoms are allocated in one table per definition; the
/// ledger records, for each, its consumption range and whether it was
/// observed. An unreachable ledger stands for paths that have not yet been
/// shown to return (recursion before the summaries converge).
#[derive(Clone, Debug)]
struct Ledger {
    reachable: bool,
    consumed: Vec<UseRange>,
    borrowed: Vec<bool>,
}

impl Ledger {
    fn reachable() -> Self {
        Self {
            reachable: true,
            consumed: Vec::new(),
            borrowed: Vec::new(),
        }
    }

    fn grow(&mut self, atoms: usize) {
        self.consumed.resize(atoms, UseRange::NONE);
        self.borrowed.resize(atoms, false);
    }
}

/// One evaluated arm: its exclusive atom allocation range, output and ledger.
struct ArmResult {
    start: usize,
    end: usize,
    output: AbstractValue,
    ledger: Ledger,
}

struct Analysis<'a, 'b> {
    context: &'a AuditContext<'b>,
    summaries: &'a BTreeMap<DefId, DefinitionUsageSummary>,
    environment_contributions: Vec<(DefId, UsageCapability)>,
    owner: DefId,
    definition: String,
    atoms: Vec<AtomInfo>,
    retired: Vec<bool>,
    refusals: Vec<UsageRefusal>,
    record: bool,
}

impl Analysis<'_, '_> {
    fn module(&self) -> &MonoCatModule {
        self.context.module
    }

    fn missing(&self, node: Option<MonoCatId>, what: &'static str) -> UsageRefusal {
        UsageRefusal::MissingAuthority {
            definition: self.definition.clone(),
            node,
            what,
        }
    }

    fn unsupported(&self, node: MonoCatId, reason: &'static str) -> UsageRefusal {
        UsageRefusal::UnsupportedNode {
            definition: self.definition.clone(),
            node,
            reason,
        }
    }

    fn refuse(&mut self, refusal: UsageRefusal) {
        if self.record {
            self.refusals.push(refusal);
        }
    }

    fn node_signature(
        &self,
        node: MonoCatId,
    ) -> Result<crate::lir::types::ConcreteMorphismSignature, UsageRefusal> {
        self.module()
            .node_signatures
            .get(node)
            .and_then(|signature| signature.clone())
            .ok_or_else(|| self.missing(Some(node), "node shape signature"))
    }

    fn structure(&self, structure: StructureId) -> Result<&ConcreteStructure, UsageRefusal> {
        self.context
            .structures
            .nodes
            .get(structure)
            .ok_or_else(|| self.missing(None, "structure"))
    }

    fn space_capability(&self, structure: StructureId) -> Result<UsageCapability, UsageRefusal> {
        self.context
            .structure_capabilities
            .get(structure)
            .map_err(|refusal| UsageRefusal::ValueShapeWithoutRule {
                definition: self.definition.clone(),
                refusal,
            })
    }

    fn protocol_facts(
        &self,
        node: MonoCatId,
        protocol: CallableEntrySignatureId,
    ) -> Result<ProtocolUsageFacts, UsageRefusal> {
        ProtocolUsageFacts::from_topology(self.context.topology, protocol)
            .map(|facts| self.context.policy.apply(facts))
            .ok_or_else(|| self.missing(Some(node), "callable protocol requirement"))
    }

    fn new_atom(&mut self, info: AtomInfo, ledger: &mut Ledger) -> AbstractValue {
        self.atoms.push(info);
        self.retired.push(false);
        ledger.grow(self.atoms.len());
        AbstractValue::Atom(self.atoms.len() - 1)
    }

    /// Builds a fresh value of `space`, expanding known products so that
    /// projections never consume a whole parent. Each leaf's capability is
    /// its space's derived capability joined with `extra` (an independent
    /// proof such as a construction fact or a callee summary).
    fn make_value(
        &mut self,
        space: StructureId,
        extra: UsageCapability,
        owned: bool,
        ledger: &mut Ledger,
        origin: &mut impl FnMut(&[u16]) -> ValueOrigin,
        path: &mut Vec<u16>,
    ) -> Result<AbstractValue, UsageRefusal> {
        let shape = self.structure(space)?.clone();
        if matches!(shape, ConcreteStructure::Unit) {
            return Ok(AbstractValue::Tuple(Vec::new()));
        }
        if let ConcreteStructure::Product { fields } = shape {
            let mut items = Vec::with_capacity(fields.len());
            for (index, field) in fields.iter().enumerate() {
                path.push(index as u16);
                items.push(self.make_value(*field, extra, owned, ledger, origin, path)?);
                path.pop();
            }
            return Ok(AbstractValue::Tuple(items));
        }
        let capability = self.space_capability(space)?.join(extra);
        Ok(self.new_atom(
            AtomInfo {
                capability,
                owned,
                origin: origin(path),
                space,
            },
            ledger,
        ))
    }

    /// A closure body's input is `(((environment, p0), p1), ...)`: the
    /// environment is borrowed (the current uniform protocol record says
    /// `environment_consumption = Borrowed`), the parameters are owned.
    fn closure_input(
        &mut self,
        space: StructureId,
        parameters: usize,
        environment: UsageCapability,
        ledger: &mut Ledger,
    ) -> Result<AbstractValue, UsageRefusal> {
        let mut spine = Vec::with_capacity(parameters);
        let mut head = space;
        for _ in 0..parameters {
            let ConcreteStructure::Product { fields } = self.structure(head)? else {
                return Err(self.missing(None, "closure parameter-packing spine"));
            };
            if fields.len() != 2 {
                return Err(self.missing(None, "binary closure parameter-packing spine"));
            }
            spine.push(fields[1]);
            head = fields[0];
        }
        spine.reverse();
        let mut value = self.make_value(
            head,
            environment,
            false,
            ledger,
            &mut |path| ValueOrigin::Capture { path: path.into() },
            &mut Vec::new(),
        )?;
        for (index, parameter) in spine.into_iter().enumerate() {
            let parameter = self.make_value(
                parameter,
                UsageCapability::LINEAR,
                true,
                ledger,
                &mut |path| {
                    let mut full = vec![index as u16];
                    full.extend_from_slice(path);
                    ValueOrigin::Parameter { path: full.into() }
                },
                &mut Vec::new(),
            )?;
            value = AbstractValue::Tuple(vec![value, parameter]);
        }
        Ok(value)
    }

    fn consume(&mut self, value: &AbstractValue, ledger: &mut Ledger) {
        if !ledger.reachable {
            return;
        }
        value.for_each_atom(&mut |atom| {
            ledger.consumed[atom] = ledger.consumed[atom].add(UseRange::ONCE);
        });
    }

    fn borrow(&mut self, atom: usize, ledger: &mut Ledger) {
        if !ledger.reachable {
            return;
        }
        let info = &self.atoms[atom];
        if info.owned && ledger.consumed[atom].max != Multiplicity::Zero && !info.capability.duplicable
        {
            let refusal = UsageRefusal::UseAfterConsume {
                definition: self.definition.clone(),
                value: info.origin.clone(),
                capability: info.capability,
            };
            self.refuse(refusal);
        }
        ledger.borrowed[atom] = true;
    }

    fn meet_of(&self, value: &AbstractValue) -> UsageCapability {
        let mut capability = UsageCapability::UNRESTRICTED;
        value.for_each_atom(&mut |atom| capability = capability.meet(self.atoms[atom].capability));
        capability
    }

    /// Checks every live atom from `first` on whose range is final, then
    /// retires it so no later scope checks it again.
    fn check_atoms(
        &mut self,
        range: std::ops::Range<usize>,
        ledger: &Ledger,
        exempt: &BTreeSet<usize>,
    ) {
        if !ledger.reachable {
            return;
        }
        for atom in range {
            if self.retired[atom] {
                continue;
            }
            self.retired[atom] = true;
            let info = self.atoms[atom].clone();
            let consumed = ledger.consumed[atom];
            if !info.owned {
                if consumed.max != Multiplicity::Zero && !info.capability.duplicable {
                    self.refuse(UsageRefusal::BorrowedValueConsumed {
                        definition: self.definition.clone(),
                        value: info.origin,
                        capability: info.capability,
                    });
                }
                continue;
            }
            let demand = consumed.demand();
            if demand.duplicable && !info.capability.duplicable {
                self.refuse(UsageRefusal::DuplicatedWithoutAuthority {
                    definition: self.definition.clone(),
                    value: info.origin.clone(),
                    capability: info.capability,
                    consumed,
                });
            }
            if demand.discardable && !info.capability.discardable && !exempt.contains(&atom) {
                self.refuse(UsageRefusal::DiscardedWithoutAuthority {
                    definition: self.definition.clone(),
                    value: info.origin,
                    capability: info.capability,
                    consumed,
                });
            }
        }
    }

    /// Joins alternative paths. Each branch's local atoms are checked at the
    /// branch end; each branch's output moves into one join value whose
    /// capability is the meet of the branch outputs (DB-4).
    fn join_branches(
        &mut self,
        node: MonoCatId,
        before: &Ledger,
        branches: Vec<ArmResult>,
        target: StructureId,
    ) -> Result<(AbstractValue, Ledger), UsageRefusal> {
        let mut branches: Vec<ArmResult> = branches;
        let reachable: Vec<usize> = (0..branches.len())
            .filter(|&index| branches[index].ledger.reachable)
            .collect();
        if reachable.is_empty() {
            let mut ledger = before.clone();
            ledger.reachable = false;
            ledger.grow(self.atoms.len());
            let output = self.make_value(
                target,
                UsageCapability::LINEAR,
                true,
                &mut ledger,
                &mut |_| ValueOrigin::BranchJoin(node),
                &mut Vec::new(),
            )?;
            return Ok((output, ledger));
        }
        let outputs: Vec<AbstractValue> =
            reachable.iter().map(|&index| branches[index].output.clone()).collect();
        let joined_capability = outputs
            .iter()
            .fold(UsageCapability::UNRESTRICTED, |acc, output| acc.meet(self.meet_of(output)));
        // K72-F01: each arm checks and retires only its own exclusive
        // allocation range, never atoms a later arm allocated.
        for &index in &reachable {
            let arm = &mut branches[index];
            let output = arm.output.clone();
            arm.ledger.grow(self.atoms.len());
            self.consume(&output, &mut arm.ledger);
            let (range, ledger_view) = (arm.start..arm.end, arm.ledger.clone());
            self.check_branch_locals(range, &ledger_view);
        }
        let mut ledger = before.clone();
        ledger.grow(self.atoms.len());
        let shared = before.consumed.len();
        let mut first = true;
        for &index in &reachable {
            let branch = &branches[index].ledger;
            for atom in 0..shared {
                if first {
                    ledger.consumed[atom] = branch.consumed[atom];
                    ledger.borrowed[atom] = branch.borrowed[atom];
                } else {
                    ledger.consumed[atom] = ledger.consumed[atom].join(branch.consumed[atom]);
                    ledger.borrowed[atom] |= branch.borrowed[atom];
                }
            }
            first = false;
        }
        let output = self.make_value(
            target,
            joined_capability,
            true,
            &mut ledger,
            &mut |_| ValueOrigin::BranchJoin(node),
            &mut Vec::new(),
        )?;
        Ok((output, ledger))
    }

    /// Checks the atoms one arm allocated, exactly its exclusive range
    /// `[start, end)`, whose uses are final once the arm's output has moved.
    fn check_branch_locals(&mut self, range: std::ops::Range<usize>, ledger: &Ledger) {
        self.check_atoms(range, ledger, &BTreeSet::new());
    }

    fn eval(
        &mut self,
        node: MonoCatId,
        input: &AbstractValue,
        ledger: &mut Ledger,
    ) -> Result<AbstractValue, UsageRefusal> {
        let value = self
            .module()
            .graph
            .get_node(node)
            .cloned()
            .ok_or_else(|| self.missing(Some(node), "MonoCat node"))?;
        // Exhaustive local rule registry (USAGE_LINEARITY_AUDIT.md section 9):
        // no wildcard, so a new MonoCat variant fails to compile here.
        match value {
            MonoCatNode::CatIdentity => Ok(input.clone()),
            MonoCatNode::Metadata { target, .. } => self.eval(target, input, ledger),
            MonoCatNode::CatCompose { outer, inner } => {
                let middle = self.eval(inner, input, ledger)?;
                self.eval(outer, &middle, ledger)
            }
            MonoCatNode::CatFanout { left, right } => {
                let left = self.eval(left, input, ledger)?;
                let right = self.eval(right, input, ledger)?;
                Ok(AbstractValue::Tuple(vec![left, right]))
            }
            MonoCatNode::CatFst | MonoCatNode::CatSnd => {
                let index = usize::from(matches!(value, MonoCatNode::CatSnd));
                match input {
                    AbstractValue::Tuple(items) if items.len() == 2 => Ok(items[index].clone()),
                    AbstractValue::Atom(atom) if !self.atoms[*atom].owned => {
                        // Borrowing elimination of the opaque environment
                        // handle: the parent stays live, the component is a
                        // rooted view at least as capable as the environment.
                        self.environment_view(node, *atom, index as u16, ledger)
                    }
                    _ => Err(self.unsupported(node, "projection of a value without a known binary product")),
                }
            }
            MonoCatNode::CatUnit => Ok(AbstractValue::Tuple(Vec::new())),
            MonoCatNode::CatInl | MonoCatNode::CatInr => {
                let target = self.node_signature(node)?.target;
                let payload = self.meet_of(input);
                self.consume(input, ledger);
                self.make_value(
                    target,
                    payload,
                    true,
                    ledger,
                    &mut |_| ValueOrigin::Injection(node),
                    &mut Vec::new(),
                )
            }
            MonoCatNode::CatCase { left, right } => {
                let AbstractValue::Atom(scrutinee) = input else {
                    return Err(self.unsupported(node, "case over a value without sum structure"));
                };
                let scrutinee = *scrutinee;
                let ConcreteStructure::Sum {
                    variants: alternatives,
                } = self.structure(self.atoms[scrutinee].space)?.clone()
                else {
                    return Err(self.unsupported(node, "case over a non-sum value space"));
                };
                if alternatives.len() != 2 {
                    return Err(self.unsupported(node, "case over a sum without exactly two alternatives"));
                }
                let target = self.node_signature(node)?.target;
                let parent = self.atoms[scrutinee].capability;
                // Consuming elimination: the parent moves into the active payload.
                self.consume(input, ledger);
                let before = ledger.clone();
                let mut branches = Vec::new();
                for (branch, alternative) in [(left, alternatives[0]), (right, alternatives[1])] {
                    let start = self.atoms.len();
                    let mut branch_ledger = before.clone();
                    let payload = self.make_value(
                        alternative,
                        parent,
                        true,
                        &mut branch_ledger,
                        &mut |_| ValueOrigin::CasePayload(node),
                        &mut Vec::new(),
                    )?;
                    let output = self.eval(branch, &payload, &mut branch_ledger)?;
                    branches.push(ArmResult {
                        start,
                        end: self.atoms.len(),
                        output,
                        ledger: branch_ledger,
                    });
                }
                let (output, joined) = self.join_branches(node, &before, branches, target)?;
                *ledger = joined;
                Ok(output)
            }
            MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                let condition = self.eval(cond, input, ledger)?;
                self.consume(&condition, ledger);
                let target = self.node_signature(node)?.target;
                let before = ledger.clone();
                let mut branches = Vec::new();
                for branch in [then_branch, else_branch] {
                    let start = self.atoms.len();
                    let mut branch_ledger = before.clone();
                    let output = self.eval(branch, input, &mut branch_ledger)?;
                    branches.push(ArmResult {
                        start,
                        end: self.atoms.len(),
                        output,
                        ledger: branch_ledger,
                    });
                }
                let (output, joined) = self.join_branches(node, &before, branches, target)?;
                *ledger = joined;
                Ok(output)
            }
            MonoCatNode::CatPrimitive { .. } => {
                // Prototype primitive rule: consume the operand, produce a
                // fresh result of the declared value space.
                let target = self.node_signature(node)?.target;
                self.consume(input, ledger);
                self.make_value(
                    target,
                    UsageCapability::LINEAR,
                    true,
                    ledger,
                    &mut |_| ValueOrigin::PrimitiveResult(node),
                    &mut Vec::new(),
                )
            }
            MonoCatNode::CatEvidenceOperation { .. } => {
                Err(self.unsupported(node, "evidence operation after evidence erasure"))
            }
            MonoCatNode::CatConstant(_) => {
                let target = self.node_signature(node)?.target;
                let static_target = self
                    .module()
                    .static_definition_targets
                    .get(node)
                    .and_then(|id| *id);
                match static_target {
                    Some(definition) => {
                        let kind = self
                            .module()
                            .definitions
                            .get(definition)
                            .map(|data| data.kind)
                            .ok_or_else(|| self.missing(Some(node), "static definition target"))?;
                        if kind == DefinitionKind::GlobalInitializer {
                            let Some(global) = self.summaries.get(&definition) else {
                                ledger.reachable = false;
                                return self.make_value(
                                    target,
                                    UsageCapability::LINEAR,
                                    true,
                                    ledger,
                                    &mut |_| ValueOrigin::GlobalValue(definition),
                                    &mut Vec::new(),
                                );
                            };
                            let capability = global.result_capability;
                            if !capability.duplicable {
                                let refusal = UsageRefusal::NonDuplicableGlobalReference {
                                    definition: self.definition.clone(),
                                    global: definition,
                                    capability,
                                };
                                self.refuse(refusal);
                            }
                            self.make_value(
                                target,
                                capability,
                                true,
                                ledger,
                                &mut |_| ValueOrigin::GlobalValue(definition),
                                &mut Vec::new(),
                            )
                        } else {
                            // OD-8: an owned reference to a declared function,
                            // which captures nothing.
                            self.make_value(
                                target,
                                UsageCapability::UNRESTRICTED,
                                true,
                                ledger,
                                &mut |_| ValueOrigin::StaticFunction(definition),
                                &mut Vec::new(),
                            )
                        }
                    }
                    None => self.make_value(
                        target,
                        UsageCapability::LINEAR,
                        true,
                        ledger,
                        &mut |_| ValueOrigin::Literal(node),
                        &mut Vec::new(),
                    ),
                }
            }
            MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. } => {
                // The input is the captured environment, moved into the closure.
                let target = self.node_signature(node)?.target;
                let intrinsic = self.meet_of(input);
                let construction = self
                    .context
                    .topology
                    .construction_at(self.owner, node)
                    .ok_or_else(|| self.missing(Some(node), "callable construction record"))?;
                let record = &self.context.topology.constructions()[construction];
                let (protocol, helper) = (record.protocol, record.helper_definition);
                let guarantee = self.protocol_facts(node, protocol)?.guarantee;
                self.environment_contributions.push((helper, intrinsic));
                if !intrinsic.satisfies(guarantee) {
                    let refusal = UsageRefusal::ProtocolGuaranteeNotSatisfied {
                        definition: self.definition.clone(),
                        node,
                        intrinsic,
                        guarantee,
                    };
                    self.refuse(refusal);
                }
                self.consume(input, ledger);
                self.make_value(
                    target,
                    intrinsic,
                    true,
                    ledger,
                    &mut |_| ValueOrigin::Closure(node),
                    &mut Vec::new(),
                )
            }
            MonoCatNode::CatUncurry { .. } => {
                Err(self.unsupported(node, "uncurry has no semantic rule in the bootstrap language"))
            }
            MonoCatNode::CatEval { closure, arguments } => {
                let callable = self.eval(closure, input, ledger)?;
                let mut operands = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    operands.push(self.eval(argument, input, ledger)?);
                }
                let AbstractValue::Atom(callable) = callable else {
                    return Err(self.unsupported(node, "evaluation of a non-callable abstract value"));
                };
                let site = self
                    .context
                    .topology
                    .call_at(self.owner, node)
                    .ok_or_else(|| self.missing(Some(node), "callable call-site record"))?;
                let environment = match &self.context.topology.call_sites()[site].edge {
                    CallableEdge::Indirect { protocol, .. } => {
                        self.protocol_facts(node, *protocol)?.environment
                    }
                    // A declared function has no environment; the current
                    // closure is invoked through its borrowed environment.
                    CallableEdge::Direct(_) | CallableEdge::RecursiveCurrent(_) => {
                        EnvironmentConsumption::Borrowed
                    }
                };
                for operand in &operands {
                    self.consume(operand, ledger);
                }
                match environment {
                    EnvironmentConsumption::Borrowed => self.borrow(callable, ledger),
                    EnvironmentConsumption::Consumed => {
                        self.consume(&AbstractValue::Atom(callable), ledger)
                    }
                }
                let target = self.node_signature(node)?.target;
                self.make_value(
                    target,
                    UsageCapability::LINEAR,
                    true,
                    ledger,
                    &mut |_| ValueOrigin::CallResult(node),
                    &mut Vec::new(),
                )
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                let argument = self.eval(args, input, ledger)?;
                self.apply_static(node, callee, &argument, ledger)
            }
            MonoCatNode::CatTailRec { func } => self.apply_static(node, func, input, ledger),
            MonoCatNode::CatCurrentClosure => {
                // A borrowed view of the executing closure: no self-copy.
                let target = self.node_signature(node)?.target;
                self.make_value(
                    target,
                    UsageCapability::LINEAR,
                    false,
                    ledger,
                    &mut |_| ValueOrigin::CurrentClosure(node),
                    &mut Vec::new(),
                )
            }
            MonoCatNode::CatIterate {
                step,
                capture_components,
            } => {
                // Prototype loop rule. The input flattens to an invariant
                // capture prefix (`capture_components` leaves, which the loop
                // borrows) and the evolving state (which moves into the loop).
                // Each iteration must consume its state exactly once, into
                // the step's `A + S` result; this is checked on a fresh state.
                let captures = usize::from(capture_components);
                let mut outer = Vec::new();
                input.for_each_atom(&mut |atom| outer.push(atom));
                for (index, &atom) in outer.iter().enumerate() {
                    if index < captures {
                        self.borrow(atom, ledger);
                    } else {
                        self.consume(&AbstractValue::Atom(atom), ledger);
                    }
                }
                let state_space = self.node_signature(step)?.source;
                let start = self.atoms.len();
                let mut iteration = ledger.clone();
                let state = self.make_value(
                    state_space,
                    UsageCapability::LINEAR,
                    true,
                    &mut iteration,
                    &mut |_| ValueOrigin::LoopState(node),
                    &mut Vec::new(),
                )?;
                let mut inner = Vec::new();
                state.for_each_atom(&mut |atom| inner.push(atom));
                for (index, &atom) in inner.iter().enumerate().take(captures) {
                    let outer_capability = outer
                        .get(index)
                        .map_or(UsageCapability::LINEAR, |&outer| self.atoms[outer].capability);
                    let info = &mut self.atoms[atom];
                    info.owned = false;
                    info.capability = info.capability.join(outer_capability);
                }
                let next = self.eval(step, &state, &mut iteration)?;
                self.consume(&next, &mut iteration);
                if iteration.reachable {
                    let range = start..self.atoms.len();
                    self.check_branch_locals(range, &iteration);
                }
                ledger.grow(self.atoms.len());
                let target = self.node_signature(node)?.target;
                self.make_value(
                    target,
                    UsageCapability::LINEAR,
                    true,
                    ledger,
                    &mut |_| ValueOrigin::LoopResult(node),
                    &mut Vec::new(),
                )
            }
            MonoCatNode::CatCaptureAccess { env, capture_index } => {
                let environment = self.eval(env, input, ledger)?;
                match environment {
                    AbstractValue::Tuple(items) if capture_index < items.len() => {
                        Ok(items[capture_index].clone())
                    }
                    AbstractValue::Atom(atom) if !self.atoms[atom].owned => {
                        self.environment_view(node, atom, capture_index as u16, ledger)
                    }
                    _ => Err(self.unsupported(node, "capture access outside the environment's shape")),
                }
            }
            MonoCatNode::Drop { .. } | MonoCatNode::RcInc { .. } => {
                Err(self.unsupported(node, "physical ownership operation offered as semantic usage"))
            }
        }
    }

    /// A component of a borrowed environment view: a fresh borrowed view of
    /// the node's target shape, at least as capable as its parent.
    fn environment_view(
        &mut self,
        node: MonoCatId,
        parent: usize,
        index: u16,
        ledger: &mut Ledger,
    ) -> Result<AbstractValue, UsageRefusal> {
        let target = self.node_signature(node)?.target;
        let capability = self.atoms[parent].capability;
        let mut base: Vec<u16> = match &self.atoms[parent].origin {
            ValueOrigin::Capture { path } => path.to_vec(),
            _ => Vec::new(),
        };
        base.push(index);
        self.make_value(
            target,
            capability,
            false,
            ledger,
            &mut |path| {
                let mut full = base.clone();
                full.extend_from_slice(path);
                ValueOrigin::Capture { path: full.into() }
            },
            &mut Vec::new(),
        )
    }

    /// A direct call is checked against the callee's summary: a parameter the
    /// callee only borrows stays with the caller; every other one moves.
    fn apply_static(
        &mut self,
        node: MonoCatId,
        callee: DefId,
        argument: &AbstractValue,
        ledger: &mut Ledger,
    ) -> Result<AbstractValue, UsageRefusal> {
        let target = self.node_signature(node)?.target;
        let Some(summary) = self.summaries.get(&callee).cloned() else {
            // Not yet known to return: this path joins nothing until the
            // summaries grow (Kleene iteration from bottom).
            ledger.reachable = false;
            return self.make_value(
                target,
                UsageCapability::LINEAR,
                true,
                ledger,
                &mut |_| ValueOrigin::CallResult(node),
                &mut Vec::new(),
            );
        };
        let mut moves = Vec::new();
        let mut borrows = Vec::new();
        argument.for_each_leaf(&mut Vec::new(), &mut |path, atom| {
            if summary.convention == ParameterConvention::Inferred
                && summary.parameter_mode(path) == Some(ParameterMode::Borrowed)
            {
                borrows.push(atom);
            } else {
                moves.push(atom);
            }
        });
        for atom in moves {
            self.consume(&AbstractValue::Atom(atom), ledger);
        }
        for atom in borrows {
            self.borrow(atom, ledger);
        }
        self.make_value(
            target,
            summary.result_capability,
            true,
            ledger,
            &mut |_| ValueOrigin::CallResult(node),
            &mut Vec::new(),
        )
    }
}

#[cfg(test)]
mod tests;
