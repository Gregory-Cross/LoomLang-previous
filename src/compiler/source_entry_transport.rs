//! Independently reconstructed EI80 stage and generated-binding relationships.
//! No topology/candidate table is an input to this checker.

use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_entry::SourceEntryRealizationV1;
use cranelift_entity::EntityRef;
use std::collections::{BTreeMap, BTreeSet};

mod completeness;
#[cfg(test)]
use crate::compiler::callable_materialization::neutral_front_window as neutral_front;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TransportWork {
    Visit,
    Operation,
    Reserve,
}

/// Ceiling of the shared Visit and Operation work meter (`Meter::visits`). A
/// provisional value, not a derived one: the owner raised it from 1,048,576 on
/// 2026-10-06 (docs/roadmaps/LOOM_TRANSPORT_LIMIT_DECISION_2026-10-06.md).
/// EXP-TRANSPORT-01 cleared flat programs of 142 to 225 functions with this
/// meter raised, under its working-set rule and with paging; the largest cleared
/// run used 1,799,708 units, so 2^23 leaves 4.66x over it. Tests keep their own
/// literals so a change here fails them.
pub(crate) const TRANSPORT_WORK_LIMIT: usize = 8_388_608;

/// Ceiling of the Reserve meter (`Meter::records`). Unchanged and provisional:
/// no completed EXP-TRANSPORT-01 run used more than 43,686 units of it.
pub(crate) const TRANSPORT_RESERVE_LIMIT: usize = 1_048_576;

/// Which of the two meters refused a charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TransportQuota {
    /// Visit and Operation units share this meter.
    Work,
    Reserve,
}

impl TransportQuota {
    pub(crate) const fn limit(self) -> usize {
        match self {
            Self::Work => TRANSPORT_WORK_LIMIT,
            Self::Reserve => TRANSPORT_RESERVE_LIMIT,
        }
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Work => "visit/operation work",
            Self::Reserve => "reserve",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum TransportError {
    #[error("declared source transport: {0}")]
    Invalid(&'static str),
    /// Checked arithmetic, an allocation request or a caller's own bound failed.
    /// A refusal by one of the two meters is `QuotaExceeded`, never this.
    #[error("declared source transport resource limit")]
    Limit,
    #[error("declared source transport {} quota exhausted", .0.name())]
    QuotaExceeded(TransportQuota),
    #[error("declared source transport observation interrupted")]
    ObservationInterrupted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResidualConstruction {
    pub(crate) owner: DefId,
    pub(crate) node: MonoCatId,
    pub(crate) helper: DefId,
    pub(crate) protocol: CallableEntrySignatureId,
    pub(crate) entry: DefId,
    pub(crate) stage: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TransportSeedKind {
    Result,
    Use,
}

/// A provisional complete association. B12 must compare capture and source
/// requery before issuing these coordinates as retained census authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TransportSeedV1 {
    pub(crate) dest_owner: DefId,
    pub(crate) key: MonoCatId,
    pub(crate) key_kind: TransportSeedKind,
    pub(crate) origin_owner: DefId,
    pub(crate) origin_node: MonoCatId,
    pub(crate) helper: DefId,
    pub(crate) protocol: CallableEntrySignatureId,
    pub(crate) entry: DefId,
    pub(crate) stage: usize,
}

impl TransportSeedV1 {
    fn from_residual(
        dest_owner: DefId,
        key: MonoCatId,
        key_kind: TransportSeedKind,
        residual: ResidualConstruction,
    ) -> Self {
        Self {
            dest_owner,
            key,
            key_kind,
            origin_owner: residual.owner,
            origin_node: residual.node,
            helper: residual.helper,
            protocol: residual.protocol,
            entry: residual.entry,
            stage: residual.stage,
        }
    }
}

/// Storage belongs to the acquisition caller and must already be authorized.
/// Callbacks append without growing, make no observations of their own, and
/// return Limit before writing if their exact-capacity buffer is exhausted.
/// Contents remain provisional even when a later checker operation refuses.
pub(crate) trait TransportSeedSink {
    fn capture(&mut self, seed: TransportSeedV1) -> Result<(), TransportError>;
    fn requery(&mut self, seed: TransportSeedV1) -> Result<(), TransportError>;
}

#[derive(Default)]
pub(crate) struct CheckedSourceTransports {
    /// Checked references to the existing declared root Curry, not new helper definitions.
    pub(crate) declared_references: BTreeMap<MonoCatId, DefId>,
    /// Exact operation targets, including generated Let invocations.
    pub(crate) calls: BTreeMap<MonoCatId, DefId>,
    pub(crate) results: BTreeMap<MonoCatId, ResidualConstruction>,
    pub(crate) inputs: BTreeMap<DefId, ResidualConstruction>,
    pub(crate) uses: BTreeMap<MonoCatId, ResidualConstruction>,
}

struct Meter<'a> {
    observer: &'a mut dyn FnMut(TransportWork, usize) -> Result<(), ()>,
    visits: usize,
    records: usize,
}

impl Meter<'_> {
    fn charge(&mut self, work: TransportWork, amount: usize) -> Result<(), TransportError> {
        #[cfg(test)]
        {
            let key = neutral_front::key(self);
            let before = [self.visits as u64, self.records as u64];
            let (used, limit, quota) = match work {
                TransportWork::Visit | TransportWork::Operation => {
                    (&mut self.visits, TRANSPORT_WORK_LIMIT, TransportQuota::Work)
                }
                TransportWork::Reserve => (
                    &mut self.records,
                    TRANSPORT_RESERVE_LIMIT,
                    TransportQuota::Reserve,
                ),
            };
            crate::compiler::backend_regression::cap_attrib::raw(
                9,
                match quota {
                    TransportQuota::Work => 0,
                    TransportQuota::Reserve => 1,
                },
                *used,
            );
            let next = used.checked_add(amount).ok_or_else(|| {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    9,
                    match quota {
                        TransportQuota::Work => 0,
                        TransportQuota::Reserve => 1,
                    },
                    *used,
                    amount,
                    None,
                    limit,
                    &TransportError::Limit,
                );
                neutral_front::refusal(
                    6,
                    key,
                    neutral_front::Site::TransportAddOverflow,
                    &before,
                    &before,
                    neutral_front::transport_info(&TransportError::Limit),
                    Some(limit),
                    Some(amount),
                );
                TransportError::Limit
            })?;
            if next > limit {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    9,
                    match quota {
                        TransportQuota::Work => 0,
                        TransportQuota::Reserve => 1,
                    },
                    *used,
                    amount,
                    Some(next),
                    limit,
                    &TransportError::QuotaExceeded(quota),
                );
                neutral_front::refusal(
                    6,
                    key,
                    neutral_front::Site::TransportLimit,
                    &before,
                    &before,
                    neutral_front::transport_info(&TransportError::QuotaExceeded(quota)),
                    Some(limit),
                    Some(amount),
                );
                return Err(TransportError::QuotaExceeded(quota));
            }
            let observed = neutral_front::observer_child(|| (self.observer)(work, amount));
            if observed.is_err() {
                neutral_front::event(
                    6,
                    key,
                    neutral_front::Site::TransportObserverReturn,
                    &before,
                    &before,
                );
                return Err(TransportError::ObservationInterrupted);
            }
            *used = next;
            crate::compiler::backend_regression::cap_attrib::sample(
                9,
                match quota {
                    TransportQuota::Work => 0,
                    TransportQuota::Reserve => 1,
                },
                next,
            );
            crate::compiler::backend_regression::cap_attrib::raw(
                9,
                match quota {
                    TransportQuota::Work => 0,
                    TransportQuota::Reserve => 1,
                },
                next,
            );
            neutral_front::event(
                6,
                key,
                neutral_front::Site::TransportCharge,
                &before,
                &[self.visits as u64, self.records as u64],
            );
            Ok(())
        }
        #[cfg(not(test))]
        {
            let (used, limit, quota) = match work {
                TransportWork::Visit | TransportWork::Operation => {
                    (&mut self.visits, TRANSPORT_WORK_LIMIT, TransportQuota::Work)
                }
                TransportWork::Reserve => (
                    &mut self.records,
                    TRANSPORT_RESERVE_LIMIT,
                    TransportQuota::Reserve,
                ),
            };
            let next = used.checked_add(amount).ok_or(TransportError::Limit)?;
            if next > limit {
                return Err(TransportError::QuotaExceeded(quota));
            }
            (self.observer)(work, amount).map_err(|_| TransportError::ObservationInterrupted)?;
            *used = next;
            Ok(())
        }
    }
    fn visit(&mut self) -> Result<(), TransportError> {
        #[cfg(test)]
        {
            neutral_front::transport_child(neutral_front::Site::TransportCharge, || {
                self.charge(TransportWork::Visit, 1)
            })
        }
        #[cfg(not(test))]
        {
            self.charge(TransportWork::Visit, 1)
        }
    }
    fn lookup(&mut self, len: usize) -> Result<(), TransportError> {
        #[cfg(test)]
        {
            let before = [self.visits as u64, self.records as u64];
            let amount = len.checked_add(1).ok_or_else(|| {
                neutral_front::refusal(
                    6,
                    neutral_front::key(self),
                    neutral_front::Site::TransportLookupOverflow,
                    &before,
                    &before,
                    neutral_front::transport_info(&TransportError::Limit),
                    None,
                    None,
                );
                TransportError::Limit
            })?;
            neutral_front::transport_child(neutral_front::Site::TransportCharge, || {
                self.charge(TransportWork::Operation, amount)
            })
        }
        #[cfg(not(test))]
        {
            self.charge(
                TransportWork::Operation,
                len.checked_add(1).ok_or(TransportError::Limit)?,
            )
        }
    }
    fn store(&mut self, fields: usize) -> Result<(), TransportError> {
        #[cfg(test)]
        {
            let before = [self.visits as u64, self.records as u64];
            let amount = fields.checked_mul(2).ok_or_else(|| {
                neutral_front::refusal(
                    6,
                    neutral_front::key(self),
                    neutral_front::Site::TransportStoreOverflow,
                    &before,
                    &before,
                    neutral_front::transport_info(&TransportError::Limit),
                    None,
                    None,
                );
                TransportError::Limit
            })?;
            neutral_front::transport_child(neutral_front::Site::TransportCharge, || {
                self.charge(TransportWork::Reserve, amount)
            })
        }
        #[cfg(not(test))]
        {
            // Covers materialization and eventual disposal, including refusal paths.
            self.charge(
                TransportWork::Reserve,
                fields.checked_mul(2).ok_or(TransportError::Limit)?,
            )
        }
    }
}

