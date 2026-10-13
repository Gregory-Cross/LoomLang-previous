//! Private source producer for actual shared LIR bodies. No RuntimeShim or
//! ordinary definition/signature ID is substituted for private source authority.
//! R13 admits straight-line functions and scalar/Unit captures with RC storage;
//! CFG ownership joins and stack lifetime planning remain explicit refusals.
use super::capture_reads::{PrivateCaptureRead, PrivateCaptureReadBinding};
use super::lir_abi::PrivateLirAbiProgram;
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
    AbiSignatureId, BlockId, ClosureLayoutId, ClosurePlanId, ClosureSiteId, LirFunctionId,
    OwnershipAtomId, ValueId,
};
use crate::lir::inst::{Instruction, IntCondition, Terminator};
use crate::lir::module::{LirModule, OwnershipClass, Representation, RepresentationKind};
use crate::lir::provenance::{BorrowRoot, OwnershipAtomOrigin, OwnershipAtomSource};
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
    roots: Vec<LirFunctionId>,
    representations: Vec<RepresentationId>,
}

/// Constructor and source are private. The module owns the complete upstream
/// replay chain, rather than a free-standing nominal marker or byte claim.
pub(crate) struct PrivateExecutableSource {
    source: PrivateLirAbiProgram,
    plan: EmissionPlan,
}

/// Finite allocation operands, not a source-fuel tariff or measured peak.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PrivateInterpreterBound {
    pub(crate) environments: usize,
    pub(crate) capture_values: usize,
    /// A reachable S2 operation needs the still-held prepared source entrance.
    pub(crate) requires_prepared_s2: bool,
}

impl PrivateExecutableSource {
    pub(crate) fn environment_plan_slots(&self) -> Result<usize> {
        self.plan.closures.keys().try_fold(0usize, |slots, id| {
            Ok(slots.max(
                (id.as_u32() as usize)
                    .checked_add(1)
                    .ok_or_else(|| anyhow!("private environment plan extent overflow"))?,
            ))
        })
    }

