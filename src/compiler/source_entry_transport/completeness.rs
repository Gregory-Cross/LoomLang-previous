//! C2 source-census reconciliation. All classification is transaction-local.

#[cfg(test)]
mod cp011_f01_row_tests;
#[cfg(test)]
mod cp011_f01_tests;
#[cfg(test)]
mod tests;

use super::*;
use crate::pcg::ids::BoundId;
use crate::pcg::source_identity::{ObservedSourceIdentityErrorV1, SourceIdentityObservationV1};

#[derive(Clone, Copy)]
struct RootCensus {
    let_offset: usize,
    lets: usize,
    lambda_offset: usize,
    lambdas: usize,
}

#[derive(Clone, Copy)]
struct LambdaSlot {
    parameters: usize,
    layer_offset: usize,
    seen: usize,
    realization: Option<SourceEntryRealizationV1>,
    source: Option<BoundId>,
}

#[derive(Clone, Copy, Default)]
struct ConstructorSlot {
    node: Option<MonoCatId>,
    parent: Option<DefId>,
    ambiguous: bool,
}

#[derive(Clone, Copy)]
enum OwnerMemo {
    Unknown,
    Resolving,
    Root(DefId),
}

pub(super) struct Completeness {
    pub(super) bound_roots: BTreeMap<BoundId, DefId>,
    selected: bool,
    roots: BTreeMap<DefId, RootCensus>,
    lets: Vec<bool>,
    lambdas: Vec<LambdaSlot>,
    layers: Vec<Option<usize>>,
    constructors: Vec<ConstructorSlot>,
    claims: Vec<bool>,
    owners: Vec<OwnerMemo>,
}

fn add(a: usize, b: usize) -> Result<usize, TransportError> {
    a.checked_add(b).ok_or(TransportError::Limit)
}

fn dense<T: Copy>(
    n: usize,
    fields: usize,
    value: T,
    meter: &mut Meter<'_>,
) -> Result<Vec<T>, TransportError> {
    meter.charge(TransportWork::Operation, 16)?;
    if n == 0 {
        return Ok(Vec::new());
    }
    let extent = n.checked_mul(fields).ok_or(TransportError::Limit)?;
    meter.store(add(extent, 3)?)?;
    meter.charge(TransportWork::Operation, extent)?;
    let mut slots = Vec::new();
    {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation =
            crate::c4_m2_allocator_probe::operation("held.completeness.dense", "reserve");
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("held.completeness.dense", "before", &slots);
        let m2_value = slots.try_reserve_exact(n);
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("held.completeness.dense", "after", &slots);
        m2_value
    }
    .map_err(|_| TransportError::Limit)?;
    {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation =
            crate::c4_m2_allocator_probe::operation("held.completeness.dense", "resize");
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("held.completeness.dense", "before", &slots);
        let m2_value = slots.resize(n, value);
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("held.completeness.dense", "after", &slots);
        m2_value
    };
    Ok(slots)
}