#[derive(Default)]
struct CensusSlot {
    occurrence: Option<(Option<DefId>, usize)>,
    incoming: Vec<(DefId, MonoCatId, usize)>,
}

/// Bound to the immutable module's complete allocated node extent. Repeated
/// occurrences and incoming triples are retained, including across owners.
struct CensusIndex {
    slots: Vec<CensusSlot>,
}

impl CensusIndex {
    fn new(nodes: usize, meter: &mut Meter<'_>) -> Result<Self, TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        let fields = nodes.checked_mul(7).ok_or(TransportError::Limit)?;
        meter.store(fields.checked_add(3).ok_or(TransportError::Limit)?)?;
        meter.charge(TransportWork::Operation, fields)?;
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(nodes)
            .map_err(|_| TransportError::Limit)?;
        slots.resize_with(nodes, CensusSlot::default);
        Ok(Self { slots })
    }

    fn record_occurrence(
        &mut self,
        node: MonoCatId,
        owner: DefId,
        meter: &mut Meter<'_>,
    ) -> Result<(), TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        let slot = self
            .slots
            .get_mut(node.index())
            .ok_or(TransportError::Invalid("missing source node"))?;
        let next = match slot.occurrence {
            Some((previous, count)) => (
                if previous == Some(owner) {
                    previous
                } else {
                    None
                },
                count.checked_add(1).ok_or(TransportError::Limit)?,
            ),
            None => (Some(owner), 1),
        };
        slot.occurrence = Some(next);
        Ok(())
    }

    fn append_incoming(
        &mut self,
        node: MonoCatId,
        edge: (DefId, MonoCatId, usize),
        meter: &mut Meter<'_>,
    ) -> Result<(), TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        let slot = self
            .slots
            .get_mut(node.index())
            .ok_or(TransportError::Invalid("missing source node"))?;
        meter.store(4)?;
        slot.incoming.push(edge);
        Ok(())
    }

    fn occurrence(
        &self,
        node: MonoCatId,
        meter: &mut Meter<'_>,
    ) -> Result<Option<(Option<DefId>, usize)>, TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        Ok(self
            .slots
            .get(node.index())
            .ok_or(TransportError::Invalid("missing source node"))?
            .occurrence)
    }

    fn incoming_is(
        &self,
        node: MonoCatId,
        edge: (DefId, MonoCatId, usize),
        meter: &mut Meter<'_>,
    ) -> Result<bool, TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        let incoming = &self
            .slots
            .get(node.index())
            .ok_or(TransportError::Invalid("missing source node"))?
            .incoming;
        // Check the length first: no arbitrary vector scan under a fixed debit.
        Ok(incoming.len() == 1 && incoming[0] == edge)
    }
}

fn require(test: bool, name: &'static str) -> Result<(), TransportError> {
    if test {
        Ok(())
    } else {
        Err(TransportError::Invalid(name))
    }
}

fn protocol(
    module: &MonoCatModule,
    helper: DefId,
    meter: &mut Meter<'_>,
) -> Result<CallableEntrySignatureId, TransportError> {
    meter.visit()?;
    module
        .callable_signatures
        .by_definition
        .get(helper)
        .and_then(|x| *x)
        .ok_or(TransportError::Invalid("stage protocol"))
}

#[derive(Clone, Copy)]
enum InputRole {
    Root,
    Parameter,
    Other,
}

// Interpret only the identity/projection context needed by the generated Let
// convention. A Snd applied to captured environment state is not its parameter,
// even if that state contains a callable with exactly the same protocol.
fn parameter_uses(
    module: &MonoCatModule,
    node: MonoCatId,
    input: InputRole,
    depth: usize,
    uses: &mut BTreeSet<MonoCatId>,
    meter: &mut Meter<'_>,
) -> Result<InputRole, TransportError> {
    meter.visit()?;
    require(depth < 256, "binding projection depth")?;
    let value = module
        .graph
        .get_node(node)
        .ok_or(TransportError::Invalid("binding projection node"))?;
    match value {
        MonoCatNode::CatCurrentClosure => Err(TransportError::Invalid("recursive binding ingress")),
        MonoCatNode::CatIdentity => Ok(input),
        MonoCatNode::CatSnd if matches!(input, InputRole::Root) => {
            meter.lookup(uses.len())?;
            meter.store(1)?;
            require(uses.insert(node), "binding projection multiplicity")?;
            Ok(InputRole::Parameter)
        }
        MonoCatNode::CatCompose { outer, inner } => {
            let intermediate = parameter_uses(module, *inner, input, depth + 1, uses, meter)?;
            parameter_uses(module, *outer, intermediate, depth + 1, uses, meter)
        }
        _ => {
            let child_input = if matches!(
                value,
                MonoCatNode::CatCase { .. }
                    | MonoCatNode::CatIterate { .. }
                    | MonoCatNode::CatCaptureAccess { .. }
            ) {
                InputRole::Other
            } else {
                input
            };
            let mut failure = None;
            value.visit_children(|child| {
                if failure.is_none() {
                    if let Err(error) =
                        parameter_uses(module, child, child_input, depth + 1, uses, meter)
                    {
                        failure = Some(error);
                    }
                }
            });
            if let Some(error) = failure {
                return Err(error);
            }
            Ok(InputRole::Other)
        }
    }
}

