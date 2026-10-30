//! Source-only N1 operands and their independently ordered late requery.
use super::*;
use crate::pcg::mono_cat_node::MonoCatNode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Extents {
    pub selected: bool,
    pub definitions: usize,
    pub source_authority: bool,
    pub origin_slots: usize,
    pub origins: usize,
    pub census_lets: usize,
    pub census_lambdas: usize,
    pub census_lambda_layers: usize,
    pub layers: usize,
    pub graph_nodes: usize,
    pub occurrences: usize,
    pub child_edges: usize,
    pub roots: usize,
    pub stages: usize,
    pub parameters: usize,
    pub references: usize,
    pub application_calls: usize,
    pub bindings: usize,
    pub binding_uses: usize,
    pub b12_kinds: [usize; 3],
}

#[derive(Clone, Copy)]
pub(super) struct PendingFrame {
    pub(super) node: MonoCatId,
    pub(super) depth: usize,
}

#[derive(Default)]
pub(super) struct Pending {
    pub(super) frames: Vec<PendingFrame>,
    requested: usize,
}

impl Pending {
    pub(super) fn ensure(
        &mut self,
        need: usize,
        retained: usize,
        allowance: Allowance,
        observer: &AuthorityObservationV1,
    ) -> Result<(), Error> {
        operation(observer, 16)?;
        if need <= self.requested {
            return Ok(());
        }
        let next = need.max(self.requested.checked_mul(2).ok_or(Error::Arithmetic)?);
        let overlap = add(self.requested, next)?
            .checked_mul(size_of::<PendingFrame>())
            .ok_or(Error::Arithmetic)?;
        let requested = add(retained, overlap)?;
        #[cfg(test)]
        if let Some(h) = observer.neutral_handle() {
            h.scratch(
                6,
                allowance.scratch_bytes as u64,
                requested as u64,
                requested <= allowance.scratch_bytes,
            );
        }
        if requested > allowance.scratch_bytes {
            return Err(Error::ScratchAllowance);
        }
        operation(
            observer,
            add(
                1,
                self.frames.len().checked_mul(2).ok_or(Error::Arithmetic)?,
            )?,
        )?;
        // Explicit separate allocation makes the old/new requested overlap
        // real. Allocator overcapacity never extends the authorized capacity.
        let mut fresh = reserve(next)?;
        fresh.extend_from_slice(&self.frames);
        self.frames = fresh;
        self.requested = next;
        Ok(())
    }
}

pub(super) fn visit(observer: &AuthorityObservationV1, amount: usize) -> Result<(), Error> {
    observer
        .charge(AuthorityWorkV1::RecordVisit, amount)
        .map_err(|e| Error::Observed(observed_i2pa_error(observer, e.into())))
}

pub(super) fn child_count(node: &MonoCatNode) -> Result<usize, Error> {
    use MonoCatNode::*;
    Ok(match node {
        CatCompose { .. } | CatFanout { .. } | CatCase { .. } => 2,
        CatSelect { .. } | CatIf { .. } => 3,
        CatEval { arguments, .. } => add(1, arguments.len())?,
        CatApplyStatic { .. } | CatIterate { .. } | CatCaptureAccess { .. } | Metadata { .. } => 1,
        Drop { cascade, .. } | RcInc { cascade, .. } => 1 + usize::from(cascade.is_some()),
        CatIdentity
        | CatFst
        | CatSnd
        | CatUnit
        | CatInl
        | CatInr
        | CatPrimitive { .. }
        | CatEvidenceOperation { .. }
        | CatConstant(_)
        | CatCurry { .. }
        | CatUncurry { .. }
        | CatFix { .. }
        | CatCurrentClosure
        | CatTailRec { .. } => 0,
    })
}