impl Completeness {
    /// G0 visits all populated origin slots, not merely the required-origin set.
    /// G1 includes all origin roots and zero-arity lambda census elements.
    pub(super) fn prepare(
        module: &MonoCatModule,
        meter: &mut Meter<'_>,
    ) -> Result<Self, TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        let source_scope = module.source_identity_context.is_some();
        let mut root_count = 0usize;
        let mut let_count = 0usize;
        let mut lambda_count = 0usize;
        let mut parameter_count = 0usize;
        for (definition, origin) in module.source_definition_origins.iter() {
            meter.visit()?;
            let Some(origin) = origin else { continue };
            require(source_scope, "generated form missing source context")?;
            meter.charge(TransportWork::Operation, 16)?;
            let data = module
                .definitions
                .get(definition)
                .ok_or(TransportError::Invalid("source origin definition"))?;
            require(
                data.kind != DefinitionKind::Closure,
                "source origin on generated helper",
            )?;
            require(
                origin.bound().logical_parameter_count() == data.user_parameter_count,
                "declared entry source parameter count",
            )?;
            let mut observation_failure = None;
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_seal = crate::c4_m2_allocator_probe::operation(
                "held.source-seal.aggregate",
                "validate-generated-forms",
            );
            let seal = origin
                .bound()
                .validate_generated_forms_observed(&mut |work, amount| {
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::debit_marker(
                        match work {
                            SourceIdentityObservationV1::RecordVisit => "RecordVisit",
                            SourceIdentityObservationV1::RecordReservation => "RecordReservation",
                            SourceIdentityObservationV1::CanonicalByteRead => "CanonicalByteRead",
                            SourceIdentityObservationV1::CanonicalByteWrite => "CanonicalByteWrite",
                            SourceIdentityObservationV1::TemporaryByteReservation => {
                                "TemporaryByteReservation"
                            }
                            SourceIdentityObservationV1::Operation => "Operation",
                            SourceIdentityObservationV1::Ordering => "Ordering",
                        },
                        amount,
                    );
                    let work = match work {
                        SourceIdentityObservationV1::RecordVisit => TransportWork::Visit,
                        SourceIdentityObservationV1::RecordReservation => TransportWork::Reserve,
                        SourceIdentityObservationV1::CanonicalByteRead
                        | SourceIdentityObservationV1::CanonicalByteWrite
                        | SourceIdentityObservationV1::TemporaryByteReservation
                        | SourceIdentityObservationV1::Operation
                        | SourceIdentityObservationV1::Ordering => TransportWork::Operation,
                    };
                    meter.charge(work, amount).map_err(|error| {
                        observation_failure = Some(error);
                    })
                });
            #[cfg(all(test, loom_c4_m2_link))]
            drop(_m2_seal);
            if let Some(error) = observation_failure {
                return Err(error);
            }
            seal.map_err(|error| match error {
                ObservedSourceIdentityErrorV1::ObservationInterrupted => {
                    TransportError::ObservationInterrupted
                }
                ObservedSourceIdentityErrorV1::Semantic(_) => {
                    TransportError::Invalid("generated form census integrity")
                }
            })?;
            meter.charge(TransportWork::Operation, 16)?;
            let forms = origin.bound().generated_form_census();
            root_count = add(root_count, 1)?;
            let_count = add(let_count, forms.let_count())?;
            lambda_count = add(lambda_count, forms.lambda_parameters().len())?;
            for parameters in forms.lambda_parameters() {
                meter.visit()?;
                parameter_count = add(parameter_count, usize::from(*parameters))?;
            }
            meter.lookup(module.source_root_binders.len())?;
            require(
                module.source_root_binders.contains_key(&definition),
                "missing declared root binder",
            )?;
        }
        for definition in &module.source_definition_authority_required {
            meter.visit()?;
            meter.charge(TransportWork::Operation, 16)?;
            require(
                module.definitions.get(*definition).is_some()
                    && module
                        .source_definition_origins
                        .get(*definition)
                        .and_then(Option::as_ref)
                        .is_some(),
                "missing declared source origin",
            )?;
        }
        let mut bound_roots = BTreeMap::new();
        for (root, binder) in &module.source_root_binders {
            meter.visit()?;
            meter.charge(TransportWork::Operation, 16)?;
            require(
                module.definitions.get(*root).is_some()
                    && module
                        .source_definition_origins
                        .get(*root)
                        .and_then(Option::as_ref)
                        .is_some(),
                "source root binder authority",
            )?;
            meter.lookup(bound_roots.len())?;
            if bound_roots.is_empty() {
                meter.store(3)?;
            }
            meter.store(2)?;
            require(
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation = crate::c4_m2_allocator_probe::operation(
                        "transport.r2.completeness.bound_roots",
                        "insert",
                    );
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.completeness.bound_roots",
                        "before",
                        &bound_roots,
                        bound_roots.len(),
                    );
                    let m2_value = bound_roots.insert(*binder, *root);
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.completeness.bound_roots",
                        "after",
                        &bound_roots,
                        bound_roots.len(),
                    );
                    m2_value
                }
                .is_none(),
                "duplicate source root binder",
            )?;
        }
        let mut source_closure = false;
        for (_, data) in module.definitions.iter() {
            meter.visit()?;
            source_closure |= source_scope && data.kind == DefinitionKind::Closure;
        }
        require(
            source_scope
                || (module.nested_closure_layers.is_empty()
                    && module.nested_capture_bindings.is_empty()),
            "generated form without source census",
        )?;
        let selected = !module.source_entries.is_empty()
            || !module.generated_let_bindings.is_empty()
            || !module.nested_closure_layers.is_empty()
            || !module.nested_capture_bindings.is_empty()
            || let_count != 0
            || lambda_count != 0
            || source_closure;
        let mut checked = Self {
            bound_roots,
            selected,
            roots: BTreeMap::new(),
            lets: Vec::new(),
            lambdas: Vec::new(),
            layers: Vec::new(),
            constructors: Vec::new(),
            claims: Vec::new(),
            owners: Vec::new(),
        };
        if !selected {
            return Ok(checked);
        }
        require(source_scope, "generated form without source census")?;
        checked.lets = dense(let_count, 1, false, meter)?;
        checked.lambdas = dense(
            lambda_count,
            5,
            LambdaSlot {
                parameters: 0,
                layer_offset: 0,
                seen: 0,
                realization: None,
                source: None,
            },
            meter,
        )?;
        checked.layers = dense(parameter_count, 1, None, meter)?;
        let mut next_let = 0usize;
        let mut next_lambda = 0usize;
        let mut next_layer = 0usize;
        if root_count != 0 {
            meter.store(3)?;
        }
        for (definition, origin) in module.source_definition_origins.iter() {
            meter.visit()?;
            let Some(origin) = origin else { continue };
            meter.charge(TransportWork::Operation, 16)?;
            let forms = origin.bound().generated_form_census();
            let facts = RootCensus {
                let_offset: next_let,
                lets: forms.let_count(),
                lambda_offset: next_lambda,
                lambdas: forms.lambda_parameters().len(),
            };
            meter.lookup(checked.roots.len())?;
            meter.store(5)?;
            require(
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation = crate::c4_m2_allocator_probe::operation(
                        "transport.r2.completeness.roots",
                        "insert",
                    );
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.completeness.roots",
                        "before",
                        &checked.roots,
                        checked.roots.len(),
                    );
                    let m2_value = checked.roots.insert(definition, facts);
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::tree_marker(
                        "transport.r2.completeness.roots",
                        "after",
                        &checked.roots,
                        checked.roots.len(),
                    );
                    m2_value
                }
                .is_none(),
                "duplicate source census owner",
            )?;
            next_let = add(next_let, facts.lets)?;
            for parameters in forms.lambda_parameters() {
                meter.visit()?;
                meter.charge(TransportWork::Operation, 16)?;
                let slot = checked
                    .lambdas
                    .get_mut(next_lambda)
                    .ok_or(TransportError::Limit)?;
                slot.parameters = usize::from(*parameters);
                slot.layer_offset = next_layer;
                next_lambda = add(next_lambda, 1)?;
                next_layer = add(next_layer, usize::from(*parameters))?;
            }
        }
        require(
            next_let == let_count && next_lambda == lambda_count && next_layer == parameter_count,
            "generated form census extent",
        )?;
        for binding in &module.generated_let_bindings {
            meter.visit()?;
            let root = checked.row_root(binding.source_owner, meter)?;
            let facts = checked.root_facts(root, meter)?;
            let ordinal = usize::try_from(binding.occurrence).map_err(|_| TransportError::Limit)?;
            require(ordinal < facts.lets, "generated binding census ordinal")?;
            meter.charge(TransportWork::Operation, 16)?;
            let slot = checked
                .lets
                .get_mut(add(facts.let_offset, ordinal)?)
                .ok_or(TransportError::Limit)?;
            require(!*slot, "duplicate generated binding occurrence")?;
            *slot = true;
        }
        for (row_index, row) in module.nested_closure_layers.iter().enumerate() {
            meter.visit()?;
            let root = checked.row_root(row.source_owner, meter)?;
            let facts = checked.root_facts(root, meter)?;
            let ordinal = usize::try_from(row.lambda_ordinal).map_err(|_| TransportError::Limit)?;
            require(ordinal < facts.lambdas, "nested closure layer census")?;
            meter.charge(TransportWork::Operation, 16)?;
            let slot = checked
                .lambdas
                .get_mut(add(facts.lambda_offset, ordinal)?)
                .ok_or(TransportError::Limit)?;
            let layer = usize::from(row.layer_ordinal);
            require(layer < slot.parameters, "nested closure layer census")?;
            require(
                slot.realization
                    .is_none_or(|value| value == row.realization)
                    && slot.source.is_none_or(|value| value == row.source),
                "nested closure layer association",
            )?;
            require(
                row.realization != SourceEntryRealizationV1::SaturatedUnaryIterate || layer == 0,
                "nested closure layer census",
            )?;
            slot.realization = Some(row.realization);
            slot.source = Some(row.source);
            slot.seen = add(slot.seen, 1)?;
            let layer_index = add(slot.layer_offset, layer)?;
            meter.charge(TransportWork::Operation, 16)?;
            let present = checked
                .layers
                .get_mut(layer_index)
                .ok_or(TransportError::Limit)?;
            require(present.is_none(), "duplicate nested closure layer")?;
            *present = Some(row_index);
        }
        for present in &checked.lets {
            meter.visit()?;
            require(*present, "missing generated binding")?;
        }
        for slot in &checked.lambdas {
            meter.visit()?;
            let expected = match slot.realization {
                Some(SourceEntryRealizationV1::CurriedStages) => slot.parameters,
                Some(SourceEntryRealizationV1::SaturatedUnaryIterate) => 1,
                None => 0,
            };
            require(
                slot.seen == expected && (slot.parameters == 0 || slot.realization.is_some()),
                "missing nested closure layer",
            )?;
        }
        Ok(checked)
    }

    pub(super) fn selected(&self) -> bool {
        self.selected
    }

    fn row_root(&self, binder: BoundId, meter: &mut Meter<'_>) -> Result<DefId, TransportError> {
        meter.lookup(self.bound_roots.len())?;
        self.bound_roots
            .get(&binder)
            .copied()
            .ok_or(TransportError::Invalid(
                "generated form without source census",
            ))
    }

    fn root_facts(&self, root: DefId, meter: &mut Meter<'_>) -> Result<RootCensus, TransportError> {
        meter.lookup(self.roots.len())?;
        self.roots
            .get(&root)
            .copied()
            .ok_or(TransportError::Invalid(
                "generated form without source census",
            ))
    }

    /// G2/G3: census claims use exact constructors; shape never assigns a class.
    pub(super) fn check_graph(
        &mut self,
        module: &MonoCatModule,
        census: &CensusIndex,
        meter: &mut Meter<'_>,
    ) -> Result<(), TransportError> {
        if !self.selected {
            return Ok(());
        }
        self.constructors = dense(
            module.definitions.len(),
            3,
            ConstructorSlot::default(),
            meter,
        )?;
        self.claims = dense(module.definitions.len(), 1, false, meter)?;
        self.owners = dense(module.definitions.len(), 2, OwnerMemo::Unknown, meter)?;
        for (node, value) in module.graph.nodes.iter() {
            meter.visit()?;
            let target = match value {
                MonoCatNode::CatCurry { func, .. }
                | MonoCatNode::CatFix { func }
                | MonoCatNode::CatUncurry { func }
                | MonoCatNode::CatTailRec { func } => Some(*func),
                _ => None,
            };
            if let Some(helper) = target {
                meter.charge(TransportWork::Operation, 16)?;
                let data = module
                    .definitions
                    .get(helper)
                    .ok_or(TransportError::Invalid("closure constructor definition"))?;
                require(
                    data.kind == DefinitionKind::Closure,
                    "closure constructor kind",
                )?;
                let parent = match census.occurrence(node, meter)? {
                    Some((Some(owner), 1)) => Some(owner),
                    _ => None,
                };
                meter.charge(TransportWork::Operation, 16)?;
                let slot = self
                    .constructors
                    .get_mut(helper.index())
                    .ok_or(TransportError::Limit)?;
                if slot.node.is_some() {
                    slot.ambiguous = true;
                } else {
                    slot.node = Some(node);
                    slot.parent = parent;
                }
            }
            // A source Closure cannot receive an unclassified static entrance.
            let reference = match value {
                MonoCatNode::CatApplyStatic { callee, .. } => Some(*callee),
                _ => {
                    meter.charge(TransportWork::Operation, 16)?;
                    module
                        .static_definition_targets
                        .get(node)
                        .and_then(|target| *target)
                }
            };
            if let Some(helper) = reference {
                meter.charge(TransportWork::Operation, 16)?;
                let data = module
                    .definitions
                    .get(helper)
                    .ok_or(TransportError::Invalid("closure reference definition"))?;
                require(
                    data.kind != DefinitionKind::Closure,
                    "unclassified closure ingress",
                )?;
            }
        }
        for (root, entry) in &module.source_entries {
            meter.visit()?;
            for stage in &entry.stages {
                meter.visit()?;
                self.claim(
                    module,
                    stage.helper,
                    stage.construction,
                    *root,
                    census,
                    meter,
                )?;
            }
        }
        for binding in &module.generated_let_bindings {
            meter.visit()?;
            let root = self.row_root(binding.source_owner, meter)?;
            meter.charge(TransportWork::Operation, 16)?;
            let Some(MonoCatNode::CatCurry { func, .. }) =
                module.graph.get_node(binding.construction)
            else {
                return Err(TransportError::Invalid("generated binding construction"));
            };
            self.claim(module, *func, binding.construction, root, census, meter)?;
        }
        for row in &module.nested_closure_layers {
            meter.visit()?;
            let root = self.row_root(row.source_owner, meter)?;
            let facts = self.root_facts(root, meter)?;
            meter.charge(TransportWork::Operation, 16)?;
            let slot = *self
                .lambdas
                .get(add(
                    facts.lambda_offset,
                    usize::try_from(row.lambda_ordinal).map_err(|_| TransportError::Limit)?,
                )?)
                .ok_or(TransportError::Limit)?;
            meter.charge(TransportWork::Operation, 16)?;
            let helper = module
                .definitions
                .get(row.helper)
                .ok_or(TransportError::Invalid("nested closure helper"))?;
            match row.realization {
                SourceEntryRealizationV1::CurriedStages => {
                    require(
                        helper.user_parameter_count == 1,
                        "nested unary helper convention",
                    )?;
                    meter.charge(TransportWork::Operation, 16)?;
                    require(
                        !matches!(
                            module.graph.get_node(helper.root),
                            Some(MonoCatNode::CatIterate { .. })
                        ),
                        "nested curried realization",
                    )?;
                    if row.layer_ordinal > 0 {
                        let previous_index =
                            add(slot.layer_offset, usize::from(row.layer_ordinal) - 1)?;
                        meter.charge(TransportWork::Operation, 16)?;
                        let previous = self
                            .layers
                            .get(previous_index)
                            .and_then(|index| *index)
                            .ok_or(TransportError::Invalid("missing nested closure layer"))?;
                        meter.charge(TransportWork::Operation, 16)?;
                        let previous = module
                            .nested_closure_layers
                            .get(previous)
                            .ok_or(TransportError::Limit)?;
                        meter.charge(TransportWork::Operation, 16)?;
                        require(
                            module
                                .definitions
                                .get(previous.helper)
                                .is_some_and(|data| data.root == row.construction)
                                && census.occurrence(row.construction, meter)?
                                    == Some((Some(previous.helper), 1)),
                            "nested closure layer spine",
                        )?;
                    }
                }
                SourceEntryRealizationV1::SaturatedUnaryIterate => {
                    meter.charge(TransportWork::Operation, 16)?;
                    require(
                        row.layer_ordinal == 0
                            && usize::from(helper.user_parameter_count) == slot.parameters
                            && matches!(
                                module.graph.get_node(helper.root),
                                Some(MonoCatNode::CatIterate { .. })
                            ),
                        "nested Iterate realization",
                    )?;
                }
            }
            self.claim(module, row.helper, row.construction, root, census, meter)?;
        }
        // A capture binding is classified through its nested lambda's checked
        // layer 0: its helper's root is exactly that construction, owned once.
        for row in &module.nested_capture_bindings {
            meter.visit()?;
            let root = self.row_root(row.source_owner, meter)?;
            let facts = self.root_facts(root, meter)?;
            let ordinal = usize::try_from(row.lambda_ordinal).map_err(|_| TransportError::Limit)?;
            require(ordinal < facts.lambdas, "nested capture binding census")?;
            meter.charge(TransportWork::Operation, 16)?;
            let slot = *self
                .lambdas
                .get(add(facts.lambda_offset, ordinal)?)
                .ok_or(TransportError::Limit)?;
            require(
                slot.source == Some(row.source) && slot.parameters != 0,
                "nested capture binding association",
            )?;
            meter.charge(TransportWork::Operation, 16)?;
            let first = self
                .layers
                .get(slot.layer_offset)
                .and_then(|index| *index)
                .ok_or(TransportError::Invalid("missing nested closure layer"))?;
            meter.charge(TransportWork::Operation, 16)?;
            let first = module
                .nested_closure_layers
                .get(first)
                .ok_or(TransportError::Limit)?;
            meter.charge(TransportWork::Operation, 16)?;
            let helper = module
                .definitions
                .get(row.helper)
                .ok_or(TransportError::Invalid("nested capture binding helper"))?;
            // The binding Curry takes the one CurrentClosure argument.
            require(
                helper.user_parameter_count == 1,
                "nested capture binding helper convention",
            )?;
            require(
                first.layer_ordinal == 0
                    && helper.root == first.construction
                    && census.occurrence(first.construction, meter)? == Some((Some(row.helper), 1)),
                "nested capture binding spine",
            )?;
            self.claim(module, row.helper, row.construction, root, census, meter)?;
        }
        for (helper, data) in module.definitions.iter() {
            meter.visit()?;
            if data.kind != DefinitionKind::Closure {
                continue;
            }
            meter.charge(TransportWork::Operation, 16)?;
            require(
                self.claims.get(helper.index()).copied() == Some(true),
                "unclassified closure definition",
            )?;
            self.source_owner(module, helper, meter)?;
        }
        Ok(())
    }

    fn claim(
        &mut self,
        module: &MonoCatModule,
        helper: DefId,
        construction: MonoCatId,
        root: DefId,
        census: &CensusIndex,
        meter: &mut Meter<'_>,
    ) -> Result<(), TransportError> {
        meter.charge(TransportWork::Operation, 16)?;
        let data = module
            .definitions
            .get(helper)
            .ok_or(TransportError::Invalid("closure classification helper"))?;
        require(
            data.kind == DefinitionKind::Closure,
            "closure classification kind",
        )?;
        meter.charge(TransportWork::Operation, 16)?;
        let slot = self
            .constructors
            .get(helper.index())
            .ok_or(TransportError::Limit)?;
        require(
            !slot.ambiguous && slot.node == Some(construction) && slot.parent.is_some(),
            "closure construction mismatch",
        )?;
        meter.charge(TransportWork::Operation, 16)?;
        require(
            matches!(module.graph.get_node(construction), Some(MonoCatNode::CatCurry { func, .. }) if *func == helper),
            "closure construction mismatch",
        )?;
        require(
            census
                .occurrence(construction, meter)?
                .is_some_and(|(owner, count)| owner.is_some() && count == 1),
            "closure construction mismatch",
        )?;
        meter.charge(TransportWork::Operation, 16)?;
        let claimed = self
            .claims
            .get_mut(helper.index())
            .ok_or(TransportError::Limit)?;
        require(!*claimed, "duplicate closure classification")?;
        *claimed = true;
        require(
            self.source_owner(module, helper, meter)? == root,
            "closure classification source owner",
        )?;
        Ok(())
    }

    /// Memoized two-walk compression. No path Vec and no repeated parent map.
    pub(super) fn source_owner(
        &mut self,
        module: &MonoCatModule,
        start: DefId,
        meter: &mut Meter<'_>,
    ) -> Result<DefId, TransportError> {
        let mut current = start;
        let root = loop {
            meter.charge(TransportWork::Operation, 16)?;
            let state = *self
                .owners
                .get(current.index())
                .ok_or(TransportError::Invalid("source owner"))?;
            match state {
                OwnerMemo::Root(root) => break root,
                OwnerMemo::Resolving => {
                    return Err(TransportError::Invalid("generated owner cycle"));
                }
                OwnerMemo::Unknown => {}
            }
            meter.visit()?;
            meter.charge(TransportWork::Operation, 16)?;
            let data = module
                .definitions
                .get(current)
                .ok_or(TransportError::Invalid("source owner"))?;
            if data.kind != DefinitionKind::Closure {
                self.root_facts(current, meter)?;
                meter.charge(TransportWork::Operation, 16)?;
                self.owners[current.index()] = OwnerMemo::Root(current);
                break current;
            }
            meter.charge(TransportWork::Operation, 16)?;
            let slot = self
                .constructors
                .get(current.index())
                .ok_or(TransportError::Limit)?;
            require(
                !slot.ambiguous && slot.node.is_some(),
                "generated source owner ingress",
            )?;
            let parent = slot
                .parent
                .ok_or(TransportError::Invalid("generated source owner ingress"))?;
            meter.charge(TransportWork::Operation, 16)?;
            self.owners[current.index()] = OwnerMemo::Resolving;
            current = parent;
        };
        current = start;
        loop {
            meter.charge(TransportWork::Operation, 16)?;
            if !matches!(self.owners.get(current.index()), Some(OwnerMemo::Resolving)) {
                break;
            }
            meter.visit()?;
            meter.charge(TransportWork::Operation, 16)?;
            let parent = self
                .constructors
                .get(current.index())
                .and_then(|slot| slot.parent)
                .ok_or(TransportError::Invalid("generated source owner ingress"))?;
            meter.charge(TransportWork::Operation, 16)?;
            self.owners[current.index()] = OwnerMemo::Root(root);
            current = parent;
        }
        Ok(root)
    }
}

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
    fn c4s4_m2_completeness_missing_actual_layouts() {
        row::<bool>("COMPLETENESS::lets_bool");
        row::<bool>("COMPLETENESS::claims_bool");
        row::<LambdaSlot>("COMPLETENESS::LambdaSlot");
        row::<Option<usize>>("COMPLETENESS::layer_option");
        row::<ConstructorSlot>("COMPLETENESS::ConstructorSlot");
        row::<OwnerMemo>("COMPLETENESS::OwnerMemo");
        row::<RootCensus>("COMPLETENESS::RootCensus");
        row::<Completeness>("COMPLETENESS::Completeness");
        println!(
            "C4S4_M2_LAYOUT_SCOPE cfg=test; backing/capacity/allocator and cfg-not-test layout UNKNOWN; allocation probes HELD GAP-LINK"
        );
    }
}