    /// Componentwise maxima cover every retained call candidate, including
    /// repeated invocations of one helper. A cycle refuses; no numeric language
    /// cap is selected. Straight-line executable bodies visit each source op once.
    pub(crate) fn interpreter_bound(
        &self,
        entry: LirFunctionId,
    ) -> Result<PrivateInterpreterBound> {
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
            ensure!(
                function.blocks.len() == 1,
                "private reserve requires a straight-line source body"
            );
            let mut bound = PrivateInterpreterBound::default();
            for &ordinal in &function.blocks[0].instructions {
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

    pub(crate) fn closure(&self, id: ClosurePlanId) -> Option<&PrivateExecutableClosure> {
        self.plan.closures.get(&id)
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
            for &ordinal in &function.blocks[0].instructions {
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
    pub(crate) fn validate_module(&self, module: &LirModule) -> Result<()> {
        self.source.validate_target(&module.selected_target)?;
        let (expected, plan) = derive(&self.source)?;
        ensure!(
            self.plan == plan,
            "private executable source associations changed"
        );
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
    program: &PrivateLirAbiProgram,
    component: C,
    borrowed: bool,
) -> Result<(RepresentationId, LirType)> {
    let b = &program.representations().builtins;
    Ok(match component {
        C::I64 => (b.machine_i64, LirType::I64),
        C::Bool => (b.boolean, LirType::Bool),
        C::Function => (b.function_ref, LirType::FunctionRef),
        C::SequenceOwner | C::TaskLoan => (
            program
                .abi()
                .sequence_representation
                .ok_or_else(|| anyhow!("private executable sequence representation missing"))?,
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
    let source_transport = transport(source);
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
    for (&(owner, instruction), (_, helper, _)) in &source.source().reads().constructions {
        let schema = &source.source().source().layouts().by_helper[helper];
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
    for (&definition, function) in &program.functions {
        let id = plan.functions[&definition];
        emit_function(source, program, function, &plan, &mut module.functions[id])?;
    }
    Ok((module, plan))
}

fn install_schemas(
    module: &mut LirModule,
    source: &PrivateLirAbiProgram,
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
            SemanticType::P0I64Sequence | SemanticType::P0I64TaskLoan => source
                .abi()
                .sequence_representation
                .ok_or_else(|| anyhow!("private nominal schema missing"))?,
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

type Bundle = SmallVec<[ValueId; 4]>;
struct Body<'a, 'b> {
    builder: LirFunctionBuilder<'a>,
    block: BlockId,
    program: &'b PrivateLirAbiProgram,
    values: BTreeMap<PrivateValueId, Bundle>,
    owners: BTreeMap<OwnershipAtomId, ValueId>,
    consumed: BTreeSet<OwnershipAtomId>,
}
impl Body<'_, '_> {
    fn bundle(&self, id: PrivateValueId) -> Result<Bundle> {
        self.values
            .get(&id)
            .cloned()
            .ok_or_else(|| anyhow!("private executable SSA operand has no actual definition"))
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
    source: &PrivateLirAbiProgram,
    transport: &PrivateTransport,
    function: &PrivateFunction,
    plan: &EmissionPlan,
    output: &mut LirFunction,
) -> Result<()> {
    ensure!(
        function.blocks.len() == 1,
        "private executable CFG ownership joins/stack frame plans remain unfinished"
    );
    let private_block = &function.blocks[0];
    ensure!(
        private_block.parameter == Some(function.entry),
        "private executable entry lost its exact parameter"
    );
    let mut builder = LirFunctionBuilder::new(output);
    let block = builder.create_block();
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
    for &ordinal in &private_block.instructions {
        let instruction = &function.instructions[ordinal as usize];
        let mono = super::executable_lir::transport(source)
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
                    .source()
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
                        ensure!(
                            selected_values.len() == 1,
                            "private take requires one nominal owner"
                        );
                        let atom = body.builder.function().values[selected_values[0]]
                            .ownership_atom
                            .expand()
                            .ok_or_else(|| {
                                anyhow!("private selected owner has no lifetime atom")
                            })?;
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
                        Some(*body.owners.get(&root).ok_or_else(|| {
                            anyhow!("private take has no original owner SSA value")
                        })?)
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
                            owner,
                        },
                        &selected_shape,
                        &anchor,
                    );
                    if let Some(owner) = owner {
                        body.consume(owner)?;
                        body.owned(
                            result[0],
                            OwnershipAtomSource::CallResult,
                            OwnedOrigin::CallResult,
                        );
                    } else {
                        for (offset, (&input, &output)) in
                            selected_values.iter().zip(&result).enumerate()
                        {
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
                            let borrowed = body
                                .builder
                                .function_mut()
                                .ownership_provenance
                                .create_projection_borrowed_atom(
                                    representation,
                                    root,
                                    parent,
                                    whole,
                                    u16::try_from(range.start + offset)?,
                                );
                            let out = &mut body.builder.function_mut().values[output];
                            out.ownership = ValueOwnership::Borrowed {
                                source: crate::lir::types::BorrowSource::Projection,
                            };
                            out.ownership_atom = Some(borrowed).into();
                        }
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
                    &source.source().reads().constructions[&(function.definition, ordinal)].2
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
                let result = body.append(call, &shape, &anchor);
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
    let Some(PrivateTerminator::Return(value)) = &private_block.terminator else {
        bail!("private executable straight-line function has no return");
    };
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
            .then_some(*value)
        })
        .collect::<Vec<_>>();
    for value in releases {
        body.append(Instruction::Release { value }, &[], &anchor);
        body.consume(value)?;
    }
    body.builder
        .terminate(block, Terminator::Return { values: returned }, anchor)?;
    Ok(())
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