pub(super) fn query(
    module: &MonoCatModule,
    reverse: bool,
    retained: usize,
    allowance: Allowance,
    observer: &AuthorityObservationV1,
) -> Result<Extents, Error> {
    operation(observer, 32)?;
    let mut out = Extents {
        selected: !module.source_entries.is_empty()
            || !module.source_entry_references.is_empty()
            || !module.source_applications.is_empty()
            || !module.generated_let_bindings.is_empty()
            || !module.source_tail_transfers.is_empty()
            || !module.nested_closure_layers.is_empty()
            || !module.nested_capture_bindings.is_empty(),
        definitions: module.definitions.len(),
        source_authority: module.has_source_declaration_authority(),
        layers: module.nested_closure_layers.len(),
        graph_nodes: module.graph.nodes.len(),
        roots: module.source_root_binders.len(),
        references: module.source_entry_references.len(),
        bindings: module.generated_let_bindings.len(),
        ..Extents::default()
    };
    // Inspect every populated origin, including orphan slots and all-zero
    // censuses. The checker owns rejection; acquisition must not omit them.
    let mut origins = module.source_definition_origins.iter();
    while let Some((_, slot)) = if reverse {
        origins.next_back()
    } else {
        origins.next()
    } {
        visit(observer, 1)?;
        operation(observer, 4)?;
        out.origin_slots = add(out.origin_slots, 1)?;
        let Some(origin) = slot.as_ref() else {
            continue;
        };
        operation(observer, 16)?;
        let census = origin.bound().generated_form_census();
        out.origins = add(out.origins, 1)?;
        out.census_lets = add(out.census_lets, census.let_count())?;
        out.census_lambdas = add(out.census_lambdas, census.lambda_parameters().len())?;
        let mut parameters = census.lambda_parameters().iter();
        while let Some(arity) = if reverse {
            parameters.next_back()
        } else {
            parameters.next()
        } {
            visit(observer, 1)?;
            operation(observer, 4)?;
            out.census_lambda_layers = add(out.census_lambda_layers, usize::from(*arity))?;
        }
    }
    out.selected |= out.census_lets != 0 || out.census_lambdas != 0;
    if out.source_authority {
        let mut definitions = module.definitions.values();
        while let Some(definition) = if reverse {
            definitions.next_back()
        } else {
            definitions.next()
        } {
            visit(observer, 1)?;
            operation(observer, 2)?;
            out.selected |= definition.kind == crate::pcg::module::DefinitionKind::Closure;
        }
    }
    // C3 P0: inspect the complete allocated arena, including unreachable nodes.
    // This runs in both query orders and before the transport-selection return.
    let mut nodes = module.graph.nodes.iter();
    while let Some((id, node)) = if reverse {
        nodes.next_back()
    } else {
        nodes.next()
    } {
        visit(observer, 1)?;
        operation(observer, 2)?;
        use crate::pcg::primitive::PrimitiveId;
        let kind = match node {
            MonoCatNode::CatEval { closure, .. }
                if !matches!(
                    module.graph.nodes.get(*closure),
                    Some(MonoCatNode::CatCurrentClosure)
                ) =>
            {
                Some(0)
            }
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                ..
            } => Some(1),
            MonoCatNode::CatCurry { .. }
            | MonoCatNode::CatFix { .. }
            | MonoCatNode::CatUncurry { .. }
            | MonoCatNode::CatCurrentClosure => Some(2),
            MonoCatNode::CatConstant(_) => {
                operation(observer, 1)?;
                module
                    .static_definition_targets
                    .get(id)
                    .and_then(|target| *target)
                    .map(|_| 2)
            }
            _ => None,
        };
        if let Some(kind) = kind {
            out.b12_kinds[kind] = add(out.b12_kinds[kind], 1)?;
        }
    }
    if !out.selected {
        return Ok(out);
    }
    let limits = crate::compiler::callable_materialization::TopologyLimits::default();
    let mut paths = 0usize;
    let mut pending = Pending::default();
    #[cfg(test)]
    let census_window = neutral_front_window::Guard::open(
        7,
        neutral_front_window::Site::TransportCensus,
        neutral_front_window::key(&out.occurrences),
        &[out.occurrences as u64, paths as u64],
        &[
            limits.structural_occurrences as u64,
            limits.structural_path_ordinals as u64,
        ],
    );
    let census_result = (|| {
        let mut definitions = module.definitions.values();
        while let Some(definition) = if reverse {
            definitions.next_back()
        } else {
            definitions.next()
        } {
            visit(observer, 2)?;
            operation(observer, 8)?;
            pending.ensure(1, retained, allowance, observer)?;
            pending.frames.push(PendingFrame {
                node: definition.root,
                depth: 0,
            });
            while !pending.frames.is_empty() {
                visit(observer, 1)?;
                operation(observer, 32)?;
                let frame = pending.frames.pop().ok_or(Error::ExtentMismatch)?;
                #[cfg(test)]
                neutral_front_window::mapped_error(
                    neutral_front_window::Site::TransportCensusCall,
                    neutral_front_window::Site::TransportCensusReturn,
                    || {
                        census_step(
                            &mut out.occurrences,
                            &mut paths,
                            frame.depth,
                            &limits,
                            &census_window,
                        )
                    },
                )?;
                #[cfg(not(test))]
                census_step(&mut out.occurrences, &mut paths, frame.depth, &limits)?;
                let node = module
                    .graph
                    .get_node(frame.node)
                    .ok_or(Error::MissingObject)?;
                let children = child_count(node)?;
                if children > usize::from(u16::MAX) + 1 {
                    return Err(Error::ExtentMismatch);
                }
                out.child_edges = add(out.child_edges, children)?;
                let depth = add(frame.depth, 1)?;
                if children == 0 {
                    continue;
                }
                let start = pending.frames.len();
                pending.ensure(add(start, children)?, retained, allowance, observer)?;
                visit(observer, children.checked_mul(2).ok_or(Error::Arithmetic)?)?;
                operation(observer, children.checked_mul(4).ok_or(Error::Arithmetic)?)?;
                let mut actual = 0usize;
                let mut mismatch = false;
                node.visit_children(|child| {
                    if actual >= children {
                        mismatch = true;
                        return;
                    }
                    pending.frames.push(PendingFrame { node: child, depth });
                    actual += 1;
                });
                if mismatch || actual != children {
                    return Err(Error::ExtentMismatch);
                }
                if reverse {
                    operation(
                        observer,
                        add(1, (children / 2).checked_mul(8).ok_or(Error::Arithmetic)?)?,
                    )?;
                    pending.frames[start..].reverse();
                }
            }
        }
        Ok(())
    })();
    #[cfg(test)]
    census_window.finish(&[out.occurrences as u64, paths as u64]);
    census_result?;
    drop(pending);
    let mut entries = module.source_entries.values();
    while let Some(entry) = if reverse {
        entries.next_back()
    } else {
        entries.next()
    } {
        visit(observer, 1)?;
        operation(observer, 6)?;
        out.parameters = add(out.parameters, entry.parameter_binders.len())?;
        out.stages = add(out.stages, entry.stages.len())?;
    }
    let mut applications = module.source_applications.iter();
    while let Some(application) = if reverse {
        applications.next_back()
    } else {
        applications.next()
    } {
        visit(observer, 1)?;
        operation(observer, 3)?;
        out.application_calls = add(out.application_calls, application.stage_calls.len())?;
    }
    let mut bindings = module.generated_let_bindings.iter();
    while let Some(binding) = if reverse {
        bindings.next_back()
    } else {
        bindings.next()
    } {
        visit(observer, 1)?;
        operation(observer, 3)?;
        out.binding_uses = add(out.binding_uses, binding.uses.len())?;
    }
    Ok(out)
}