fn require_source_entry_presence(
    module: &MonoCatModule,
    meter: &mut Meter<'_>,
) -> Result<(), TransportError> {
    let mut expected_entries = 0usize;
    for (definition, data) in module.definitions.iter() {
        meter.visit()?;
        let Some(origin) = module
            .source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
        else {
            continue;
        };
        if origin.source_kind()
            != crate::pcg::source_identity::SourceDeclarationKindV1::NamedRootFunction
            || origin.bound().logical_parameter_count() == 0
            || data.kind != DefinitionKind::GlobalInitializer
        {
            continue;
        }
        let Some(MonoCatNode::CatCurry { captures, .. }) = module.graph.get_node(data.root) else {
            continue;
        };
        if !captures.is_empty() {
            continue;
        }
        require(
            data.user_parameter_count == origin.bound().logical_parameter_count(),
            "declared entry source parameter count",
        )?;
        meter.lookup(module.source_root_binders.len())?;
        require(
            module.source_root_binders.contains_key(&definition),
            "missing declared root binder",
        )?;
        meter.lookup(module.source_entries.len())?;
        require(
            module.source_entries.contains_key(&definition),
            "missing declared entry",
        )?;
        expected_entries = expected_entries
            .checked_add(1)
            .ok_or(TransportError::Limit)?;
    }
    require(
        expected_entries == module.source_entries.len(),
        "declared entry selection extent",
    )?;

    // This independent source identity table is not reconstructed from the
    // deletable EI80 reference/application rows. No name or protocol lookup.
    let mut expected_references = 0usize;
    for (reference, target) in module.static_definition_targets.iter() {
        meter.visit()?;
        let Some(target) = target else {
            continue;
        };
        meter.lookup(module.source_entries.len())?;
        if !module.source_entries.contains_key(target) {
            continue;
        }
        meter.lookup(module.source_entry_references.len())?;
        require(
            module.source_entry_references.get(&reference) == Some(target),
            "missing declared reference association",
        )?;
        expected_references = expected_references
            .checked_add(1)
            .ok_or(TransportError::Limit)?;
    }
    require(
        expected_references == module.source_entry_references.len(),
        "declared reference selection extent",
    )?;
    Ok(())
}

fn expected_tail_transfers(
    module: &MonoCatModule,
    meter: &mut Meter<'_>,
) -> Result<BTreeMap<MonoCatId, (DefId, MonoCatId)>, TransportError> {
    let mut expected = BTreeMap::new();
    for (entry_id, entry) in &module.source_entries {
        meter.visit()?;
        // reconstruct has already checked the full nonempty stage spine.
        let last = entry
            .stages
            .last()
            .ok_or(TransportError::Invalid("entry parameter spine"))?;
        let helper = module
            .definitions
            .get(last.helper)
            .ok_or(TransportError::Invalid("stage helper"))?;
        let root = module
            .graph
            .get_node(helper.root)
            .ok_or(TransportError::Invalid("stage body node"))?;
        if entry.realization == SourceEntryRealizationV1::CurriedStages {
            require(
                !matches!(root, MonoCatNode::CatIterate { .. }),
                "entry realization",
            )?;
            continue;
        }
        let MonoCatNode::CatIterate {
            step,
            capture_components,
        } = root
        else {
            return Err(TransportError::Invalid("entry realization"));
        };
        require(
            entry.stages.len() == 1 && helper.user_parameter_count == 1 && *capture_components == 1,
            "unary Iterate realization",
        )?;
        meter.store(1)?;
        let mut pending = vec![*step];
        let mut saw_transfer = false;
        while let Some(node) = pending.pop() {
            meter.visit()?;
            let value = module
                .graph
                .get_node(node)
                .ok_or(TransportError::Invalid("tail continuation node"))?;
            match value {
                MonoCatNode::CatIf {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    // The condition is ordinary data computation. Only the
                    // two result positions feed the Iterate continuation.
                    meter.store(2)?;
                    pending.push(*else_branch);
                    pending.push(*then_branch);
                }
                MonoCatNode::CatCompose { outer, inner } => {
                    meter.visit()?;
                    match module.graph.get_node(*outer) {
                        Some(MonoCatNode::CatInl) => {
                            // Exit payload may itself contain a data-sum Inr.
                            // It cannot create a loop continuation, so stop here.
                        }
                        Some(MonoCatNode::CatInr) => {
                            meter.lookup(expected.len())?;
                            // Key transfer, declared entry, complete unary actual.
                            meter.store(3)?;
                            require(
                                expected.insert(node, (*entry_id, *inner)).is_none(),
                                "tail transfer occurrence",
                            )?;
                            saw_transfer = true;
                        }
                        _ => return Err(TransportError::Invalid("tail continuation shape")),
                    }
                }
                _ => return Err(TransportError::Invalid("tail continuation shape")),
            }
        }
        require(saw_transfer, "tail continuation missing")?;
    }
    Ok(expected)
}

fn check_present_let_rows(
    module: &MonoCatModule,
    completeness: &mut completeness::Completeness,
    census: &CensusIndex,
    meter: &mut Meter<'_>,
) -> Result<(), TransportError> {
    let exact_owner = |node, meter: &mut Meter<'_>| match census.occurrence(node, meter)? {
        Some((Some(owner), 1)) => Ok(owner),
        _ => Err(TransportError::Invalid("binding occurrence multiplicity")),
    };
    let mut invocations = BTreeSet::new();
    let mut binders = BTreeSet::new();
    for binding in &module.generated_let_bindings {
        meter.visit()?;
        require(
            binding.parameter_ordinal == 0,
            "generated binding parameter ordinal",
        )?;
        let owner = exact_owner(binding.invocation, meter)?;
        require(
            exact_owner(binding.construction, meter)? == owner
                && exact_owner(binding.value, meter)? == owner,
            "generated binding owner",
        )?;
        let declared_owner = completeness.source_owner(module, owner, meter)?;
        meter.lookup(completeness.bound_roots.len())?;
        require(
            completeness.bound_roots.get(&binding.source_owner) == Some(&declared_owner),
            "binding declared owner",
        )?;
        let Some(MonoCatNode::CatCurry { func: helper, .. }) =
            module.graph.get_node(binding.construction)
        else {
            return Err(TransportError::Invalid("generated binding construction"));
        };
        require(
            module.definitions.get(*helper).is_some_and(|definition| {
                definition.kind == DefinitionKind::Closure && definition.user_parameter_count == 1
            }),
            "generated binding helper",
        )?;
        require(
            matches!(module.graph.get_node(binding.invocation),
                Some(MonoCatNode::CatEval { closure, arguments })
                if *closure == binding.construction && arguments.as_slice() == [binding.value]),
            "generated binding invocation",
        )?;
        meter.lookup(invocations.len())?;
        meter.store(1)?;
        require(
            invocations.insert(binding.invocation),
            "duplicate binding invocation row",
        )?;
        meter.lookup(binders.len())?;
        meter.store(2)?;
        require(
            binding.binder != binding.source_owner
                && binders.insert((binding.source_owner, binding.binder)),
            "duplicate binding binder row",
        )?;
        let mut uses = BTreeSet::new();
        for node in &binding.uses {
            meter.visit()?;
            let use_owner = exact_owner(*node, meter)?;
            require(
                completeness.source_owner(module, use_owner, meter)? == declared_owner,
                "binding use source owner",
            )?;
            // Captured uses can be in nested helpers for unselected values.
            // The stronger exact-parameter census is only the closed-origin gate.
            meter.lookup(uses.len())?;
            meter.store(1)?;
            require(uses.insert(*node), "duplicate binding use row")?;
        }
    }
    Ok(())
}

/// Validate every selected row and every actual helper ingress, including owners
/// with no ordinary/traversal replay sites. Results contain coordinates only.
pub(crate) fn reconstruct(
    module: &MonoCatModule,
    observer: &mut dyn FnMut(TransportWork, usize) -> Result<(), ()>,
) -> Result<CheckedSourceTransports, TransportError> {
    reconstruct_inner(module, observer, None)
}

/// Capture checked insertions and independently requery the completed maps.
/// Successful reconstruction alone does not finalize the caller's seed sink.
pub(crate) fn reconstruct_with_seeds(
    module: &MonoCatModule,
    observer: &mut dyn FnMut(TransportWork, usize) -> Result<(), ()>,
    sink: &mut dyn TransportSeedSink,
) -> Result<CheckedSourceTransports, TransportError> {
    reconstruct_inner(module, observer, Some(sink))
}