#[cfg(all(test, loom_c4_m2_link))]
mod c4_m2_link_tests {
    use super::*;
    use crate::c4_m2_allocator_probe as m2;
    #[test]
    fn c4s4_m2_link_dense_and_payload() {
        let joined = std::thread::Builder::new()
            .name("m2-completeness".into())
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let typed = super::super::c4_m2_link_tests::fixture();
                let module = typed.module();
                let mut allowed = |_, _| Ok(());
                let mut meter = Meter {
                    observer: &mut allowed,
                    visits: 0,
                    records: 0,
                };
                let checked = Completeness::prepare(module, &mut meter).unwrap();
                let baseline = (
                    checked.selected(),
                    checked.bound_roots.len(),
                    checked.roots.len(),
                );
                drop(checked);
                let (e, m, l) = super::super::c4_m2_link_tests::caps(module);
                let (got, trace) = m2::record(e, m, l, || {
                    let mut allow = |_, _| Ok(());
                    let mut meter = Meter {
                        observer: &mut allow,
                        visits: 0,
                        records: 0,
                    };
                    let checked = Completeness::prepare(module, &mut meter)?;
                    let shape = (
                        checked.selected(),
                        checked.bound_roots.len(),
                        checked.roots.len(),
                    );
                    drop(checked);
                    Ok::<_, TransportError>(shape)
                });
                assert_eq!(got.unwrap(), baseline);
                assert_eq!(trace.flags, 0);
                assert_eq!(trace.live_requested, 0);
                assert!(
                    trace
                        .markers
                        .iter()
                        .any(|m| m.row == "held.source-seal.aggregate")
                );
                assert!(
                    trace
                        .markers
                        .iter()
                        .any(|m| m.row == "held.completeness.dense")
                );
                println!(
                    "M2_COMPLETENESS remint=aggregate private_payload=HELD private_canonical=HELD"
                );
            })
            .unwrap()
            .join();
        if let Err(payload) = joined {
            std::panic::resume_unwind(payload);
        }
    }
}