#[cfg(test)]
#[path = "i2p_transport_acquisition_tests.rs"]
mod tests;

#[cfg(test)]
mod c2_tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::ids::DefId;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::source_identity::{
        BoundRootDeclarationAuthorityV1, SourceCompilationIdentityContextV1,
        SourceExecutableDefinitionOriginV1, SourceRootDeclarationOriginV1,
    };
    use cranelift_entity::EntityRef;

    fn source(lets: usize, lambdas: &[u16]) -> MonoCatModule {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let root = module
            .graph
            .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let owner = module.definitions.push(MonoCatDefinition {
            name: "c2-census-only".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        let context = SourceCompilationIdentityContextV1::new(
            vec!["C2".into()],
            vec!["reader".into()],
            vec![],
        )
        .unwrap();
        let source = SourceRootDeclarationOriginV1::named_root(
            &context,
            context.entry_unit().clone(),
            "inactive".into(),
        )
        .unwrap();
        let bound = BoundRootDeclarationAuthorityV1::bind_with_generated_forms(
            &context, source, 0, lets, lambdas,
        )
        .unwrap();
        module.source_definition_origins[owner] =
            Some(SourceExecutableDefinitionOriginV1::monomorphic(bound).unwrap());
        module.source_identity_context = Some(context);
        module
    }

    #[test]
    fn c2_transport_census_reads_zero_arity_and_inactive_origins_in_both_orders() {
        for (lets, lambdas, selected, layers) in [
            (0, vec![], false, 0),
            (1, vec![], true, 0),
            (0, vec![0], true, 0),
            (2, vec![2, 0, 3], true, 5),
        ] {
            let module = source(lets, &lambdas);
            let observer = AuthorityObservationV1::disabled();
            let forward = query(
                &module,
                false,
                0,
                Allowance {
                    scratch_bytes: 1024,
                },
                &observer,
            )
            .unwrap();
            let reverse = query(
                &module,
                true,
                0,
                Allowance {
                    scratch_bytes: 1024,
                },
                &observer,
            )
            .unwrap();
            assert_eq!(forward, reverse);
            assert_eq!(forward.selected, selected);
            assert_eq!(
                (forward.origins, forward.origin_slots, forward.definitions),
                (1, 1, 1)
            );
            assert_eq!(forward.census_lets, lets);
            assert_eq!(forward.census_lambdas, lambdas.len());
            assert_eq!(forward.census_lambda_layers, layers);
            assert_eq!(forward.occurrences, usize::from(selected));
        }
    }

    /// Counts work and visits together and refuses the debit past `limit`.
    fn capped(limit: usize) -> (AuthorityObservationV1, std::rc::Rc<std::cell::Cell<usize>>) {
        let spent = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let seen = std::rc::Rc::clone(&spent);
        let observer = AuthorityObservationV1::new(move |_, amount| {
            let next = seen.get().checked_add(amount).unwrap();
            if next > limit {
                return Err(crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1::Limit {
                    resource: "CP011 capture-only census",
                    limit,
                });
            }
            seen.set(next);
            Ok(())
        });
        (observer, spent)
    }

    #[test]
    fn c2_transport_capture_only_row_selects_the_census_exact_and_one_short_in_both_orders() {
        use crate::pcg::ids::BoundId;
        use crate::pcg::source_entry::NestedCaptureBindingV1;
        let scratch = || Allowance {
            scratch_bytes: 1024,
        };
        let mut module = source(0, &[]);
        let (observer, plain) = capped(usize::MAX);
        let unselected = query(&module, false, 0, scratch(), &observer).unwrap();
        assert!(!unselected.selected);
        assert_eq!(unselected.occurrences, 0);
        // A malformed raw row the checker refuses: no Lambda census, no layer.
        let root = module.definitions[DefId::new(0)].root;
        module.nested_capture_bindings.push(NestedCaptureBindingV1 {
            source_owner: BoundId::new(0),
            source: BoundId::new(1),
            lambda_ordinal: 0,
            construction: root,
            helper: DefId::new(0),
        });
        for reverse in [false, true] {
            let (observer, spent) = capped(usize::MAX);
            let selected = query(&module, reverse, 0, scratch(), &observer).unwrap();
            // The row alone selects the dense census, as it selects the checker.
            assert!(selected.selected);
            assert_eq!(selected.occurrences, 1);
            assert_eq!(selected.layers, 0);
            let exact = spent.get();
            assert!(exact > plain.get());
            let (observer, _) = capped(exact);
            assert_eq!(
                query(&module, reverse, 0, scratch(), &observer),
                Ok(selected)
            );
            let (observer, short) = capped(exact - 1);
            assert!(query(&module, reverse, 0, scratch(), &observer).is_err());
            assert!(short.get() < exact);
        }
    }

    #[test]
    fn c2_transport_census_counts_orphan_origin_slots_without_admitting_them() {
        let mut module = source(1, &[0, 2]);
        let origin = module.source_definition_origins[DefId::new(0)].clone();
        module.source_definition_origins[DefId::new(3)] = origin;
        module.source_identity_context = None;
        let observer = AuthorityObservationV1::disabled();
        let forward = query(
            &module,
            false,
            0,
            Allowance {
                scratch_bytes: 1024,
            },
            &observer,
        )
        .unwrap();
        let reverse = query(
            &module,
            true,
            0,
            Allowance {
                scratch_bytes: 1024,
            },
            &observer,
        )
        .unwrap();
        assert_eq!(forward, reverse);
        assert!(!forward.source_authority);
        assert_eq!((forward.origin_slots, forward.origins), (4, 2));
        assert_eq!(
            (
                forward.census_lets,
                forward.census_lambdas,
                forward.census_lambda_layers
            ),
            (2, 4, 4)
        );
        // This is a raw reader test. G0 must separately reject missing context
        // and the origin without a corresponding executable definition.
    }

    #[test]
    fn c2_transport_closure_selection_requires_source_authority() {
        let mut module = source(0, &[]);
        module.definitions[DefId::new(0)].kind = DefinitionKind::Closure;
        let observer = AuthorityObservationV1::disabled();
        assert!(
            query(
                &module,
                false,
                0,
                Allowance {
                    scratch_bytes: 1024
                },
                &observer
            )
            .unwrap()
            .selected
        );
        module.source_identity_context = None;
        let raw = query(&module, false, 0, Allowance { scratch_bytes: 0 }, &observer).unwrap();
        assert!(!raw.selected);
        assert_eq!(raw.origins, 1); // Presence is still counted for G0's refusal.
        assert_eq!(raw.occurrences, 0);
    }
}

// Same native mutation/check order as the original loop body. Diagnostics do
// not supply an error, a limit, or the checked multiplication operand.
fn census_step(
    occurrences: &mut usize,
    paths: &mut usize,
    depth: usize,
    limits: &crate::compiler::callable_materialization::TopologyLimits,
    #[cfg(test)] window: &neutral_front_window::Guard,
) -> Result<(), Error> {
    #[cfg(test)]
    let before = [*occurrences as u64, *paths as u64];
    #[cfg(test)]
    let mut site = neutral_front_window::Site::TransportCensusOccurrenceAdd;
    #[cfg(test)]
    let mut operand_state = 0;
    #[cfg(test)]
    let mut operand = None;
    let result = (|| {
        *occurrences = add(*occurrences, 1)?;
        #[cfg(test)]
        {
            site = neutral_front_window::Site::TransportCensusPathAdd;
        }
        *paths = add(*paths, depth)?;
        #[cfg(test)]
        {
            site = neutral_front_window::Site::TransportCensusOccurrenceLimit;
        }
        if *occurrences > limits.structural_occurrences {
            return Err(Error::TransportLimit {
                resource: "N1 transport census occurrences",
                limit: limits.structural_occurrences,
            });
        }
        #[cfg(test)]
        {
            site = neutral_front_window::Site::TransportCensusPathMultiply;
        }
        let doubled = match paths.checked_mul(2).ok_or(Error::Arithmetic) {
            Ok(value) => value,
            Err(error) => {
                #[cfg(test)]
                {
                    operand_state = 2;
                }
                return Err(error);
            }
        };
        #[cfg(test)]
        {
            operand_state = 1;
            operand = Some(doubled);
            site = neutral_front_window::Site::TransportCensusPathLimit;
        }
        if doubled > limits.structural_path_ordinals {
            return Err(Error::TransportLimit {
                resource: "N1 transport census paths",
                limit: limits.structural_path_ordinals,
            });
        }
        Ok(())
    })();
    #[cfg(test)]
    {
        window.census_operand(operand_state, operand);
        let after = [*occurrences as u64, *paths as u64];
        if result.is_err() {
            use neutral_front_window::Site;
            let info = match site {
                Site::TransportCensusOccurrenceAdd => Some((71, 1, None, Some(1))),
                Site::TransportCensusPathAdd => Some((71, 2, None, Some(depth))),
                Site::TransportCensusOccurrenceLimit => Some((
                    70,
                    1,
                    Some(limits.structural_occurrences),
                    Some(*occurrences),
                )),
                Site::TransportCensusPathMultiply => Some((71, 3, None, None)),
                Site::TransportCensusPathLimit => {
                    Some((70, 3, Some(limits.structural_path_ordinals), operand))
                }
                _ => None,
            };
            if let Some((code, resource, limit, amount)) = info {
                window.refusal(
                    site,
                    &before,
                    &after,
                    neutral_front_window::census_info(
                        Site::TransportCensus,
                        code,
                        resource,
                        limit,
                        amount,
                    ),
                );
            } else {
                window.invalidate();
            }
        } else {
            window.observe(
                neutral_front_window::Site::TransportCensusSuccess,
                &before,
                &after,
            );
        }
    }
    result
}

#[cfg(test)]
#[path = "i2p_transport_census_window_tests.rs"]
mod census_window_tests;