fn reconstruct_inner(
    module: &MonoCatModule,
    observer: &mut dyn FnMut(TransportWork, usize) -> Result<(), ()>,
    mut sink: Option<&mut dyn TransportSeedSink>,
) -> Result<CheckedSourceTransports, TransportError> {
    #[cfg(test)]
    {
        let mut meter = Meter {
            observer,
            visits: 0,
            records: 0,
        };
        let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
            9,
            "source-transport:reconstruction",
            &[
                ("Work", TRANSPORT_WORK_LIMIT),
                ("Reserve", TRANSPORT_RESERVE_LIMIT),
            ],
        );

        crate::compiler::backend_regression::cap_attrib::sample(9, 0, meter.visits);
        crate::compiler::backend_regression::cap_attrib::sample(9, 1, meter.records);

        #[cfg(test)]
        let neutral_window = neutral_front::Guard::open(
            6,
            neutral_front::Site::Transport,
            neutral_front::key(&meter),
            &[meter.visits as u64, meter.records as u64],
            &[TRANSPORT_WORK_LIMIT as u64, TRANSPORT_RESERVE_LIMIT as u64],
        );
        let native_result = (|| {
            let mut checked = CheckedSourceTransports::default();
            let mut completeness = completeness::Completeness::prepare(module, &mut meter)?;
            require_source_entry_presence(module, &mut meter)?;
            if !completeness.selected() {
                require(
                    module.source_entry_references.is_empty()
                        && module.source_applications.is_empty()
                        && module.source_tail_transfers.is_empty(),
                    "missing declared entry",
                )?;
                return Ok(checked);
            }
            // An occurrence census, not a unique-node traversal. Definition edges are
            // inspected separately below; visit_children contains structural edges only.
            let mut census = CensusIndex::new(module.graph.nodes.len(), &mut meter)?;
            for (owner, data) in module.definitions.iter() {
                meter.visit()?;
                meter.store(1)?;
                let mut pending = vec![data.root];
                while let Some(node) = pending.pop() {
                    meter.visit()?;
                    census.record_occurrence(node, owner, &mut meter)?;
                    let value = module
                        .graph
                        .get_node(node)
                        .ok_or(TransportError::Invalid("missing source node"))?;
                    // Gather at most one node's outgoing edges. Authorization precedes
                    // every scratch element, including before a failing later child.
                    let mut failure = None;
                    let mut ordinal = 0usize;
                    value.visit_children(|child| {
                        if failure.is_some() {
                            return;
                        }
                        let result = (|| {
                            meter.visit()?;
                            census.append_incoming(child, (owner, node, ordinal), &mut meter)?;
                            meter.store(1)?;
                            pending.push(child);
                            ordinal += 1;
                            Ok::<_, TransportError>(())
                        })();
                        if let Err(error) = result {
                            failure = Some(error);
                        }
                    });
                    if let Some(error) = failure {
                        return Err(error);
                    }
                }
            }
            let exact_owner =
                |node: MonoCatId, meter: &mut Meter<'_>| -> Result<DefId, TransportError> {
                    match census.occurrence(node, meter)? {
                        Some((Some(owner), 1)) => Ok(owner),
                        _ => Err(TransportError::Invalid("selected occurrence multiplicity")),
                    }
                };
            completeness.check_graph(module, &census, &mut meter)?;
            let mut stages = BTreeMap::<(DefId, usize), ResidualConstruction>::new();
            check_present_let_rows(module, &mut completeness, &census, &mut meter)?;
            for (entry_id, entry) in &module.source_entries {
                meter.visit()?;
                let data = module
                    .definitions
                    .get(*entry_id)
                    .ok_or(TransportError::Invalid("entry owner"))?;
                require(
                    data.kind == DefinitionKind::GlobalInitializer && data.root == entry.root,
                    "entry root",
                )?;
                require(
                    module
                        .source_definition_origins
                        .get(*entry_id)
                        .and_then(Option::as_ref)
                        .is_some(),
                    "entry declaration authority",
                )?;
                meter.lookup(completeness.bound_roots.len())?;
                require(
                    completeness.bound_roots.get(&entry.source_binder) == Some(entry_id),
                    "declared binder association",
                )?;
                require(
                    !entry.parameter_binders.is_empty()
                        && entry.parameter_binders.len() == usize::from(data.user_parameter_count)
                        && entry.stages.len() == entry.parameter_binders.len(),
                    "entry parameter spine",
                )?;
                require(
                    entry.realization != SourceEntryRealizationV1::SaturatedUnaryIterate
                        || entry.stages.len() == 1,
                    "unary Iterate stage",
                )?;
                let mut parameters = BTreeSet::new();
                for binder in &entry.parameter_binders {
                    meter.visit()?;
                    meter.lookup(parameters.len())?;
                    meter.store(1)?;
                    require(
                        *binder != entry.source_binder && parameters.insert(*binder),
                        "duplicate declared parameter binder",
                    )?;
                }
                let mut owner = *entry_id;
                for (index, stage) in entry.stages.iter().enumerate() {
                    meter.visit()?;
                    meter.charge(TransportWork::Visit, stage.applied_parameters.len())?;
                    meter.charge(
                        TransportWork::Operation,
                        stage
                            .applied_parameters
                            .len()
                            .checked_mul(2)
                            .ok_or(TransportError::Limit)?,
                    )?;
                    require(
                        stage.applied_parameters.as_ref() == &entry.parameter_binders[..index],
                        "captured parameter prefix",
                    )?;
                    require(
                        module.definitions[owner].root == stage.construction
                            && exact_owner(stage.construction, &mut meter)? == owner,
                        "stage construction owner",
                    )?;
                    let Some(MonoCatNode::CatCurry { func, captures }) =
                        module.graph.get_node(stage.construction)
                    else {
                        return Err(TransportError::Invalid("stage Curry"));
                    };
                    require(
                        *func == stage.helper
                            && captures.as_slice() == stage.applied_parameters.as_ref(),
                        "stage helper or capture prefix",
                    )?;
                    for (ordinal, binder) in stage.applied_parameters.iter().enumerate() {
                        meter.visit()?;
                        meter.lookup(module.capture_source_authorities.len())?;
                        require(
                            module
                                .capture_source_authorities
                                .get(&(stage.construction, *binder))
                                == Some(&CaptureSourceAuthority::LocalLexicalBinder {
                                    lexical_ordinal: ordinal as u32,
                                }),
                            "stage capture correspondence",
                        )?;
                    }
                    let helper = module
                        .definitions
                        .get(stage.helper)
                        .ok_or(TransportError::Invalid("stage helper"))?;
                    require(
                        helper.kind == DefinitionKind::Closure && helper.user_parameter_count == 1,
                        "unary helper convention",
                    )?;
                    // Selected source self references must denote the declaration.
                    // Internal CurrentClosure in unrelated helper definitions is unchanged.
                    meter.store(1)?;
                    let mut pending = vec![helper.root];
                    while let Some(node) = pending.pop() {
                        meter.visit()?;
                        let node = module
                            .graph
                            .get_node(node)
                            .ok_or(TransportError::Invalid("stage body node"))?;
                        require(
                            !matches!(node, MonoCatNode::CatCurrentClosure),
                            "helper recursion in declared stage",
                        )?;
                        let mut failure = None;
                        node.visit_children(|child| {
                            if failure.is_none() {
                                match meter.store(1) {
                                    Ok(()) => pending.push(child),
                                    Err(error) => failure = Some(error),
                                }
                            }
                        });
                        if let Some(error) = failure {
                            return Err(error);
                        }
                    }
                    let signature = protocol(module, stage.helper, &mut meter)?;
                    if let Some(next) = entry.stages.get(index + 1) {
                        meter.charge(TransportWork::Visit, 2)?;
                        let semantic = module
                            .callable_signatures
                            .semantic(signature)
                            .map_err(|_| TransportError::Invalid("stage signature"))?;
                        require(
                            module.callable_signatures.objects.get(semantic.codomain)
                                == Some(&SemanticObject::Callable(protocol(
                                    module,
                                    next.helper,
                                    &mut meter,
                                )?)),
                            "residual protocol",
                        )?;
                    }
                    meter.lookup(stages.len())?;
                    meter.store(8)?;
                    stages.insert(
                        (*entry_id, index),
                        ResidualConstruction {
                            owner,
                            node: stage.construction,
                            helper: stage.helper,
                            protocol: signature,
                            entry: *entry_id,
                            stage: index,
                        },
                    );
                    owner = stage.helper;
                }
            }
            let mut expected_tails = expected_tail_transfers(module, &mut meter)?;
            for tail in &module.source_tail_transfers {
                meter.visit()?;
                meter.lookup(completeness.bound_roots.len())?;
                let target = *completeness
                    .bound_roots
                    .get(&tail.target)
                    .ok_or(TransportError::Invalid("tail declaration"))?;
                let entry = module
                    .source_entries
                    .get(&target)
                    .ok_or(TransportError::Invalid("tail entry"))?;
                require(
                    entry.realization == SourceEntryRealizationV1::SaturatedUnaryIterate
                        && tail.source_owner == tail.target
                        && tail.actuals.len() == 1,
                    "saturated tail source",
                )?;
                require(
                    exact_owner(tail.transfer, &mut meter)? == entry.stages[0].helper
                        && exact_owner(tail.actuals[0], &mut meter)? == entry.stages[0].helper,
                    "tail occurrence owner",
                )?;
                require(
                    matches!(module.graph.get_node(tail.transfer),
            Some(MonoCatNode::CatCompose { outer, inner })
            if *inner == tail.actuals[0] && matches!(module.graph.get_node(*outer), Some(MonoCatNode::CatInr))),
                    "tail state correspondence",
                )?;
                meter.lookup(expected_tails.len())?;
                require(
                    expected_tails.remove(&tail.transfer) == Some((target, tail.actuals[0])),
                    "tail transfer correspondence",
                )?;
            }
            require(expected_tails.is_empty(), "complete tail transfer census")?;
            // Exact declaration references have no graph-child edge into the body.
            let mut values = BTreeMap::<MonoCatId, ResidualConstruction>::new();
            for (node, entry) in &module.source_entry_references {
                meter.visit()?;
                require(
                    matches!(
                        module.graph.get_node(*node),
                        Some(MonoCatNode::CatConstant(_))
                    ) && module.static_definition_targets.get(*node).and_then(|x| *x)
                        == Some(*entry),
                    "declared reference target",
                )?;
                exact_owner(*node, &mut meter)?;
                meter.lookup(stages.len())?;
                let value = *stages
                    .get(&(*entry, 0))
                    .ok_or(TransportError::Invalid("reference stage"))?;
                meter.lookup(values.len())?;
                meter.store(8)?;
                values.insert(*node, value);
                meter.lookup(checked.declared_references.len())?;
                meter.store(2)?;
                require(
                    checked
                        .declared_references
                        .insert(*node, value.helper)
                        .is_none(),
                    "duplicate declared reference",
                )?;
            }
            // Dependency order comes from actual partial-result/Let links; no retained
            // candidate set, displayed name, or equal-signature search participates.
            meter.store(module.source_applications.len() + module.generated_let_bindings.len())?;
            let mut done_apps = vec![false; module.source_applications.len()];
            let mut done_bindings = vec![false; module.generated_let_bindings.len()];
            loop {
                let mut progress = false;
                for (i, application) in module.source_applications.iter().enumerate() {
                    meter.visit()?;
                    if done_apps[i] {
                        continue;
                    }
                    meter.lookup(values.len())?;
                    let Some(mut selected) = values.get(&application.reference).copied() else {
                        continue;
                    };
                    require(
                        application.actuals.len() == application.stage_calls.len(),
                        "source application extent",
                    )?;

                    let owner = exact_owner(application.reference, &mut meter)?;
                    let declared_owner = completeness.source_owner(module, owner, &mut meter)?;
                    meter.lookup(completeness.bound_roots.len())?;
                    require(
                        completeness
                            .bound_roots
                            .get(&application.source_owner)
                            .copied()
                            == Some(declared_owner),
                        "application declared owner",
                    )?;
                    let mut previous = application.reference;
                    let mut known_stage = true;
                    for (_ordinal, (actual, call)) in application
                        .actuals
                        .iter()
                        .zip(&application.stage_calls)
                        .enumerate()
                    {
                        meter.visit()?;
                        require(
                            exact_owner(*call, &mut meter)? == owner
                                && exact_owner(*actual, &mut meter)? == owner,
                            "application source owner",
                        )?;
                        let Some(MonoCatNode::CatEval { closure, arguments }) =
                            module.graph.get_node(*call)
                        else {
                            return Err(TransportError::Invalid("stage evaluation"));
                        };
                        require(
                            *closure == previous
                                && arguments.as_slice() == [*actual]
                                && module
                                    .graph
                                    .application_argument_counts
                                    .get(*call)
                                    .and_then(|x| *x)
                                    == Some(1),
                            "application argument correspondence",
                        )?;
                        // Result-callable continuations beyond the declaration are
                        // still typed as actual unary evaluations. This contract does
                        // not invent a closed target for their returned values.
                        if !known_stage {
                            previous = *call;
                            continue;
                        }
                        meter.lookup(checked.calls.len())?;
                        meter.store(2)?;
                        require(
                            checked.calls.insert(*call, selected.helper).is_none(),
                            "duplicate stage invocation",
                        )?;
                        let next_stage =
                            selected.stage.checked_add(1).ok_or(TransportError::Limit)?;
                        meter.lookup(stages.len())?;
                        if let Some(next) = stages.get(&(selected.entry, next_stage)).copied() {
                            meter.lookup(checked.results.len())?;
                            meter.store(8)?;
                            checked.results.insert(*call, next);
                            if let Some(sink) = sink.as_mut() {
                                meter.store(9)?;
                                sink.capture(TransportSeedV1::from_residual(
                                    owner,
                                    *call,
                                    TransportSeedKind::Result,
                                    next,
                                ))?;
                            }
                            meter.lookup(values.len())?;
                            meter.store(8)?;
                            values.insert(*call, next);
                            selected = next;
                        } else {
                            known_stage = false;
                        }
                        previous = *call;
                    }
                    done_apps[i] = true;
                    progress = true;
                }
                for (i, binding) in module.generated_let_bindings.iter().enumerate() {
                    meter.visit()?;
                    if done_bindings[i] {
                        continue;
                    }
                    meter.lookup(values.len())?;
                    let Some(residual) = values.get(&binding.value).copied() else {
                        continue;
                    };
                    require(
                        binding.parameter_ordinal == 0,
                        "generated binding parameter ordinal",
                    )?;
                    let Some(MonoCatNode::CatCurry { func: helper, .. }) =
                        module.graph.get_node(binding.construction)
                    else {
                        return Err(TransportError::Invalid("generated binding construction"));
                    };
                    let owner = exact_owner(binding.invocation, &mut meter)?;
                    let declared_owner = completeness.source_owner(module, owner, &mut meter)?;
                    meter.lookup(completeness.bound_roots.len())?;
                    require(
                        completeness.bound_roots.get(&binding.source_owner).copied()
                            == Some(declared_owner),
                        "binding declared owner",
                    )?;
                    require(
                        exact_owner(binding.value, &mut meter)? == owner
                            && exact_owner(binding.construction, &mut meter)? == owner,
                        "generated binding owner",
                    )?;
                    require(
                        matches!(module.graph.get_node(binding.invocation),
                Some(MonoCatNode::CatEval { closure, arguments })
                if *closure == binding.construction && arguments.as_slice() == [binding.value]),
                        "generated binding invocation",
                    )?;
                    require(
                        module.definitions.get(*helper).is_some_and(|data| {
                            data.kind == DefinitionKind::Closure && data.user_parameter_count == 1
                        }),
                        "generated binding helper",
                    )?;
                    require(
                        !module.exports.contains(helper) && module.entry_point != Some(*helper),
                        "exported binding helper",
                    )?;
                    let helper_protocol = protocol(module, *helper, &mut meter)?;
                    meter.charge(TransportWork::Visit, 2)?;
                    let helper_signature = module
                        .callable_signatures
                        .semantic(helper_protocol)
                        .map_err(|_| TransportError::Invalid("binding signature"))?;
                    require(
                        module
                            .callable_signatures
                            .objects
                            .get(helper_signature.domain)
                            == Some(&SemanticObject::Callable(residual.protocol)),
                        "binding parameter protocol",
                    )?;
                    require(
                        census.incoming_is(
                            binding.construction,
                            (owner, binding.invocation, 0),
                            &mut meter,
                        )?,
                        "binding construction escape",
                    )?;
                    // All definition references, including unreachable retained nodes,
                    // are checked. A foreign entrance cannot be hidden by a replay skip.
                    for (node, value) in module.graph.nodes.iter() {
                        meter.visit()?;
                        let referenced = match value {
                            MonoCatNode::CatCurry { func, .. }
                            | MonoCatNode::CatFix { func }
                            | MonoCatNode::CatUncurry { func }
                            | MonoCatNode::CatTailRec { func } => Some(*func),
                            MonoCatNode::CatApplyStatic { callee, .. } => Some(*callee),
                            _ => module.static_definition_targets.get(node).and_then(|x| *x),
                        };
                        require(
                            referenced != Some(*helper) || node == binding.construction,
                            "unassociated binding ingress",
                        )?;
                        if census
                            .occurrence(node, &mut meter)?
                            .is_some_and(|(definition, _)| definition == Some(*helper))
                        {
                            require(
                                !matches!(value, MonoCatNode::CatCurrentClosure),
                                "recursive binding ingress",
                            )?;
                        }
                    }
                    let mut expected_uses = BTreeSet::new();
                    parameter_uses(
                        module,
                        module.definitions[*helper].root,
                        InputRole::Root,
                        0,
                        &mut expected_uses,
                        &mut meter,
                    )?;
                    require(
                        expected_uses.len() == binding.uses.len(),
                        "complete binding use census",
                    )?;
                    for node in &binding.uses {
                        meter.visit()?;
                        meter.lookup(expected_uses.len())?;
                        require(
                            expected_uses.remove(node)
                                && exact_owner(*node, &mut meter)? == *helper,
                            "binding use correspondence",
                        )?;
                        meter.lookup(values.len())?;
                        meter.store(8)?;
                        values.insert(*node, residual);
                        meter.lookup(checked.uses.len())?;
                        meter.store(8)?;
                        checked.uses.insert(*node, residual);
                        if let Some(sink) = sink.as_mut() {
                            meter.store(9)?;
                            sink.capture(TransportSeedV1::from_residual(
                                *helper,
                                *node,
                                TransportSeedKind::Use,
                                residual,
                            ))?;
                        }
                    }
                    meter.lookup(checked.inputs.len())?;
                    meter.store(8)?;
                    require(
                        checked.inputs.insert(*helper, residual).is_none(),
                        "duplicate binding ingress",
                    )?;
                    meter.lookup(checked.calls.len())?;
                    meter.store(2)?;
                    require(
                        checked.calls.insert(binding.invocation, *helper).is_none(),
                        "duplicate binding invocation",
                    )?;
                    done_bindings[i] = true;
                    progress = true;
                }
                if !progress {
                    break;
                }
            }
            require(
                done_apps.iter().all(|done| *done),
                "unresolved source application",
            )?;
            // Unselected non-callable Let initializers grant no origin. Their ordinary
            // behavior is unaffected; only applications with selected references above
            // require this narrow returned-stage transport.
            for (node, value) in module.graph.nodes.iter() {
                meter.visit()?;
                if let MonoCatNode::CatEval { closure, arguments } = value {
                    meter.lookup(values.len())?;
                    if let Some(residual) = values.get(closure) {
                        require(arguments.len() == 1, "unary binding invocation")?;
                        meter.lookup(checked.calls.len())?;
                        require(
                            checked.calls.get(&node) == Some(&residual.helper),
                            "unassociated selected invocation",
                        )?;
                    }
                }
            }
            if let Some(sink) = sink.as_mut() {
                // Only completed, checked maps are requeried. Destination custody is
                // recovered from the occurrence index, never from captured tuples.
                for (kind, map) in [
                    (TransportSeedKind::Result, &checked.results),
                    (TransportSeedKind::Use, &checked.uses),
                ] {
                    for (key, residual) in map {
                        meter.visit()?;
                        let dest_owner = exact_owner(*key, &mut meter)?;
                        meter.store(10)?;
                        sink.requery(TransportSeedV1::from_residual(
                            dest_owner, *key, kind, *residual,
                        ))?;
                    }
                }
            }
            Ok(checked)
        })();
        #[cfg(test)]
        neutral_window.finish(&[meter.visits as u64, meter.records as u64]);
        native_result
    }
    #[cfg(not(test))]
    {
        let mut meter = Meter {
            observer,
            visits: 0,
            records: 0,
        };
        let mut checked = CheckedSourceTransports::default();
        let mut completeness = completeness::Completeness::prepare(module, &mut meter)?;
        require_source_entry_presence(module, &mut meter)?;
        if !completeness.selected() {
            require(
                module.source_entry_references.is_empty()
                    && module.source_applications.is_empty()
                    && module.source_tail_transfers.is_empty(),
                "missing declared entry",
            )?;
            return Ok(checked);
        }
        // An occurrence census, not a unique-node traversal. Definition edges are
        // inspected separately below; visit_children contains structural edges only.
        let mut census = CensusIndex::new(module.graph.nodes.len(), &mut meter)?;
        for (owner, data) in module.definitions.iter() {
            meter.visit()?;
            meter.store(1)?;
            let mut pending = vec![data.root];
            while let Some(node) = pending.pop() {
                meter.visit()?;
                census.record_occurrence(node, owner, &mut meter)?;
                let value = module
                    .graph
                    .get_node(node)
                    .ok_or(TransportError::Invalid("missing source node"))?;
                // Gather at most one node's outgoing edges. Authorization precedes
                // every scratch element, including before a failing later child.
                let mut failure = None;
                let mut ordinal = 0usize;
                value.visit_children(|child| {
                    if failure.is_some() {
                        return;
                    }
                    let result = (|| {
                        meter.visit()?;
                        census.append_incoming(child, (owner, node, ordinal), &mut meter)?;
                        meter.store(1)?;
                        pending.push(child);
                        ordinal += 1;
                        Ok::<_, TransportError>(())
                    })();
                    if let Err(error) = result {
                        failure = Some(error);
                    }
                });
                if let Some(error) = failure {
                    return Err(error);
                }
            }
        }
        let exact_owner =
            |node: MonoCatId, meter: &mut Meter<'_>| -> Result<DefId, TransportError> {
                match census.occurrence(node, meter)? {
                    Some((Some(owner), 1)) => Ok(owner),
                    _ => Err(TransportError::Invalid("selected occurrence multiplicity")),
                }
            };
        completeness.check_graph(module, &census, &mut meter)?;
        let mut stages = BTreeMap::<(DefId, usize), ResidualConstruction>::new();
        check_present_let_rows(module, &mut completeness, &census, &mut meter)?;
        for (entry_id, entry) in &module.source_entries {
            meter.visit()?;
            let data = module
                .definitions
                .get(*entry_id)
                .ok_or(TransportError::Invalid("entry owner"))?;
            require(
                data.kind == DefinitionKind::GlobalInitializer && data.root == entry.root,
                "entry root",
            )?;
            require(
                module
                    .source_definition_origins
                    .get(*entry_id)
                    .and_then(Option::as_ref)
                    .is_some(),
                "entry declaration authority",
            )?;
            meter.lookup(completeness.bound_roots.len())?;
            require(
                completeness.bound_roots.get(&entry.source_binder) == Some(entry_id),
                "declared binder association",
            )?;
            require(
                !entry.parameter_binders.is_empty()
                    && entry.parameter_binders.len() == usize::from(data.user_parameter_count)
                    && entry.stages.len() == entry.parameter_binders.len(),
                "entry parameter spine",
            )?;
            require(
                entry.realization != SourceEntryRealizationV1::SaturatedUnaryIterate
                    || entry.stages.len() == 1,
                "unary Iterate stage",
            )?;
            let mut parameters = BTreeSet::new();
            for binder in &entry.parameter_binders {
                meter.visit()?;
                meter.lookup(parameters.len())?;
                meter.store(1)?;
                require(
                    *binder != entry.source_binder && parameters.insert(*binder),
                    "duplicate declared parameter binder",
                )?;
            }
            let mut owner = *entry_id;
            for (index, stage) in entry.stages.iter().enumerate() {
                meter.visit()?;
                meter.charge(TransportWork::Visit, stage.applied_parameters.len())?;
                meter.charge(
                    TransportWork::Operation,
                    stage
                        .applied_parameters
                        .len()
                        .checked_mul(2)
                        .ok_or(TransportError::Limit)?,
                )?;
                require(
                    stage.applied_parameters.as_ref() == &entry.parameter_binders[..index],
                    "captured parameter prefix",
                )?;
                require(
                    module.definitions[owner].root == stage.construction
                        && exact_owner(stage.construction, &mut meter)? == owner,
                    "stage construction owner",
                )?;
                let Some(MonoCatNode::CatCurry { func, captures }) =
                    module.graph.get_node(stage.construction)
                else {
                    return Err(TransportError::Invalid("stage Curry"));
                };
                require(
                    *func == stage.helper
                        && captures.as_slice() == stage.applied_parameters.as_ref(),
                    "stage helper or capture prefix",
                )?;
                for (ordinal, binder) in stage.applied_parameters.iter().enumerate() {
                    meter.visit()?;
                    meter.lookup(module.capture_source_authorities.len())?;
                    require(
                        module
                            .capture_source_authorities
                            .get(&(stage.construction, *binder))
                            == Some(&CaptureSourceAuthority::LocalLexicalBinder {
                                lexical_ordinal: ordinal as u32,
                            }),
                        "stage capture correspondence",
                    )?;
                }
                let helper = module
                    .definitions
                    .get(stage.helper)
                    .ok_or(TransportError::Invalid("stage helper"))?;
                require(
                    helper.kind == DefinitionKind::Closure && helper.user_parameter_count == 1,
                    "unary helper convention",
                )?;
                // Selected source self references must denote the declaration.
                // Internal CurrentClosure in unrelated helper definitions is unchanged.
                meter.store(1)?;
                let mut pending = vec![helper.root];
                while let Some(node) = pending.pop() {
                    meter.visit()?;
                    let node = module
                        .graph
                        .get_node(node)
                        .ok_or(TransportError::Invalid("stage body node"))?;
                    require(
                        !matches!(node, MonoCatNode::CatCurrentClosure),
                        "helper recursion in declared stage",
                    )?;
                    let mut failure = None;
                    node.visit_children(|child| {
                        if failure.is_none() {
                            match meter.store(1) {
                                Ok(()) => pending.push(child),
                                Err(error) => failure = Some(error),
                            }
                        }
                    });
                    if let Some(error) = failure {
                        return Err(error);
                    }
                }
                let signature = protocol(module, stage.helper, &mut meter)?;
                if let Some(next) = entry.stages.get(index + 1) {
                    meter.charge(TransportWork::Visit, 2)?;
                    let semantic = module
                        .callable_signatures
                        .semantic(signature)
                        .map_err(|_| TransportError::Invalid("stage signature"))?;
                    require(
                        module.callable_signatures.objects.get(semantic.codomain)
                            == Some(&SemanticObject::Callable(protocol(
                                module,
                                next.helper,
                                &mut meter,
                            )?)),
                        "residual protocol",
                    )?;
                }
                meter.lookup(stages.len())?;
                meter.store(8)?;
                stages.insert(
                    (*entry_id, index),
                    ResidualConstruction {
                        owner,
                        node: stage.construction,
                        helper: stage.helper,
                        protocol: signature,
                        entry: *entry_id,
                        stage: index,
                    },
                );
                owner = stage.helper;
            }
        }
        let mut expected_tails = expected_tail_transfers(module, &mut meter)?;
        for tail in &module.source_tail_transfers {
            meter.visit()?;
            meter.lookup(completeness.bound_roots.len())?;
            let target = *completeness
                .bound_roots
                .get(&tail.target)
                .ok_or(TransportError::Invalid("tail declaration"))?;
            let entry = module
                .source_entries
                .get(&target)
                .ok_or(TransportError::Invalid("tail entry"))?;
            require(
                entry.realization == SourceEntryRealizationV1::SaturatedUnaryIterate
                    && tail.source_owner == tail.target
                    && tail.actuals.len() == 1,
                "saturated tail source",
            )?;
            require(
                exact_owner(tail.transfer, &mut meter)? == entry.stages[0].helper
                    && exact_owner(tail.actuals[0], &mut meter)? == entry.stages[0].helper,
                "tail occurrence owner",
            )?;
            require(
                matches!(module.graph.get_node(tail.transfer),
            Some(MonoCatNode::CatCompose { outer, inner })
            if *inner == tail.actuals[0] && matches!(module.graph.get_node(*outer), Some(MonoCatNode::CatInr))),
                "tail state correspondence",
            )?;
            meter.lookup(expected_tails.len())?;
            require(
                expected_tails.remove(&tail.transfer) == Some((target, tail.actuals[0])),
                "tail transfer correspondence",
            )?;
        }
        require(expected_tails.is_empty(), "complete tail transfer census")?;
        // Exact declaration references have no graph-child edge into the body.
        let mut values = BTreeMap::<MonoCatId, ResidualConstruction>::new();
        for (node, entry) in &module.source_entry_references {
            meter.visit()?;
            require(
                matches!(
                    module.graph.get_node(*node),
                    Some(MonoCatNode::CatConstant(_))
                ) && module.static_definition_targets.get(*node).and_then(|x| *x) == Some(*entry),
                "declared reference target",
            )?;
            exact_owner(*node, &mut meter)?;
            meter.lookup(stages.len())?;
            let value = *stages
                .get(&(*entry, 0))
                .ok_or(TransportError::Invalid("reference stage"))?;
            meter.lookup(values.len())?;
            meter.store(8)?;
            values.insert(*node, value);
            meter.lookup(checked.declared_references.len())?;
            meter.store(2)?;
            require(
                checked
                    .declared_references
                    .insert(*node, value.helper)
                    .is_none(),
                "duplicate declared reference",
            )?;
        }
        // Dependency order comes from actual partial-result/Let links; no retained
        // candidate set, displayed name, or equal-signature search participates.
        meter.store(module.source_applications.len() + module.generated_let_bindings.len())?;
        let mut done_apps = vec![false; module.source_applications.len()];
        let mut done_bindings = vec![false; module.generated_let_bindings.len()];
        loop {
            let mut progress = false;
            for (i, application) in module.source_applications.iter().enumerate() {
                meter.visit()?;
                if done_apps[i] {
                    continue;
                }
                meter.lookup(values.len())?;
                let Some(mut selected) = values.get(&application.reference).copied() else {
                    continue;
                };
                require(
                    application.actuals.len() == application.stage_calls.len(),
                    "source application extent",
                )?;

                let owner = exact_owner(application.reference, &mut meter)?;
                let declared_owner = completeness.source_owner(module, owner, &mut meter)?;
                meter.lookup(completeness.bound_roots.len())?;
                require(
                    completeness
                        .bound_roots
                        .get(&application.source_owner)
                        .copied()
                        == Some(declared_owner),
                    "application declared owner",
                )?;
                let mut previous = application.reference;
                let mut known_stage = true;
                for (_ordinal, (actual, call)) in application
                    .actuals
                    .iter()
                    .zip(&application.stage_calls)
                    .enumerate()
                {
                    meter.visit()?;
                    require(
                        exact_owner(*call, &mut meter)? == owner
                            && exact_owner(*actual, &mut meter)? == owner,
                        "application source owner",
                    )?;
                    let Some(MonoCatNode::CatEval { closure, arguments }) =
                        module.graph.get_node(*call)
                    else {
                        return Err(TransportError::Invalid("stage evaluation"));
                    };
                    require(
                        *closure == previous
                            && arguments.as_slice() == [*actual]
                            && module
                                .graph
                                .application_argument_counts
                                .get(*call)
                                .and_then(|x| *x)
                                == Some(1),
                        "application argument correspondence",
                    )?;
                    // Result-callable continuations beyond the declaration are
                    // still typed as actual unary evaluations. This contract does
                    // not invent a closed target for their returned values.
                    if !known_stage {
                        previous = *call;
                        continue;
                    }
                    meter.lookup(checked.calls.len())?;
                    meter.store(2)?;
                    require(
                        checked.calls.insert(*call, selected.helper).is_none(),
                        "duplicate stage invocation",
                    )?;
                    let next_stage = selected.stage.checked_add(1).ok_or(TransportError::Limit)?;
                    meter.lookup(stages.len())?;
                    if let Some(next) = stages.get(&(selected.entry, next_stage)).copied() {
                        meter.lookup(checked.results.len())?;
                        meter.store(8)?;
                        checked.results.insert(*call, next);
                        if let Some(sink) = sink.as_mut() {
                            meter.store(9)?;
                            sink.capture(TransportSeedV1::from_residual(
                                owner,
                                *call,
                                TransportSeedKind::Result,
                                next,
                            ))?;
                        }
                        meter.lookup(values.len())?;
                        meter.store(8)?;
                        values.insert(*call, next);
                        selected = next;
                    } else {
                        known_stage = false;
                    }
                    previous = *call;
                }
                done_apps[i] = true;
                progress = true;
            }
            for (i, binding) in module.generated_let_bindings.iter().enumerate() {
                meter.visit()?;
                if done_bindings[i] {
                    continue;
                }
                meter.lookup(values.len())?;
                let Some(residual) = values.get(&binding.value).copied() else {
                    continue;
                };
                require(
                    binding.parameter_ordinal == 0,
                    "generated binding parameter ordinal",
                )?;
                let Some(MonoCatNode::CatCurry { func: helper, .. }) =
                    module.graph.get_node(binding.construction)
                else {
                    return Err(TransportError::Invalid("generated binding construction"));
                };
                let owner = exact_owner(binding.invocation, &mut meter)?;
                let declared_owner = completeness.source_owner(module, owner, &mut meter)?;
                meter.lookup(completeness.bound_roots.len())?;
                require(
                    completeness.bound_roots.get(&binding.source_owner).copied()
                        == Some(declared_owner),
                    "binding declared owner",
                )?;
                require(
                    exact_owner(binding.value, &mut meter)? == owner
                        && exact_owner(binding.construction, &mut meter)? == owner,
                    "generated binding owner",
                )?;
                require(
                    matches!(module.graph.get_node(binding.invocation),
                Some(MonoCatNode::CatEval { closure, arguments })
                if *closure == binding.construction && arguments.as_slice() == [binding.value]),
                    "generated binding invocation",
                )?;
                require(
                    module.definitions.get(*helper).is_some_and(|data| {
                        data.kind == DefinitionKind::Closure && data.user_parameter_count == 1
                    }),
                    "generated binding helper",
                )?;
                require(
                    !module.exports.contains(helper) && module.entry_point != Some(*helper),
                    "exported binding helper",
                )?;
                let helper_protocol = protocol(module, *helper, &mut meter)?;
                meter.charge(TransportWork::Visit, 2)?;
                let helper_signature = module
                    .callable_signatures
                    .semantic(helper_protocol)
                    .map_err(|_| TransportError::Invalid("binding signature"))?;
                require(
                    module
                        .callable_signatures
                        .objects
                        .get(helper_signature.domain)
                        == Some(&SemanticObject::Callable(residual.protocol)),
                    "binding parameter protocol",
                )?;
                require(
                    census.incoming_is(
                        binding.construction,
                        (owner, binding.invocation, 0),
                        &mut meter,
                    )?,
                    "binding construction escape",
                )?;
                // All definition references, including unreachable retained nodes,
                // are checked. A foreign entrance cannot be hidden by a replay skip.
                for (node, value) in module.graph.nodes.iter() {
                    meter.visit()?;
                    let referenced = match value {
                        MonoCatNode::CatCurry { func, .. }
                        | MonoCatNode::CatFix { func }
                        | MonoCatNode::CatUncurry { func }
                        | MonoCatNode::CatTailRec { func } => Some(*func),
                        MonoCatNode::CatApplyStatic { callee, .. } => Some(*callee),
                        _ => module.static_definition_targets.get(node).and_then(|x| *x),
                    };
                    require(
                        referenced != Some(*helper) || node == binding.construction,
                        "unassociated binding ingress",
                    )?;
                    if census
                        .occurrence(node, &mut meter)?
                        .is_some_and(|(definition, _)| definition == Some(*helper))
                    {
                        require(
                            !matches!(value, MonoCatNode::CatCurrentClosure),
                            "recursive binding ingress",
                        )?;
                    }
                }
                let mut expected_uses = BTreeSet::new();
                parameter_uses(
                    module,
                    module.definitions[*helper].root,
                    InputRole::Root,
                    0,
                    &mut expected_uses,
                    &mut meter,
                )?;
                require(
                    expected_uses.len() == binding.uses.len(),
                    "complete binding use census",
                )?;
                for node in &binding.uses {
                    meter.visit()?;
                    meter.lookup(expected_uses.len())?;
                    require(
                        expected_uses.remove(node) && exact_owner(*node, &mut meter)? == *helper,
                        "binding use correspondence",
                    )?;
                    meter.lookup(values.len())?;
                    meter.store(8)?;
                    values.insert(*node, residual);
                    meter.lookup(checked.uses.len())?;
                    meter.store(8)?;
                    checked.uses.insert(*node, residual);
                    if let Some(sink) = sink.as_mut() {
                        meter.store(9)?;
                        sink.capture(TransportSeedV1::from_residual(
                            *helper,
                            *node,
                            TransportSeedKind::Use,
                            residual,
                        ))?;
                    }
                }
                meter.lookup(checked.inputs.len())?;
                meter.store(8)?;
                require(
                    checked.inputs.insert(*helper, residual).is_none(),
                    "duplicate binding ingress",
                )?;
                meter.lookup(checked.calls.len())?;
                meter.store(2)?;
                require(
                    checked.calls.insert(binding.invocation, *helper).is_none(),
                    "duplicate binding invocation",
                )?;
                done_bindings[i] = true;
                progress = true;
            }
            if !progress {
                break;
            }
        }
        require(
            done_apps.iter().all(|done| *done),
            "unresolved source application",
        )?;
        // Unselected non-callable Let initializers grant no origin. Their ordinary
        // behavior is unaffected; only applications with selected references above
        // require this narrow returned-stage transport.
        for (node, value) in module.graph.nodes.iter() {
            meter.visit()?;
            if let MonoCatNode::CatEval { closure, arguments } = value {
                meter.lookup(values.len())?;
                if let Some(residual) = values.get(closure) {
                    require(arguments.len() == 1, "unary binding invocation")?;
                    meter.lookup(checked.calls.len())?;
                    require(
                        checked.calls.get(&node) == Some(&residual.helper),
                        "unassociated selected invocation",
                    )?;
                }
            }
        }
        if let Some(sink) = sink.as_mut() {
            // Only completed, checked maps are requeried. Destination custody is
            // recovered from the occurrence index, never from captured tuples.
            for (kind, map) in [
                (TransportSeedKind::Result, &checked.results),
                (TransportSeedKind::Use, &checked.uses),
            ] {
                for (key, residual) in map {
                    meter.visit()?;
                    let dest_owner = exact_owner(*key, &mut meter)?;
                    meter.store(10)?;
                    sink.requery(TransportSeedV1::from_residual(
                        dest_owner, *key, kind, *residual,
                    ))?;
                }
            }
        }
        Ok(checked)
    }
}

