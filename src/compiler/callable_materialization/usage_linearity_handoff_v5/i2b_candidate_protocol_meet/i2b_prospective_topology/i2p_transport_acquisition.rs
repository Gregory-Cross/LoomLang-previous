//! Source-only N1 operands and their independently ordered late requery.
use super::*;
use crate::pcg::mono_cat_node::MonoCatNode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Extents {
    pub selected: bool,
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
}

#[derive(Clone, Copy)]
struct PendingFrame {
    node: MonoCatId,
    depth: usize,
}

#[derive(Default)]
struct Pending {
    frames: Vec<PendingFrame>,
    requested: usize,
}

impl Pending {
    fn ensure(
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
        if add(retained, overlap)? > allowance.scratch_bytes {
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

fn visit(observer: &AuthorityObservationV1, amount: usize) -> Result<(), Error> {
    observer
        .charge(AuthorityWorkV1::RecordVisit, amount)
        .map_err(|e| Error::Observed(observed_i2pa_error(observer, e.into())))
}

fn child_count(node: &MonoCatNode) -> Result<usize, Error> {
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
            || !module.source_tail_transfers.is_empty(),
        graph_nodes: module.graph.nodes.len(),
        roots: module.source_root_binders.len(),
        references: module.source_entry_references.len(),
        bindings: module.generated_let_bindings.len(),
        ..Extents::default()
    };
    if !out.selected {
        return Ok(out);
    }
    let limits = crate::compiler::callable_materialization::TopologyLimits::default();
    let mut paths = 0usize;
    let mut pending = Pending::default();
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
            out.occurrences = add(out.occurrences, 1)?;
            paths = add(paths, frame.depth)?;
            if out.occurrences > limits.structural_occurrences {
                return Err(Error::TransportLimit {
                    resource: "N1 transport census occurrences",
                    limit: limits.structural_occurrences,
                });
            }
            if paths.checked_mul(2).ok_or(Error::Arithmetic)? > limits.structural_path_ordinals {
                return Err(Error::TransportLimit {
                    resource: "N1 transport census paths",
                    limit: limits.structural_path_ordinals,
                });
            }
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
