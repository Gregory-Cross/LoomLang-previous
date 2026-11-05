//! SPIKE: throwaway branch `cloud/first-native-run-spike-1`, never to be merged.
//!
//! A minimal UsageLinearity audit for one narrow fragment only: programs in
//! which every value is *unrestricted* (Duplicable and Discardable), every
//! callable is a Curry that captures only unrestricted values by value, the
//! only calls are closed, non-recursive `Eval`s of such callables, and nothing
//! recurses, loops or branches. Everything else is refused with a named reason.
//!
//! Rules taken from `docs/compiler/USAGE_LINEARITY_AUDIT.md`:
//! - capabilities and classes: section 3.1;
//! - Unit, I64 and Bool are unrestricted by the builtin registry; products and
//!   sums are the meet of their parts; callables follow their own contract;
//!   unknown, cyclic or empty structure fails closed: section 3.2;
//! - every MonoCat node kind has an explicit disposition, with no wildcard:
//!   section 9.
//!
//! Why this fragment needs no path-sensitive state. In an admitted program
//! every value's class is "unrestricted": any number of uses is authorized,
//! including zero (spec TARGET-EFFECT-004). So no use can be an unauthorized
//! duplicate, no abandoned value can be an undischarged obligation, and no use
//! can follow a consumption that forbids it. The audit must still prove that
//! every value really is unrestricted, from language authority rather than
//! from machine representation, and that no node falls outside the fragment.
//!
//! Not implemented here, and required of a real audit (section 10): canonical
//! evidence bytes, `UsageAuditEvidenceManifestIdentity`,
//! `UsageAuditedProgramIdentity`, independent reconstruction before
//! publication, obligation lineages and states, borrow roots, and every rule
//! for affine, relevant and linear values.

use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::callable_topology::{
    CallableConstructionKind, CallableEdge, CaptureModeRequirement, InvocationMultiplicity,
};
use crate::pcg::ids::{MonoCatId, SemanticObjectId};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;
use std::collections::{BTreeMap, BTreeSet};

/// The one profile this spike can publish. A result is qualified to it alone.
pub const SPIKE_USAGE_PROFILE: &str = "spike.usage.unrestricted-first-order.v0";

/// Duplicable and Discardable, as two independent booleans (section 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsageCapability {
    pub duplicable: bool,
    pub discardable: bool,
}

impl UsageCapability {
    pub const UNRESTRICTED: Self = Self {
        duplicable: true,
        discardable: true,
    };

    fn meet(self, other: Self) -> Self {
        Self {
            duplicable: self.duplicable && other.duplicable,
            discardable: self.discardable && other.discardable,
        }
    }

    /// The four-class name of this capability (section 3.1 table).
    pub fn class(self) -> &'static str {
        match (self.duplicable, self.discardable) {
            (true, true) => "unrestricted",
            (false, true) => "affine",
            (true, false) => "relevant",
            (false, false) => "linear",
        }
    }
}