pub(crate) fn reconstruct_local(
    module: &MonoCatModule,
) -> Result<CheckedSourceTransports, TransportError> {
    reconstruct(module, &mut |_, _| Ok(()))
}

#[cfg(test)]
#[path = "source_entry_transport_focused_tests.rs"]
mod focused_tests;

#[cfg(test)]
#[path = "source_entry_transport_n1_index_tests.rs"]
mod n1_index_tests;

#[cfg(test)]
#[path = "source_entry_transport_n1_corpus_tests.rs"]
mod n1_corpus_tests;

#[cfg(test)]
#[path = "source_entry_transport_c2_baseline_tests.rs"]
mod c2_baseline_tests;

#[cfg(test)]
#[path = "source_entry_transport/c3_seed_tests.rs"]
mod c3_seed_tests;

#[cfg(test)]
#[path = "source_entry_transport_neutral_tests.rs"]
mod neutral_native_tests;

#[cfg(test)]
mod c4_m2_binding_layout_tests {
    use super::*;

    fn row<T>(id: &str) {
        let size = std::mem::size_of::<T>();
        let align = std::mem::align_of::<T>();
        assert!(align.is_power_of_two());
        assert_eq!(size % align, 0);
        println!(
            "C4S4_M2_LAYOUT id={id} rust_type={} size={size} align={align} vec_header={} box_slice_header={} cfg=test",
            std::any::type_name::<T>(),
            std::mem::size_of::<Vec<T>>(),
            std::mem::size_of::<Box<[T]>>(),
        );
    }

    #[test]
    fn c4s4_m2_transport_missing_actual_layouts() {
        row::<CensusSlot>("TRANSPORT::CensusSlot");
        row::<CensusIndex>("TRANSPORT::CensusIndex");
        row::<(DefId, MonoCatId, usize)>("TRANSPORT::incoming_tuple");
        row::<Option<(Option<DefId>, usize)>>("TRANSPORT::occurrence_option");
        row::<ResidualConstruction>("TRANSPORT::ResidualConstruction");
        row::<CheckedSourceTransports>("TRANSPORT::CheckedSourceTransports");
        row::<Result<CheckedSourceTransports, TransportError>>("TRANSPORT::reconstruct_result");
        println!(
            "C4S4_M2_LAYOUT_SCOPE cfg=test; backing/capacity/allocator and cfg-not-test layout UNKNOWN; allocation probes HELD GAP-LINK"
        );
    }
}
