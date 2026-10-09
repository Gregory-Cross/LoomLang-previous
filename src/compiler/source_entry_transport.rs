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
        {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("transport.r2.incoming.actual", "push");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker(
                "transport.r2.incoming.actual",
                "before",
                &slot.incoming,
            );
            let m2_value = slot.incoming.push(edge);
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker(
                "transport.r2.incoming.actual",
                "after",
                &slot.incoming,
            );
            m2_value
        };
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
        let mut pending = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("transport.r2.pending.tail", "new");

            let m2_value = vec![*step];
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker(
                "transport.r2.pending.tail",
                "after",
                &m2_value,
            );
            m2_value
        };
        let mut saw_transfer = false;
        while let Some(node) = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("transport.r2.pending.tail", "pop");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker(
                "transport.r2.pending.tail",
                "before",
                &pending,
            );
            let m2_value = pending.pop();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker(
                "transport.r2.pending.tail",
                "after",
                &pending,
            );
            m2_value
        } {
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
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.pending.tail",
                            "push",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.tail",
                            "before",
                            &pending,
                        );
                        let m2_value = pending.push(*else_branch);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.tail",
                            "after",
                            &pending,
                        );
                        m2_value
                    };
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.pending.tail",
                            "push",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.tail",
                            "before",
                            &pending,
                        );
                        let m2_value = pending.push(*then_branch);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.tail",
                            "after",
                            &pending,
                        );
                        m2_value
                    };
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
    let mut invocations = {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation =
            crate::c4_m2_allocator_probe::operation("transport.r2.let_rows.invocations", "new");

        let m2_value = BTreeSet::new();
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::tree_marker(
            "transport.r2.let_rows.invocations",
            "after",
            &m2_value,
            m2_value.len(),
        );
        m2_value
    };
    let mut binders = {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation =
            crate::c4_m2_allocator_probe::operation("transport.r2.let_rows.binders", "new");

        let m2_value = BTreeSet::new();
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::tree_marker(
            "transport.r2.let_rows.binders",
            "after",
            &m2_value,
            m2_value.len(),
        );
        m2_value
    };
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
            {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                    "transport.r2.let_rows.invocations",
                    "insert",
                );
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.let_rows.invocations",
                    "before",
                    &invocations,
                    invocations.len(),
                );
                let m2_value = invocations.insert(binding.invocation);
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.let_rows.invocations",
                    "after",
                    &invocations,
                    invocations.len(),
                );
                m2_value
            },
            "duplicate binding invocation row",
        )?;
        meter.lookup(binders.len())?;
        meter.store(2)?;
        require(
            binding.binder != binding.source_owner && {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                    "transport.r2.let_rows.binders",
                    "insert",
                );
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.let_rows.binders",
                    "before",
                    &binders,
                    binders.len(),
                );
                let m2_value = binders.insert((binding.source_owner, binding.binder));
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.let_rows.binders",
                    "after",
                    &binders,
                    binders.len(),
                );
                m2_value
            },
            "duplicate binding binder row",
        )?;
        let mut uses = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("transport.r2.let_rows.uses", "new");

            let m2_value = BTreeSet::new();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::tree_marker(
                "transport.r2.let_rows.uses",
                "after",
                &m2_value,
                m2_value.len(),
            );
            m2_value
        };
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
            require(
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation = crate::c4_m2_allocator_probe::operation(
                        "transport.r2.let_rows.uses",
                        "insert",
                    );
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.let_rows.uses",
                        "before",
                        &uses,
                        uses.len(),
                    );
                    let m2_value = uses.insert(*node);
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.let_rows.uses",
                        "after",
                        &uses,
                        uses.len(),
                    );
                    m2_value
                },
                "duplicate binding use row",
            )?;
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
                let mut pending = {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation = crate::c4_m2_allocator_probe::operation(
                        "transport.r2.pending.occurrence",
                        "new",
                    );

                    let m2_value = vec![data.root];
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker(
                        "transport.r2.pending.occurrence",
                        "after",
                        &m2_value,
                    );
                    m2_value
                };
                while let Some(node) = {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation = crate::c4_m2_allocator_probe::operation(
                        "transport.r2.pending.occurrence",
                        "pop",
                    );
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker(
                        "transport.r2.pending.occurrence",
                        "before",
                        &pending,
                    );
                    let m2_value = pending.pop();
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker(
                        "transport.r2.pending.occurrence",
                        "after",
                        &pending,
                    );
                    m2_value
                } {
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
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "transport.r2.pending.occurrence",
                                    "push",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "transport.r2.pending.occurrence",
                                    "before",
                                    &pending,
                                );
                                let m2_value = pending.push(child);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "transport.r2.pending.occurrence",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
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
            let mut stages = {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("transport.r2.stages", "new");

                let m2_value = BTreeMap::<(DefId, usize), ResidualConstruction>::new();
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.stages",
                    "after",
                    &m2_value,
                    m2_value.len(),
                );
                m2_value
            };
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
                let mut parameters = {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation =
                        crate::c4_m2_allocator_probe::operation("transport.r2.parameters", "new");

                    let m2_value = BTreeSet::new();
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.parameters",
                        "after",
                        &m2_value,
                        m2_value.len(),
                    );
                    m2_value
                };
                for binder in &entry.parameter_binders {
                    meter.visit()?;
                    meter.lookup(parameters.len())?;
                    meter.store(1)?;
                    require(
                        *binder != entry.source_binder && {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "transport.r2.parameters",
                                "insert",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.parameters",
                                "before",
                                &parameters,
                                parameters.len(),
                            );
                            let m2_value = parameters.insert(*binder);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.parameters",
                                "after",
                                &parameters,
                                parameters.len(),
                            );
                            m2_value
                        },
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
                    let mut pending = {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.pending.helper",
                            "new",
                        );

                        let m2_value = vec![helper.root];
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.helper",
                            "after",
                            &m2_value,
                        );
                        m2_value
                    };
                    while let Some(node) = {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.pending.helper",
                            "pop",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.helper",
                            "before",
                            &pending,
                        );
                        let m2_value = pending.pop();
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "transport.r2.pending.helper",
                            "after",
                            &pending,
                        );
                        m2_value
                    } {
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
                                    Ok(()) => {
                                        #[cfg(all(test, loom_c4_m2_link))]
                                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                            "transport.r2.pending.helper",
                                            "push",
                                        );
                                        #[cfg(all(test, loom_c4_m2_link))]
                                        crate::c4_m2_allocator_probe::vec_marker(
                                            "transport.r2.pending.helper",
                                            "before",
                                            &pending,
                                        );
                                        let m2_value = pending.push(child);
                                        #[cfg(all(test, loom_c4_m2_link))]
                                        crate::c4_m2_allocator_probe::vec_marker(
                                            "transport.r2.pending.helper",
                                            "after",
                                            &pending,
                                        );
                                        m2_value
                                    }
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
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.stages",
                            "insert",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "transport.r2.stages",
                            "before",
                            &stages,
                            stages.len(),
                        );
                        let m2_value = stages.insert(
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
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "transport.r2.stages",
                            "after",
                            &stages,
                            stages.len(),
                        );
                        m2_value
                    };
                    owner = stage.helper;
                }
            }
            let mut expected_tails = {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("transport.r2.expected_tails", "new");

                let m2_value = expected_tail_transfers(module, &mut meter)?;
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.expected_tails",
                    "after",
                    &m2_value,
                    m2_value.len(),
                );
                m2_value
            };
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
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.expected_tails",
                            "remove",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "transport.r2.expected_tails",
                            "before",
                            &expected_tails,
                            expected_tails.len(),
                        );
                        let m2_value = expected_tails.remove(&tail.transfer);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "transport.r2.expected_tails",
                            "after",
                            &expected_tails,
                            expected_tails.len(),
                        );
                        m2_value
                    } == Some((target, tail.actuals[0])),
                    "tail transfer correspondence",
                )?;
            }
            require(expected_tails.is_empty(), "complete tail transfer census")?;
            // Exact declaration references have no graph-child edge into the body.
            let mut values = {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("transport.r2.values", "new");

                let m2_value = BTreeMap::<MonoCatId, ResidualConstruction>::new();
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "transport.r2.values",
                    "after",
                    &m2_value,
                    m2_value.len(),
                );
                m2_value
            };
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
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation =
                        crate::c4_m2_allocator_probe::operation("transport.r2.values", "insert");
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.values",
                        "before",
                        &values,
                        values.len(),
                    );
                    let m2_value = values.insert(*node, value);
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.values",
                        "after",
                        &values,
                        values.len(),
                    );
                    m2_value
                };
                meter.lookup(checked.declared_references.len())?;
                meter.store(2)?;
                require(
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_declared = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.checked.declared_references",
                            "insert",
                        );
                        let m2_value = checked.declared_references.insert(*node, value.helper);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "transport.r2.checked.declared_references",
                            "after",
                            &checked.declared_references,
                            checked.declared_references.len(),
                        );
                        m2_value
                    }
                    .is_none(),
                    "duplicate declared reference",
                )?;
            }
            // Dependency order comes from actual partial-result/Let links; no retained
            // candidate set, displayed name, or equal-signature search participates.
            meter.store(module.source_applications.len() + module.generated_let_bindings.len())?;
            let mut done_apps = {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("transport.r2.done_apps", "new");

                let m2_value = vec![false; module.source_applications.len()];
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker(
                    "transport.r2.done_apps",
                    "after",
                    &m2_value,
                );
                m2_value
            };
            let mut done_bindings = {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("transport.r2.done_bindings", "new");

                let m2_value = vec![false; module.generated_let_bindings.len()];
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker(
                    "transport.r2.done_bindings",
                    "after",
                    &m2_value,
                );
                m2_value
            };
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
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "transport.r2.checked.calls",
                                    "insert",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.checked.calls",
                                    "before",
                                    &checked.calls,
                                    checked.calls.len(),
                                );
                                let m2_value = checked.calls.insert(*call, selected.helper);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.checked.calls",
                                    "after",
                                    &checked.calls,
                                    checked.calls.len(),
                                );
                                m2_value
                            }
                            .is_none(),
                            "duplicate stage invocation",
                        )?;
                        let next_stage =
                            selected.stage.checked_add(1).ok_or(TransportError::Limit)?;
                        meter.lookup(stages.len())?;
                        if let Some(next) = stages.get(&(selected.entry, next_stage)).copied() {
                            meter.lookup(checked.results.len())?;
                            meter.store(8)?;
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "transport.r2.checked.results",
                                    "insert",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.checked.results",
                                    "before",
                                    &checked.results,
                                    checked.results.len(),
                                );
                                let m2_value = checked.results.insert(*call, next);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.checked.results",
                                    "after",
                                    &checked.results,
                                    checked.results.len(),
                                );
                                m2_value
                            };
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
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "transport.r2.values",
                                    "insert",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.values",
                                    "before",
                                    &values,
                                    values.len(),
                                );
                                let m2_value = values.insert(*call, next);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.values",
                                    "after",
                                    &values,
                                    values.len(),
                                );
                                m2_value
                            };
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
                    let mut expected_uses = {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "transport.r2.expected_uses",
                            "new",
                        );

                        let m2_value = BTreeSet::new();
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "transport.r2.expected_uses",
                            "after",
                            &m2_value,
                            m2_value.len(),
                        );
                        m2_value
                    };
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
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "transport.r2.expected_uses",
                                    "remove",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.expected_uses",
                                    "before",
                                    &expected_uses,
                                    expected_uses.len(),
                                );
                                let m2_value = expected_uses.remove(node);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "transport.r2.expected_uses",
                                    "after",
                                    &expected_uses,
                                    expected_uses.len(),
                                );
                                m2_value
                            } && exact_owner(*node, &mut meter)? == *helper,
                            "binding use correspondence",
                        )?;
                        meter.lookup(values.len())?;
                        meter.store(8)?;
                        {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "transport.r2.values",
                                "insert",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.values",
                                "before",
                                &values,
                                values.len(),
                            );
                            let m2_value = values.insert(*node, residual);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.values",
                                "after",
                                &values,
                                values.len(),
                            );
                            m2_value
                        };
                        meter.lookup(checked.uses.len())?;
                        meter.store(8)?;
                        {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "transport.r2.checked.uses",
                                "insert",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.checked.uses",
                                "before",
                                &checked.uses,
                                checked.uses.len(),
                            );
                            let m2_value = checked.uses.insert(*node, residual);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.checked.uses",
                                "after",
                                &checked.uses,
                                checked.uses.len(),
                            );
                            m2_value
                        };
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
                        {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "transport.r2.checked.inputs",
                                "insert",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.checked.inputs",
                                "before",
                                &checked.inputs,
                                checked.inputs.len(),
                            );
                            let m2_value = checked.inputs.insert(*helper, residual);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.checked.inputs",
                                "after",
                                &checked.inputs,
                                checked.inputs.len(),
                            );
                            m2_value
                        }
                        .is_none(),
                        "duplicate binding ingress",
                    )?;
                    meter.lookup(checked.calls.len())?;
                    meter.store(2)?;
                    require(
                        {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "transport.r2.checked.calls",
                                "insert",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.checked.calls",
                                "before",
                                &checked.calls,
                                checked.calls.len(),
                            );
                            let m2_value = checked.calls.insert(binding.invocation, *helper);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "transport.r2.checked.calls",
                                "after",
                                &checked.calls,
                                checked.calls.len(),
                            );
                            m2_value
                        }
                        .is_none(),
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