/// Why the spike refused a program. Every refusal names what is missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsageSpikeRefusal {
    TopologyOutsideProfile { reason: &'static str },
    UnknownNode { node: usize },
    MissingNodeSemanticSignature { node: usize, kind: String },
    UnknownSemanticObject { object: usize },
    CyclicOrTooDeepSemanticObject { object: usize },
    EmptyStructure { object: usize, kind: &'static str },
    CallableOutsideProfile { object: usize },
    NotUnrestricted { node: usize, object: usize, class: &'static str },
    SemanticTypeNotUnrestricted { node: usize, kind: String, reason: &'static str },
    NodeMissingFromRederivation { node: usize, kind: String },
    UnknownDefinition { node: usize },
    UnsupportedPrimitive { node: usize, primitive: String },
    UnsupportedNode { node: usize, kind: &'static str, reason: &'static str },
}

impl std::fmt::Display for UsageSpikeRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

/// What the spike checked, for the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageSpikeReport {
    pub profile: &'static str,
    pub definitions_audited: usize,
    pub nodes_audited: usize,
    /// (semantic object index, rule identity, four-class name)
    pub objects: Vec<(usize, &'static str, &'static str)>,
    /// node rule identity -> number of nodes it covered
    pub node_rules: BTreeMap<&'static str, usize>,
}

const MAX_OBJECT_DEPTH: usize = 256;

struct Capabilities<'a> {
    objects: &'a cranelift_entity::PrimaryMap<SemanticObjectId, SemanticObject>,
    callables_capture_only_unrestricted: bool,
    derived: BTreeMap<SemanticObjectId, (UsageCapability, &'static str)>,
}

impl Capabilities<'_> {
    fn of(&mut self, object: SemanticObjectId) -> Result<UsageCapability, UsageSpikeRefusal> {
        let mut visiting = BTreeSet::new();
        self.derive(object, &mut visiting, 0)
    }

    fn derive(
        &mut self,
        object: SemanticObjectId,
        visiting: &mut BTreeSet<SemanticObjectId>,
        depth: usize,
    ) -> Result<UsageCapability, UsageSpikeRefusal> {
        if let Some((capability, _)) = self.derived.get(&object) {
            return Ok(*capability);
        }
        if depth > MAX_OBJECT_DEPTH || !visiting.insert(object) {
            return Err(UsageSpikeRefusal::CyclicOrTooDeepSemanticObject {
                object: object.index(),
            });
        }
        let semantic = self
            .objects
            .get(object)
            .ok_or(UsageSpikeRefusal::UnknownSemanticObject {
                object: object.index(),
            })?
            .clone();
        let (capability, rule) = match semantic {
            // Language authority (section 3.2 table), not machine layout.
            SemanticObject::Unit => (UsageCapability::UNRESTRICTED, "loom.usage.builtin-v1.unit"),
            SemanticObject::I64 => (UsageCapability::UNRESTRICTED, "loom.usage.builtin-v1.i64"),
            SemanticObject::Bool => (UsageCapability::UNRESTRICTED, "loom.usage.builtin-v1.bool"),
            SemanticObject::Product(fields) => {
                if fields.is_empty() {
                    // No declared Unit equivalence is checked by this spike.
                    return Err(UsageSpikeRefusal::EmptyStructure {
                        object: object.index(),
                        kind: "product",
                    });
                }
                let mut meet = UsageCapability::UNRESTRICTED;
                for field in fields {
                    meet = meet.meet(self.derive(field, visiting, depth + 1)?);
                }
                (meet, "loom.usage.structural.product-meet")
            }
            SemanticObject::Sum(alternatives) => {
                if alternatives.is_empty() {
                    return Err(UsageSpikeRefusal::EmptyStructure {
                        object: object.index(),
                        kind: "sum",
                    });
                }
                let mut meet = UsageCapability::UNRESTRICTED;
                for alternative in alternatives {
                    meet = meet.meet(self.derive(alternative, visiting, depth + 1)?);
                }
                (meet, "loom.usage.structural.sum-meet")
            }
            SemanticObject::Callable(_) => {
                // Section 6: a callable's intrinsic capability is the meet of
                // its captures. The topology check proved that every callable
                // in this program is built by a Curry whose captured
                // environment is unrestricted and captured by value, so the
                // meet is unrestricted.
                if !self.callables_capture_only_unrestricted {
                    return Err(UsageSpikeRefusal::CallableOutsideProfile {
                        object: object.index(),
                    });
                }
                (
                    UsageCapability::UNRESTRICTED,
                    "spike.usage.callable.unrestricted-by-value-captures",
                )
            }
        };
        visiting.remove(&object);
        self.derived.insert(object, (capability, rule));
        Ok(capability)
    }
}

/// Audits one callable-materialized program, taken from inside its
/// EffectAudited authority. Returns the report, or the first refusal.
pub(crate) fn audit(
    materialized: &CallableMaterializedMonoCatProgram,
) -> Result<UsageSpikeReport, UsageSpikeRefusal> {
    let module = materialized.module();
    let topology = materialized.callable_topology();

    // Calls: only closed, non-recursive indirect calls (an `Eval` whose callee
    // set is known). Direct static calls, self-recursive calls and open
    // indirect calls are refused.
    for site in topology.call_sites().values() {
        match &site.edge {
            CallableEdge::Indirect {
                closed_candidates: Some(candidates),
                ..
            } if !candidates.is_empty()
                && candidates
                    .iter()
                    .all(|candidate| module.definitions.get(*candidate).is_some()) => {}
            CallableEdge::Indirect { .. } => {
                return Err(UsageSpikeRefusal::TopologyOutsideProfile {
                    reason: "an open or empty indirect call",
                });
            }
            CallableEdge::Direct(_) => {
                return Err(UsageSpikeRefusal::TopologyOutsideProfile {
                    reason: "the program calls a definition directly",
                });
            }
            CallableEdge::RecursiveCurrent(_) => {
                return Err(UsageSpikeRefusal::TopologyOutsideProfile {
                    reason: "a recursive call",
                });
            }
        }
    }
    if !topology.iterations().is_empty() || !topology.traversal_invocations().is_empty() {
        return Err(UsageSpikeRefusal::TopologyOutsideProfile {
            reason: "the program iterates or traverses",
        });
    }
    if topology.recursion_sccs().values().any(|scc| scc.recursive) {
        return Err(UsageSpikeRefusal::TopologyOutsideProfile {
            reason: "the program is recursive",
        });
    }
    // Every node's semantic input and output, closure environments included,
    // as recorded by `semantic_signature::derive` before materialization.
    let rederived = &module.usage_spike_unrestricted_nodes;
    let unrestricted_by_type = |node: MonoCatId| -> Result<(), UsageSpikeRefusal> {
        let kind = || format!("{:?}", module.graph.nodes.get(node));
        match rederived.get(node).and_then(Option::as_ref) {
            Some(Ok(())) => Ok(()),
            Some(Err(reason)) => Err(UsageSpikeRefusal::SemanticTypeNotUnrestricted {
                node: node.index(),
                kind: kind(),
                reason,
            }),
            None => Err(UsageSpikeRefusal::NodeMissingFromRederivation {
                node: node.index(),
                kind: kind(),
            }),
        }
    };
    let mut capabilities = Capabilities {
        objects: &module.callable_signatures.objects,
        callables_capture_only_unrestricted: false,
        derived: BTreeMap::new(),
    };
    // Every callable construction must be a Curry that captures by value, and
    // the environment it captures (the Curry node's input) must be
    // unrestricted. While this runs, callables are not yet admitted, so an
    // environment that holds a callable is refused rather than assumed.
    for construction in topology.constructions().values() {
        if construction.kind != CallableConstructionKind::Curry {
            return Err(UsageSpikeRefusal::TopologyOutsideProfile {
                reason: "a callable construction other than Curry",
            });
        }
        if construction
            .ordered_logical_captures
            .iter()
            .any(|capture| capture.mode != CaptureModeRequirement::ByValue)
        {
            return Err(UsageSpikeRefusal::TopologyOutsideProfile {
                reason: "a borrowed capture (rooted observations are not covered)",
            });
        }
        let node = construction.value_node;
        if !matches!(module.graph.nodes.get(node), Some(MonoCatNode::CatCurry { .. })) {
            return Err(UsageSpikeRefusal::TopologyOutsideProfile {
                reason: "a Curry construction whose value node is not a Curry node",
            });
        }
        // The Curry node's input is the environment it captures from.
        unrestricted_by_type(node)?;
    }
    capabilities.callables_capture_only_unrestricted = true;
    // How many places refer to each node (definition roots included). An
    // at-most-once callable must be a Curry used exactly once.
    let mut parents = BTreeMap::<MonoCatId, usize>::new();
    for data in module.definitions.values() {
        *parents.entry(data.root).or_default() += 1;
    }
    for node in module.graph.nodes.values() {
        let children: Vec<MonoCatId> = match node {
            MonoCatNode::CatCompose { outer, inner } => vec![*outer, *inner],
            MonoCatNode::CatFanout { left, right } | MonoCatNode::CatCase { left, right } => {
                vec![*left, *right]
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
            } => vec![*cond, *then_branch, *else_branch],
            MonoCatNode::CatEval { closure, arguments } => {
                let mut all = vec![*closure];
                all.extend(arguments.iter().copied());
                all
            }
            MonoCatNode::CatApplyStatic { args, .. } => vec![*args],
            MonoCatNode::CatIterate { step, .. } => vec![*step],
            MonoCatNode::CatCaptureAccess { env, .. } => vec![*env],
            MonoCatNode::Drop { value, cascade } | MonoCatNode::RcInc { value, cascade } => {
                let mut all = vec![*value];
                all.extend(*cascade);
                all
            }
            MonoCatNode::Metadata { target, .. } => vec![*target],
            MonoCatNode::CatIdentity
            | MonoCatNode::CatFst
            | MonoCatNode::CatSnd
            | MonoCatNode::CatUnit
            | MonoCatNode::CatInl
            | MonoCatNode::CatInr
            | MonoCatNode::CatPrimitive { .. }
            | MonoCatNode::CatEvidenceOperation { .. }
            | MonoCatNode::CatConstant(_)
            | MonoCatNode::CatCurry { .. }
            | MonoCatNode::CatUncurry { .. }
            | MonoCatNode::CatFix { .. }
            | MonoCatNode::CatCurrentClosure
            | MonoCatNode::CatTailRec { .. } => vec![],
        };
        for child in children {
            *parents.entry(child).or_default() += 1;
        }
    }
    let mut node_rules = BTreeMap::<&'static str, usize>::new();
    let mut seen = BTreeSet::<MonoCatId>::new();
    let mut stack: Vec<MonoCatId> = module.definitions.values().map(|data| data.root).collect();

    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        let node = module
            .graph
            .nodes
            .get(id)
            .ok_or(UsageSpikeRefusal::UnknownNode { node: id.index() })?;
        // Both the value a node receives and the value it produces must be
        // unrestricted. This covers the node's own duplicate or discard: a
        // Fanout duplicates its input, Fst/Snd/Unit/Constant discard part or
        // all of it, and an unrestricted value authorizes both.
        unrestricted_by_type(id)?;
        // Where the published semantic objects exist (nodes outside closure
        // environments), they must agree.
        if let Some(signature) = module.node_semantic_signatures.get(id).and_then(Option::as_ref) {
            for object in [signature.source, signature.target] {
                let capability = capabilities.of(object)?;
                if capability != UsageCapability::UNRESTRICTED {
                    return Err(UsageSpikeRefusal::NotUnrestricted {
                        node: id.index(),
                        object: object.index(),
                        class: capability.class(),
                    });
                }
            }
        }
        let refuse = |kind: &'static str, reason: &'static str| {
            Err(UsageSpikeRefusal::UnsupportedNode {
                node: id.index(),
                kind,
                reason,
            })
        };
        // Section 9: an explicit disposition for every variant; no wildcard.
        let rule: &'static str = match node {
            MonoCatNode::CatIdentity => "spike.usage.identity.transfer",
            MonoCatNode::CatCompose { outer, inner } => {
                stack.push(*outer);
                stack.push(*inner);
                "spike.usage.compose.ordered"
            }
            MonoCatNode::CatFanout { left, right } => {
                stack.push(*left);
                stack.push(*right);
                "spike.usage.fanout.duplicate-unrestricted"
            }
            MonoCatNode::CatFst | MonoCatNode::CatSnd => {
                "spike.usage.projection.discard-unrestricted-sibling"
            }
            MonoCatNode::CatUnit => "spike.usage.unit.discard-unrestricted-input",
            MonoCatNode::CatConstant(_) => "spike.usage.constant.discard-unrestricted-input",
            MonoCatNode::CatPrimitive { primitive, .. } => match primitive {
                PrimitiveId::I64AddWrapping => "spike.usage.primitive.i64-add-wrapping",
                PrimitiveId::BoolNot => "spike.usage.primitive.bool-not",
                other => {
                    return Err(UsageSpikeRefusal::UnsupportedPrimitive {
                        node: id.index(),
                        primitive: format!("{other:?}"),
                    });
                }
            },
            MonoCatNode::CatCurry { func, .. } => {
                // Its constructions were checked above: by-value captures of
                // an unrestricted environment.
                let helper = module
                    .definitions
                    .get(*func)
                    .ok_or(UsageSpikeRefusal::UnknownDefinition { node: id.index() })?;
                stack.push(helper.root);
                "spike.usage.curry.by-value-unrestricted-environment"
            }
            MonoCatNode::CatInl | MonoCatNode::CatInr | MonoCatNode::CatCase { .. } => {
                return refuse("Inl/Inr/Case", "sum construction and elimination are not covered");
            }
            MonoCatNode::CatSelect { .. } | MonoCatNode::CatIf { .. } => {
                return refuse("Select/If", "branch-local states and joins are not covered");
            }
            MonoCatNode::CatEvidenceOperation { .. } => {
                return refuse("EvidenceOperation", "phase error after evidence erasure");
            }
            MonoCatNode::CatEval { closure, arguments } => {
                // The call site's protocol: an at-most-once callable must be a
                // Curry built right here and used by nothing else.
                let site = topology
                    .call_sites()
                    .values()
                    .find(|site| site.node == id)
                    .ok_or_else(|| UsageSpikeRefusal::UnsupportedNode {
                        node: id.index(),
                        kind: "Eval",
                        reason: "no call site in the callable topology",
                    })?;
                let CallableEdge::Indirect { protocol, .. } = &site.edge else {
                    return refuse("Eval", "only closed indirect calls are covered");
                };
                let requirement = topology.protocol_requirement(*protocol).ok_or_else(|| {
                    UsageSpikeRefusal::UnsupportedNode {
                        node: id.index(),
                        kind: "Eval",
                        reason: "no protocol requirement for the callee",
                    }
                })?;
                if requirement.invocation_multiplicity == InvocationMultiplicity::AtMostOnce
                    && !(matches!(module.graph.nodes.get(*closure), Some(MonoCatNode::CatCurry { .. }))
                        && parents.get(closure).copied() == Some(1))
                {
                    return refuse(
                        "Eval",
                        "an at-most-once callable that is not a single-use Curry",
                    );
                }
                stack.push(*closure);
                stack.extend(arguments.iter().copied());
                "spike.usage.eval.closed-call-unrestricted"
            }
            MonoCatNode::CatUncurry { .. } | MonoCatNode::CatApplyStatic { .. } => {
                return refuse("Uncurry/ApplyStatic", "static call-entry transactions are not covered");
            }
            MonoCatNode::CatFix { .. }
            | MonoCatNode::CatCurrentClosure
            | MonoCatNode::CatTailRec { .. } => {
                return refuse("Fix/CurrentClosure/TailRec", "recursive usage equations are not covered");
            }
            MonoCatNode::CatIterate { .. } => {
                return refuse("Iterate", "loop-backedge usage plans are not covered");
            }
            MonoCatNode::CatCaptureAccess { .. } => {
                return refuse("CaptureAccess", "rooted capture projections are not covered");
            }
            MonoCatNode::Drop { .. } | MonoCatNode::RcInc { .. } => {
                return refuse("Drop/RcInc", "physical ownership operations are never semantic proof");
            }
            MonoCatNode::Metadata { .. } => {
                return refuse("Metadata", "transparent metadata traversal is not covered");
            }
        };
        *node_rules.entry(rule).or_default() += 1;
    }

    let objects = capabilities
        .derived
        .iter()
        .map(|(object, (capability, rule))| (object.index(), *rule, capability.class()))
        .collect();
    Ok(UsageSpikeReport {
        profile: SPIKE_USAGE_PROFILE,
        definitions_audited: module.definitions.len(),
        nodes_audited: seen.len(),
        objects,
        node_rules,
    })
}
