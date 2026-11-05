//! Private source producer for actual shared LIR bodies. No RuntimeShim or
//! ordinary definition/signature ID is substituted for private source authority.
//! R13 admits straight-line functions and scalar/Unit captures with RC storage;
//! J-1 adds scalar acyclic joins (contract section 2.2b); ownership joins
//! outside admitted loops and stack lifetime planning remain explicit refusals.
// G126-BEGIN optional attribution
#[cfg(test)]
use crate::lir::attribution::{Phase as G126Phase, Span as G126Span};
// G126-END optional attribution
pub(crate) use self::scan_slots::PrivateScanRuntimeRow;
pub(crate) use super::scan_preparation::PrivateScanHeldProof;
use super::capture_reads::{PrivateCaptureRead, PrivateCaptureReadBinding};
use super::lir_abi::{PrivateLirAbiProgram, PrivateLirCompilerInputs, PrivateLirAbiRequirements};
use super::monomorphic_graph::PrivateDefinitionKind;
use super::semantic::SemanticType;
use super::transport::{
    PrivateComponent as C, PrivateFunction, PrivateOperation as Op, PrivateTerminator,
    PrivateTransport, PrivateValueId,
};
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{
    AbiSignatureId, BlockId, ClosureLayoutId, ClosurePlanId, ClosureSiteId, InstId, LirFunctionId,
    OwnershipAtomId, OwnershipPhiId, ValueId,
};
use crate::lir::inst::{Instruction, IntCondition, Terminator};
use crate::lir::module::{LirModule, OwnershipClass, Representation, RepresentationKind};
use crate::lir::provenance::{
    BorrowRoot, CfgEdgeId, EdgeOwnershipAction, OwnershipAtomOrigin, OwnershipAtomSource,
    OwnershipPhiIncoming,
};
use crate::lir::types::{LirType, ParameterOwnership, PhysicalClosureLayout, ResultOwnership};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId, PrivateP0S1Operation as P};
use anyhow::{Result, anyhow, bail, ensure};
use smallvec::{SmallVec, smallvec};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateExecutableClosure {
    pub(crate) owner: DefId,
    pub(crate) instruction: u32,
    pub(crate) helper: DefId,
    pub(crate) function: LirFunctionId,
    pub(crate) signature: AbiSignatureId,
    pub(crate) site: ClosureSiteId,
    pub(crate) layout: ClosureLayoutId,
    pub(crate) storage: crate::compiler::closure_plan::EnvironmentStorageClass,
    /// Logical capture ordinal -> physical runtime field, after the code word.
    pub(crate) runtime_fields: BTreeMap<u32, u16>,
    pub(crate) scalar_representations: Vec<RepresentationId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EmissionPlan {
    functions: BTreeMap<DefId, LirFunctionId>,
    signatures: BTreeMap<DefId, AbiSignatureId>,
    closures: BTreeMap<ClosurePlanId, PrivateExecutableClosure>,
    construction: BTreeMap<(DefId, u32), ClosurePlanId>,
    /// Source call occurrence -> actual emitted instruction, for task lending only.
    task_calls: BTreeMap<(DefId, u32), InstId>,
    // Fixed role/header/tail coordinates, reconstructed with the whole plan.
    // They are physical associations, not a SCAN readiness certificate.
    scan_slots: BTreeMap<DefId, scan_slots::PrivateScanPhysicalSlots>,
    roots: Vec<LirFunctionId>,
    representations: Vec<RepresentationId>,
}

/// Constructor and source are private. The module owns the complete upstream
/// replay chain, rather than a free-standing nominal marker or byte claim.
pub(crate) struct PrivateExecutableSource {
    source: PrivateLirAbiProgram,
    plan: EmissionPlan,
}

/// Test-only analysis facts, issued after complete source/plan reconstruction.
/// This is not an executable-source token and cannot enable installed SCAN replay.
#[cfg(test)]
pub(crate) struct PrivateDetachedClosurePlans {
    target: crate::compiler::target_layout::SelectedTarget,
    occurrences: BTreeSet<(LirFunctionId, InstId, ClosurePlanId)>,
    closures: BTreeMap<ClosurePlanId, (usize, crate::compiler::closure_plan::EnvironmentStorageClass)>,
    task_source: Option<Box<PrivateDetachedTaskSource>>,
}

/// Analysis-only source correspondence. Neither this type nor its expected
/// module contains an installed PrivateExecutableSource. The reconstruction
/// binds each actual caller and source-selected target identity. Other bodies
/// remain inputs to the ownership/task checks, not pre-approved source bytes.
#[cfg(test)]
struct PrivateDetachedTaskSource {
    expected: LirModule,
    plan: EmissionPlan,
    candidates: BTreeMap<(DefId, u32), Vec<LirFunctionId>>,
}

#[cfg(test)]
impl PrivateDetachedClosurePlans {
    pub(crate) fn target(&self) -> &crate::compiler::target_layout::SelectedTarget { &self.target }
    pub(crate) fn occurrences(&self) -> &BTreeSet<(LirFunctionId, InstId, ClosurePlanId)> { &self.occurrences }
    pub(crate) fn closure(&self, id: ClosurePlanId)
        -> Option<(usize, crate::compiler::closure_plan::EnvironmentStorageClass)> {
        self.closures.get(&id).copied()
    }
    pub(crate) fn without_closures(target: &crate::compiler::target_layout::SelectedTarget) -> Self {
        Self { target: target.clone(), occurrences: BTreeSet::new(), closures: BTreeMap::new(), task_source: None }
    }

    /// None means no source-issued task-transfer facts. It is never a license
    /// to skip the unchanged X1 escape rule or to guess a call target.
    pub(crate) fn task_call_targets(&self, module: &LirModule,
        function: &LirFunction, instruction: InstId) -> Result<Option<Vec<LirFunctionId>>> {
        let Some(source) = &self.task_source else { return Ok(None); };
        ensure!(module.private_p0_s1.is_none(), "detached task analysis acquired installed authority");
        ensure!(module.selected_target == self.target, "detached private closure target differs");
        let crate::lir::function::FunctionOrigin::PrivateP0S1(origin) = function.origin else {
            bail!("X1 lending caller has no private source owner");
        };
        let definition = origin.definition();
        let physical = *source.plan.functions.get(&definition)
            .ok_or_else(|| anyhow!("X1 lending caller source association absent"))?;
        ensure!(module.functions.get(physical).is_some_and(|actual| std::ptr::eq(actual, function)),
            "X1 lending instruction has a different actual owner");
        check_detached_task_caller(module, &source.expected, &source.plan, physical, function)?;
        let mut matches = source.plan.task_calls.iter().filter(|((owner, _), actual)|
            *owner == definition && **actual == instruction);
        let (&key, _) = matches.next().ok_or_else(|| anyhow!("X1 lending source occurrence absent"))?;
        ensure!(matches.next().is_none(), "X1 lending source occurrence is ambiguous");
        ensure!(function.instructions.get(instruction).is_some_and(|row|
            matches!(row.operation, Instruction::CallStatic { .. } | Instruction::CallIndirect { .. })),
            "X1 lending occurrence is not its actual call");
        let candidates = source.candidates.get(&key)
            .ok_or_else(|| anyhow!("X1 lending complete candidate population absent"))?;
        ensure!(!candidates.is_empty(), "X1 lending complete candidate population is empty");
        for id in candidates {
            let expected = source.expected.functions.get(*id)
                .ok_or_else(|| anyhow!("X1 lending candidate function association absent"))?;
            let actual = module.functions.get(*id)
                .ok_or_else(|| anyhow!("X1 indirect lending target is missing"))?;
            ensure!(actual.origin == expected.origin,
                "detached task target source identity changed");
        }
        Ok(Some(candidates.clone()))
    }

    pub(super) fn clear_task_source_for_test(&mut self) { self.task_source = None; }

    // Intentional corruption hooks for the owning BR1 controls. They can only
    // mutate an already-issued test carrier; fields and constructors stay private.
    pub(super) fn corrupt_fact_for_test(&mut self, id: ClosurePlanId, fault: u8) {
        match fault {
            0 => { assert!(self.closures.remove(&id).is_some()); }
            1 => self.closures.get_mut(&id).unwrap().0 += 1,
            2 => self.closures.get_mut(&id).unwrap().1 = crate::compiler::closure_plan::EnvironmentStorageClass::Static,
            _ => panic!("unknown detached fact fault"),
        }
    }
}

#[cfg(test)]
fn detached_plans_core(module: &LirModule, plan: &EmissionPlan,
    inputs: &PrivateLirCompilerInputs<'_>) -> Result<PrivateDetachedClosurePlans> {
    let mut out = PrivateDetachedClosurePlans::without_closures(&module.selected_target);
    for (function, body) in module.functions.iter() {
        for (instruction, data) in body.instructions.iter() {
            if let Instruction::MakeEnvironment { plan: id, .. } = data.operation {
                let closure = plan.closures.get(&id)
                    .ok_or_else(|| anyhow!("detached closure source plan missing"))?;
                ensure!(plan.functions.get(&closure.owner) == Some(&function),
                    "detached closure source owner differs");
                out.occurrences.insert((function, instruction, id));
                out.closures.insert(id, (closure.scalar_representations.len(), closure.storage));
            }
        }
    }
    if !plan.task_calls.is_empty() {
        let (expected, reconstructed) = derive_compiler_inputs(inputs, None)?;
        ensure!(&reconstructed == plan, "detached task source emission plan differs");
        ensure!(expected.private_p0_s1.is_none(), "detached task reconstruction installed authority");
        check_module_correspondence(module, &expected, &reconstructed)?;
        let candidates = inputs.abi().calls.iter().map(|(&key, rows)| {
            let targets = rows.iter().map(|candidate| reconstructed.functions.get(&candidate.definition).copied()
                .ok_or_else(|| anyhow!("X1 lending candidate function association absent")))
                .collect::<Result<Vec<_>>>()?;
            Ok((key, targets))
        }).collect::<Result<BTreeMap<_, _>>>()?;
        out.task_source = Some(Box::new(PrivateDetachedTaskSource { expected, plan: reconstructed, candidates }));
    }
    Ok(out)
}

/// Bind the source-transfer fact to the actual whole caller, including the
/// callee's defining chain. An instruction ID or signature alone is insufficient.
/// This uses the same per-function predicates as source correspondence, but
/// leaves other bodies for the real task/ownership checks and their controls.
#[cfg(test)]
fn check_detached_task_caller(module: &LirModule, expected: &LirModule,
    plan: &EmissionPlan, id: LirFunctionId, actual: &LirFunction) -> Result<()> {
    ensure!(module.abi_signatures == expected.abi_signatures, "private executable ABI table changed");
    let wanted = expected.functions.get(id)
        .ok_or_else(|| anyhow!("X1 lending caller source association absent"))?;
    let crate::lir::function::FunctionOrigin::PrivateP0S1(origin) = actual.origin else {
        bail!("private function source/callable authority changed");
    };
    ensure!(
        plan.functions.get(&origin.definition()) == Some(&id),
        "private executable definition/function association changed"
    );
    ensure!(
        actual.origin == wanted.origin
            && actual.calling_convention == wanted.calling_convention
            && actual.name == wanted.name
            && actual.semantic_signature == wanted.semantic_signature
            && actual.abi_signature == wanted.abi_signature
            && actual.provenance == wanted.provenance
            && actual.entry_block == wanted.entry_block,
        "private function source/callable authority changed"
    );
    ensure!(
        actual.blocks.len() == wanted.blocks.len()
            && actual.instructions.len() == wanted.instructions.len()
            && actual.values.len() == wanted.values.len(),
        "private executable body census changed"
    );
    for (block, row) in wanted.blocks.iter() {
        let a = &actual.blocks[block];
        ensure!(
            a.origin == row.origin
                && a.params == row.params
                && a.instructions == row.instructions,
            "private executable block changed"
        );
        ensure!(
            a.terminator.as_ref().map(|t| (&t.operation, &t.provenance))
                == row
                    .terminator
                    .as_ref()
                    .map(|t| (&t.operation, &t.provenance)),
            "private executable terminator changed"
        );
    }
    for (instruction, row) in wanted.instructions.iter() {
        let a = &actual.instructions[instruction];
        ensure!(
            a.operation == row.operation
                && a.results == row.results
                && a.provenance == row.provenance,
            "private executable instruction changed"
        );
    }
    for (value, row) in wanted.values.iter() {
        let a = &actual.values[value];
        ensure!(
            a.representation == row.representation
                && a.lir_type == row.lir_type
                && a.ownership == row.ownership
                && a.ownership_atom == row.ownership_atom
                && a.environment_origin == row.environment_origin
                && a.definition == row.definition
                && a.provenance == row.provenance,
            "private executable SSA/ownership value changed"
        );
    }
    ensure!(
        actual.ownership_provenance == wanted.ownership_provenance,
        "private executable ownership acquisition/drop plan changed"
    );
    Ok(())
}

/// Finite allocation operands, not a source-fuel tariff or measured peak.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PrivateInterpreterBound {
    pub(crate) environments: usize,
    pub(crate) capture_values: usize,
    /// A reachable S2 operation needs the still-held prepared source entrance.
    pub(crate) requires_prepared_s2: bool,
}

fn environment_plan_slots_core(plan: &EmissionPlan) -> Result<usize> {
        plan.closures.keys().try_fold(0usize, |slots, id| {
            Ok(slots.max(
                (id.as_u32() as usize)
                    .checked_add(1)
                    .ok_or_else(|| anyhow!("private environment plan extent overflow"))?,
            ))
        })
    }

fn interpreter_bound_core(source: &PrivateLirCompilerInputs<'_>, plan: &EmissionPlan, entry: LirFunctionId) -> Result<PrivateInterpreterBound> {
        fn visit(
            source: &PrivateLirCompilerInputs<'_>,
            plan: &EmissionPlan,
            definition: DefId,
            active: &mut BTreeSet<DefId>,
            memo: &mut BTreeMap<DefId, PrivateInterpreterBound>,
        ) -> Result<PrivateInterpreterBound> {
            if let Some(bound) = memo.get(&definition) {
                return Ok(*bound);
            }
            ensure!(
                active.insert(definition),
                "private interpreter reserve graph is recursive"
            );
            let transport = source.transport();
            let function = transport
                .transport()
                .functions
                .get(&definition)
                .ok_or_else(|| anyhow!("private reserve source function missing"))?;
            // L1: an admitted loop body constructs and calls nothing (owner Q2
            // admission), so every static site is still counted once.
            ensure!(
                function.blocks.len() == 1 || loop_definition(source, definition)
                    || admit_acyclic_scalar_joins(transport.transport(), function).is_ok(),
                "private reserve requires a straight-line source body"
            );
            let mut bound = PrivateInterpreterBound::default();
            for &ordinal in function.blocks.iter().flat_map(|block| &block.instructions) {
                let instruction = function
                    .instructions
                    .get(ordinal as usize)
                    .ok_or_else(|| anyhow!("private reserve instruction missing"))?;
                match &instruction.operation {
                    Op::Store { operation: P::Read | P::Write | P::Import | P::ReadTask, .. } => {
                        bound.requires_prepared_s2 = true;
                    }
                    Op::MakeClosure { .. } | Op::StaticReference { .. } => {
                        let closure_plan = plan
                            .construction
                            .get(&(definition, ordinal))
                            .ok_or_else(|| {
                                anyhow!("private reserve construction association missing")
                            })?;
                        let closure = plan
                            .closures
                            .get(closure_plan)
                            .ok_or_else(|| anyhow!("private reserve closure missing"))?;
                        bound.environments = bound
                            .environments
                            .checked_add(1)
                            .ok_or_else(|| anyhow!("private environment reserve overflow"))?;
                        bound.capture_values = bound
                            .capture_values
                            .checked_add(closure.scalar_representations.len())
                            .and_then(|n| n.checked_add(1))
                            .ok_or_else(|| anyhow!("private capture reserve overflow"))?;
                    }
                    Op::Call { .. } | Op::ApplyStatic { .. } => {
                        let targets = source.abi()
                            .calls
                            .get(&(definition, ordinal))
                            .ok_or_else(|| anyhow!("private reserve call association missing"))?;
                        ensure!(!targets.is_empty(), "private reserve call has no targets");
                        let mut maximum = PrivateInterpreterBound::default();
                        for target in targets {
                            let child = visit(source, plan, target.definition, active, memo)?;
                            maximum.environments = maximum.environments.max(child.environments);
                            maximum.capture_values =
                                maximum.capture_values.max(child.capture_values);
                            maximum.requires_prepared_s2 |= child.requires_prepared_s2;
                        }
                        bound.environments =
                            bound
                                .environments
                                .checked_add(maximum.environments)
                                .ok_or_else(|| anyhow!("private environment reserve overflow"))?;
                        bound.capture_values = bound
                            .capture_values
                            .checked_add(maximum.capture_values)
                            .ok_or_else(|| anyhow!("private capture reserve overflow"))?;
                        bound.requires_prepared_s2 |= maximum.requires_prepared_s2;
                    }
                    _ => {}
                }
            }
            active.remove(&definition);
            memo.insert(definition, bound);
            Ok(bound)
        }
        let definition = plan
            .functions
            .iter()
            .find_map(|(definition, function)| (*function == entry).then_some(*definition))
            .ok_or_else(|| anyhow!("private reserve entry has no source association"))?;
        visit(source, plan, definition, &mut BTreeSet::new(), &mut BTreeMap::new())
    }