#[cfg(all(test, loom_c4_m2_link))]
mod c4_m2_link_tests {
    use super::*;
    use crate::c4_m2_allocator_probe as m2;
    use crate::compiler::linker::Linker;
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
    };
    use crate::compiler::semantic_signature;
    use crate::pcg::source_identity::{
        SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
    };
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    // The existing focused-tests INTERNAL_LET bytes and acquisition recipe.
    const TEXT: &str = concat!(
        "fn{main, {}, recur{10, 2}}\n",
        "fn{recur, {a, n}, ",
        "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}}\n"
    );
    pub(super) fn fixture() -> SemanticallyTypedMonoCatProgram {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "loom_m2_link_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        struct Owned(std::path::PathBuf);
        impl Drop for Owned {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _owned = Owned(directory.clone());
        let file = directory.join("program.loom");
        std::fs::write(&file, TEXT.as_bytes()).unwrap();
        let context = SourceCompilationIdentityContextV1::new(
            vec!["LoomRegression".into()],
            vec!["Main".into()],
            Vec::new(),
        )
        .unwrap();
        let parsed = Linker::new()
            .link_unclassified_with_source_identity(file.to_str().unwrap(), context)
            .unwrap();
        let erased = EvidenceErasedMonoCatProgram::validate(parsed).unwrap();
        let typed = semantic_signature::derive(erased).unwrap();
        independently_validate_module_source_authority(typed.module()).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), TEXT.as_bytes());
        assert!(typed.module().callable_topology.is_none());
        assert!(
            reconstruct_local(typed.module()).is_ok(),
            "separate successful full-caller baseline"
        );
        typed
    }
    fn on_stack(body: impl FnOnce() + Send + 'static) {
        let joined = std::thread::Builder::new()
            .name("m2-transport".into())
            .stack_size(64 * 1024 * 1024)
            .spawn(body)
            .unwrap()
            .join();
        if let Err(payload) = joined {
            std::panic::resume_unwind(payload);
        }
    }
    fn cap_add(a: usize, b: usize) -> usize {
        a.checked_add(b)
            .expect("GAP-CAPACITY: diagnostic sum overflow")
    }
    fn cap_mul(a: usize, b: usize) -> usize {
        a.checked_mul(b)
            .expect("GAP-CAPACITY: diagnostic product overflow")
    }
    fn tree_births(attempts: usize, maximum_keys: usize) -> usize {
        // Pinned alloc B-tree insertion: an empty root needs one node;
        // otherwise at most height + 2 nodes (path splits and a new root).
        // A nonempty valid tree has height <= key_count - 1. Scalar keys and
        // values here have allocation-free Ord/Clone/Drop implementations.
        cap_mul(attempts, cap_add(maximum_keys.min(attempts), 1))
    }
    pub(super) fn caps(module: &MonoCatModule) -> (usize, usize, usize) {
        // CAPACITY_LEDGER.md binds the complete caller, validator, source
        // specialization and GNU 1.96.1 std paths. This preflight reads only
        // the typed input; it does not run reconstruction, an observer, or an
        // allocator recorder, and never chooses slots from a successful tape.
        fn walk(
            module: &MonoCatModule,
            node: MonoCatId,
            memo: &mut [Option<usize>],
            active: &mut [bool],
            depth: usize,
        ) -> usize {
            assert!(depth < 256, "GAP-CAPACITY: structural depth operand");
            let i = node.index();
            assert!(i < memo.len(), "GAP-CAPACITY: structural node operand");
            if let Some(n) = memo[i] {
                return n;
            }
            assert!(!active[i], "GAP-CAPACITY: structural cycle operand");
            active[i] = true;
            let value = module
                .graph
                .get_node(node)
                .expect("GAP-CAPACITY: node operand");
            let mut n = 1;
            value.visit_children(|child| {
                n = cap_add(n, walk(module, child, memo, active, depth + 1));
            });
            active[i] = false;
            memo[i] = Some(n);
            n
        }
        let nodes = module.graph.nodes.len();
        let definitions = module.definitions.len();
        let mut memo = vec![None; nodes];
        let mut active = vec![false; nodes];
        let mut visits = 0;
        for (_, data) in module.definitions.iter() {
            visits = cap_add(visits, walk(module, data.root, &mut memo, &mut active, 0));
        }
        // Each definition walk is an occurrence tree, including shared or
        // repeated child positions. Its edges equal its visits minus one.
        let edges = visits
            .checked_sub(definitions)
            .expect("GAP-CAPACITY: forest operand");
        let binders = module.source_root_binders.len();
        let mut roots = 0;
        let mut lambdas = 0;
        let mut payload_bytes = 0;
        let mut canonical_bytes = 0;
        for (_, origin) in module.source_definition_origins.iter() {
            let Some(origin) = origin else { continue };
            roots = cap_add(roots, 1);
            let bound = origin.bound();
            let count = bound.generated_form_census().lambda_parameters().len();
            lambdas = cap_add(lambdas, count);
            // Exact private payload shape: version + u64 bound-byte length +
            // bound bytes + two u32 census counts + ordered u16 parameters.
            // These sizes are fixed-width wire fields, not backend/ABI rates.
            let payload = cap_add(
                cap_add(17, bound.authority().canonical_bytes().len()),
                cap_mul(2, count),
            );
            let canonical = cap_add(b"LOOM\0SOURCE_GENERATED_FORM_CENSUS\0V1".len(), payload);
            assert!(
                canonical <= 64 * 1024 * 1024,
                "GAP-CAPACITY: canonical extent operand"
            );
            payload_bytes = cap_add(payload_bytes, payload);
            canonical_bytes = cap_add(canonical_bytes, canonical);
        }
        let entries = module.source_entries.len();
        let mut parameters = 0;
        let mut stages = 0;
        let mut helper_visits = 0;
        for (_, entry) in &module.source_entries {
            parameters = cap_add(parameters, entry.parameter_binders.len());
            stages = cap_add(stages, entry.stages.len());
            for stage in &entry.stages {
                let data = module
                    .definitions
                    .get(stage.helper)
                    .expect("GAP-CAPACITY: stage helper operand");
                helper_visits = cap_add(
                    helper_visits,
                    walk(module, data.root, &mut memo, &mut active, 0),
                );
            }
        }
        let bindings = module.generated_let_bindings.len();
        let mut uses = 0;
        let mut parameter_visits = 0;
        for binding in &module.generated_let_bindings {
            uses = cap_add(uses, binding.uses.len());
            // A non-Curry row refuses before parameter_uses and owns no
            // expected-use set. This is a source branch, not a reach claim.
            if let Some(MonoCatNode::CatCurry { func, .. }) =
                module.graph.get_node(binding.construction)
            {
                let data = module
                    .definitions
                    .get(*func)
                    .expect("GAP-CAPACITY: binding helper operand");
                parameter_visits = cap_add(
                    parameter_visits,
                    walk(module, data.root, &mut memo, &mut active, 0),
                );
            }
        }
        let references = module.source_entry_references.len();
        let mut calls = 0;
        for application in &module.source_applications {
            calls = cap_add(calls, application.stage_calls.len());
        }
        let tails = module.source_tail_transfers.len();
        let values = cap_add(cap_add(references, calls), uses);
        let checked_calls = cap_add(calls, bindings);
        // Fifteen complete B-tree owner families. Each tuple is an independent
        // insertion-attempt / maximum-key bound; removals and final drops
        // release nodes, and scalar replacement creates no backing owners.
        let trees = [
            (binders, binders),        // completeness.bound_roots
            (roots, roots),            // completeness.roots
            (bindings, bindings),      // let-row invocations
            (bindings, bindings),      // let-row binder pairs
            (uses, uses),              // per-row listed uses
            (parameters, parameters),  // per-entry parameter binders
            (stages, stages),          // stage coordinates
            (helper_visits, nodes),    // expected tail transfers
            (values, nodes),           // residual values
            (references, nodes),       // checked.declared_references
            (checked_calls, nodes),    // checked.calls
            (calls, nodes),            // checked.results
            (uses, nodes),             // checked.uses
            (bindings, definitions),   // checked.inputs
            (parameter_visits, nodes), // per-binding expected uses
        ];
        let mut births = 0;
        for (attempts, keys) in trees {
            births = cap_add(births, tree_births(attempts, keys));
        }
        // Every birth can be freed once on success or any partial failure.
        // Each push can request at most once; each pending/dense backing has
        // one final free. Pay both paths without using Vec growth heuristics.
        let mut events = cap_add(cap_mul(5, roots), cap_mul(2, births));
        events = cap_add(events, 2); // CensusSlot slab
        events = cap_add(events, cap_mul(2, edges)); // all incoming Vecs
        events = cap_add(events, cap_add(visits, definitions)); // census pending
        events = cap_add(events, cap_add(helper_visits, stages)); // stage pending
        events = cap_add(events, cap_add(helper_visits, cap_mul(2, entries))); // tail pending
        events = cap_add(events, 16); // six dense + two done flags
        // Source site loads, independent of allocation absence. New/pop/push
        // scopes produce <=4 markers. Validator emits 19+3*lambda observer
        // callbacks and two operation markers per origin, plus root insertion.
        let mut markers = cap_add(128, cap_add(cap_mul(4, binders), cap_mul(25, roots)));
        markers = cap_add(markers, cap_mul(3, lambdas));
        for n in [
            visits,
            definitions,
            helper_visits,
            stages,
            entries,
            parameters,
            uses,
            references,
            calls,
        ] {
            markers = cap_add(markers, cap_mul(16, n));
        }
        markers = cap_add(markers, cap_mul(32, bindings));
        markers = cap_add(markers, cap_mul(4, tails));
        // All B-tree births are allowed to coexist (a conservative union),
        // plus incoming backings, slab, six dense, two done, three pending,
        // two private byte backings, and two spare vector-family positions.
        let live = cap_add(cap_add(births, nodes), 16);
        println!(
            "M2_CAPACITY source=0594aea std=GNU1.96.1 N={nodes} D={definitions} V={visits} edges={edges} B={binders} R={roots} lambda={lambdas} entry={entries} P={parameters} S={stages} H={helper_visits} G={bindings} U={uses} F={references} A={calls} J={parameter_visits} T={tails} tree_births={births} payload_bytes={payload_bytes} canonical_bytes={canonical_bytes} E={events} M={markers} L={live}"
        );
        (events, markers, live)
    }
    fn same_associations(a: &CheckedSourceTransports, b: &CheckedSourceTransports) -> bool {
        a.declared_references == b.declared_references
            && a.calls == b.calls
            && a.results == b.results
            && a.inputs == b.inputs
            && a.uses == b.uses
    }
    fn unarmed_trial(
        module: &MonoCatModule,
    ) -> (Result<CheckedSourceTransports, TransportError>, [usize; 5]) {
        let mut work = [0usize; 5];
        let result = reconstruct(module, &mut |kind, amount| {
            let i = match kind {
                TransportWork::Visit => 0,
                TransportWork::Operation => 1,
                TransportWork::Reserve => 2,
            };
            work[i] = work[i].checked_add(amount).ok_or(())?;
            Ok(())
        });
        (result, work)
    }
    fn trial(
        module: &MonoCatModule,
        reserve: usize,
        baseline: &CheckedSourceTransports,
    ) -> (Result<bool, TransportError>, [usize; 5], m2::Trace) {
        let (e, m, l) = caps(module);
        let mut a = [0usize; 5];
        let mut observer = |work, amount| {
            let i = match work {
                TransportWork::Visit => 0,
                TransportWork::Operation => 1,
                TransportWork::Reserve => 2,
            };
            let next = a[i].checked_add(amount).ok_or(())?;
            if i == 2 && next > reserve {
                a[3] = amount;
                a[4] = a[2];
                return Err(());
            }
            a[i] = next;
            Ok(())
        };
        let (result, trace) = m2::record(e, m, l, || match reconstruct(module, &mut observer) {
            Ok(checked) => {
                let result = {
                    let _diagnostic =
                        m2::operation("diagnostic.transport.associations", "complete-equality");
                    same_associations(&checked, baseline)
                };
                drop(checked);
                Ok(result)
            }
            Err(error) => Err(error),
        });
        (result, a, trace)
    }
    fn component(
        limit: usize,
        local: usize,
        missing: bool,
    ) -> (Result<(), TransportError>, [usize; 3], usize, m2::Trace) {
        let mut setup = |_, _| Ok(());
        let mut index = CensusIndex::new(
            1,
            &mut Meter {
                observer: &mut setup,
                visits: 0,
                records: 0,
            },
        )
        .unwrap();
        let mut a = [0usize; 3];
        let mut observer = |work, amount| {
            let i = match work {
                TransportWork::Visit => 0,
                TransportWork::Operation => 1,
                TransportWork::Reserve => 2,
            };
            let next = a[i] + amount;
            if i == 2 && next > limit {
                return Err(());
            }
            a[i] = next;
            Ok(())
        };
        let mut meter = Meter {
            observer: &mut observer,
            visits: 0,
            records: local,
        };
        let mut session = m2::Session::new(3, 8, 2).unwrap();
        session.seed_vec("held.transport.census.slots", &index.slots);
        let guard = session.arm().unwrap();
        let node = MonoCatId::new(usize::from(missing));
        let result = index.append_incoming(node, (DefId::new(0), MonoCatId::new(0), 0), &mut meter);
        let len = index.slots[0].incoming.len();
        drop(index);
        drop(guard);
        let trace = session.into_trace();
        (result, a, len, trace)
    }
    fn dense(n: usize, f: usize) -> usize {
        if n == 0 { 0 } else { 2 * (f * n + 3) }
    }
    #[test]
    fn c4s4_m2_link_incoming_exact_one_short() {
        for (limit, accepted) in [(8, true), (7, false)] {
            let (result, a, len, t) = component(limit, 0, false);
            assert_eq!(t.flags, 0);
            assert_eq!(t.live_requested, 0);
            assert_eq!(t.carry_in_generations, 0);
            assert_eq!(a[1], 16);
            if accepted {
                assert!(result.is_ok());
                assert_eq!(a[2], 8);
                assert_eq!(len, 1);
            } else {
                assert_eq!(result, Err(TransportError::ObservationInterrupted));
                assert_eq!(a[2], 0);
                assert_eq!(len, 0);
            }
        }
        for (seed, ok) in [
            (TRANSPORT_RESERVE_LIMIT - 8, true),
            (TRANSPORT_RESERVE_LIMIT - 7, false),
        ] {
            let (result, _, len, t) = component(usize::MAX, seed, false);
            assert_eq!(t.flags, 0);
            if ok {
                assert!(result.is_ok());
                assert_eq!(len, 1);
            } else {
                assert_eq!(
                    result,
                    Err(TransportError::QuotaExceeded(TransportQuota::Reserve))
                );
                assert_eq!(len, 0);
            }
        }
        let (result, a, len, t) = component(8, 0, true);
        assert_eq!(result, Err(TransportError::Invalid("missing source node")));
        assert_eq!(a, [0, 16, 0]);
        assert_eq!(len, 0);
        assert_eq!(t.flags, 0);
        on_stack(|| {
            let typed = fixture();
            let module = typed.module();
            let b = module.source_root_binders.len();
            let mut r = 0usize;
            let mut l = 0usize;
            let mut h = 0usize;
            let mut t = 0usize;
            for origin in module.source_definition_origins.values().flatten() {
                r += 1;
                let f = origin.bound().generated_form_census();
                l += f.let_count();
                h += f.lambda_parameters().len();
                t += f
                    .lambda_parameters()
                    .iter()
                    .map(|v| usize::from(*v))
                    .sum::<usize>();
            }
            let c = 6 * usize::from(b > 0)
                + 4 * b
                + dense(l, 1)
                + dense(h, 5)
                + dense(t, 1)
                + 6 * usize::from(r > 0)
                + 10 * r;
            let n = module.graph.nodes.len();
            let mut target = None;
            for (i, (owner, data)) in module.definitions.iter().enumerate() {
                let mut first = None;
                module
                    .graph
                    .get_node(data.root)
                    .unwrap()
                    .visit_children(|child| {
                        if first.is_none() {
                            first = Some(child);
                        }
                    });
                if let Some(child) = first {
                    target = Some((i + 1, owner, data.root, child));
                    break;
                }
            }
            let (k, owner, root, child) = target.expect("real first structural edge");
            let earlier = 0usize;
            let p = c + 2 * (7 * n + 3) + 2 * k + 10 * earlier + 8;
            assert!(p + 2 <= TRANSPORT_RESERVE_LIMIT);
            let (baseline, baseline_work) = unarmed_trial(module);
            let baseline = baseline.unwrap();
            let (full, full_work, full_t) = trial(module, usize::MAX, &baseline);
            assert!(full.unwrap());
            assert_eq!(full_work, baseline_work);
            assert_eq!(full_t.flags, 0);
            assert_eq!(full_t.live_requested, 0);
            let (exact, _, et) = trial(module, p + 2, &baseline);
            let (short, a, st) = trial(module, p + 1, &baseline);
            assert!(exact == Ok(true) || exact == Err(TransportError::ObservationInterrupted));
            assert_eq!(short, Err(TransportError::ObservationInterrupted));
            assert_eq!(&a[2..], &[p, 2, p]);
            assert_eq!(et.flags, 0);
            assert_eq!(st.flags, 0);
            assert_eq!(et.live_requested, 0);
            assert_eq!(st.live_requested, 0);
            assert!(
                et.markers
                    .iter()
                    .any(|m| m.row == "transport.r2.pending.occurrence" && m.action == "push")
            );
            assert!(
                !st.markers
                    .iter()
                    .any(|m| m.row == "transport.r2.pending.occurrence" && m.action == "push")
            );
            assert!(
                st.markers
                    .iter()
                    .any(|m| m.row == "transport.r2.incoming.actual"
                        && m.action == "after"
                        && m.len == 1)
            );
            println!(
                "M2_PENDING B={b} R={r} L={l} H={h} T={t} N={n} K={k} A={earlier} C={c} P={p} G=2 edge={owner:?}:{root:?}->{child:?}"
            );
        });
    }
    #[test]
    fn c4s4_m2_link_transport_owner_union() {
        on_stack(|| {
            let typed = fixture();
            let module = typed.module();
            let (baseline, baseline_work) = unarmed_trial(module);
            let baseline = baseline.unwrap();
            assert!(same_associations(&baseline, &baseline));
            let mut changed = reconstruct_local(module).unwrap();
            let old_lengths = [
                changed.declared_references.len(),
                changed.calls.len(),
                changed.results.len(),
                changed.inputs.len(),
                changed.uses.len(),
            ];
            let key = *changed
                .calls
                .keys()
                .next()
                .expect("fixture call association");
            let old_target = changed.calls[&key];
            let replacement = module
                .definitions
                .iter()
                .map(|(id, _)| id)
                .find(|id| *id != old_target)
                .expect("distinct fixture target");
            *changed.calls.get_mut(&key).unwrap() = replacement;
            assert_eq!(
                old_lengths,
                [
                    changed.declared_references.len(),
                    changed.calls.len(),
                    changed.results.len(),
                    changed.inputs.len(),
                    changed.uses.len()
                ]
            );
            assert!(!same_associations(&changed, &baseline));
            drop(changed);
            let (result, work, trace) = trial(module, usize::MAX, &baseline);
            assert!(result.unwrap());
            assert_eq!(work, baseline_work);
            assert_eq!(trace.flags, 0);
            assert_eq!(trace.live_requested, 0);
            assert_eq!(trace.exported_generations, 0);
            let source_bytes = module.clone();
            let mut refused = module.clone();
            refused.source_root_binders.clear();
            let (expected, expected_work) = unarmed_trial(&refused);
            let expected = match expected {
                Err(error) => error,
                Ok(_) => panic!("unarmed malformed transport unexpectedly succeeded"),
            };
            let (result, bad_work, bad) = trial(&refused, usize::MAX, &baseline);
            assert_eq!(result, Err(expected));
            assert_eq!(bad_work, expected_work);
            assert_eq!(bad.flags, 0);
            assert_eq!(bad.live_requested, 0);
            assert_eq!(module.source_root_binders, source_bytes.source_root_binders);
            independently_validate_module_source_authority(module).unwrap();
            println!(
                "M2_OWNER_UNION receiver_drop=observed borrowed_source=HELD diagnostic_bytes={}",
                trace.diagnostic_bytes
            );
        });
    }
}