fn prepared_loop_capture_plans_core(source: &PrivateLirCompilerInputs<'_>, plan: &EmissionPlan, entry: LirFunctionId) -> Result<Option<Vec<ClosurePlanId>>> {
        fn visit(
            source: &PrivateLirCompilerInputs<'_>,
            plan: &EmissionPlan,
            def: DefId,
            seen: &mut BTreeSet<DefId>,
            sites: &mut BTreeSet<ClosurePlanId>,
            looped: &mut bool,
            alternatives: &mut bool,
        ) -> Result<()> {
            if !seen.insert(def) {
                return Ok(());
            }
            *looped |= loop_definition(source, def);
            let function = source.transport()
                .transport()
                .functions
                .get(&def)
                .ok_or_else(|| anyhow!("prepared source definition absent"))?;
            for &ordinal in function.blocks.iter().flat_map(|block| &block.instructions) {
                match &function.instructions[ordinal as usize].operation {
                    Op::MakeClosure { .. } | Op::StaticReference { .. } => {
                        sites.insert(*plan.construction.get(&(def, ordinal)).ok_or_else(
                            || anyhow!("prepared construction association absent"),
                        )?);
                    }
                    Op::Call { .. } | Op::ApplyStatic { .. } => {
                        let targets = source.abi()
                            .calls
                            .get(&(def, ordinal))
                            .ok_or_else(|| anyhow!("prepared call association absent"))?;
                        // F0007-04: a call with alternative targets could build one
                        // site twice and another never; only the loop class refuses.
                        *alternatives |= targets.len() != 1;
                        for target in targets {
                            visit(source, plan, target.definition, seen, sites, looped, alternatives)?;
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        let def = plan
            .functions
            .iter()
            .find_map(|(def, f)| (*f == entry).then_some(*def))
            .ok_or_else(|| anyhow!("prepared entry source association absent"))?;
        let mut sites = BTreeSet::new();
        let mut looped = false;
        let mut alternatives = false;
        visit(source, plan, def, &mut BTreeSet::new(), &mut sites, &mut looped, &mut alternatives)?;
        if !looped {
            return Ok(None);
        }
        // The site census below equals the per-invocation construction count
        // only when every reachable call has exactly one target.
        ensure!(
            !alternatives,
            "P0-S2 HELD: loop prepared class requires single-target calls"
        );
        let bound = interpreter_bound_core(source, plan, entry)?;
        ensure!(
            sites.len() == bound.environments,
            "P0-S2 HELD: loop prepared class construction census differs"
        );
        let mut capture_values = 0usize;
        for &site in &sites {
            let closure = plan.closures.get(&site)
                .ok_or_else(|| anyhow!("prepared closure absent"))?;
            ensure!(
                copy_only_rc_layout_core(source, plan, closure.layout).is_some(),
                "P0-S2 HELD: loop prepared class has a non-scalar destruction closure"
            );
            capture_values = capture_values
                .checked_add(closure.scalar_representations.len() + 1)
                .ok_or_else(|| anyhow!("loop prepared capture population overflow"))?;
        }
        ensure!(
            capture_values == bound.capture_values,
            "loop prepared capture population differs"
        );
        Ok(Some(sites.into_iter().collect()))
    }

fn copy_only_rc_layout_core<'a>(source: &PrivateLirCompilerInputs<'_>, plan: &'a EmissionPlan, layout: ClosureLayoutId) -> Option<&'a PrivateExecutableClosure> {
        let builtins = &source.representations().builtins;
        plan.closures.values().find(|closure| {
            closure.layout == layout
                && closure.storage == crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap
                && closure.scalar_representations.iter().all(|representation| {
                    *representation == builtins.machine_i64 || *representation == builtins.boolean
                })
        })
    }

impl PrivateExecutableSource {
    #[cfg(test)]
    fn r1_environment_plan_slots_for_test(&self) -> Result<usize> {
        self.plan.closures.keys().try_fold(0usize, |slots, id| {
            Ok(slots.max(
                (id.as_u32() as usize)
                    .checked_add(1)
                    .ok_or_else(|| anyhow!("private environment plan extent overflow"))?,
            ))
        })
    }
    #[cfg(test)]
    fn r1_interpreter_bound_for_test(&self, entry: LirFunctionId) -> Result<PrivateInterpreterBound> {
        fn visit(
            source: &PrivateExecutableSource,
            definition: DefId,
            active: &mut BTreeSet<DefId>,
            memo: &mut BTreeMap<DefId, PrivateInterpreterBound>,
        ) -> Result<PrivateInterpreterBound> {
            if let Some(bound) = memo.get(&definition) {
                return Ok(*bound);
            }
            ensure!(
                active.insert(definition),
                "private interpreter reserve graph is recursive"
            );
            let transport = transport(&source.source);
            let function = transport
                .transport()
                .functions
                .get(&definition)
                .ok_or_else(|| anyhow!("private reserve source function missing"))?;
            // L1: an admitted loop body constructs and calls nothing (owner Q2
            // admission), so every static site is still counted once.
            ensure!(
                function.blocks.len() == 1 || loop_definition(&source.source.compiler_inputs(), definition)
                    || admit_acyclic_scalar_joins(transport.transport(), function).is_ok(),
                "private reserve requires a straight-line source body"
            );
            let mut bound = PrivateInterpreterBound::default();
            for &ordinal in function.blocks.iter().flat_map(|block| &block.instructions) {
                let instruction = function
                    .instructions
                    .get(ordinal as usize)
                    .ok_or_else(|| anyhow!("private reserve instruction missing"))?;
                match &instruction.operation {
                    Op::Store { operation: P::Read | P::Write | P::Import | P::ReadTask, .. } => {
                        bound.requires_prepared_s2 = true;
                    }
                    Op::MakeClosure { .. } | Op::StaticReference { .. } => {
                        let plan = source
                            .plan
                            .construction
                            .get(&(definition, ordinal))
                            .ok_or_else(|| {
                                anyhow!("private reserve construction association missing")
                            })?;
                        let closure = source
                            .plan
                            .closures
                            .get(plan)
                            .ok_or_else(|| anyhow!("private reserve closure missing"))?;
                        bound.environments = bound
                            .environments
                            .checked_add(1)
                            .ok_or_else(|| anyhow!("private environment reserve overflow"))?;
                        bound.capture_values = bound
                            .capture_values
                            .checked_add(closure.scalar_representations.len())
                            .and_then(|n| n.checked_add(1))
                            .ok_or_else(|| anyhow!("private capture reserve overflow"))?;
                    }
                    Op::Call { .. } | Op::ApplyStatic { .. } => {
                        let targets = source
                            .source
                            .abi()
                            .calls
                            .get(&(definition, ordinal))
                            .ok_or_else(|| anyhow!("private reserve call association missing"))?;
                        ensure!(!targets.is_empty(), "private reserve call has no targets");
                        let mut maximum = PrivateInterpreterBound::default();
                        for target in targets {
                            let child = visit(source, target.definition, active, memo)?;
                            maximum.environments = maximum.environments.max(child.environments);
                            maximum.capture_values =
                                maximum.capture_values.max(child.capture_values);
                            maximum.requires_prepared_s2 |= child.requires_prepared_s2;
                        }
                        bound.environments =
                            bound
                                .environments
                                .checked_add(maximum.environments)
                                .ok_or_else(|| anyhow!("private environment reserve overflow"))?;
                        bound.capture_values = bound
                            .capture_values
                            .checked_add(maximum.capture_values)
                            .ok_or_else(|| anyhow!("private capture reserve overflow"))?;
                        bound.requires_prepared_s2 |= maximum.requires_prepared_s2;
                    }
                    _ => {}
                }
            }
            active.remove(&definition);
            memo.insert(definition, bound);
            Ok(bound)
        }
        let definition = self
            .plan
            .functions
            .iter()
            .find_map(|(definition, function)| (*function == entry).then_some(*definition))
            .ok_or_else(|| anyhow!("private reserve entry has no source association"))?;
        visit(self, definition, &mut BTreeSet::new(), &mut BTreeMap::new())
    }
    #[cfg(test)]
    fn r1_prepared_loop_capture_plans_for_test(&self, entry: LirFunctionId) -> Result<Option<Vec<ClosurePlanId>>> {
        fn visit(
            source: &PrivateExecutableSource,
            def: DefId,
            seen: &mut BTreeSet<DefId>,
            sites: &mut BTreeSet<ClosurePlanId>,
            looped: &mut bool,
            alternatives: &mut bool,
        ) -> Result<()> {
            if !seen.insert(def) {
                return Ok(());
            }
            *looped |= loop_definition(&source.source.compiler_inputs(), def);
            let function = transport(&source.source)
                .transport()
                .functions
                .get(&def)
                .ok_or_else(|| anyhow!("prepared source definition absent"))?;
            for &ordinal in function.blocks.iter().flat_map(|block| &block.instructions) {
                match &function.instructions[ordinal as usize].operation {
                    Op::MakeClosure { .. } | Op::StaticReference { .. } => {
                        sites.insert(*source.plan.construction.get(&(def, ordinal)).ok_or_else(
                            || anyhow!("prepared construction association absent"),
                        )?);
                    }
                    Op::Call { .. } | Op::ApplyStatic { .. } => {
                        let targets = source
                            .source
                            .abi()
                            .calls
                            .get(&(def, ordinal))
                            .ok_or_else(|| anyhow!("prepared call association absent"))?;
                        // F0007-04: a call with alternative targets could build one
                        // site twice and another never; only the loop class refuses.
                        *alternatives |= targets.len() != 1;
                        for target in targets {
                            visit(source, target.definition, seen, sites, looped, alternatives)?;
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        let def = self
            .plan
            .functions
            .iter()
            .find_map(|(def, f)| (*f == entry).then_some(*def))
            .ok_or_else(|| anyhow!("prepared entry source association absent"))?;
        let mut sites = BTreeSet::new();
        let mut looped = false;
        let mut alternatives = false;
        visit(self, def, &mut BTreeSet::new(), &mut sites, &mut looped, &mut alternatives)?;
        if !looped {
            return Ok(None);
        }
        // The site census below equals the per-invocation construction count
        // only when every reachable call has exactly one target.
        ensure!(
            !alternatives,
            "P0-S2 HELD: loop prepared class requires single-target calls"
        );
        let bound = self.r1_interpreter_bound_for_test(entry)?;
        ensure!(
            sites.len() == bound.environments,
            "P0-S2 HELD: loop prepared class construction census differs"
        );
        let mut capture_values = 0usize;
        for &site in &sites {
            let closure = self
                .closure(site)
                .ok_or_else(|| anyhow!("prepared closure absent"))?;
            ensure!(
                self.r1_copy_only_rc_layout_for_test(closure.layout).is_some(),
                "P0-S2 HELD: loop prepared class has a non-scalar destruction closure"
            );
            capture_values = capture_values
                .checked_add(closure.scalar_representations.len() + 1)
                .ok_or_else(|| anyhow!("loop prepared capture population overflow"))?;
        }
        ensure!(
            capture_values == bound.capture_values,
            "loop prepared capture population differs"
        );
        Ok(Some(sites.into_iter().collect()))
    }
    #[cfg(test)]
    fn r1_copy_only_rc_layout_for_test(&self, layout: ClosureLayoutId) -> Option<&PrivateExecutableClosure> {
        let builtins = &self.source.representations().builtins;
        self.plan.closures.values().find(|closure| {
            closure.layout == layout
                && closure.storage == crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap
                && closure.scalar_representations.iter().all(|representation| {
                    *representation == builtins.machine_i64 || *representation == builtins.boolean
                })
        })
    }
    #[cfg(test)]
    pub(super) fn compare_census_to_r1_for_test(&self, entry: LirFunctionId) {
        fn result<T: std::fmt::Debug>(value: Result<T>) -> String {
            match value { Ok(value) => format!("OK:{value:?}"), Err(error) => format!("ERR:{error}") }
        }
        assert_eq!(result(self.environment_plan_slots()), result(self.r1_environment_plan_slots_for_test()));
        assert_eq!(result(self.interpreter_bound(entry)), result(self.r1_interpreter_bound_for_test(entry)));
        assert_eq!(result(self.prepared_loop_capture_plans(entry)), result(self.r1_prepared_loop_capture_plans_for_test(entry)));
    }

    pub(crate) fn environment_plan_slots(&self) -> Result<usize> {
        environment_plan_slots_core(&self.plan)
    }

    /// Componentwise maxima cover every retained call candidate, including
    /// repeated invocations of one helper. A cycle refuses; no numeric language
    /// cap is selected. Straight-line executable bodies visit each source op once.
    pub(crate) fn interpreter_bound(
        &self,
        entry: LirFunctionId,
    ) -> Result<PrivateInterpreterBound> {
        interpreter_bound_core(&self.source.compiler_inputs(), &self.plan, entry)
    }

    pub(crate) fn closure(&self, id: ClosurePlanId) -> Option<&PrivateExecutableClosure> {
        self.plan.closures.get(&id)
    }

    #[cfg(test)]
    pub(super) fn detached_closure_plans_for_test(&self, module: &LirModule)
        -> Result<PrivateDetachedClosurePlans> {
        self.validate_module(module)?;
        detached_plans_core(module, &self.plan, &self.source.compiler_inputs())
    }

    /// Consumer check for the paper S2 one-environment class. Traverse every
    /// retained candidate without filtering by a convenient endpoint or name.
    /// General plan inference/checking and multiple construction sites stay out.
    pub(crate) fn prepared_s2_capture_plan(&self, entry: LirFunctionId) -> Result<Option<ClosurePlanId>> {
        let bound = self.interpreter_bound(entry)?;
        ensure!(bound.environments == 1, "P0-S2 HELD: prepared source plan requires one environment occurrence");
        fn visit(source: &PrivateExecutableSource, def: DefId, seen: &mut BTreeSet<DefId>, sites: &mut BTreeSet<ClosurePlanId>) -> Result<()> {
            if !seen.insert(def) { return Ok(()); }
            let function = transport(&source.source).transport().functions.get(&def)
                .ok_or_else(|| anyhow!("prepared source definition absent"))?;
            for &ordinal in function.blocks.iter().flat_map(|block| &block.instructions) {
                match &function.instructions[ordinal as usize].operation {
                    Op::MakeClosure { .. } | Op::StaticReference { .. } => {
                        sites.insert(*source.plan.construction.get(&(def,ordinal))
                            .ok_or_else(|| anyhow!("prepared construction association absent"))?);
                    }
                    Op::Call { .. } | Op::ApplyStatic { .. } => {
                        for target in source.source.abi().calls.get(&(def,ordinal))
                            .ok_or_else(|| anyhow!("prepared call association absent"))? {
                            visit(source,target.definition,seen,sites)?;
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        let def = self.plan.functions.iter().find_map(|(def,f)| (*f==entry).then_some(*def))
            .ok_or_else(|| anyhow!("prepared entry source association absent"))?;
        let mut sites=BTreeSet::new();visit(self,def,&mut BTreeSet::new(),&mut sites)?;
        ensure!(sites.len() <= 1, "P0-S2 HELD: prepared source plan has alternative construction sites");
        let site=sites.into_iter().next();
        ensure!(usize::from(site.is_some())==bound.environments,"prepared source census differs");
        if let Some(site)=site {
            let closure=self.closure(site).ok_or_else(|| anyhow!("prepared closure absent"))?;
            ensure!(closure.scalar_representations.len()==1,"P0-S2 HELD: prepared source plan requires one scalar capture");
            ensure!(self.copy_only_rc_layout(closure.layout).is_some(),"P0-S2 HELD: prepared source plan has a non-scalar destruction closure");
            ensure!(closure.scalar_representations.len()+1==bound.capture_values,"prepared capture population differs");
        }
        Ok(site)
    }

    /// L1 loop prepared class, consumer side. It applies only when the entry
    /// reaches a loop that the sequence analysis admitted; otherwise it returns
    /// `None` and S2a's fixed class above decides, unchanged. Every reachable
    /// generated construction site must be a copy-only scalar RC layout built
    /// once per invocation. Admitted loop bodies construct nothing, so the
    /// reserve bound equals the site census.
    #[cfg_attr(not(test), allow(dead_code))] // the S2 prepared route has no non-test caller yet
    pub(crate) fn prepared_loop_capture_plans(
        &self,
        entry: LirFunctionId,
    ) -> Result<Option<Vec<ClosurePlanId>>> {
        prepared_loop_capture_plans_core(&self.source.compiler_inputs(), &self.plan, entry)
    }
    pub(crate) fn closures(&self) -> impl Iterator<Item = &PrivateExecutableClosure> {
        self.plan.closures.values()
    }
    pub(crate) fn closure_for_function(
        &self,
        function: LirFunctionId,
    ) -> Option<&PrivateExecutableClosure> {
        self.plan.closures.values().find(|c| c.function == function)
    }
    pub(crate) fn roots(&self) -> &[LirFunctionId] {
        &self.plan.roots
    }
    /// L1 R7 (F0009-03): test-only access to the call association, for the
    /// loop class's single-target negative control. No production caller.
    #[cfg(test)]
    pub(crate) fn abi_mut_for_test(&mut self) -> &mut super::lir_abi::PrivateLirAbi {
        self.source.abi_mut_for_test()
    }
    pub(crate) fn has_signature(&self, id: AbiSignatureId) -> bool {
        self.plan.signatures.values().any(|actual| *actual == id)
    }
    pub(crate) fn copy_only_rc_layout(
        &self,
        layout: ClosureLayoutId,
    ) -> Option<&PrivateExecutableClosure> {
        let builtins = &self.source.representations().builtins;
        self.plan.closures.values().find(|closure| {
            closure.layout == layout
                && closure.storage == crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap
                && closure.scalar_representations.iter().all(|representation| {
                    *representation == builtins.machine_i64 || *representation == builtins.boolean
                })
        })
    }
    /// Join an actual instruction to the complete retained source population.
    /// Full source reconstruction precedes consuming the private occurrence map;
    /// matching ABI bytes or a convenient candidate never supplies this authority.
    pub(crate) fn task_call_targets(&self, module: &LirModule,
        function: &LirFunction, instruction: InstId) -> Result<Vec<LirFunctionId>> {
        self.validate_module_structure(module)?;
        let crate::lir::function::FunctionOrigin::PrivateP0S1(origin) = function.origin else {
            bail!("X1 lending caller has no private source owner");
        };
        let definition = origin.definition();
        let physical = *self.plan.functions.get(&definition)
            .ok_or_else(|| anyhow!("X1 lending caller source association absent"))?;
        ensure!(module.functions.get(physical).is_some_and(|actual| std::ptr::eq(actual, function)),
            "X1 lending instruction has a different actual owner");
        let mut matches = self.plan.task_calls.iter().filter(|((owner, _), actual)|
            *owner == definition && **actual == instruction);
        let (&key, _) = matches.next().ok_or_else(|| anyhow!("X1 lending source occurrence absent"))?;
        ensure!(matches.next().is_none(), "X1 lending source occurrence is ambiguous");
        ensure!(function.instructions.get(instruction).is_some_and(|row|
            matches!(row.operation, Instruction::CallStatic { .. } | Instruction::CallIndirect { .. })),
            "X1 lending occurrence is not its actual call");
        let candidates = self.source.abi().calls.get(&key)
            .ok_or_else(|| anyhow!("X1 lending complete candidate population absent"))?;
        ensure!(!candidates.is_empty(), "X1 lending complete candidate population is empty");
        candidates.iter().map(|candidate| self.plan.functions.get(&candidate.definition).copied()
            .ok_or_else(|| anyhow!("X1 lending candidate function association absent"))).collect()
    }

    /// Replay upstream source and the complete SCAN population, independently of stored LIR.
    /// This predicate is a storage demand, never readiness. The physical
    /// validator and prepared entry replay the whole source/module separately.
    pub(crate) fn requires_scan_frame_storage(&self) -> bool {
        !transport(&self.source).transport().scan_preparations.is_empty()
    }

    pub(crate) fn validate_scan_preparations(&self, target: &crate::compiler::target_layout::SelectedTarget) -> Result<()> {
        self.source.validate_target(target)?;
        super::scan_preparation::require_realized(transport(&self.source).transport())
    }

    /// This replays source before using the retained coordinates to authorize
    /// any frame extent. It still reaches the source/physical SCAN holds.
    pub(crate) fn check_scan_frame_slot_extents(&self, module: &LirModule, values: usize, owned: usize) -> Result<()> {
        self.source.validate_target(&module.selected_target)?;
        let population = &transport(&self.source).transport().scan_preparations;
        ensure!(self.plan.scan_slots.keys().eq(population.keys()), "SCAN physical source population differs");
        if population.is_empty() { return Ok(()); }
        let limits = self.source.source().source().source().report().limits;
        let expected = scan_requirements(transport(&self.source), limits)?;
        expected.validate(transport(&self.source), limits)?;
        ensure!(expected.demand.max_value_slots <= values && expected.demand.max_owner_atoms <= owned,
            "SCAN module-wide demands exceed secured frame maps");
        ensure!(self.plan.scan_slots == expected.plan.scan_slots && self.plan.functions == expected.plan.functions,
            "SCAN independently reconstructed physical associations differ");
        for (definition, slots) in &self.plan.scan_slots {
            let function = expected.plan.functions.get(definition).and_then(|id| module.functions.get(*id))
                .ok_or_else(|| anyhow!("SCAN physical function association absent"))?;
            scan_slots::check(function, slots)?;
            ensure!(function.values.len() <= values && function.ownership_provenance.atoms.len() <= owned,
                "SCAN physical roles exceed secured frame maps");
        }
        Ok(())
    }


    /// Reconstruct source/physical associations before exporting runtime inputs.
    /// A copied row is not admission; both existing SCAN holds remain earlier.
    #[cfg_attr(not(test), expect(dead_code, reason = "L2 runtime-owner checks are reached only by the held private prepared entrance"))]
    pub(crate) fn scan_runtime_rows(&self, module: &LirModule)
        -> Result<Vec<scan_slots::PrivateScanRuntimeRow>> {
        let values = module.functions.values().map(|f| f.values.len()).max().unwrap_or(0);
        let owned = module.functions.values().map(|f| f.ownership_provenance.atoms.len()).max().unwrap_or(0);
        self.check_scan_frame_slot_extents(module, values, owned)?;
        scan_runtime_rows_core(module, &self.plan)
    }
    #[cfg_attr(not(test), expect(dead_code, reason = "held private entrance"))]
    /// Borrow the exact complete obligations only after replaying the source.
    pub(crate) fn scan_held_obligations(&self, target: &crate::compiler::target_layout::SelectedTarget)
        -> Result<&[PrivateScanHeldProof]> {
        self.source.validate_target(target)?;
        let rows = &transport(&self.source).transport().scan_preparations;
        ensure!(rows.len() == 1, "SCAN held obligation population differs");
        Ok(rows.values().next().unwrap().held.as_slice())
    }

    pub(crate) fn validate_module(&self, module: &LirModule) -> Result<()> {
        self.validate_module_structure(module)?;
        ensure!(!self.requires_scan_frame_storage(),
            "SCAN preparation/commit HELD: native and backend routes are not admitted");
        Ok(())
    }

    /// Full source, physical and ownership correspondence without route admission.
    pub(crate) fn validate_module_structure(&self, module: &LirModule) -> Result<()> {
        // D4-E1-BEGIN direction 4 E1's B2 measurement arm, cfg(test) only: true only
        // while a B2 guard for exactly this module object is active.
        #[cfg(test)]
        if crate::lir::interpreter::validate_once_for_test::b2_replay_satisfied(module) {
            return Ok(());
        }
        // D4-E1-END
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_correspondence = G126Span::enter(G126Phase::PrivateCorrespondence);
        // G126-END optional attribution
        self.source.validate_target(&module.selected_target)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let mut _g126_pass = G126Span::enter(G126Phase::PrivateDerive);
        // G126-END optional attribution
        let (expected, plan) = derive(&self.source)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::PrivateCompare);
        // G126-END optional attribution
        // Inspect the reconstructed role coordinates against actual module
        // extents before the unchanged physical readiness refusal. This is a
        // real library consumer too, never a lint-only reference or readiness.
        if self.requires_scan_frame_storage() {
            let values = module.functions.values().map(|function| function.values.len()).max().unwrap_or(0);
            let owned = module.functions.values().map(|function| function.ownership_provenance.atoms.len()).max().unwrap_or(0);
            self.check_scan_frame_slot_extents(module, values, owned)?;
        }
        ensure!(
            self.plan == plan,
            "private executable source associations changed"
        );
        check_module_correspondence(module, &expected, &plan)
    }
}


fn check_module_correspondence(module: &LirModule, expected: &LirModule, plan: &EmissionPlan) -> Result<()> {
    ensure!(
        module.entry_point == expected.entry_point,
        "private executable entry changed"
    );
    ensure!(
        module.abi_signatures == expected.abi_signatures,
        "private executable ABI table changed"
    );
    ensure!(
        module.functions.len() == expected.functions.len(),
        "private executable function census changed"
    );
    ensure!(
        module.closure_planning.plans.is_empty() && module.closure_planning.sites.is_empty(),
        "private executable source acquired ordinary closure identities"
    );
    ensure!(
        module.closure_planning.layouts == expected.closure_planning.layouts,
        "private physical capture layouts changed"
    );
    ensure!(
        module.closure_planning.drop_plans.is_empty(),
        "private copy-only drop plan changed"
    );
    ensure!(
        module
            .closure_planning
            .drop_plan_by_layout
            .values()
            .all(Option::is_none)
            && module
                .closure_planning
                .plan_by_node
                .values()
                .all(Option::is_none)
            && module
                .closure_planning
                .frame_plans
                .values()
                .all(Option::is_none)
            && module.closure_planning.environment_schemas.is_empty()
            && module
                .closure_planning
                .schema_by_helper
                .values()
                .all(Option::is_none)
            && module
                .closure_planning
                .schema_by_plan
                .values()
                .all(Option::is_none),
        "private executable module acquired an unbound ordinary lifetime/drop schema"
    );
    ensure!(
        module.constants.is_empty()
            && module.materialized_sum_layouts.is_empty()
            && module.dictionary_layouts.is_empty(),
        "private executable module acquired an unbound executable data table"
    );
    ensure!(
        module.callable_signatures.entries.is_empty()
            && module.callable_signatures.objects.is_empty(),
        "private callable authority acquired ordinary signature IDs"
    );
    ensure!(
        module.representations.entries.len() == expected.representations.entries.len(),
        "private executable representation census changed"
    );
    let builtin_ids = |b: &crate::lir::module::BuiltinRepresentations| {
        [
            b.zero_sized,
            b.machine_i64,
            b.sum_tag,
            b.boolean,
            b.function_ref,
            b.managed_environment,
            b.borrowed_environment,
            b.static_environment,
            b.dropping_environment,
        ]
    };
    ensure!(
        builtin_ids(&module.representations.builtins)
            == builtin_ids(&expected.representations.builtins),
        "private executable builtin representation identities changed"
    );
    for (id, row) in expected.representations.entries.iter() {
        let actual = &module.representations.entries[id];
        ensure!(
            actual.kind == row.kind
                && actual.components == row.components
                && actual.aggregate == row.aggregate
                && actual.size == row.size
                && actual.alignment == row.alignment
                && actual.passing == row.passing
                && actual.ownership == row.ownership,
            "private executable representation changed"
        );
    }
    for (id, wanted) in expected.functions.iter() {
        let actual = &module.functions[id];
        let crate::lir::function::FunctionOrigin::PrivateP0S1(origin) = actual.origin else {
            bail!("private function source/callable authority changed");
        };
        ensure!(
            plan.functions.get(&origin.definition()) == Some(&id),
            "private executable definition/function association changed"
        );
        ensure!(
            actual.origin == wanted.origin
                && actual.calling_convention == wanted.calling_convention
                && actual.name == wanted.name
                && actual.semantic_signature == wanted.semantic_signature
                && actual.abi_signature == wanted.abi_signature
                && actual.provenance == wanted.provenance
                && actual.entry_block == wanted.entry_block,
            "private function source/callable authority changed"
        );
        ensure!(
            actual.blocks.len() == wanted.blocks.len()
                && actual.instructions.len() == wanted.instructions.len()
                && actual.values.len() == wanted.values.len(),
            "private executable body census changed"
        );
        for (block, row) in wanted.blocks.iter() {
            let a = &actual.blocks[block];
            ensure!(
                a.origin == row.origin
                    && a.params == row.params
                    && a.instructions == row.instructions,
                "private executable block changed"
            );
            ensure!(
                a.terminator.as_ref().map(|t| (&t.operation, &t.provenance))
                    == row
                        .terminator
                        .as_ref()
                        .map(|t| (&t.operation, &t.provenance)),
                "private executable terminator changed"
            );
        }
        for (instruction, row) in wanted.instructions.iter() {
            let a = &actual.instructions[instruction];
            ensure!(
                a.operation == row.operation
                    && a.results == row.results
                    && a.provenance == row.provenance,
                "private executable instruction changed"
            );
        }
        for (value, row) in wanted.values.iter() {
            let a = &actual.values[value];
            ensure!(
                a.representation == row.representation
                    && a.lir_type == row.lir_type
                    && a.ownership == row.ownership
                    && a.ownership_atom == row.ownership_atom
                    && a.environment_origin == row.environment_origin
                    && a.definition == row.definition
                    && a.provenance == row.provenance,
                "private executable SSA/ownership value changed"
            );
        }
        ensure!(
            actual.ownership_provenance == wanted.ownership_provenance,
            "private executable ownership acquisition/drop plan changed"
        );
    }
    Ok(())
}

pub(crate) fn lower(source: PrivateLirAbiProgram) -> Result<LirModule> {
    let target = transport(&source).target();
    source.validate_target(target)?;
    let (mut module, plan) = derive(&source)?;
    module.private_p0_s1 = Some(Box::new(PrivateExecutableSource { source, plan }));
    // The ordinary structural/SSA/ownership validators still run. Replay is an
    // additional source boundary; it does not replace their cleanup report.
    crate::lir::validator::LirValidator::validate(&module)?;
    Ok(module)
}

fn transport(source: &PrivateLirAbiProgram) -> &super::transport::PrivateTransportProgram {
    source.source().source().source().source()
}
fn scalar(
    program: &PrivateLirCompilerInputs<'_>,
    component: C,
    borrowed: bool,
) -> Result<(RepresentationId, LirType)> {
    let b = &program.representations().builtins;
    Ok(match component {
        C::I64 => (b.machine_i64, LirType::I64),
        C::Bool => (b.boolean, LirType::Bool),
        C::Function => (b.function_ref, LirType::FunctionRef),
        C::SequenceOwner => (
            program
                .abi()
                .sequence_representation
                .ok_or_else(|| anyhow!("private executable sequence representation missing"))?,
            LirType::EnvironmentRef,
        ),
        C::TaskLoan => (
            program
                .abi()
                .task_loan_representation
                .ok_or_else(|| anyhow!("private executable task-loan representation missing"))?,
            LirType::EnvironmentRef,
        ),
        C::Environment => (
            if borrowed {
                b.borrowed_environment
            } else {
                b.managed_environment
            },
            LirType::EnvironmentRef,
        ),
    })
}

fn derive(source: &PrivateLirAbiProgram) -> Result<(LirModule, EmissionPlan)> {
    derive_with_exit_fault(source, #[cfg(test)] None)
}
fn derive_with_exit_fault(
    source: &PrivateLirAbiProgram,
    #[cfg(test)] exit_fault: Option<ExitFault>,
) -> Result<(LirModule, EmissionPlan)> {
    let source_transport = transport(source);
    let program = source_transport.transport();
    super::scan_preparation::require_realized(program)?;
    derive_compiler_inputs(&source.compiler_inputs(), #[cfg(test)] exit_fault)
}

fn derive_compiler_inputs(
    source: &PrivateLirCompilerInputs<'_>,
    #[cfg(test)] exit_fault: Option<ExitFault>,
) -> Result<(LirModule, EmissionPlan)> {
    let source_transport = source.transport();
    let program = source_transport.transport();
    let mono = source_transport
        .source()
        .materialized()
        .solved()
        .source()
        .module();
    let mut module = LirModule::with_selected_target(source_transport.target().clone());
    module.representations = source.representations().clone();
    let mut plan = EmissionPlan {
        functions: BTreeMap::new(),
        signatures: BTreeMap::new(),
        closures: BTreeMap::new(),
        construction: BTreeMap::new(),
        task_calls: BTreeMap::new(),
        scan_slots: BTreeMap::new(),
        roots: Vec::new(),
        representations: install_schemas(&mut module, source, program)?,
    };
    for (&definition, function) in &program.functions {
        let declaration = &source.abi().declarations[&definition];
        let original = &mono.definitions[definition];
        let signature = module.abi_signatures.push(declaration.abi.clone());
        plan.signatures.insert(definition, signature);
        let id = module.functions.push(LirFunction::new_private_p0_s1(
            definition,
            original.name.clone(),
            declaration.abi.clone(),
            original.provenance.clone(),
            function.contract.kind == PrivateDefinitionKind::Closure,
        ));
        plan.functions.insert(definition, id);
    }
    for (&(owner, instruction), (_, helper, _)) in &source.reads().constructions {
        let schema = &source.layouts().by_helper[helper];
        let mut runtime_fields = BTreeMap::new();
        let mut fields = Vec::new();
        let mut scalar_representations = Vec::new();
        for capture in &schema.fields {
            if capture.components.is_empty() {
                continue;
            }
            ensure!(
                capture.components.len() == 1,
                "private executable capture is not one scalar"
            );
            let (representation, _) = scalar(source, capture.components[0].kind, false)?;
            let index = u16::try_from(scalar_representations.len() + 1)?;
            runtime_fields.insert(capture.ordinal, index);
            fields.push(crate::lir::types::ClosureField {
                capture: crate::lir::ids::CaptureFieldId::from_u32(u32::from(index - 1)),
                representation,
                offset: capture.components[0].offset,
                ownership: crate::lir::types::FieldOwnership::Trivial,
            });
            scalar_representations.push(representation);
        }
        let layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields,
            payload_size: schema.payload_size,
            payload_alignment: schema.payload_alignment,
        });
        let ordinal = u32::try_from(plan.closures.len())?;
        let id = ClosurePlanId::from_u32(ordinal);
        plan.closures.insert(
            id,
            PrivateExecutableClosure {
                owner,
                instruction,
                helper: *helper,
                function: plan.functions[helper],
                signature: plan.signatures[helper],
                site: ClosureSiteId::from_u32(ordinal),
                layout,
                storage: crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap,
                runtime_fields,
                scalar_representations,
            },
        );
        plan.construction.insert((owner, instruction), id);
    }
    // A retained static reference names an actual source definition. Its empty
    // immortal context is distinct from a generated Curry's copied RC payload.
    for (&owner, function) in &program.functions {
        for (ordinal, instruction) in function.instructions.iter().enumerate() {
            let Op::StaticReference { definition, .. } = &instruction.operation else {
                continue;
            };
            let instruction = u32::try_from(ordinal)?;
            let ordinal = u32::try_from(plan.closures.len())?;
            let id = ClosurePlanId::from_u32(ordinal);
            let layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
                fields: Vec::new(),
                payload_size: 0,
                payload_alignment: 1,
            });
            plan.closures.insert(
                id,
                PrivateExecutableClosure {
                    owner,
                    instruction,
                    helper: *definition,
                    function: plan.functions[definition],
                    signature: plan.signatures[definition],
                    site: ClosureSiteId::from_u32(ordinal),
                    layout,
                    storage: crate::compiler::closure_plan::EnvironmentStorageClass::Static,
                    runtime_fields: BTreeMap::new(),
                    scalar_representations: Vec::new(),
                },
            );
            plan.construction.insert((owner, instruction), id);
        }
    }
    for definition in &program.source_roots {
        plan.roots.push(plan.functions[definition]);
    }
    module.entry_point = plan.roots.first().copied();
    let mut task_calls = BTreeMap::new();
    let mut scan_slots = BTreeMap::new();
    for (&definition, function) in &program.functions {
        let id = plan.functions[&definition];
        if let Some(slots) = emit_function(source, program, function, &plan, &mut module.functions[id], &mut task_calls, #[cfg(test)] exit_fault)? {
            ensure!(scan_slots.insert(definition, slots).is_none(), "SCAN physical owner repeated");
        }
    }
    let expected_task_calls = source.abi().calls.iter().filter_map(|(key, targets)|
        targets.iter().any(|target| target.arguments.iter().any(|arg|
            arg.nominal_component == C::TaskLoan)).then_some(*key)).collect::<BTreeSet<_>>();
    ensure!(task_calls.keys().copied().collect::<BTreeSet<_>>() == expected_task_calls,
        "X1 task lending occurrence census differs from complete source calls");
    plan.task_calls = task_calls;
    ensure!(scan_slots.keys().eq(program.scan_preparations.keys()), "SCAN physical source population differs");
    plan.scan_slots = scan_slots;
    Ok((module, plan))
}

fn install_schemas(
    module: &mut LirModule,
    source: &PrivateLirCompilerInputs<'_>,
    program: &PrivateTransport,
) -> Result<Vec<RepresentationId>> {
    use crate::compiler::target_layout::align_up;
    use crate::lir::module::{
        AggregateRepresentation, RepresentationMemoryComponent, passing_mode_for_physical_arity,
    };
    let mut table = module.representations.to_builder();
    let mut ids = Vec::new();
    for row in &program.representations {
        let id = match &row.semantic {
            SemanticType::Unit => table.builtins.zero_sized,
            SemanticType::I64 => table.builtins.machine_i64,
            SemanticType::Bool => table.builtins.boolean,
            SemanticType::P0I64Sequence => source
                .abi()
                .sequence_representation
                .ok_or_else(|| anyhow!("private nominal schema missing"))?,
            SemanticType::P0I64TaskLoan => source
                .abi()
                .task_loan_representation
                .ok_or_else(|| anyhow!("private task-loan schema missing"))?,
            SemanticType::Environment(_) => table.builtins.borrowed_environment,
            SemanticType::Product(_) | SemanticType::Callable { .. } => {
                let fields: SmallVec<[RepresentationId; 4]> =
                    if matches!(row.semantic, SemanticType::Callable { .. }) {
                        smallvec![
                            table.builtins.function_ref,
                            table.builtins.managed_environment
                        ]
                    } else {
                        row.fields
                            .iter()
                            .map(|id| {
                                ids.get(*id as usize).copied().ok_or_else(|| {
                                    anyhow!("private whole schema child is not earlier")
                                })
                            })
                            .collect::<Result<_>>()?
                    };
                let mut order = (0..fields.len())
                    .filter(|i| !table.entries[fields[*i]].is_zero_sized())
                    .collect::<Vec<_>>();
                order.sort_by_key(|i| {
                    (
                        std::cmp::Reverse(table.entries[fields[*i]].alignment),
                        std::cmp::Reverse(table.entries[fields[*i]].size),
                        *i,
                    )
                });
                let mut offsets = vec![0u32; fields.len()];
                let mut size = 0u32;
                let mut alignment = 1u32;
                for ordinal in order {
                    let field = &table.entries[fields[ordinal]];
                    size = align_up(size, field.alignment)?;
                    offsets[ordinal] = size;
                    size = size
                        .checked_add(align_up(field.size, field.alignment)?)
                        .ok_or_else(|| anyhow!("private shared schema size overflow"))?;
                    alignment = alignment.max(field.alignment);
                }
                size = align_up(size, alignment)?;
                let mut memory = Vec::new();
                let mut components = SmallVec::new();
                let mut ranges = SmallVec::new();
                for (ordinal, &field) in fields.iter().enumerate() {
                    let child = &table.entries[field];
                    let start = components.len();
                    components.extend_from_slice(&child.components);
                    ranges.push(start..components.len());
                    if let Some(aggregate) = &child.aggregate {
                        for component in &aggregate.memory {
                            let mut path = smallvec![u16::try_from(ordinal)?];
                            path.extend_from_slice(&component.path);
                            memory.push(RepresentationMemoryComponent {
                                path,
                                representation: component.representation,
                                ty: component.ty,
                                offset: offsets[ordinal].checked_add(component.offset).ok_or_else(
                                    || anyhow!("private shared schema offset overflow"),
                                )?,
                                alignment: component.alignment,
                            });
                        }
                    } else if !child.is_zero_sized() {
                        ensure!(
                            child.components.len() == 1,
                            "private shared scalar schema is not one component"
                        );
                        memory.push(RepresentationMemoryComponent {
                            path: smallvec![u16::try_from(ordinal)?],
                            representation: field,
                            ty: child.components[0],
                            offset: offsets[ordinal],
                            alignment: child.alignment,
                        });
                    }
                }
                // Derive shared physical ownership from the actual whole field
                // representations, including borrowed hidden environments and
                // managed callable contexts. Nominal sequence ownership alone
                // does not describe these additional physical obligations.
                let ownership = fields.iter().try_fold(
                    OwnershipClass::Trivial,
                    |current, field| -> Result<OwnershipClass> {
                        let field = table
                            .entries
                            .get(*field)
                            .ok_or_else(|| anyhow!("private whole field representation missing"))?;
                        Ok(match (current, field.ownership) {
                            (_, OwnershipClass::Managed) => OwnershipClass::Managed,
                            (OwnershipClass::Trivial, OwnershipClass::BorrowableReference) => {
                                OwnershipClass::BorrowableReference
                            }
                            (current, _) => current,
                        })
                    },
                )?;
                let passing = passing_mode_for_physical_arity(components.len());
                table.entries.push(Representation {
                    kind: RepresentationKind::PLAIN,
                    components,
                    aggregate: Some(AggregateRepresentation {
                        fields,
                        logical_field_ranges: Some(ranges),
                        memory,
                    }),
                    size,
                    alignment,
                    passing,
                    ownership,
                })
            }
            _ => bail!("private executable whole schema is outside S1"),
        };
        ids.push(id);
    }
    module.representations = table.freeze()?;
    Ok(ids)
}

#[path = "scan_slots.rs"]
mod scan_slots;

type Bundle = SmallVec<[ValueId; 4]>;
struct Body<'a, 'b> {
    builder: LirFunctionBuilder<'a>,
    block: BlockId,
    program: &'b PrivateLirCompilerInputs<'b>,
    values: BTreeMap<PrivateValueId, Bundle>,
    owners: BTreeMap<OwnershipAtomId, ValueId>,
    consumed: BTreeSet<OwnershipAtomId>,
}
impl Body<'_, '_> {
    fn bundle(&self, id: PrivateValueId) -> Result<Bundle> {
        self.bundle_in(self.block, id)
    }
    /// F-1: the bundle as code in `block` names it, each owner by its holder.
    fn bundle_in(&self, block: BlockId, id: PrivateValueId) -> Result<Bundle> {
        let mut bundle = self
            .values
            .get(&id)
            .cloned()
            .ok_or_else(|| anyhow!("private executable SSA operand has no actual definition"))?;
        for value in &mut bundle {
            *value = self.holder(block, *value);
        }
        Ok(bundle)
    }
    /// F-1: the value holding `value`'s owned atom in `block`. An owner carried
    /// into `block` is held by its identity parameter there (`carry_into`), the
    /// only owned parameter of `block` with that atom: code in the block names
    /// it, never the dominating original, because an owning edge transfer moves
    /// the atom to the parameter (scan_transfer.rs). Any other value holds
    /// itself. The parameters are the record; nothing else is kept.
    fn holder(&self, block: BlockId, value: ValueId) -> ValueId {
        let function = self.builder.function();
        let data = &function.values[value];
        match data.ownership_atom.expand() {
            Some(atom) if matches!(data.ownership, ValueOwnership::Owned { .. }) => function.blocks[block]
                .params
                .iter()
                .copied()
                .find(|param| {
                    let param = &function.values[*param];
                    matches!(param.ownership, ValueOwnership::Owned { .. })
                        && param.ownership_atom.expand() == Some(atom)
                })
                .unwrap_or(value),
            _ => value,
        }
    }
    /// F-1: the SSA value holding `atom` in the current block.
    fn owner(&self, atom: OwnershipAtomId) -> Option<ValueId> {
        self.owners.get(&atom).map(|value| self.holder(self.block, *value))
    }
    fn append(
        &mut self,
        instruction: Instruction,
        shape: &[(RepresentationId, LirType)],
        anchor: &SourceAnchor,
    ) -> Bundle {
        let representations = shape.iter().map(|x| x.0).collect::<Vec<_>>();
        let types = shape.iter().map(|x| x.1).collect::<Vec<_>>();
        let values = self.builder.append_instruction(
            self.block,
            instruction,
            &representations,
            &types,
            anchor.clone(),
        );
        values.into_iter().collect()
    }
    fn owned(&mut self, value: ValueId, source: OwnershipAtomSource, origin: OwnedOrigin) {
        let representation = self.builder.function().values[value].representation;
        let atom = self
            .builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(representation, source);
        let data = &mut self.builder.function_mut().values[value];
        data.ownership = ValueOwnership::Owned { origin };
        data.ownership_atom = Some(atom).into();
        if data.lir_type == LirType::EnvironmentRef
            && !self.program.representations().entries[representation]
                .kind
                .is_p0_i64_sequence()
        {
            data.environment_origin = Some(EnvironmentOrigin::RcHeap);
        }
        self.builder
            .function_mut()
            .ownership_provenance
            .record_bundle(smallvec![value], representation, Some(atom));
        self.owners.insert(atom, value);
    }
    fn consume(&mut self, value: ValueId) -> Result<()> {
        let atom = self.builder.function().values[value]
            .ownership_atom
            .expand()
            .ok_or_else(|| anyhow!("private consuming call operand has no owned atom"))?;
        ensure!(
            matches!(
                self.builder.function().ownership_provenance.atoms[atom].origin,
                OwnershipAtomOrigin::Owned { .. }
            ),
            "private consuming call cannot promote a loan"
        );
        ensure!(
            self.consumed.insert(atom),
            "private executable owner consumed twice"
        );
        Ok(())
    }
    fn read(
        &mut self,
        binding: &PrivateCaptureReadBinding,
        plan: &EmissionPlan,
        anchor: &SourceAnchor,
    ) -> Result<Bundle> {
        Ok(match &binding.read {
            PrivateCaptureRead::Elided => smallvec![],
            PrivateCaptureRead::Value {
                value, component, ..
            } => smallvec![
                *self
                    .bundle(*value)?
                    .get(*component as usize)
                    .ok_or_else(|| anyhow!("private physical capture source component missing"))?
            ],
            PrivateCaptureRead::Environment {
                helper,
                entry,
                environment_component,
                capture_ordinal,
                ..
            } => {
                let environment = self.bundle(*entry)?[*environment_component as usize];
                let closure = plan
                    .closures
                    .values()
                    .find(|c| c.helper == *helper)
                    .ok_or_else(|| anyhow!("private capture helper physical schema missing"))?;
                let capture = *closure
                    .runtime_fields
                    .get(capture_ordinal)
                    .ok_or_else(|| anyhow!("private physical capture field missing"))?;
                let component = if binding.semantic == SemanticType::Bool {
                    C::Bool
                } else {
                    C::I64
                };
                self.append(
                    Instruction::LoadCapture {
                        environment,
                        capture,
                    },
                    &[scalar(self.program, component, false)?],
                    anchor,
                )
            }
        })
    }
    fn borrowed_argument(
        &mut self,
        value: ValueId,
        representation: RepresentationId,
        anchor: &SourceAnchor,
    ) -> Result<ValueId> {
        if self.builder.function().values[value].representation == representation {
            return Ok(value);
        }
        let old_representation = self.builder.function().values[value].representation;
        let old = &self.builder.function().values[value];
        ensure!(
            old.lir_type == LirType::EnvironmentRef,
            "private borrowed ABI conversion is not an environment"
        );
        let atom = old
            .ownership_atom
            .expand()
            .ok_or_else(|| anyhow!("private hidden environment lacks lifetime authority"))?;
        let (root, parent) = match self.builder.function().ownership_provenance.atoms[atom].origin {
            OwnershipAtomOrigin::Owned { .. } => (BorrowRoot::OwnedAtom(atom), None),
            OwnershipAtomOrigin::Borrowed { region } => (
                self.builder.function().ownership_provenance.regions[region].root,
                Some(region),
            ),
            OwnershipAtomOrigin::ImmortalStatic => (BorrowRoot::ImmortalStatic, None),
        };
        let source = self
            .builder
            .function_mut()
            .ownership_provenance
            .record_bundle(smallvec![value], old_representation, Some(atom));
        let result = self.append(
            Instruction::BorrowProjection { value },
            &[(representation, LirType::EnvironmentRef)],
            anchor,
        )[0];
        let borrowed = self
            .builder
            .function_mut()
            .ownership_provenance
            .create_projection_borrowed_atom(representation, root, parent, source, 0);
        let data = &mut self.builder.function_mut().values[result];
        data.ownership_atom = Some(borrowed).into();
        data.ownership = ValueOwnership::Borrowed {
            source: crate::lir::types::BorrowSource::Projection,
        };
        Ok(result)
    }
}

fn emit_function(
    source: &PrivateLirCompilerInputs<'_>,
    transport: &PrivateTransport,
    function: &PrivateFunction,
    plan: &EmissionPlan,
    output: &mut LirFunction,
    task_calls: &mut BTreeMap<(DefId, u32), InstId>,
    #[cfg(test)] exit_fault: Option<ExitFault>,
) -> Result<Option<scan_slots::PrivateScanPhysicalSlots>> {
    let execution = super::scan_preparation::execution_function(transport,function)?;
    let function = execution.as_ref();
    // J-1 admits only scalar acyclic joins outside the existing loop profile.
    let looped = loop_definition(source, function.definition);
    let acyclic = !looped && function.blocks.len() > 1;
    if acyclic {
        admit_acyclic_scalar_joins(transport, function)?;
    }
    if looped {
        admit_loop_frames(source, transport, function)?;
    }
    let private_block = &function.blocks[0];
    ensure!(
        private_block.parameter == Some(function.entry),
        "private executable entry lost its exact parameter"
    );
    let order = private_order(function)?;
    let mut builder = LirFunctionBuilder::new(output);
    let blocks = function
        .blocks
        .iter()
        .map(|_| builder.create_block())
        .collect::<Vec<_>>();
    let block = blocks[0];
    builder.set_entry_block(block)?;
    let anchor = builder.function().provenance.clone();
    let mut body = Body {
        builder,
        block,
        program: source,
        values: BTreeMap::new(),
        owners: BTreeMap::new(),
        consumed: BTreeSet::new(),
    };
    let abi = body.builder.function().abi_signature.clone();
    let mut entry = Bundle::new();
    for (index, parameter) in abi.params.iter().enumerate() {
        let value = body.builder.append_block_parameter(
            block,
            parameter.representation,
            parameter.ty,
            anchor.clone(),
        );
        match parameter.ownership {
            ParameterOwnership::Trivial => {}
            ParameterOwnership::Borrowed => {
                body.builder
                    .annotate_declared_borrowed_entry_parameter(block, index)?;
            }
            ParameterOwnership::Consumed => body.owned(
                value,
                OwnershipAtomSource::Parameter(u16::try_from(index)?),
                OwnedOrigin::Parameter(u16::try_from(index)?),
            ),
        }
        entry.push(value);
    }
    body.values.insert(function.entry, entry);
    let task_loop = source.report().task_loops.iter()
        .find(|plan| plan.definition == function.definition);
    let task_lane = task_loop.map(|plan| {
        let entry_component = component_of(transport, function.contract.input_representation, &plan.entry_path)?;
        body.values[&function.entry].get(entry_component).copied()
            .ok_or_else(|| anyhow!("X1 task entry lane is absent"))
    }).transpose()?;
    // L1 join parameters: one LIR parameter per representation component, in
    // path order. An owned sequence component is an owned phi; its incoming
    // edges are recorded as each predecessor terminator is emitted, so a phi
    // never takes a first-field bundle summary (C47-5). Environments, callables
    // and task loans cannot cross a loop edge in the first profile (C47-6).
    let mut phis = BTreeMap::new();
    // Keys remain complete logical component coordinates. Only the destination
    // ABI/edge position uses the retained physical component map.
    let mut retained = BTreeMap::new();
    for (index, private) in function.blocks.iter().enumerate().skip(1) {
        let Some(parameter) = private.parameter else {
            continue;
        };
        let target = blocks[index];
        let row = &transport.representations
            [function.values[parameter.0 as usize].representation as usize];
        let mut values = Bundle::new();
        for (component, kind) in row.components.iter().enumerate() {
            if *kind == C::TaskLoan {
                let plan = task_loop.ok_or_else(|| anyhow!("X1 join task lacks source admission"))?;
                ensure!(u32::try_from(index)? == plan.region.header
                    && component == component_of(transport, function.values[parameter.0 as usize].representation, &plan.path)?,
                    "X1 join task is not the declared invariant header component");
                values.push(task_lane.ok_or_else(|| anyhow!("X1 task entry value is missing"))?);
                continue;
            }
            ensure!(
                matches!(kind, C::I64 | C::Bool | C::SequenceOwner),
                "private loop join carries an environment, callable or task loan"
            );
            let (representation, ty) = scalar(source, *kind, false)?;
            retained.insert((u32::try_from(index)?, component),
                body.builder.function().blocks[target].params.len());
            let value =
                body.builder
                    .append_block_parameter(target, representation, ty, anchor.clone());
            if *kind == C::SequenceOwner {
                let phi = OwnershipPhiId::from_u32(u32::try_from(
                    body.builder.function().ownership_provenance.phis.len(),
                )?);
                let atom = body
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_owned_phi(representation, SmallVec::new());
                let data = &mut body.builder.function_mut().values[value];
                data.ownership = ValueOwnership::Owned {
                    origin: OwnedOrigin::Retain,
                };
                data.ownership_atom = Some(atom).into();
                body.builder
                    .function_mut()
                    .ownership_provenance
                    .record_bundle(smallvec![value], representation, Some(atom));
                body.owners.insert(atom, value);
                phis.insert((u32::try_from(index)?, component), (phi, atom));
            }
            values.push(value);
        }
        body.values.insert(parameter, values);
    }
    let dominators = private_immediate_dominators(function, &order)?;
    let mut consumed_after = BTreeMap::new();
    // L1 R8 (Stop 2): the shared ownership validator transfers owners only
    // explicitly. After every CFG edge the live owned atoms must be exactly the
    // destination's owned parameters (ownership_validator.rs
    // transfer_semantic_ownership_edge). Each live owner that no loop phi
    // receives is carried by an identity parameter keeping its atom, which
    // needs no edge action (derive_ownership_edge_actions). The defining block
    // of each owner decides where it is live.
    let mut atom_block: BTreeMap<OwnershipAtomId, u32> =
        body.owners.keys().map(|atom| (*atom, 0)).collect();
    for (&(index, _), &(_, atom)) in &phis {
        atom_block.insert(atom, index);
    }
    let mut carries: BTreeMap<u32, Vec<OwnershipAtomId>> = BTreeMap::new();
    for &private in &order {
        body.block = blocks[private as usize];
        // A branch consumes only on its own paths: each block starts from its
        // immediate dominator's custody, never from a sibling branch's.
        if private != 0 {
            body.consumed = consumed_after
                .get(&dominators[&private])
                .cloned()
                .ok_or_else(|| anyhow!("private block emitted before its dominator"))?;
        }
        emit_block(source, transport, function, plan, &mut body, private, task_calls)?;
        for atom in body.owners.keys() {
            atom_block.entry(*atom).or_insert(private);
        }
        match &function.blocks[private as usize].terminator {
            Some(PrivateTerminator::Return(value)) => {
                let returned = body.bundle(*value)?;
                let escaped = returned
                    .iter()
                    .filter_map(|value| {
                        body.builder.function().values[*value]
                            .ownership_atom
                            .expand()
                    })
                    .collect::<BTreeSet<_>>();
                let releases = body
                    .owners
                    .iter()
                    .rev()
                    .filter_map(|(atom, value)| {
                        let data = &body.builder.function().values[*value];
                        (!body.consumed.contains(atom)
                            && !escaped.contains(atom)
                            && !source.representations().entries[data.representation]
                                .kind
                                .is_p0_i64_sequence())
                        .then(|| body.holder(body.block, *value))
                    })
                    .collect::<Vec<_>>();
                ensure!(
                    releases.is_empty() || !looped,
                    "private loop function releases a managed environment outside the first loop profile"
                );
                for value in releases {
                    body.append(Instruction::Release { value }, &[], &anchor);
                    body.consume(value)?;
                }
                body.builder.terminate(
                    body.block,
                    Terminator::Return { values: returned },
                    anchor.clone(),
                )?;
            }
            Some(PrivateTerminator::Jump { target, value }) => {
                ensure!(looped || acyclic, "private executable straight-line function has no return");
                let mut args = body.bundle(*value)?;
                let edge = CfgEdgeId {
                    source: body.block,
                    successor_ordinal: 0,
                };
                for (component, &argument) in args.iter().enumerate() {
                    let Some(&(phi, result_phi)) = phis.get(&(*target, component)) else {
                        continue;
                    };
                    let source_atom = body.builder.function().values[argument]
                        .ownership_atom
                        .expand()
                        .ok_or_else(|| anyhow!("private loop owner transfer has no owned atom"))?;
                    body.consume(argument)?;
                    let destination_parameter = u16::try_from(*retained.get(&(*target, component))
                        .ok_or_else(|| anyhow!("X1 owner component has no retained position"))?)?;
                    let provenance = &mut body.builder.function_mut().ownership_provenance;
                    provenance.phis[phi].incoming.push(OwnershipPhiIncoming {
                        edge,
                        atom: source_atom,
                    });
                    provenance.phis[phi].incoming.sort_by_key(|incoming| incoming.edge);
                    provenance
                        .record_edge_action(
                            edge,
                            blocks[*target as usize],
                            EdgeOwnershipAction::MoveOwnedIntoPhi {
                                source_atom,
                                result_phi,
                                destination_parameter,
                            },
                        )
                        .map_err(|error| anyhow!("private loop edge ownership refused: {error}"))?;
                }
                if let Some(parameter) = function.blocks[*target as usize].parameter {
                    let row = &transport.representations[function.values[parameter.0 as usize].representation as usize];
                    ensure!(args.len() == row.components.len(), "X1 transfer lost its complete logical components");
                    args = args.into_iter().enumerate().filter_map(|(component, value)|
                        retained.contains_key(&(*target,component)).then_some(value)).collect();
                }
                #[cfg(test)]
                if exit_fault == Some(ExitFault::UntransferredOwner)
                    && function.loop_exit_origins.iter().any(|origin| origin.block == private)
                {
                    if let Some(write) = function.blocks[private as usize].instructions.iter()
                        .map(|ordinal| &function.instructions[*ordinal as usize])
                        .find(|instruction| matches!(instruction.operation, Op::Store { operation: P::Write, .. }))
                    {
                        let predecessor = body.bundle(write.inputs[0])?[0];
                        let atom = body.builder.function().values[predecessor].ownership_atom.expand()
                            .ok_or_else(|| anyhow!("exit test predecessor has no atom"))?;
                        ensure!(body.consumed.remove(&atom), "exit test predecessor was not consumed");
                    }
                }
                #[cfg(test)]
                if exit_fault == Some(ExitFault::IdentityMismatch)
                    && !phis.keys().any(|(block, _)| block == target)
                {
                    if let Some(previous) = carries.get_mut(target) { previous.pop(); }
                }
                // L1 R8 (Stop 2): every owner still live after the phi moves.
                let live = live_owned_after(&body, &atom_block, &dominators, private)?;
                args.extend(carry_into(
                    &mut body, &mut carries, &phis, &blocks, *target, &live, &anchor,
                )?);
                body.builder.terminate(
                    body.block,
                    Terminator::Jump {
                        target: blocks[*target as usize],
                        args,
                    },
                    anchor.clone(),
                )?;
            }
            Some(PrivateTerminator::Branch {
                condition,
                then_block,
                else_block,
            }) => {
                ensure!(looped || acyclic, "private executable straight-line function has no return");
                let condition = body.bundle(*condition)?;
                ensure!(
                    condition.len() == 1,
                    "private branch condition is not one Bool component"
                );
                // L1 R8 (Stop 2): both arms receive every live owner.
                let live = live_owned_after(&body, &atom_block, &dominators, private)?;
                if acyclic {
                    ensure!(live.is_empty(), "private executable CFG ownership joins/stack frame plans remain unfinished");
                }
                let then_args = carry_into(
                    &mut body, &mut carries, &phis, &blocks, *then_block, &live, &anchor,
                )?;
                let else_args = carry_into(
                    &mut body, &mut carries, &phis, &blocks, *else_block, &live, &anchor,
                )?;
                body.builder.terminate(
                    body.block,
                    Terminator::Branch {
                        condition: condition[0],
                        then_target: blocks[*then_block as usize],
                        then_args,
                        else_target: blocks[*else_block as usize],
                        else_args,
                    },
                    anchor.clone(),
                )?;
            }
            None => bail!("private executable straight-line function has no return"),
        }
        consumed_after.insert(private, body.consumed.clone());
    }
    let scan_slots = check_scan_emission(transport,function,&blocks,&body)?;
    if looped {
        check_loop_correspondence(
            source,
            transport,
            function,
            &blocks,
            &phis,
            &retained,
            body.builder.function(),
        )?;
        #[cfg(test)]
        if let Some(fault) = exit_fault {
            mutate_exit_for_test(function, &blocks, &phis, body.builder.function_mut(), fault)?;
        }
        check_loop_exit_correspondence(source, transport, function, &blocks, &phis,
            &body, body.builder.function())?;
    }
    Ok(scan_slots)
}

/// L1 R8: whether private block `dominator` dominates `block` (reflexive),
/// walking the immediate-dominator tree up to the entry.
fn dominates(dominators: &BTreeMap<u32, u32>, dominator: u32, mut block: u32) -> bool {
    loop {
        if block == dominator {
            return true;
        }
        match dominators.get(&block) {
            Some(&parent) if parent != block => block = parent,
            _ => return false,
        }
    }
}

/// L1 R8 (Stop 2): the owned atoms live at the end of `block`: defined in a
/// dominating block and not consumed on this path (the dominator-scoped
/// `consumed` set), in atom order.
fn live_owned_after(
    body: &Body<'_, '_>,
    atom_block: &BTreeMap<OwnershipAtomId, u32>,
    dominators: &BTreeMap<u32, u32>,
    block: u32,
) -> Result<Vec<OwnershipAtomId>> {
    let mut live = Vec::new();
    for atom in body.owners.keys() {
        let origin = *atom_block
            .get(atom)
            .ok_or_else(|| anyhow!("private loop owner has no defining block"))?;
        if !body.consumed.contains(atom) && dominates(dominators, origin, block) {
            live.push(*atom);
        }
    }
    Ok(live)
}

/// L1 R8 (Stop 2): the identity-carried owners of one successor. They are
/// created on its first incoming edge, with the same atoms, after any private
/// join components; every later edge must carry exactly the same owners. A
/// loop header or exit join takes owners only through its phis, so any other
/// live owner there refuses.
fn carry_into(
    body: &mut Body<'_, '_>,
    carries: &mut BTreeMap<u32, Vec<OwnershipAtomId>>,
    phis: &BTreeMap<(u32, usize), (OwnershipPhiId, OwnershipAtomId)>,
    blocks: &[BlockId],
    target: u32,
    live: &[OwnershipAtomId],
    anchor: &SourceAnchor,
) -> Result<Bundle> {
    if phis.keys().any(|(block, _)| *block == target) {
        ensure!(
            live.is_empty(),
            "private loop edge leaves an owner outside its loop transfer"
        );
        return Ok(Bundle::new());
    }
    if let Some(existing) = carries.get(&target) {
        ensure!(
            existing.as_slice() == live,
            "private loop join receives different owners on its incoming edges"
        );
    } else {
        for &atom in live {
            let original = *body
                .owners
                .get(&atom)
                .ok_or_else(|| anyhow!("private carried owner has no SSA value"))?;
            let data = &body.builder.function().values[original];
            let (representation, ty, environment_origin) =
                (data.representation, data.lir_type, data.environment_origin);
            let value = body.builder.append_block_parameter(
                blocks[target as usize],
                representation,
                ty,
                anchor.clone(),
            );
            let carried = &mut body.builder.function_mut().values[value];
            carried.ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            };
            carried.ownership_atom = Some(atom).into();
            carried.environment_origin = environment_origin;
            body.builder
                .function_mut()
                .ownership_provenance
                .record_bundle(smallvec![value], representation, Some(atom));
        }
        carries.insert(target, live.to_vec());
    }
    // F-1: each edge passes the source block's own holder of the owner.
    live.iter()
        .map(|atom| {
            body.owner(*atom)
                .ok_or_else(|| anyhow!("private carried owner has no SSA value"))
        })
        .collect()
}

/// L1: bind semantic latest-generation/header/backedge records, then every
/// emitted owned phi (including exit joins) to exact source arguments/actions.
/// The path-level root log is many-to-one; it is not a numeric runtime generation
/// equality or a machine-stack/spill qualification.
fn check_loop_correspondence(
    source: &PrivateLirCompilerInputs<'_>,
    transport: &PrivateTransport,
    function: &PrivateFunction,
    blocks: &[BlockId],
    phis: &BTreeMap<(u32, usize), (OwnershipPhiId, OwnershipAtomId)>,
    retained: &BTreeMap<(u32, usize), usize>,
    emitted: &LirFunction,
) -> Result<()> {
    let order = private_order(function)?;
    let dominators = private_immediate_dominators(function, &order)?;
    let mut semantic: BTreeMap<(u32, usize), BTreeSet<BlockId>> = BTreeMap::new();
    let mut headers = BTreeSet::new();
    for edge in source.report()
        .loop_edges
        .iter()
        .filter(|edge| edge.definition == function.definition)
    {
        ensure!(matches!(&function.blocks[edge.block as usize].terminator,
            Some(PrivateTerminator::Jump { target, .. }) if *target == edge.header),
            "private loop semantic edge does not name its exact jump");
        ensure!(edge.backedge == dominates(&dominators, edge.header, edge.block),
            "private loop backedge flag differs from the exact CFG dominance");
        ensure!(edge.carried.values().all(|ticket| ticket.loan.is_none()
            && edge.live.get(&ticket.root) == Some(&ticket.generation)),
            "private loop carried ticket is not the latest loan-free generation");
        headers.insert(edge.header);
        let parameter = function.blocks[edge.header as usize]
            .parameter
            .ok_or_else(|| anyhow!("private loop header lacks its state"))?;
        let representation = function.values[parameter.0 as usize].representation;
        for path in edge.carried.keys() {
            let component = component_of(transport, representation, path)?;
            semantic
                .entry((edge.header, component))
                .or_default()
                .insert(blocks[edge.block as usize]);
        }
    }
    for ((header, component), sources) in &semantic {
        let (phi, _) = phis.get(&(*header, *component)).ok_or_else(|| {
            anyhow!("private loop physical ownership plan lacks a carried slot")
        })?;
        let physical = emitted.ownership_provenance.phis[*phi]
            .incoming
            .iter()
            .map(|incoming| incoming.edge.source)
            .collect::<BTreeSet<_>>();
        ensure!(
            physical == *sources,
            "private loop physical ownership plan differs from the semantic loop edges"
        );
    }
    // Index all edges once without inspecting arguments. Vectors retain the
    // original block/successor order and every action, including duplicates.
    let mut incoming_edges: BTreeMap<BlockId, Vec<(CfgEdgeId, &[ValueId])>> = BTreeMap::new();
    for (source_block, block) in emitted.blocks.iter() {
        match block.terminator.as_ref().map(|t| &t.operation) {
            Some(Terminator::Jump { target, args }) => {
                incoming_edges.entry(*target).or_default().push((
                    CfgEdgeId { source: source_block, successor_ordinal: 0 }, args));
            }
            Some(Terminator::Branch { then_target, then_args, else_target, else_args, .. }) => {
                incoming_edges.entry(*then_target).or_default().push((
                    CfgEdgeId { source: source_block, successor_ordinal: 0 }, then_args));
                incoming_edges.entry(*else_target).or_default().push((
                    CfgEdgeId { source: source_block, successor_ordinal: 1 }, else_args));
            }
            _ => {}
        }
    }
    let mut phi_actions: BTreeMap<(CfgEdgeId, BlockId, usize), Vec<&EdgeOwnershipAction>> = BTreeMap::new();
    for plan in &emitted.ownership_provenance.edge_plans {
        for action in &plan.actions {
            if let EdgeOwnershipAction::MoveOwnedIntoPhi { destination_parameter, .. } = action {
                phi_actions.entry((plan.edge, plan.destination, usize::from(*destination_parameter)))
                    .or_default().push(action);
            }
        }
    }
    // No path is sampled: enumerate all emitted predecessors of every owned
    // header/exit phi, including selected successor ordinals and source atoms.
    for (&(target, component), &(phi_id, result_atom)) in phis {
        // X1 keeps schema components distinct from the actual parameter slots:
        // a task-loan header lane is omitted, while exit bundles stay complete.
        let source_component = component;
        let component = *retained.get(&(target, source_component))
            .ok_or_else(|| anyhow!("X1 correspondence lost a retained owner position"))?;
        let destination = blocks[target as usize];
        let phi = &emitted.ownership_provenance.phis[phi_id];
        ensure!(phi.result == result_atom, "private loop phi result atom differs");
        let mut expected = BTreeSet::new();
        for &(edge, args) in incoming_edges.get(&destination).into_iter().flatten() {
            let argument = *args.get(component).ok_or_else(|| anyhow!("private loop phi argument absent"))?;
            let source_atom = emitted.values[argument].ownership_atom.expand()
                .ok_or_else(|| anyhow!("private loop phi source atom absent"))?;
            ensure!(expected.insert((edge, source_atom)), "private loop phi edge repeats");
            let actions = phi_actions.get(&(edge, destination, component))
                .map(Vec::as_slice).unwrap_or(&[]);
            ensure!(actions.len() == 1 && *actions[0] == EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom, result_phi: result_atom, destination_parameter: u16::try_from(component)? },
                "private loop phi exact ownership edge action differs");
        }
        let actual: BTreeSet<_> = phi.incoming.iter().map(|incoming| (incoming.edge, incoming.atom)).collect();
        ensure!(!expected.is_empty() && actual == expected && phi.incoming.len() == expected.len(),
            "private loop header/exit phi latest source arguments differ");
        let expected = u16::try_from(*retained.get(&(target,source_component))
            .ok_or_else(|| anyhow!("X1 correspondence lost a retained owner position"))?)?;
        let atom = emitted.ownership_provenance.phis[phi_id].result;
        for incoming in &emitted.ownership_provenance.phis[phi_id].incoming {
            ensure!(emitted.ownership_provenance.edge_plans.iter().any(|plan|
                plan.edge == incoming.edge && plan.destination == blocks[target as usize]
                    && plan.actions.iter().any(|action| matches!(action,
                        EdgeOwnershipAction::MoveOwnedIntoPhi { source_atom, result_phi, destination_parameter }
                        if *source_atom == incoming.atom && *result_phi == atom && *destination_parameter == expected))),
                "X1 physical owner action differs from its retained component position");
        }
    }
    for (block, component) in phis.keys() {
        ensure!(
            !headers.contains(block) || semantic.contains_key(&(*block, *component)),
            "private loop header phi carries a slot the sequence analysis did not"
        );
    }
    if let Some(plan) = source.report().task_loops.iter()
        .find(|plan| plan.definition == function.definition) {
        let physical = crate::lir::task_loop::physical_region(emitted)?;
        ensure!(physical == plan.region, "X1 physical step region differs from the semantic region");
    }
    Ok(())
}

/// Source-bound, many-to-one exit witness check, before successful commitment.
/// Scalar positions are compared by actual source value, including equal-width
/// I64 lanes. Owned positions additionally bind current tickets, phis and actions.
fn check_loop_exit_correspondence(
    source: &PrivateLirCompilerInputs<'_>,
    transport: &PrivateTransport,
    function: &PrivateFunction,
    blocks: &[BlockId],
    phis: &BTreeMap<(u32, usize), (OwnershipPhiId, OwnershipAtomId)>,
    body: &Body<'_, '_>,
    emitted: &LirFunction,
) -> Result<()> {
    let records = &source.report().exit_transfers;
    let mut normalized = BTreeMap::new();
    let mut incoming: BTreeMap<(u32, usize), BTreeMap<CfgEdgeId, OwnershipAtomId>> = BTreeMap::new();
    let mut exits = BTreeSet::new();
    for origin in &function.loop_exit_origins {
        ensure!(origin.definition == function.definition, "private physical exit declaration differs");
        exits.insert(origin.exit);
        let matches = records.iter().filter(|record| record.origin == *origin).collect::<Vec<_>>();
        ensure!(!matches.is_empty(), "private physical exit lacks a semantic transfer");
        for record in matches {
            ensure!(record.active_loans.is_empty(), "private physical exit keeps a loan");
            ensure!(record.returned.values().all(|ticket| ticket.loan.is_none()
                && record.live.get(&ticket.root) == Some(&ticket.generation)),
                "private physical exit ticket is borrowed or stale");
            ensure!(record.returned.values().map(|ticket| ticket.root.clone()).collect::<BTreeSet<_>>()
                == record.live.keys().cloned().collect::<BTreeSet<_>>(),
                "private physical exit has an untransferred obligation");
            let association = (&record.returned, &record.live, &record.locations);
            if let Some(previous) = normalized.insert(origin.block, association) {
                ensure!(previous == association, "private semantic paths disagree on an exit transfer");
            }
            let source_block = blocks[origin.block as usize];
            let bundle = body.values.get(&origin.value)
                .ok_or_else(|| anyhow!("private physical exit has no source bundle"))?;
            let row = &transport.representations[origin.result_representation as usize];
            let destination = blocks[origin.exit as usize];
            let Some(Terminator::Jump { target, args }) = emitted.blocks[source_block]
                .terminator.as_ref().map(|terminator| &terminator.operation) else {
                bail!("private physical exit is not its actual Jump");
            };
            // F-1: compared as the exit block names it, each owner by its holder.
            ensure!(*target == destination && args.len() == bundle.len()
                && args.iter().zip(bundle).all(|(arg, value)| *arg == body.holder(source_block, *value))
                && args.len() == row.components.len()
                && emitted.blocks[destination].params.len() == row.components.len(),
                "private physical exit result components differ from source packing");
            let edge = CfgEdgeId { source: source_block, successor_ordinal: 0 };
            let mut actions = Vec::new();
            for (component, kind) in row.components.iter().enumerate() {
                let (representation, ty) = scalar(source, *kind, false)?;
                let argument = emitted.values[args[component]].representation;
                let parameter = emitted.blocks[destination].params[component];
                ensure!(argument == representation && emitted.values[args[component]].lir_type == ty
                    && emitted.values[parameter].representation == representation
                    && emitted.values[parameter].lir_type == ty,
                    "private physical exit component representation differs");
                if *kind != C::SequenceOwner { continue; }
                let (path, ticket) = record.returned.iter().find(|(path, _)|
                    component_of(transport, origin.result_representation, path).ok() == Some(component))
                    .ok_or_else(|| anyhow!("private physical exit owned slot has no semantic ticket"))?;
                let location = record.locations.get(&ticket.root)
                    .ok_or_else(|| anyhow!("private physical exit owner location absent"))?;
                ensure!(location.value == origin.value && &location.field == path
                    && location.component as usize == component
                    && transport.storage_layouts[origin.result_representation as usize]
                        .component_offsets.get(component) == Some(&location.byte_offset),
                    "private physical exit owner location differs from its result field");
                let atom = emitted.values[args[component]].ownership_atom.expand()
                    .ok_or_else(|| anyhow!("private physical exit owner atom absent"))?;
                let (phi, result_phi) = phis.get(&(origin.exit, component))
                    .ok_or_else(|| anyhow!("private physical exit owned phi absent"))?;
                ensure!(emitted.ownership_provenance.phis[*phi].result == *result_phi
                    && emitted.values[parameter].ownership_atom.expand() == Some(*result_phi),
                    "private physical exit phi result differs from its destination slot");
                if let Some(previous) = incoming.entry((origin.exit, component)).or_default().insert(edge, atom) {
                    ensure!(previous == atom, "private physical exit source atom differs between paths");
                }
                actions.push(EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: atom, result_phi: *result_phi,
                    destination_parameter: u16::try_from(component)?,
                });
            }
            let plans = emitted.ownership_provenance.edge_plans.iter().filter(|plan| plan.edge == edge).collect::<Vec<_>>();
            if actions.is_empty() {
                ensure!(plans.is_empty() || (plans.len() == 1 && plans[0].destination == destination
                    && plans[0].actions.is_empty()), "private scalar exit has unexpected ownership actions");
            } else {
                ensure!(plans.len() == 1 && plans[0].destination == destination && plans[0].actions == actions,
                    "private physical exit ownership actions differ from semantic transfer");
            }
        }
    }
    ensure!(records.iter().filter(|record| record.origin.definition == function.definition)
        .all(|record| function.loop_exit_origins.contains(&record.origin)),
        "private semantic exit names an unmatched source origin");
    for ((exit, component), expected) in &incoming {
        let (phi, _) = phis[&(*exit, *component)];
        let actual = &emitted.ownership_provenance.phis[phi].incoming;
        let actual_set = actual.iter().map(|item| (item.edge, item.atom)).collect::<BTreeMap<_, _>>();
        ensure!(actual.len() == actual_set.len() && actual_set == *expected,
            "private physical exit phi incoming edges differ from semantic transfers");
    }
    for (block, component) in phis.keys() {
        ensure!(!exits.contains(block) || incoming.contains_key(&(*block, *component)),
            "private physical exit phi has no semantic owned field");
    }
    Ok(())
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExitFault {
    MissingIncoming, ExtraIncoming, WrongAtom, WrongSlot, WrongPhi,
    MissingAction, WrongComponent, DuplicatePlan, UntransferredOwner, IdentityMismatch,
}
#[cfg(test)]
pub(super) fn emit_with_exit_fault_for_test(module: &LirModule, fault: ExitFault) -> Result<()> {
    let source = module.private_p0_s1.as_ref().ok_or_else(|| anyhow!("exit test source absent"))?;
    source.source.validate_target(&module.selected_target)?;
    derive_with_exit_fault(&source.source, Some(fault))?;
    Ok(())
}
#[cfg(test)]
fn mutate_exit_for_test(
    function: &PrivateFunction, blocks: &[BlockId],
    phis: &BTreeMap<(u32, usize), (OwnershipPhiId, OwnershipAtomId)>,
    emitted: &mut LirFunction, fault: ExitFault,
) -> Result<()> {
    let Some(origin) = function.loop_exit_origins.iter().find(|origin|
        phis.keys().any(|(block, _)| *block == origin.exit)) else { return Ok(()); };
    let (&(_, component), &(phi, result)) = phis.iter().find(|((block, _), _)| *block == origin.exit).unwrap();
    let edge = CfgEdgeId { source: blocks[origin.block as usize], successor_ordinal: 0 };
    let index = emitted.ownership_provenance.phis[phi].incoming.iter().position(|item| item.edge == edge).unwrap();
    let alternate = *phis.iter().find(|((block, _), _)| *block == origin.header).unwrap().1;
    match fault {
        ExitFault::MissingIncoming => { emitted.ownership_provenance.phis[phi].incoming.remove(index); }
        ExitFault::ExtraIncoming => {
            let item = emitted.ownership_provenance.phis[phi].incoming[index];
            emitted.ownership_provenance.phis[phi].incoming.push(item);
        }
        ExitFault::WrongAtom => emitted.ownership_provenance.phis[phi].incoming[index].atom = alternate.1,
        ExitFault::WrongPhi => emitted.ownership_provenance.phis[phi].result = alternate.1,
        ExitFault::WrongComponent => {
            if let Terminator::Jump { args, .. } = &mut emitted.blocks[edge.source].terminator.as_mut().unwrap().operation {
                args.swap(component + 1, component + 2);
            }
        }
        ExitFault::WrongSlot | ExitFault::MissingAction | ExitFault::DuplicatePlan => {
            let plan = emitted.ownership_provenance.edge_plans.iter_mut().find(|plan| plan.edge == edge).unwrap();
            if fault == ExitFault::MissingAction { plan.actions.clear(); }
            else if fault == ExitFault::WrongSlot {
                let source_atom = emitted.ownership_provenance.phis[phi].incoming[index].atom;
                plan.actions[0] = EdgeOwnershipAction::MoveOwnedIntoPhi { source_atom, result_phi: result,
                    destination_parameter: u16::try_from(component + 1)? };
            } else { let duplicate = plan.clone(); emitted.ownership_provenance.edge_plans.push(duplicate); }
        }
        ExitFault::UntransferredOwner | ExitFault::IdentityMismatch => {}
    }
    Ok(())
}

/// The first physical component of a logical field path inside a complete
/// private representation (the owner-location rule of sequence analysis).
fn component_of(transport: &PrivateTransport, representation: u32, path: &[u16]) -> Result<usize> {
    let mut representation = representation;
    let mut component = 0usize;
    for &ordinal in path {
        let row = transport
            .representations
            .get(representation as usize)
            .ok_or_else(|| anyhow!("private loop slot representation missing"))?;
        component = component
            .checked_add(
                row.ranges
                    .get(usize::from(ordinal))
                    .ok_or_else(|| anyhow!("private loop slot range missing"))?
                    .start as usize,
            )
            .ok_or_else(|| anyhow!("private loop slot component overflow"))?;
        representation = *row
            .fields
            .get(usize::from(ordinal))
            .ok_or_else(|| anyhow!("private loop slot field missing"))?;
    }
    Ok(component)
}

/// The former straight-line instruction body, applied to one private block.
fn emit_block(
    source: &PrivateLirCompilerInputs<'_>,
    transport: &PrivateTransport,
    function: &PrivateFunction,
    plan: &EmissionPlan,
    body: &mut Body<'_, '_>,
    private: u32,
    task_calls: &mut BTreeMap<(DefId, u32), InstId>,
) -> Result<()> {
    for &ordinal in &function.blocks[private as usize].instructions {
        let instruction = &function.instructions[ordinal as usize];
        let mono = source.transport()
            .source()
            .materialized()
            .solved()
            .source()
            .module();
        let anchor = mono.graph.provenance[instruction.node].clone();
        let components = &transport.representations
            [function.values[instruction.result.0 as usize].representation as usize]
            .components;
        let shape = components
            .iter()
            .map(|c| scalar(source, *c, false))
            .collect::<Result<Vec<_>>>()?;
        let result = match &instruction.operation {
            Op::Unit => smallvec![],
            Op::Constant(value) => {
                body.append(Instruction::IConst { value: *value }, &shape, &anchor)
            }
            Op::Product => {
                let mut values = Bundle::new();
                for input in &instruction.inputs {
                    values.extend(body.bundle(*input)?);
                }
                values
            }
            Op::LogicalField(field) => {
                if let Some(binding) = source
                    .reads()
                    .projections
                    .get(&(function.definition, ordinal))
                {
                    body.read(binding, plan, &anchor)?
                } else {
                    let input = instruction.inputs[0];
                    let row = &transport.representations
                        [function.values[input.0 as usize].representation as usize];
                    if matches!(row.semantic, SemanticType::Environment(_)) {
                        ensure!(
                            row.components.as_slice() == [C::Environment]
                                && components.as_slice() == [C::Environment],
                            "private virtual environment projection needs a bound scalar body read"
                        );
                        let result = body.bundle(input)?;
                        body.values.insert(instruction.result, result);
                        continue;
                    }
                    let range = row
                        .ranges
                        .get(*field as usize)
                        .ok_or_else(|| anyhow!("private executable whole field range missing"))?;
                    body.bundle(input)?[range.start as usize..range.end as usize]
                        .iter()
                        .copied()
                        .collect()
                }
            }
            Op::Core(primitive) => {
                let mut inputs = Bundle::new();
                for input in &instruction.inputs {
                    inputs.extend(body.bundle(*input)?);
                }
                body.append(core(*primitive, &inputs)?, &shape, &anchor)
            }
            Op::Store {
                operation,
                contract,
            } => {
                if let Some(field) = operation.field() {
                    let input = instruction.inputs[0];
                    let values = body.bundle(input)?;
                    let schema = plan.representations[contract.input_representation as usize];
                    let selected = contract
                        .selected
                        .as_ref()
                        .ok_or_else(|| anyhow!("private complete selector field missing"))?;
                    let range =
                        selected.components.start as usize..selected.components.end as usize;
                    let field_atoms: SmallVec<[_; 4]> = values
                        .iter()
                        .map(|v| body.builder.function().values[*v].ownership_atom)
                        .collect();
                    let whole_atom = field_atoms.iter().find_map(|atom| atom.expand());
                    let whole = body
                        .builder
                        .function_mut()
                        .ownership_provenance
                        .record_bundle_with_field_atoms(
                            values.clone(),
                            schema,
                            whole_atom,
                            field_atoms,
                        );
                    let taking = matches!(operation, P::TakeField0 | P::TakeField1);
                    let selected_values = values
                        .get(range.clone())
                        .ok_or_else(|| anyhow!("private selector whole source range missing"))?;
                    let owner = if taking {
                        // W2-T (owner record 2026-10-13, "Start W2 + X1"): one whole
                        // component keeps its exact rule. A field of several
                        // components holds exactly one owned leaf, an owner or an
                        // arena borrow, and that leaf's root owner is consumed; its
                        // loan leaves are borrowed below and its scalars copied.
                        let (position, atom) = if selected_values.len() == 1 {
                            (
                                0,
                                body.builder.function().values[selected_values[0]]
                                    .ownership_atom
                                    .expand()
                                    .ok_or_else(|| {
                                        anyhow!("private selected owner has no lifetime atom")
                                    })?,
                            )
                        } else {
                            let lir = body.builder.function();
                            let mut owned = None;
                            let mut loan = false;
                            for (position, value) in selected_values.iter().enumerate() {
                                let Some(atom) = lir.values[*value].ownership_atom.expand() else {
                                    continue;
                                };
                                // The validator's leaf classes: a loan is rooted at
                                // a task import or an external parameter.
                                match lir.ownership_provenance.atoms[atom].origin {
                                    OwnershipAtomOrigin::Borrowed { region }
                                        if matches!(
                                            lir.ownership_provenance.regions[region].root,
                                            BorrowRoot::P0TaskImport { .. }
                                                | BorrowRoot::ExternalParameter { .. }
                                        ) =>
                                    {
                                        loan = true;
                                    }
                                    _ => {
                                        ensure!(
                                            owned.replace((position, atom)).is_none(),
                                            "private take requires one nominal owner"
                                        );
                                    }
                                }
                            }
                            match owned {
                                Some(owned) => owned,
                                None if loan => bail!("private take cannot promote an external loan"),
                                None => bail!("private take requires one nominal owner"),
                            }
                        };
                        let root = match body.builder.function().ownership_provenance.atoms[atom]
                            .origin
                        {
                            OwnershipAtomOrigin::Owned { .. } => atom,
                            OwnershipAtomOrigin::Borrowed { region } => {
                                match body.builder.function().ownership_provenance.regions[region]
                                    .root
                                {
                                    BorrowRoot::OwnedAtom(root) => root,
                                    _ => bail!("private take cannot promote an external loan"),
                                }
                            }
                            _ => bail!("private take cannot promote static authority"),
                        };
                        Some((
                            position,
                            body.owner(root).ok_or_else(|| {
                                anyhow!("private take has no original owner SSA value")
                            })?,
                        ))
                    } else {
                        None
                    };
                    let selected_shape = selected_values
                        .iter()
                        .map(|v| {
                            let data = &body.builder.function().values[*v];
                            (data.representation, data.lir_type)
                        })
                        .collect::<Vec<_>>();
                    let result = body.append(
                        Instruction::P0Project {
                            source: whole,
                            schema,
                            primitive: *operation,
                            field,
                            values: selected_values.iter().copied().collect(),
                            owner: owner.map(|(_, owner)| owner),
                        },
                        &selected_shape,
                        &anchor,
                    );
                    if let Some((position, owner)) = owner {
                        body.consume(owner)?;
                        body.owned(
                            result[position],
                            OwnershipAtomSource::CallResult,
                            OwnedOrigin::CallResult,
                        );
                    }
                    // W2-B/W2-T: every other non-trivial component is borrowed:
                    // all of them for a borrowing projection, the loan leaves of a
                    // taken W2 field. A taken whole component has none left.
                    let taken = owner.map(|(position, _)| position);
                    for (offset, (&input, &output)) in
                        selected_values.iter().zip(&result).enumerate()
                    {
                        if taken == Some(offset) {
                            continue;
                        }
                        let data = &body.builder.function().values[input];
                        if source.representations().entries[data.representation].ownership
                            == OwnershipClass::Trivial
                        {
                            continue;
                        }
                        let representation = data.representation;
                        let atom = data.ownership_atom.expand().ok_or_else(|| {
                            anyhow!("private selected loan lacks an owner atom")
                        })?;
                        let (root, parent) =
                            match body.builder.function().ownership_provenance.atoms[atom]
                                .origin
                            {
                                OwnershipAtomOrigin::Owned { .. } => {
                                    (BorrowRoot::OwnedAtom(atom), None)
                                }
                                OwnershipAtomOrigin::Borrowed { region } => (
                                    body.builder.function().ownership_provenance.regions
                                        [region]
                                        .root,
                                    Some(region),
                                ),
                                OwnershipAtomOrigin::ImmortalStatic => {
                                    (BorrowRoot::ImmortalStatic, None)
                                }
                            };
                        // L1 R8 (Stop 1): the P0 projection rule binds each
                        // borrow to its own source bundle and component
                        // (validator.rs validate_p0_project). The
                        // canonicalizing helper would reuse a repeated
                        // component's first region, so a second borrow of the
                        // same field named another bundle. Exact origin here.
                        let borrowed = body
                            .builder
                            .function_mut()
                            .ownership_provenance
                            .create_borrowed_atom(
                                representation,
                                root,
                                parent,
                                crate::lir::provenance::BorrowOrigin::Projection {
                                    source: whole,
                                    component: u16::try_from(range.start + offset)?,
                                },
                            );
                        let out = &mut body.builder.function_mut().values[output];
                        out.ownership = ValueOwnership::Borrowed {
                            source: crate::lir::types::BorrowSource::Projection,
                        };
                        out.ownership_atom = Some(borrowed).into();
                    }
                    body.values.insert(instruction.result, result);
                    continue;
                }
                if let Some(indexed) = s2a_operation(*operation) {
                    // S2a: the retained whole argument product supplies the
                    // exact lanes {slot}, {sequence, index} or
                    // {owner, {index, value}}. No lane is recovered by shape.
                    use crate::lir::types::P0S2Operation as Q;
                    let operands = body.bundle(instruction.inputs[0])?;
                    let arity = match indexed {
                        Q::Import => 1,
                        Q::Read | Q::ReadTask => 2,
                        Q::Write => 3,
                    };
                    ensure!(
                        operands.len() == arity,
                        "private S2a store operand census differs"
                    );
                    let result = body.append(
                        Instruction::P0S2 {
                            operation: indexed,
                            operands: operands.clone(),
                        },
                        &shape,
                        &anchor,
                    );
                    if indexed == Q::Write {
                        // The commit consumes the exact predecessor owner.
                        body.consume(operands[0])?;
                    }
                    if indexed == Q::Write {
                        body.owned(
                            result[0],
                            OwnershipAtomSource::CallResult,
                            OwnedOrigin::CallResult,
                        );
                    }
                    if indexed == Q::Import {
                        let value = result[0];
                        let crate::lir::function::ValueDefinition::InstructionResult { instruction: import, index: 0 }
                            = &body.builder.function().values[value].definition else {
                            bail!("S2a import lost its exact instruction-result association");
                        };
                        let import = *import;
                        let function = body.builder.function_mut();
                        let region = function.ownership_provenance.regions.push(
                            crate::lir::provenance::BorrowRegion {
                                root: BorrowRoot::P0TaskImport { instruction: import },
                                parent: None.into(),
                                origin: crate::lir::provenance::BorrowOrigin::P0TaskImport { instruction: import },
                            }
                        );
                        let atom = function.ownership_provenance.create_borrowed_atom_for_region(shape[0].0, region);
                        function.values[value].ownership = ValueOwnership::Borrowed { source: crate::lir::types::BorrowSource::Projection };
                        function.values[value].ownership_atom = Some(atom).into();
                    }
                    ensure!(
                        result.len() == components.len(),
                        "private executable whole result width differs"
                    );
                    body.values.insert(instruction.result, result);
                    continue;
                }
                let input = body.bundle(instruction.inputs[0])?;
                ensure!(input.len() == 1, "private scalar store input arity differs");
                let operation = match operation {
                    P::NewZero => crate::lir::types::P0S1Operation::NewZero,
                    P::Length => crate::lir::types::P0S1Operation::Length,
                    P::Drop => crate::lir::types::P0S1Operation::Drop,
                    _ => bail!("private store operation unsupported"),
                };
                let result = body.append(
                    Instruction::P0S1 {
                        operation,
                        input: input[0],
                    },
                    &shape,
                    &anchor,
                );
                if operation == crate::lir::types::P0S1Operation::NewZero {
                    body.owned(
                        result[0],
                        OwnershipAtomSource::CallResult,
                        OwnedOrigin::CallResult,
                    );
                }
                if operation == crate::lir::types::P0S1Operation::Drop {
                    body.consume(input[0])?;
                }
                result
            }
            Op::MakeClosure { .. } => {
                let id = plan.construction[&(function.definition, ordinal)];
                let closure = &plan.closures[&id];
                let code = body.append(
                    Instruction::FunctionRef {
                        function: closure.function,
                    },
                    &[scalar(source, C::Function, false)?],
                    &anchor,
                )[0];
                let mut captures = smallvec![code];
                for binding in
                    &source.reads().constructions[&(function.definition, ordinal)].2
                {
                    captures.extend(body.read(binding, plan, &anchor)?);
                }
                let environment = body.append(
                    Instruction::MakeEnvironment { plan: id, captures },
                    &[scalar(source, C::Environment, false)?],
                    &anchor,
                )[0];
                body.owned(
                    environment,
                    OwnershipAtomSource::HeapEnvironment(id),
                    OwnedOrigin::HeapEnvironment(id),
                );
                body.builder
                    .set_environment_origin(environment, Some(EnvironmentOrigin::RcHeap));
                smallvec![code, environment]
            }
            Op::Call { .. } | Op::ApplyStatic { .. } => {
                let targets = &source.abi().calls[&(function.definition, ordinal)];
                let first = targets
                    .first()
                    .ok_or_else(|| anyhow!("private actual call target missing"))?;
                ensure!(
                    targets.iter().all(|t| t.abi == first.abi
                        && source.abi().declarations[&t.definition].input_semantic_bytes
                            == source.abi().declarations[&first.definition].input_semantic_bytes
                        && source.abi().declarations[&t.definition].result_semantic_bytes
                            == source.abi().declarations[&first.definition].result_semantic_bytes),
                    "private call candidates disagree on complete semantic ABI"
                );
                let mut args = SmallVec::new();
                for (operand, expected) in first.arguments.iter().zip(&first.abi.params) {
                    let mut value = body.bundle(operand.value)?[operand.component as usize];
                    if expected.ownership == ParameterOwnership::Borrowed {
                        value = body.borrowed_argument(value, expected.representation, &anchor)?;
                    }
                    if expected.ownership == ParameterOwnership::Consumed {
                        body.consume(value)?;
                    }
                    args.push(value);
                }
                let bound_static = matches!(&instruction.operation, Op::Call { static_target: Some(definition), .. } if *definition == first.definition);
                let call = if bound_static {
                    ensure!(
                        targets.len() == 1,
                        "private bound static call has ambiguous actual targets"
                    );
                    Instruction::CallStatic {
                        function: plan.functions[&first.definition],
                        args,
                    }
                } else if let Some(callee) = &first.callee {
                    Instruction::CallIndirect {
                        callee: body.bundle(callee.value)?[callee.component as usize],
                        signature: plan.signatures[&first.definition],
                        arguments: args,
                    }
                } else {
                    Instruction::CallStatic {
                        function: plan.functions[&first.definition],
                        args,
                    }
                };
                let physical_call = InstId::from_u32(u32::try_from(body.builder.function().instructions.len())?);
                let result = body.append(call, &shape, &anchor);
                if first.arguments.iter().any(|arg| arg.nominal_component == C::TaskLoan) {
                    ensure!(body.builder.function().instructions.get(physical_call).is_some_and(|row|
                        matches!(row.operation, Instruction::CallStatic { .. } | Instruction::CallIndirect { .. })),
                        "X1 task call lost its actual emitted instruction");
                    ensure!(task_calls.insert((function.definition, ordinal), physical_call).is_none(),
                        "X1 task call occurrence was emitted twice");
                }
                for (&value, returned) in result.iter().zip(&first.abi.returns) {
                    if returned.ownership == ResultOwnership::Produced {
                        body.owned(
                            value,
                            OwnershipAtomSource::CallResult,
                            OwnedOrigin::CallResult,
                        );
                    }
                }
                result
            }
            Op::StaticReference { definition, .. } => {
                let id = plan.construction[&(function.definition, ordinal)];
                let closure = &plan.closures[&id];
                ensure!(
                    closure.helper == *definition,
                    "private static reference target changed"
                );
                let code = body.append(
                    Instruction::FunctionRef {
                        function: closure.function,
                    },
                    &[scalar(source, C::Function, false)?],
                    &anchor,
                )[0];
                let environment = body.append(
                    Instruction::MakeEnvironment {
                        plan: id,
                        captures: smallvec![code],
                    },
                    &[scalar(source, C::Environment, false)?],
                    &anchor,
                )[0];
                let atom = body
                    .builder
                    .function()
                    .ownership_provenance
                    .immortal_static();
                let data = &mut body.builder.function_mut().values[environment];
                data.ownership = ValueOwnership::Static;
                data.ownership_atom = Some(atom).into();
                data.environment_origin = Some(EnvironmentOrigin::ImmortalStatic);
                smallvec![code, environment]
            }
        };
        ensure!(
            result.len() == components.len(),
            "private executable whole result width differs"
        );
        body.values.insert(instruction.result, result);
    }
    Ok(())
}

/// Reverse postorder of a private CFG from its entry. The sequence analysis has
/// already admitted only reducible loops; every block is reachable.
/// J-1 (contract section 2.2b): pure scalar instructions and scalar joins on
/// an acyclic CFG. Reused by emission and the reserve walk; no construction or
/// call can consume reserve. Native and prepared-S2 have explicit HELD guards.
fn admit_acyclic_scalar_joins(
    transport: &PrivateTransport,
    function: &PrivateFunction,
) -> Result<()> {
    ensure!(
        function.instructions.iter().all(|i| matches!(
            i.operation,
            Op::Unit | Op::Constant(_) | Op::Product | Op::LogicalField(_) | Op::Core(_)
        )),
        "private executable CFG ownership joins/stack frame plans remain unfinished"
    );
    let order = private_order(function)?;
    let rank: BTreeMap<u32, usize> = order.iter().enumerate().map(|(r, b)| (*b, r)).collect();
    for (block, data) in function.blocks.iter().enumerate() {
        let successors = match &data.terminator {
            Some(PrivateTerminator::Jump { target, .. }) => vec![*target],
            Some(PrivateTerminator::Branch {
                then_block,
                else_block,
                ..
            }) => vec![*then_block, *else_block],
            Some(PrivateTerminator::Return(_)) | None => vec![],
        };
        for target in successors {
            ensure!(
                rank[&target] > rank[&(block as u32)],
                "private executable CFG ownership joins/stack frame plans remain unfinished"
            );
        }
    }
    for block in function.blocks.iter().skip(1) {
        let Some(parameter) = block.parameter else {
            continue;
        };
        let row = &transport.representations
            [function.values[parameter.0 as usize].representation as usize];
        ensure!(
            row.components.iter().all(|k| matches!(k, C::I64 | C::Bool)),
            "private executable CFG ownership joins/stack frame plans remain unfinished"
        );
    }
    Ok(())
}

fn private_order(function: &PrivateFunction) -> Result<Vec<u32>> {
    let successors = |block: usize| -> Vec<u32> {
        match &function.blocks[block].terminator {
            Some(PrivateTerminator::Jump { target, .. }) => vec![*target],
            Some(PrivateTerminator::Branch {
                then_block,
                else_block,
                ..
            }) => vec![*then_block, *else_block],
            Some(PrivateTerminator::Return(_)) | None => vec![],
        }
    };
    let mut seen = vec![false; function.blocks.len()];
    let mut post = Vec::with_capacity(function.blocks.len());
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some(top) = stack.last_mut() {
        let (block, cursor) = *top;
        if let Some(&next) = successors(block).get(cursor) {
            top.1 += 1;
            let next = next as usize;
            ensure!(next < seen.len(), "private executable block target missing");
            if !seen[next] {
                seen[next] = true;
                stack.push((next, 0));
            }
        } else {
            post.push(u32::try_from(block)?);
            stack.pop();
        }
    }
    ensure!(
        post.len() == function.blocks.len(),
        "private executable CFG has an unreachable block"
    );
    post.reverse();
    Ok(post)
}

/// Immediate dominators over a reverse postorder (iterative dominator sets;
/// the closest strict dominator is the one with the largest dominator set).
fn private_immediate_dominators(
    function: &PrivateFunction,
    order: &[u32],
) -> Result<BTreeMap<u32, u32>> {
    let mut predecessors: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (block, data) in function.blocks.iter().enumerate() {
        let next = match &data.terminator {
            Some(PrivateTerminator::Jump { target, .. }) => vec![*target],
            Some(PrivateTerminator::Branch {
                then_block,
                else_block,
                ..
            }) => vec![*then_block, *else_block],
            Some(PrivateTerminator::Return(_)) | None => vec![],
        };
        for target in next {
            predecessors
                .entry(target)
                .or_default()
                .push(u32::try_from(block)?);
        }
    }
    let all: BTreeSet<u32> = order.iter().copied().collect();
    let mut sets: BTreeMap<u32, BTreeSet<u32>> = order
        .iter()
        .map(|&block| {
            (
                block,
                if block == 0 {
                    BTreeSet::from([0])
                } else {
                    all.clone()
                },
            )
        })
        .collect();
    loop {
        let mut changed = false;
        for &block in order.iter().filter(|&&block| block != 0) {
            let mut common: Option<BTreeSet<u32>> = None;
            for pred in predecessors.get(&block).into_iter().flatten() {
                let incoming = &sets[pred];
                common = Some(match common {
                    None => incoming.clone(),
                    Some(common) => common.intersection(incoming).copied().collect(),
                });
            }
            let mut next = common.unwrap_or_default();
            next.insert(block);
            if next != sets[&block] {
                sets.insert(block, next);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut result = BTreeMap::new();
    for (&block, dominators) in &sets {
        if block == 0 {
            continue;
        }
        let closest = dominators
            .iter()
            .filter(|&&dominator| dominator != block)
            .max_by_key(|&&dominator| sets[&dominator].len())
            .copied()
            .ok_or_else(|| anyhow!("private block has no immediate dominator"))?;
        result.insert(block, closest);
    }
    Ok(result)
}

/// L1 frame admission (the L1 first-profile frame, F-2: contract section 2.2
/// without its optional task loan, which X1 adds in L2; G04, F0008-02), the
/// gate before any loop is emitted: each loop header's state carries at least
/// one I64 (F0008-01), with I64/Bool scalars beside it, and either exactly one
/// exclusive arena (section 2.2) or, as an S-1 scalar loop (section 2.2a), no
/// arena, no task loan and no S2 operation in the loop function. A two-arena
/// frame refuses here; the sequence analysis stays analysis-only for it.
/// Carried loans refuse in the sequence analysis, sums in transport, and
/// callables, environments and task loans also at the join guard. A05 (no
/// evolving state) is not enforced.
fn admit_loop_frames(
    source: &PrivateLirCompilerInputs<'_>,
    transport: &PrivateTransport,
    function: &PrivateFunction,
) -> Result<()> {
    let headers = source.report()
        .loop_edges
        .iter()
        .filter(|edge| edge.definition == function.definition)
        .map(|edge| edge.header)
        .collect::<BTreeSet<_>>();
    for &header in &headers {
        let parameter = function.blocks[header as usize]
            .parameter
            .ok_or_else(|| anyhow!("private loop header lacks its state"))?;
        let row = &transport.representations
            [function.values[parameter.0 as usize].representation as usize];
        let arenas = row
            .components
            .iter()
            .filter(|kind| **kind == C::SequenceOwner)
            .count();
        let tasks = row.components.iter().filter(|kind| **kind == C::TaskLoan).count();
        let plan = source.report().task_loops.iter()
            .find(|plan| plan.definition == function.definition && plan.region.header == header);
        ensure!(tasks == usize::from(plan.is_some()), "X1 frame task census differs from its source admission");
        if let Some(plan) = plan {
            ensure!(row.components.get(component_of(transport,
                function.values[parameter.0 as usize].representation, &plan.path)?) == Some(&C::TaskLoan),
                "X1 frame task is at a different logical path");
        }
        ensure!(
            row.components.iter().any(|kind| *kind == C::I64)
                && row
                    .components
                    .iter()
                    .all(|kind| matches!(kind, C::I64 | C::Bool | C::SequenceOwner | C::TaskLoan)),
            "private loop frame admission requires scalar state with at least one I64"
        );
        if arenas == 0 {
            // S-1 (contract section 2.2a): a scalar frame carries no task loan,
            // and its loop function performs no S2 operation.
            ensure!(tasks == 0, "private S-1 scalar loop frame carries a task loan");
            ensure!(
                !performs_s2_operation(function),
                "private S-1 scalar loop performs an S2 operation"
            );
        } else {
            ensure!(
                arenas == 1,
                "private loop frame admission requires at most one exclusive arena"
            );
        }
    }
    // G07 (R6, stated admission): a loop function joins at its loop headers,
    // their explicitly source-bound exit joins and, for a value-position
    // `if` (Demo 1's F-2 indices), at a join whose value is scalar only. An
    // arena through a value-position join stays HELD until X6.
    for (index, block) in function.blocks.iter().enumerate().skip(1) {
        let index = u32::try_from(index)?;
        let Some(parameter) = block.parameter else {
            continue;
        };
        if headers.contains(&index)
            || function.loop_exit_origins.iter().any(|origin| origin.exit == index)
        {
            continue;
        }
        let row = &transport.representations
            [function.values[parameter.0 as usize].representation as usize];
        ensure!(
            row.components
                .iter()
                .all(|kind| matches!(kind, C::I64 | C::Bool)),
            "private loop function value join carrying an arena is HELD (value-position if, X6)"
        );
    }
    Ok(())
}

/// S-1 (contract section 2.2a): whether a function performs an S2 operation.
/// `p0_field` binds to a P0-S1 field borrow, so only S2a's READ, WRITE, import
/// and task READ count: the set that routes a program to the dedicated S2
/// entrance (`interpreter_bound_core`).
fn performs_s2_operation(function: &PrivateFunction) -> bool {
    function.blocks.iter().flat_map(|block| &block.instructions).any(|&ordinal| {
        matches!(
            function.instructions.get(ordinal as usize).map(|instruction| &instruction.operation),
            Some(Op::Store { operation: P::Read | P::Write | P::Import | P::ReadTask, .. })
        )
    })
}

/// S-1 (contract section 2.2a): whether a loop definition's header state
/// carries no arena. The prepared-S2 class and native L1 stay HELD for it.
fn scalar_loop_definition(
    source: &PrivateLirCompilerInputs<'_>,
    transport: &PrivateTransport,
    function: &PrivateFunction,
) -> Result<bool> {
    for edge in source
        .report()
        .loop_edges
        .iter()
        .filter(|edge| edge.definition == function.definition)
    {
        let parameter = function.blocks[edge.header as usize]
            .parameter
            .ok_or_else(|| anyhow!("private loop header lacks its state"))?;
        let row = &transport.representations
            [function.values[parameter.0 as usize].representation as usize];
        if !row.components.iter().any(|kind| *kind == C::SequenceOwner) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// L1: the sequence analysis recorded a loop transfer in this definition.
fn loop_definition(source: &PrivateLirCompilerInputs<'_>, definition: DefId) -> bool {
    source.report()
        .loop_edges
        .iter()
        .any(|edge| edge.definition == definition)
}

/// The S2a private source operations and their typed LIR store family. S1
/// operations keep their unary P0-S1 instruction.
fn s2a_operation(operation: P) -> Option<crate::lir::types::P0S2Operation> {
    use crate::lir::types::P0S2Operation as Q;
    match operation {
        P::Read => Some(Q::Read),
        P::Write => Some(Q::Write),
        P::Import => Some(Q::Import),
        P::ReadTask => Some(Q::ReadTask),
        P::NewZero
        | P::Length
        | P::Drop
        | P::BorrowField0
        | P::BorrowField1
        | P::TakeField0
        | P::TakeField1 => None,
    }
}

fn core(primitive: crate::pcg::primitive::PrimitiveId, inputs: &[ValueId]) -> Result<Instruction> {
    use crate::pcg::primitive::PrimitiveId as K;
    ensure!(
        inputs.len() == primitive.semantic_arity(),
        "private executable core physical arity differs"
    );
    let lhs = inputs[0];
    Ok(match primitive {
        K::I64NegChecked => Instruction::INegChecked { value: lhs },
        K::I64NegWrapping => Instruction::INegWrapping { value: lhs },
        K::I64NegSaturating => Instruction::INegSaturating { value: lhs },
        _ => {
            ensure!(
                inputs.len() == 2,
                "private non-integer unary primitive is not admitted"
            );
            let rhs = inputs[1];
            match primitive {
                K::I64AddChecked => Instruction::IAddChecked { lhs, rhs },
                K::I64AddWrapping => Instruction::IAddWrapping { lhs, rhs },
                K::I64AddSaturating => Instruction::IAddSaturating { lhs, rhs },
                K::I64SubChecked => Instruction::ISubChecked { lhs, rhs },
                K::I64SubWrapping => Instruction::ISubWrapping { lhs, rhs },
                K::I64SubSaturating => Instruction::ISubSaturating { lhs, rhs },
                K::I64MulChecked => Instruction::IMulChecked { lhs, rhs },
                K::I64MulWrapping => Instruction::IMulWrapping { lhs, rhs },
                K::I64MulSaturating => Instruction::IMulSaturating { lhs, rhs },
                K::I64DivChecked => Instruction::IDivChecked { lhs, rhs },
                K::I64ModChecked => Instruction::IModChecked { lhs, rhs },
                K::I64ShiftLeftChecked => Instruction::IShiftLeftChecked {
                    value: lhs,
                    count: rhs,
                },
                K::I64ShiftRightChecked => Instruction::IShiftRightChecked {
                    value: lhs,
                    count: rhs,
                },
                K::I64Eq => Instruction::ICmp {
                    cond: IntCondition::Eq,
                    lhs,
                    rhs,
                },
                K::I64Ne => Instruction::ICmp {
                    cond: IntCondition::Ne,
                    lhs,
                    rhs,
                },
                K::I64Lt => Instruction::ICmp {
                    cond: IntCondition::Lt,
                    lhs,
                    rhs,
                },
                K::I64Le => Instruction::ICmp {
                    cond: IntCondition::Le,
                    lhs,
                    rhs,
                },
                K::I64Gt => Instruction::ICmp {
                    cond: IntCondition::Gt,
                    lhs,
                    rhs,
                },
                K::I64Ge => Instruction::ICmp {
                    cond: IntCondition::Ge,
                    lhs,
                    rhs,
                },
                _ => bail!("private executable non-integer core primitive is not admitted"),
            }
        }
    })
}

// Native census follows retained call-site candidates, never ABI/name similarity.
impl PrivateExecutableSource {
    pub(crate) fn native_function_occurrences(&self, entry: LirFunctionId)
        -> Result<Vec<(LirFunctionId, usize)>> {
        type Census = BTreeMap<LirFunctionId, usize>;
        fn visit(source: &PrivateExecutableSource, definition: DefId,
            active: &mut BTreeSet<DefId>, memo: &mut BTreeMap<DefId, Census>) -> Result<Census> {
            if let Some(found) = memo.get(&definition) { return Ok(found.clone()); }
            ensure!(active.insert(definition), "native S2 source call graph is recursive");
            let function = transport(&source.source).transport().functions.get(&definition)
                .ok_or_else(|| anyhow!("native S2 source worker absent"))?;
            ensure!(function.blocks.len() == 1, "native S2 requires straight-line source");
            let id = *source.plan.functions.get(&definition)
                .ok_or_else(|| anyhow!("native S2 source/function association absent"))?;
            let mut result = Census::from([(id, 1)]);
            for &ordinal in &function.blocks[0].instructions {
                let instruction = function.instructions.get(ordinal as usize)
                    .ok_or_else(|| anyhow!("native S2 source instruction absent"))?;
                if matches!(instruction.operation, Op::Call { .. } | Op::ApplyStatic { .. }) {
                    let targets = source.source.abi().calls.get(&(definition, ordinal))
                        .ok_or_else(|| anyhow!("native S2 retained call binding absent"))?;
                    ensure!(!targets.is_empty(), "native S2 retained call has no targets");
                    let mut maximum = Census::new();
                    for target in targets {
                        for (function, count) in visit(source, target.definition, active, memo)? {
                            let value = maximum.entry(function).or_insert(0usize);
                            *value = (*value).max(count);
                        }
                    }
                    for (function, count) in maximum {
                        let value = result.entry(function).or_insert(0usize);
                        *value = value.checked_add(count).ok_or_else(|| anyhow!("native S2 call occurrence overflow"))?;
                    }
                }
            }
            active.remove(&definition);memo.insert(definition, result.clone());Ok(result)
        }
        let definition = self.plan.functions.iter().find_map(|(def, id)| (*id == entry).then_some(*def))
            .ok_or_else(|| anyhow!("native S2 entry source association absent"))?;
        Ok(visit(self, definition, &mut BTreeSet::new(), &mut BTreeMap::new())?.into_iter().collect())
    }
}


impl PrivateExecutableSource {
    /// Native L1 static call-site census. Backedges are CFG edges, not calls.
    /// Counts do not bound runtime trips, WRITE generations or cumulative work.
    /// The separately prepared native entrance remains held in this R0 draft.
    pub(crate) fn native_l1_function_occurrences(&self, entry: LirFunctionId)
        -> Result<(Vec<(LirFunctionId, usize)>, Vec<LirFunctionId>)> {
        type Census = BTreeMap<LirFunctionId, usize>;
        fn visit(source: &PrivateExecutableSource, definition: DefId,
            active: &mut BTreeSet<DefId>, memo: &mut BTreeMap<DefId, Census>, loops: &mut BTreeSet<LirFunctionId>) -> Result<Census> {
            if let Some(found) = memo.get(&definition) { return Ok(found.clone()); }
            ensure!(active.insert(definition), "native L1 source call graph is recursive");
            let function = transport(&source.source).transport().functions.get(&definition)
                .ok_or_else(|| anyhow!("native L1 source worker absent"))?;
            ensure!(function.blocks.len() == 1 || loop_definition(&source.source.compiler_inputs(), definition),
                "native L1 requires an admitted first-profile CFG");
            let id = *source.plan.functions.get(&definition)
                .ok_or_else(|| anyhow!("native L1 source/function association absent"))?;
            if loop_definition(&source.source.compiler_inputs(), definition) { loops.insert(id); }
            let mut result = Census::from([(id, 1)]);
            for &ordinal in function.blocks.iter().flat_map(|block| &block.instructions) {
                let instruction = function.instructions.get(ordinal as usize)
                    .ok_or_else(|| anyhow!("native L1 source instruction absent"))?;
                if matches!(instruction.operation, Op::Call { .. } | Op::ApplyStatic { .. }) {
                    let targets = source.source.abi().calls.get(&(definition, ordinal))
                        .ok_or_else(|| anyhow!("native L1 retained call binding absent"))?;
                    ensure!(targets.len() == 1, "native L1 requires single-target retained calls");
                    let mut maximum = Census::new();
                    for target in targets {
                        for (function, count) in visit(source, target.definition, active, memo, loops)? {
                            let value = maximum.entry(function).or_insert(0usize);
                            *value = (*value).max(count);
                        }
                    }
                    for (function, count) in maximum {
                        let value = result.entry(function).or_insert(0usize);
                        *value = value.checked_add(count).ok_or_else(|| anyhow!("native L1 call occurrence overflow"))?;
                    }
                }
            }
            active.remove(&definition);memo.insert(definition, result.clone());Ok(result)
        }
        let definition = self.plan.functions.iter().find_map(|(def, id)| (*id == entry).then_some(*def))
            .ok_or_else(|| anyhow!("native L1 entry source association absent"))?;
        let mut loops = BTreeSet::new();
        let occurrences = visit(self, definition, &mut BTreeSet::new(), &mut BTreeMap::new(), &mut loops)?;
        Ok((occurrences.into_iter().collect(), loops.into_iter().collect()))
    }
}

impl PrivateExecutableSource {
    /// Module-wide J-1 census, before either unreviewed backend's early return.
    pub(crate) fn has_acyclic_scalar_joins(&self) -> Result<bool> {
        let source = self.source.compiler_inputs();
        let transport = source.transport().transport();
        for function in transport.functions.values() {
            if function.blocks.len() > 1 && !loop_definition(&source, function.definition) {
                admit_acyclic_scalar_joins(transport, function)?;
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub(crate) fn has_native_l1_loops(&self) -> bool {
        !self.source.source().source().source().report().loop_edges.is_empty()
    }
    /// S-1 (contract section 2.2a): whether any loop the sequence analysis
    /// recorded carries a scalar frame. The prepared-S2 class and native L1
    /// stay HELD for such a module: explicit guards in the Interpreter's S2
    /// entrance and in `BackendLegalLirModule::native_l1_plans`.
    pub(crate) fn has_s1_scalar_loops(&self) -> Result<bool> {
        let source = self.source.compiler_inputs();
        let transport = source.transport().transport();
        for function in transport.functions.values() {
            if scalar_loop_definition(&source, transport, function)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}


/// Check the actual emitted population, not a remembered visit-order marker.
/// Complete owned-source/module replay still checks all fields later. This
/// skeleton and guard correspondence do not open the SCAN runtime hold.
fn check_scan_emission(program:&PrivateTransport,function:&PrivateFunction,
    blocks:&[BlockId],body:&Body<'_, '_>) -> Result<Option<scan_slots::PrivateScanPhysicalSlots>> {
    let Some(row)=program.scan_preparations.get(&function.definition) else {return Ok(None);};
    super::scan_preparation::validate(program,&program.scan_preparations)?;
    let actual=body.builder.function();
    let commit=*blocks.get(row.backedge_block as usize).ok_or_else(||anyhow!("SCAN physical commit block absent"))?;
    let critical=actual.blocks[commit].instructions.iter().filter(|id|matches!(actual.instructions[**id].operation,
        Instruction::P0S2 {operation:crate::lir::types::P0S2Operation::ReadTask | crate::lir::types::P0S2Operation::Write,..}
        | Instruction::IAddChecked {..} | Instruction::ISubChecked {..}
        | Instruction::P0Project {primitive:P::TakeField0 | P::TakeField1,..})).copied().collect::<Vec<_>>();
    ensure!(critical.len()==9,"SCAN physical READ/CALC/TAKE/WRITE population differs");
    // F-1: each value is compared as its own block names it (Body::bundle_in).
    for (&source_id,&physical) in row.required_schedule.iter().zip(&critical) {
        let inst=&function.instructions[source_id as usize];
        let result=body.bundle_in(commit,inst.result)?;
        let data=&actual.instructions[physical];
        ensure!(data.results.as_slice()==result.as_slice(),"SCAN physical source result components differ");
        let mut inputs=Bundle::new();
        for &input in &inst.inputs {inputs.extend(body.bundle_in(commit,input)?);}
        let correct=match (&inst.operation,&data.operation) {
            (Op::Core(primitive),operation)=>*operation==core(*primitive,&inputs)?,
            (Op::Store {operation:P::ReadTask,..},Instruction::P0S2 {operation:crate::lir::types::P0S2Operation::ReadTask,operands})
            | (Op::Store {operation:P::Write,..},Instruction::P0S2 {operation:crate::lir::types::P0S2Operation::Write,operands})=>operands.as_slice()==inputs.as_slice(),
            (Op::Store {operation,contract},Instruction::P0Project {primitive,field,values,owner:Some(_),..})
                if operation.takes_owner()=>{
                let selected=contract.selected.as_ref().ok_or_else(||anyhow!("SCAN physical selected contract absent"))?;
                *primitive==*operation && Some(*field)==operation.field()
                    && inputs.get(selected.components.start as usize..selected.components.end as usize)==Some(values.as_slice())
            }
            _=>false,
        };
        ensure!(correct,"SCAN physical source operation/input association differs");
    }
    let header=row.task_loop.region.header;
    let super::transport::PrivateTerminator::Branch {else_block:fuel,..}=function.blocks[header as usize].terminator.as_ref()
        .ok_or_else(||anyhow!("SCAN source header terminator absent"))? else {bail!("SCAN source completion guard absent");};
    for private in [header,*fuel] {
        let source_block=&function.blocks[private as usize];
        let super::transport::PrivateTerminator::Branch {condition,then_block,else_block}=source_block.terminator.as_ref()
            .ok_or_else(||anyhow!("SCAN source guard terminator absent"))? else {bail!("SCAN source guard is not a branch");};
        let condition=body.bundle_in(blocks[private as usize],*condition)?;
        let operation=&actual.blocks[blocks[private as usize]].terminator.as_ref()
            .ok_or_else(||anyhow!("SCAN physical guard terminator absent"))?.operation;
        ensure!(matches!(operation,Terminator::Branch {condition:got,then_target,else_target,..}
            if condition.len()==1 && *got==condition[0] && *then_target==blocks[*then_block as usize]
                && *else_target==blocks[*else_block as usize]),"SCAN physical guard/root/successor correspondence differs");
    }
    let single = |value| -> Result<ValueId> {
        let bundle = body.bundle_in(commit, value)?;
        let [value] = bundle.as_slice() else { bail!("SCAN saved role is not one physical scalar"); };
        Ok(*value)
    };
    let mut saved = [ValueId::from_u32(0); 6];
    for (index, role) in row.saved.iter().enumerate() { saved[index] = single(role.result)?; }
    let bundle = |block, value| -> Result<[ValueId; 5]> {
        body.bundle_in(block, value)?.as_slice().try_into().map_err(|_| anyhow!("SCAN frame lost complete five components"))
    };
    let header_values = bundle(blocks[header as usize], row.header)?;
    let tail_values = bundle(commit, row.tail_value)?;
    let mut read_inputs = [[ValueId::from_u32(0); 2]; 2];
    let mut calculation_inputs = [[ValueId::from_u32(0); 2]; 4];
    for (index, target) in read_inputs.iter_mut().chain(calculation_inputs.iter_mut()).enumerate() {
        let mut values = Bundle::new();
        for input in &function.instructions[row.required_schedule[index] as usize].inputs {
            values.extend(body.bundle_in(commit, *input)?);
        }
        *target = values.as_slice().try_into().map_err(|_| anyhow!("SCAN source operation input width differs"))?;
    }
    let write_input = &function.instructions[row.write_instruction as usize].inputs;
    let [write_input] = write_input.as_slice() else { bail!("SCAN WRITE lost its source argument"); };
    let write_inputs = body.bundle_in(commit, *write_input)?.as_slice().try_into()
        .map_err(|_| anyhow!("SCAN WRITE lost its three source components"))?;
    let slots = scan_slots::PrivateScanPhysicalSlots {
        definition: function.definition, header: blocks[header as usize], commit,
        representations: [scalar(body.program, C::TaskLoan, false)?.0,
            scalar(body.program, C::SequenceOwner, false)?.0, scalar(body.program, C::I64, false)?.0],
        header_values, tail_values, saved, read_inputs, calculation_inputs, write_inputs,
        critical: critical.as_slice().try_into().map_err(|_| anyhow!("SCAN critical population differs"))?,
    };
    scan_slots::check(actual, &slots)?;
    Ok(Some(slots))
}
// Compiler-only L2 proof. The contained module has no installed private source
// authority and is never returned as an admitted/ownership-validated module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PrivateScanPhysicalDemand {
    functions: usize,
    max_value_slots: usize,
    max_owner_atoms: usize,
    max_block_parameters: usize,
    max_call_operands: usize,
    max_return_lanes: usize,
    instructions: usize,
    blocks: usize,
    phis: usize,
    edge_actions: usize,
    saved_scalar_roles: usize,
}
fn scan_physical_demand(module: &LirModule, plan: &EmissionPlan) -> Result<PrivateScanPhysicalDemand> {
    fn add(total: &mut usize, n: usize) -> Result<()> {
        *total = total.checked_add(n).ok_or_else(|| anyhow!("L2 physical demand population overflow"))?;
        Ok(())
    }
    let mut demand = PrivateScanPhysicalDemand { functions: module.functions.len(), ..Default::default() };
    for function in module.functions.values() {
        demand.max_value_slots = demand.max_value_slots.max(function.values.len());
        demand.max_owner_atoms = demand.max_owner_atoms.max(function.ownership_provenance.atoms.len());
        add(&mut demand.instructions, function.instructions.len())?;
        add(&mut demand.blocks, function.blocks.len())?;
        add(&mut demand.phis, function.ownership_provenance.phis.len())?;
        for edge in &function.ownership_provenance.edge_plans { add(&mut demand.edge_actions, edge.actions.len())?; }
        for block in function.blocks.values() {
            demand.max_block_parameters = demand.max_block_parameters.max(block.params.len());
            if let Some(terminator) = &block.terminator {
                if let Terminator::Return { values } = &terminator.operation {
                    demand.max_return_lanes = demand.max_return_lanes.max(values.len());
                }
            }
        }
        for instruction in function.instructions.values() {
            let operands = match &instruction.operation {
                Instruction::CallStatic { args, .. } => args.len(),
                Instruction::CallIndirect { arguments, .. } => arguments.len(),
                _ => 0,
            };
            demand.max_call_operands = demand.max_call_operands.max(operands);
        }
    }
    for slots in plan.scan_slots.values() { add(&mut demand.saved_scalar_roles, slots.saved.len())?; }
    Ok(demand)
}


fn scan_runtime_rows_core(module: &LirModule, plan: &EmissionPlan)
    -> Result<Vec<scan_slots::PrivateScanRuntimeRow>> {
    plan.scan_slots.iter().map(|(definition, slots)| {
        let id = *plan.functions.get(definition)
            .ok_or_else(|| anyhow!("SCAN runtime row function association absent"))?;
        let function = module.functions.get(id)
            .ok_or_else(|| anyhow!("SCAN runtime row function absent"))?;
        scan_slots::check(function, slots)?;
        Ok(slots.runtime_row(id))
    }).collect()
}

/// Test bridge consumes an already revalidated unadmitted preview. No Clone
/// implementation, source installation or alternate Interpreter constructor.
#[cfg(test)]
pub(crate) struct PrivateScanRuntimePreview {
    pub(crate) module: LirModule,
    pub(crate) closure_plans: PrivateDetachedClosurePlans,
    pub(crate) rows: Vec<scan_slots::PrivateScanRuntimeRow>,
    pub(crate) entry: LirFunctionId,
    pub(crate) plan_slots: usize,
    pub(crate) bound: PrivateInterpreterBound,
    pub(crate) captures: Vec<usize>,
}

pub(super) struct PrivateScanPhysicalRequirements<'a> {
    source: PrivateLirAbiRequirements<'a>,
    module: LirModule,
    plan: EmissionPlan,
    demand: PrivateScanPhysicalDemand,
}
/// Retain all actual compiler populations. This does not authorize runtime
/// preparation, secure backing, or mint an admitted source/module token.
pub(super) fn scan_requirements<'a>(source: &'a super::transport::PrivateTransportProgram,
    limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<PrivateScanPhysicalRequirements<'a>>
{
    source.validate_target(source.target())?;
    ensure!(!source.transport().scan_preparations.is_empty(), "L2 physical requirements have no source SCAN candidate");
    let layouts = super::capture_layout::PrivateCaptureLayoutRequirements::plan(source, limits)?;
    let reads = super::capture_reads::PrivateCaptureReadRequirements::bind(layouts, limits)?;
    let source = PrivateLirAbiRequirements::materialize(reads, limits)?;
    let (module, plan) = derive_compiler_inputs(&source.compiler_inputs(), #[cfg(test)] None)?;
    ensure!(module.private_p0_s1.is_none(), "L2 compiler preview acquired admitted source authority");
    let demand = scan_physical_demand(&module, &plan)?;
    Ok(PrivateScanPhysicalRequirements { source, module, plan, demand })
}
impl PrivateScanPhysicalRequirements<'_> {
    #[cfg(test)]
    pub(super) fn assert_runtime_rows_match_plan_for_test(&self,
        source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) {
        let rows = self.scan_runtime_rows(source, limits).unwrap();
        assert_eq!(rows.len(), self.plan.scan_slots.len());
        for row in rows {
            let slots = &self.plan.scan_slots[&row.definition];
            assert_eq!(row.function, self.plan.functions[&row.definition]);
            assert_eq!((row.header, row.commit), (slots.header, slots.commit));
            assert_eq!(row.representations, slots.representations);
            assert_eq!(row.header_values, slots.header_values);
            assert_eq!(row.tail_values, slots.tail_values);
            assert_eq!(row.saved, slots.saved);
            assert_eq!(row.read_inputs, slots.read_inputs);
            assert_eq!(row.calculation_inputs, slots.calculation_inputs);
            assert_eq!(row.write_inputs, slots.write_inputs);
            assert_eq!(row.critical, slots.critical);
            assert!(self.module.functions.get(row.function).is_some());
        }
    }

    #[cfg_attr(not(test), expect(dead_code, reason = "L2 runtime-owner checks are reached only by the held private prepared entrance"))]
    pub(super) fn scan_runtime_rows(&self, source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits)
        -> Result<Vec<scan_slots::PrivateScanRuntimeRow>> {
        self.validate(source, limits)?;
        scan_runtime_rows_core(&self.module, &self.plan)
    }
    #[cfg(test)]
    fn returned_entry_for_test(&self) -> Result<LirFunctionId> {
        use crate::lir::function::ValueDefinition;
        let initializer = self.module.entry_point.ok_or_else(|| anyhow!("SCAN preview initializer absent"))?;
        ensure!(self.plan.roots.first() == Some(&initializer), "SCAN preview initializer/root association differs");
        let root = self.module.functions.get(initializer)
            .ok_or_else(|| anyhow!("SCAN preview initializer function absent"))?;
        let crate::lir::function::FunctionOrigin::PrivateP0S1(origin) = root.origin else {
            bail!("SCAN preview initializer private origin absent");
        };
        let block = root.entry_block.and_then(|id| root.blocks.get(id))
            .ok_or_else(|| anyhow!("SCAN preview initializer block absent"))?;
        ensure!(root.blocks.len() == 1, "SCAN preview initializer is not straight-line");
        let Some(Terminator::Return { values }) = block.terminator.as_ref().map(|t| &t.operation) else {
            bail!("SCAN preview initializer does not return a callable");
        };
        let [code, environment] = values.as_slice() else {
            bail!("SCAN preview initializer result is not code and environment");
        };
        let instruction_for = |value: ValueId| -> Result<&Instruction> {
            let ValueDefinition::InstructionResult { instruction, index: 0 } = root.values
                .get(value).ok_or_else(|| anyhow!("SCAN preview initializer result absent"))?.definition else {
                bail!("SCAN preview initializer result is not an instruction result");
            };
            let data = root.instructions.get(instruction)
                .ok_or_else(|| anyhow!("SCAN preview initializer producer absent"))?;
            ensure!(block.instructions.contains(&instruction) && data.results.as_slice() == [value],
                "SCAN preview initializer producer/result association differs");
            Ok(&data.operation)
        };
        let Instruction::FunctionRef { function } = instruction_for(*code)? else {
            bail!("SCAN preview initializer code is not a function reference");
        };
        let Instruction::MakeEnvironment { plan, captures } = instruction_for(*environment)? else {
            bail!("SCAN preview initializer environment is not constructed");
        };
        let closure = self.plan.closures.get(plan)
            .ok_or_else(|| anyhow!("SCAN preview initializer closure association absent"))?;
        ensure!(captures.first() == Some(code) && closure.function == *function
            && origin.definition() == closure.owner
            && self.plan.functions.get(&closure.owner) == Some(&initializer)
            && self.plan.construction.get(&(closure.owner, closure.instruction)) == Some(plan)
            && self.module.functions.get(*function).is_some(),
            "SCAN preview initializer callable association differs");
        Ok(*function)
    }
    /// Resolve the returned callable by checked IDs, not the initializer or a
    /// display-name search. No initializer or SCAN program is executed.
    #[cfg(test)]
    pub(super) fn entry_for_runtime_test(&self,
        source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<LirFunctionId> {
        self.validate(source, limits)?;
        self.returned_entry_for_test()
    }
    #[cfg(test)]
    pub(super) fn into_runtime_preview_for_test(self,
        source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits)
        -> Result<PrivateScanRuntimePreview> {
        self.validate(source, limits)?;
        let closure_plans = detached_plans_core(&self.module, &self.plan, &self.source.compiler_inputs())?;
        let entry = self.returned_entry_for_test()?;
        let rows = scan_runtime_rows_core(&self.module, &self.plan)?;
        let inputs = self.source.compiler_inputs();
        let plan_slots = environment_plan_slots_core(&self.plan)?;
        let bound = interpreter_bound_core(&inputs, &self.plan, entry)?;
        ensure!(bound.requires_prepared_s2, "SCAN preview callable has no prepared S2 operations");
        let plans = prepared_loop_capture_plans_core(&inputs, &self.plan, entry)?
            .ok_or_else(|| anyhow!("SCAN preview loop census absent"))?;
        let captures = plans.iter().map(|id| self.plan.closures.get(id)
            .ok_or_else(|| anyhow!("SCAN preview capture plan absent"))
            .and_then(|closure| closure.scalar_representations.len().checked_add(1)
                .ok_or_else(|| anyhow!("SCAN preview capture extent overflow"))))
            .collect::<Result<Vec<_>>>()?;
        ensure!(self.module.private_p0_s1.is_none(), "SCAN runtime preview acquired authority");
        Ok(PrivateScanRuntimePreview { module: self.module, closure_plans, rows, entry, plan_slots, bound, captures })
    }

    /// Preview-only census. Validation precedes all three borrowed-input cores;
    /// this cannot produce an admitted program or source token.
    #[cfg(test)]
    pub(super) fn census_for_runtime_test(&self,
        source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits,
        entry: LirFunctionId,
    ) -> Result<(usize, PrivateInterpreterBound, Option<Vec<ClosurePlanId>>)> {
        self.validate(source, limits)?;
        let inputs = self.source.compiler_inputs();
        Ok((environment_plan_slots_core(&self.plan)?,
            interpreter_bound_core(&inputs, &self.plan, entry)?,
            prepared_loop_capture_plans_core(&inputs, &self.plan, entry)?))
    }
    #[cfg(test)]
    pub(super) fn module_for_census_test(&self,
        source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits,
    ) -> Result<&LirModule> {
        self.validate(source, limits)?;
        Ok(&self.module)
    }

    pub(super) fn validate(&self, source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<()>
    {
        self.source.validate(source, limits)?;
        ensure!(self.module.private_p0_s1.is_none(), "L2 compiler preview acquired admitted source authority");
        ensure!(self.module.selected_target == *source.target(), "L2 physical preview target differs");
        let (expected, plan) = derive_compiler_inputs(&self.source.compiler_inputs(), #[cfg(test)] None)?;
        ensure!(self.plan == plan, "L2 physical source emission plan differs from independent reconstruction");
        ensure!(plan.scan_slots.keys().eq(source.transport().scan_preparations.keys()),
            "L2 physical source candidate population differs");
        for (definition, slots) in &plan.scan_slots {
            let function = plan.functions.get(definition).and_then(|id| self.module.functions.get(*id))
                .ok_or_else(|| anyhow!("L2 physical SCAN function absent"))?;
            scan_slots::check(function, slots)?;
        }
        check_module_correspondence(&self.module, &expected, &plan)?;
        ensure!(self.demand == scan_physical_demand(&expected, &plan)?,
            "L2 physical demand differs from actual complete module");
        Ok(())
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) enum L2PhysicalFault {
    SavedRole,
    CriticalOrder(usize),
    TaskRoot,
    CoherentPhiAction,
    MissingSaved,
    SavedDefinition,
    Calc4Operand,
    CompletionGuard,
    FuelGuard,
    MissingExitLane,
    HeaderType,
    TaskEntry,
    TailScalar,
    ReadOperand,
    CalcOperand,
    WriteOperand,
    PhiIncoming,
    EdgeAction,
    CallOperand,
    ReturnLane,
    MissingFunction,
    MissingMapping,
    ForeignSlot,
    Demand,
}
#[cfg(test)]
pub(super) fn corrupt_scan_requirements_for_test(preview: &mut PrivateScanPhysicalRequirements<'_>, fault: L2PhysicalFault) {
    let definition = *preview.plan.scan_slots.keys().next().unwrap();
    let slots = preview.plan.scan_slots[&definition].clone();
    let id = preview.plan.functions[&definition];
    let function = &mut preview.module.functions[id];
    match fault {
        L2PhysicalFault::SavedRole => { preview.plan.scan_slots.get_mut(&definition).unwrap().saved.swap(0, 1); }
        L2PhysicalFault::CriticalOrder(index) => {
            let order = &mut function.blocks[slots.commit].instructions;
            let first = order.iter().position(|id| *id == slots.critical[index]).unwrap();
            let second = order.iter().position(|id| *id == slots.critical[(index + 1) % 9]).unwrap();
            order.swap(first, second);
        }
        L2PhysicalFault::TaskRoot => {
            let crate::lir::function::ValueDefinition::BlockParameter { index, .. } = function.values[slots.header_values[0]].definition else { unreachable!() };
            assert_ne!(index, 0);
            let mut changed = false;
            for region in function.ownership_provenance.regions.values_mut() {
                if region.root == (BorrowRoot::ExternalParameter { parameter: index }) {
                    region.root = BorrowRoot::ExternalParameter { parameter: 0 }; changed = true;
                }
            }
            assert!(changed);
        }
        L2PhysicalFault::CoherentPhiAction => {
            let (_, phi) = function.ownership_provenance.phis.iter_mut().find(|(_, row)| !row.incoming.is_empty()).unwrap();
            let previous = phi.incoming[0]; let result = phi.result;
            let replacement = function.values[slots.tail_values[1]].ownership_atom.expand().unwrap();
            assert_ne!(previous.atom, replacement); phi.incoming[0].atom = replacement;
            let action = function.ownership_provenance.edge_plans.iter_mut().filter(|plan| plan.edge == previous.edge)
                .flat_map(|plan| plan.actions.iter_mut()).find(|action| matches!(action,
                    EdgeOwnershipAction::MoveOwnedIntoPhi { source_atom, result_phi, .. }
                    if *source_atom == previous.atom && *result_phi == result)).unwrap();
            let EdgeOwnershipAction::MoveOwnedIntoPhi { source_atom, .. } = action else { unreachable!() };
            *source_atom = replacement;
        }
        L2PhysicalFault::MissingSaved => { function.instructions[slots.critical[2]].results.clear(); }
        L2PhysicalFault::SavedDefinition => {
            function.values[slots.saved[2]].definition = function.values[slots.saved[4]].definition.clone();
        }
        L2PhysicalFault::Calc4Operand => {
            let Instruction::ISubChecked { lhs, .. } = &mut function.instructions[slots.critical[5]].operation else { unreachable!() };
            *lhs = slots.header_values[2];
        }
        L2PhysicalFault::CompletionGuard | L2PhysicalFault::FuelGuard => {
            let block = if matches!(fault, L2PhysicalFault::CompletionGuard) { slots.header } else {
                let Terminator::Branch { else_target, .. } = function.blocks[slots.header].terminator.as_ref().unwrap().operation else { unreachable!() }; else_target
            };
            let Terminator::Branch { then_target, else_target, then_args, else_args, .. } = &mut function.blocks[block].terminator.as_mut().unwrap().operation else { unreachable!() };
            std::mem::swap(then_target, else_target); std::mem::swap(then_args, else_args);
        }
        L2PhysicalFault::MissingExitLane => {
            let block = function.blocks.values_mut().find(|row| matches!(&row.terminator,
                Some(row) if matches!(&row.operation, Terminator::Return { values } if values.len() == 5))).unwrap();
            let Terminator::Return { values } = &mut block.terminator.as_mut().unwrap().operation else { unreachable!() };
            values.pop();
        }
        L2PhysicalFault::HeaderType => { function.values[slots.header_values[2]].lir_type = LirType::Bool; }
        L2PhysicalFault::TaskEntry => { function.values[slots.header_values[0]].ownership_atom = function.values[slots.header_values[1]].ownership_atom; }
        L2PhysicalFault::TailScalar => {
            let Terminator::Jump { args, .. } = &mut function.blocks[slots.commit].terminator.as_mut().unwrap().operation else { unreachable!() };
            args.swap(1, 2);
        }
        L2PhysicalFault::ReadOperand => {
            let Instruction::P0S2 { operands, .. } = &mut function.instructions[slots.critical[0]].operation else { unreachable!() };
            operands[1] = slots.header_values[3];
        }
        L2PhysicalFault::CalcOperand => {
            let Instruction::IAddChecked { rhs, .. } = &mut function.instructions[slots.critical[2]].operation else { unreachable!() };
            *rhs = slots.saved[1];
        }
        L2PhysicalFault::WriteOperand => {
            let Instruction::P0S2 { operands, .. } = &mut function.instructions[slots.critical[8]].operation else { unreachable!() };
            operands[2] = slots.saved[4];
        }
        L2PhysicalFault::PhiIncoming => {
            let (_, phi) = function.ownership_provenance.phis.iter_mut().find(|(_, row)| !row.incoming.is_empty()).unwrap();
            phi.incoming[0].atom = function.values[slots.header_values[0]].ownership_atom.expand().unwrap();
        }
        L2PhysicalFault::EdgeAction => {
            let action = function.ownership_provenance.edge_plans.iter_mut().flat_map(|edge| edge.actions.iter_mut()).next().unwrap();
            match action {
                EdgeOwnershipAction::MoveOwnedIntoPhi { destination_parameter, .. }
                | EdgeOwnershipAction::PromoteBorrowToOwned { destination_parameter, .. } => *destination_parameter += 1,
            }
        }
        L2PhysicalFault::CallOperand => {
            let row = preview.module.functions.values_mut().flat_map(|f| f.instructions.values_mut()).find(|row|
                matches!(&row.operation, Instruction::CallIndirect { arguments, .. } if arguments.len() == 6)
                || matches!(&row.operation, Instruction::CallStatic { args, .. } if args.len() == 6)).unwrap();
            match &mut row.operation {
                Instruction::CallIndirect { arguments, .. } => arguments.swap(0, 1),
                Instruction::CallStatic { args, .. } => args.swap(0, 1),
                _ => unreachable!(),
            }
        }
        L2PhysicalFault::ReturnLane => {
            let block = function.blocks.values_mut().find(|row| matches!(&row.terminator,
                Some(row) if matches!(&row.operation, Terminator::Return { values } if values.len() == 5))).unwrap();
            let Terminator::Return { values } = &mut block.terminator.as_mut().unwrap().operation else { unreachable!() };
            values.swap(1, 2);
        }
        L2PhysicalFault::MissingFunction => { preview.module.functions.clear(); }
        L2PhysicalFault::MissingMapping => { preview.plan.functions.remove(&definition); }
        L2PhysicalFault::ForeignSlot => {
            let foreign = *preview.plan.functions.keys().find(|key| !preview.plan.scan_slots.contains_key(key)).unwrap();
            let slots = preview.plan.scan_slots.remove(&definition).unwrap(); preview.plan.scan_slots.insert(foreign, slots);
        }
        L2PhysicalFault::Demand => { preview.demand.max_value_slots += 1; }
    }
}
#[cfg(test)]
pub(super) fn assert_scan_requirements_baseline_for_test(preview: &PrivateScanPhysicalRequirements<'_>) {
    assert!(preview.module.private_p0_s1.is_none());
    assert!(!preview.plan.scan_slots.is_empty());
    for (definition, slots) in &preview.plan.scan_slots {
        let function = &preview.module.functions[preview.plan.functions[definition]];
        scan_slots::check(function, slots).unwrap();
        assert_eq!(function.abi_signature.params.len(), 6);
        assert_eq!(function.abi_signature.returns.len(), 5);
        assert_eq!(function.blocks[slots.header].params.as_slice(), &slots.header_values[1..]);
        assert!(!function.blocks[slots.header].params.contains(&slots.header_values[0]));
        assert_eq!(slots.saved.iter().copied().collect::<BTreeSet<_>>().len(), 6);
        assert_eq!(slots.critical.iter().copied().collect::<BTreeSet<_>>().len(), 9);
    }
    assert!(preview.demand.max_call_operands >= 6);
    assert!(preview.demand.max_return_lanes >= 5);
    assert!(preview.demand.edge_actions > 0 && preview.demand.phis > 0);
    assert!(preview.demand.max_value_slots > 4);
}

#[cfg(test)]
pub(super) fn corrupt_scan_bridge_for_test(preview: &mut PrivateScanPhysicalRequirements<'_>, case: u8) {
    preview.source.corrupt_bridge_for_test(case);
}
