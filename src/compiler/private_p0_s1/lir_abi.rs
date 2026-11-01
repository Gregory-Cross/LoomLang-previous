//! Source-bound materialization into the shared LIR ABI/representation types.
//! This carrier has actual AbiSignatures and a frozen physical table, but no
//! LirModule/functions, ownership seal or executable producer yet. Complete
//! private nominal protocols stay attached; no core signature IDs are invented.
use super::capture_reads::PrivateCaptureReadProgram;
use super::monomorphic_graph::PrivateDefinitionKind;
use super::transport::{
    PrivateComponent as C, PrivateOperation as Op, PrivateParameterAccess, PrivateTransport,
    PrivateValueId,
};
use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::module::{
    OwnershipClass, Representation, RepresentationKind, RepresentationTableBuilder,
    ValidatedRepresentationTable,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, ParameterOwnership,
    ResultOwnership,
};
use crate::pcg::private_p0_s1::PrivateP0MonoDefId as DefId;
use anyhow::{Result, anyhow, ensure};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateAbiWholeParameter {
    pub(crate) source_ordinal: Option<u16>,
    pub(crate) source_path: Vec<u16>,
    pub(crate) semantic_bytes: Box<[u8]>,
    pub(crate) private_representation: u32,
    /// Unit is retained here with an empty physical range.
    pub(crate) physical: std::ops::Range<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateLirDeclaration {
    pub(crate) definition: DefId,
    pub(crate) kind: PrivateDefinitionKind,
    pub(crate) source_contract: Box<[u8]>,
    pub(crate) callable_contract: Box<[u8]>,
    pub(crate) input_semantic_bytes: Box<[u8]>,
    pub(crate) result_semantic_bytes: Box<[u8]>,
    pub(crate) whole_parameters: Vec<PrivateAbiWholeParameter>,
    pub(crate) abi: AbiSignature,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateLirCallOperand {
    pub(crate) value: PrivateValueId,
    pub(crate) component: u32,
    pub(crate) byte_offset: u32,
    pub(crate) nominal_component: C,
    pub(crate) source_ordinal: Option<u16>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateLirCallTarget {
    pub(crate) definition: DefId,
    pub(crate) callable_contract: Box<[u8]>,
    pub(crate) abi: AbiSignature,
    /// Preserve the evaluated source callee even when provenance yields a
    /// singleton target. The future producer must not beta-inline the stage.
    pub(crate) callee: Option<PrivateLirCallOperand>,
    pub(crate) source_call: Option<super::transport::PrivateCallOrigin>,
    pub(crate) arguments: Vec<PrivateLirCallOperand>,
    pub(crate) result: PrivateValueId,
    pub(crate) result_representation: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateLirAbi {
    pub(crate) native_target_bytes: Box<[u8]>,
    /// S1 owners keep their existing managed entry and ordinal.
    pub(crate) sequence_representation: Option<RepresentationId>,
    /// X1 P-B: every task-loan component has this distinct borrowable entry.
    pub(crate) task_loan_representation: Option<RepresentationId>,
    pub(crate) declarations: BTreeMap<DefId, PrivateLirDeclaration>,
    pub(crate) calls: BTreeMap<(DefId, u32), Vec<PrivateLirCallTarget>>,
}
pub(crate) struct PrivateLirAbiProgram {
    source: PrivateCaptureReadProgram,
    representations: ValidatedRepresentationTable,
    abi: PrivateLirAbi,
}
impl PrivateLirAbiProgram {
    pub(crate) fn materialize(source: PrivateCaptureReadProgram) -> Result<Self> {
        let target = source.source().source().source().target();
        source.validate_target(target)?;
        let (representations, abi) = derive(&source, target)?;
        Ok(Self {
            source,
            representations,
            abi,
        })
    }
    pub(crate) fn source(&self) -> &PrivateCaptureReadProgram {
        &self.source
    }
    pub(crate) fn representations(&self) -> &ValidatedRepresentationTable {
        &self.representations
    }
    pub(crate) fn abi(&self) -> &PrivateLirAbi {
        &self.abi
    }
    /// L1 R7 (F0009-03): test-only mutable access for the loop class's
    /// single-target negative control. No production caller.
    #[cfg(test)]
    pub(crate) fn abi_mut_for_test(&mut self) -> &mut PrivateLirAbi {
        &mut self.abi
    }
    pub(crate) fn validate_target(&self, target: &SelectedTarget) -> Result<()> {
        // R15: the raw validator below always validates the retained parent
        // target before its complete local replay. Equal immutable targets
        // need that parent replay once; unequal targets retain the original
        // requested-target then retained-target order. No cached authority.
        if target != self.source.source().source().source().target() {
            self.source.validate_target(target)?;
        }
        self.validate_abi(&self.abi)
    }
    pub(crate) fn validate_abi(&self, raw: &PrivateLirAbi) -> Result<()> {
        let target = self.source.source().source().source().target();
        self.source.validate_target(target)?;
        let (expected_table, expected) = derive(&self.source, target)?;
        ensure!(
            raw == &expected,
            "private LIR ABI differs from owned-source replay"
        );
        ensure!(
            self.representations.entries.len() == expected_table.entries.len(),
            "private LIR representation table changed"
        );
        for (id, row) in expected_table.entries.iter() {
            let actual = &self.representations.entries[id];
            ensure!(
                actual.kind == row.kind
                    && actual.components == row.components
                    && actual.aggregate == row.aggregate
                    && actual.size == row.size
                    && actual.alignment == row.alignment
                    && actual.passing == row.passing
                    && actual.ownership == row.ownership,
                "private LIR physical representation differs"
            );
        }
        Ok(())
    }
}

fn physical(
    component: C,
    access: PrivateParameterAccess,
    table: &ValidatedRepresentationTable,
    sequence: Option<RepresentationId>,
    task_loan: Option<RepresentationId>,
) -> Result<(LirType, RepresentationId, ParameterOwnership)> {
    let b = &table.builtins;
    Ok(match component {
        C::I64 => (LirType::I64, b.machine_i64, ParameterOwnership::Trivial),
        C::Bool => (LirType::Bool, b.boolean, ParameterOwnership::Trivial),
        C::Function => (
            LirType::FunctionRef,
            b.function_ref,
            ParameterOwnership::Trivial,
        ),
        // Access describes the whole logical parameter. A mixed loop frame
        // consumes its arena, while this individual component is always lent.
        // The source-bound T1-1 check ran before the ABI was materialized.
        C::TaskLoan => (
            LirType::EnvironmentRef,
            task_loan.ok_or_else(|| anyhow!("private task-loan representation missing"))?,
            ParameterOwnership::Borrowed,
        ),
        C::SequenceOwner => {
            ensure!(
                access == PrivateParameterAccess::ConsumeOwner,
                "private sequence ABI operand lacks consuming authority"
            );
            (
                LirType::EnvironmentRef,
                sequence
                    .ok_or_else(|| anyhow!("private nominal sequence representation missing"))?,
                ParameterOwnership::Consumed,
            )
        }
        C::Environment => match access {
            PrivateParameterAccess::BorrowHiddenEnvironment => (
                LirType::EnvironmentRef,
                b.borrowed_environment,
                ParameterOwnership::Borrowed,
            ),
            PrivateParameterAccess::ConsumeOwner => (
                LirType::EnvironmentRef,
                b.managed_environment,
                ParameterOwnership::Consumed,
            ),
            PrivateParameterAccess::Trivial => {
                return Err(anyhow!(
                    "private environment cannot become a trivial ABI word"
                ));
            }
        },
    })
}

fn operand(
    program: &PrivateTransport,
    function: DefId,
    value: PrivateValueId,
    component: u32,
    source_ordinal: Option<u16>,
) -> Result<PrivateLirCallOperand> {
    let value_data = &program.functions[&function].values[value.0 as usize];
    let nominal_component = *program.representations[value_data.representation as usize]
        .components
        .get(component as usize)
        .ok_or_else(|| anyhow!("private call physical operand component absent"))?;
    let byte_offset = *program.storage_layouts[value_data.representation as usize]
        .component_offsets
        .get(component as usize)
        .ok_or_else(|| anyhow!("private call physical operand offset absent"))?;
    Ok(PrivateLirCallOperand {
        value,
        component,
        byte_offset,
        nominal_component,
        source_ordinal,
    })
}

fn derive(
    source: &PrivateCaptureReadProgram,
    target: &SelectedTarget,
) -> Result<(ValidatedRepresentationTable, PrivateLirAbi)> {
    let sequence_source = source.source().source();
    derive_requirements(sequence_source.source().transport(), sequence_source.report(), target)
}

// Single ABI derivation shared by admitted and compiler-requirements paths.
fn derive_requirements(
    program: &PrivateTransport,
    report: &super::sequence_ownership::PrivateSequenceOwnershipReport,
    target: &SelectedTarget,
) -> Result<(ValidatedRepresentationTable, PrivateLirAbi)> {
    ensure!(
        program.native_target_bytes.as_ref() == target.native_identity().canonical_encoding(),
        "private LIR ABI target identity differs"
    );
    let mut table = RepresentationTableBuilder::bootstrap(target.layout())?;
    let has_sequence = program
        .representations
        .iter()
        .any(|r| r.components.contains(&C::SequenceOwner));
    let sequence = if has_sequence {
        let geometry = target.layout().scalar(&LirType::EnvironmentRef)?;
        Some(table.entries.push(Representation {
            kind: RepresentationKind::P0_I64_SEQUENCE,
            components: smallvec::smallvec![LirType::EnvironmentRef],
            aggregate: None,
            size: geometry.size,
            alignment: geometry.alignment,
            passing: PassingMode::Direct,
            ownership: OwnershipClass::Managed,
        }))
    } else {
        None
    };
    let has_task_loan = program
        .representations
        .iter()
        .any(|r| r.components.contains(&C::TaskLoan));
    let task_loan = if has_task_loan {
        let geometry = target.layout().scalar(&LirType::EnvironmentRef)?;
        Some(table.entries.push(Representation {
            kind: RepresentationKind::P0_I64_SEQUENCE,
            components: smallvec::smallvec![LirType::EnvironmentRef],
            aggregate: None,
            size: geometry.size,
            alignment: geometry.alignment,
            passing: PassingMode::Direct,
            ownership: OwnershipClass::BorrowableReference,
        }))
    } else {
        None
    };
    let table = table.freeze()?;
    let mut result = PrivateLirAbi {
        native_target_bytes: program.native_target_bytes.clone(),
        sequence_representation: sequence,
        task_loan_representation: task_loan,
        declarations: BTreeMap::new(),
        calls: BTreeMap::new(),
    };
    for (&definition, contract) in &program.callables {
        let mut abi = AbiSignature {
            params: smallvec::SmallVec::new(),
            returns: smallvec::SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut parameters = Vec::new();
        for (ordinal, parameter) in contract.parameters.iter().enumerate() {
            let whole = contract
                .parameter_bindings
                .iter()
                .find(|b| b.parameter as usize == ordinal)
                .ok_or_else(|| anyhow!("private ABI whole parameter binding absent"))?;
            let start = abi.params.len();
            let role = if parameter.source_ordinal.is_none() {
                AbiParameterRole::HiddenEnvironment
            } else {
                AbiParameterRole::User
            };
            let components = &program.representations[parameter.representation as usize].components;
            if parameter.source_ordinal.is_none() {
                ensure!(
                    ordinal == 0
                        && components.as_slice() == [C::Environment]
                        && parameter.access == PrivateParameterAccess::BorrowHiddenEnvironment,
                    "private ABI hidden environment must be one exact borrowed first parameter"
                );
            }
            for &component in components {
                let (ty, representation, ownership) =
                    physical(component, parameter.access, &table, sequence, task_loan)?;
                abi.params.push(AbiParameter {
                    ty,
                    representation,
                    role: role.clone(),
                    ownership,
                });
            }
            parameters.push(PrivateAbiWholeParameter {
                source_ordinal: parameter.source_ordinal,
                source_path: whole.path.clone(),
                semantic_bytes: parameter.semantic.canonical_bytes()?.into_boxed_slice(),
                private_representation: parameter.representation,
                physical: start..abi.params.len(),
            });
        }
        for &component in
            &program.representations[contract.result_representation as usize].components
        {
            let (ty, representation, ownership) = physical(
                component,
                PrivateParameterAccess::ConsumeOwner,
                &table,
                sequence,
                task_loan,
            )?;
            abi.returns.push(AbiResult {
                ty,
                representation,
                ownership: if ownership == ParameterOwnership::Consumed {
                    ResultOwnership::Produced
                } else {
                    ResultOwnership::Trivial
                },
            });
        }
        result.declarations.insert(
            definition,
            PrivateLirDeclaration {
                definition,
                kind: contract.kind,
                source_contract: contract.source_contract.clone(),
                callable_contract: contract.canonical.clone(),
                input_semantic_bytes: contract
                    .signature
                    .input
                    .canonical_bytes()?
                    .into_boxed_slice(),
                result_semantic_bytes: contract
                    .signature
                    .output
                    .canonical_bytes()?
                    .into_boxed_slice(),
                whole_parameters: parameters,
                abi,
            },
        );
    }
    // Sequence analysis supplies actual source-flow targets. It is not used as
    // a physical closure lifetime proof or as a shared-LIR validation seal.
    for (&definition, function) in &program.functions {
        for (ordinal, instruction) in function.instructions.iter().enumerate() {
            if !matches!(
                instruction.operation,
                Op::Call { .. } | Op::ApplyStatic { .. }
            ) {
                continue;
            }
            let id =
                u32::try_from(ordinal).map_err(|_| anyhow!("private call instruction overflow"))?;
            let step = report
                .steps
                .iter()
                .find(|s| s.definition == definition && s.instruction == id)
                .ok_or_else(|| anyhow!("private call has no source custody site"))?;
            ensure!(
                step.calls.len() == 1,
                "private LIR ABI requires one explicit source call stage"
            );
            let mut targets = Vec::new();
            for target in &step.calls[0].targets {
                let contract = &program.callables[target];
                let declaration = &result.declarations[target];
                let mut arguments = Vec::new();
                for (parameter_index, parameter) in contract.parameters.iter().enumerate() {
                    let count = program.representations[parameter.representation as usize]
                        .components
                        .len();
                    match &instruction.operation {
                        Op::Call { .. } => {
                            if let Some(ordinal) = parameter.source_ordinal {
                                let value = *instruction
                                    .inputs
                                    .get(usize::from(ordinal) + 1)
                                    .ok_or_else(|| anyhow!("private whole call operand absent"))?;
                                ensure!(
                                    function.values[value.0 as usize].semantic
                                        == parameter.semantic,
                                    "private call ABI changed whole argument semantic identity"
                                );
                                for component in 0..count {
                                    arguments.push(operand(
                                        program,
                                        definition,
                                        value,
                                        u32::try_from(component)?,
                                        Some(ordinal),
                                    )?);
                                }
                            } else {
                                let value = instruction.inputs[0];
                                ensure!(
                                    matches!(
                                        function.values[value.0 as usize].semantic,
                                        super::semantic::SemanticType::Callable { .. }
                                    ),
                                    "private hidden ABI argument has no complete callable source"
                                );
                                ensure!(count == 1, "private hidden environment ABI width changed");
                                arguments.push(operand(program, definition, value, 1, None)?);
                            }
                        }
                        Op::ApplyStatic { .. } => {
                            let value = *instruction
                                .inputs
                                .first()
                                .ok_or_else(|| anyhow!("private static call input absent"))?;
                            ensure!(
                                function.values[value.0 as usize].semantic
                                    == contract.signature.input,
                                "private static call packed input differs"
                            );
                            let whole = contract
                                .parameter_bindings
                                .iter()
                                .find(|b| b.parameter as usize == parameter_index)
                                .ok_or_else(|| {
                                    anyhow!("private static parameter binding absent")
                                })?;
                            for component in whole.components.clone() {
                                arguments.push(operand(
                                    program,
                                    definition,
                                    value,
                                    component,
                                    parameter.source_ordinal,
                                )?);
                            }
                        }
                        _ => unreachable!(),
                    }
                }
                ensure!(
                    arguments.len() == declaration.abi.params.len(),
                    "private call physical argument arity differs"
                );
                for (argument, expected) in arguments.iter().zip(&declaration.abi.params) {
                    let access = match expected.ownership {
                        ParameterOwnership::Borrowed => {
                            PrivateParameterAccess::BorrowHiddenEnvironment
                        }
                        ParameterOwnership::Consumed => PrivateParameterAccess::ConsumeOwner,
                        ParameterOwnership::Trivial => PrivateParameterAccess::Trivial,
                    };
                    let (ty, representation, ownership) =
                        physical(argument.nominal_component, access, &table, sequence, task_loan)?;
                    ensure!(
                        ty == expected.ty
                            && representation == expected.representation
                            && ownership == expected.ownership,
                        "private call physical argument lost nominal/ownership authority"
                    );
                }
                let returned = &function.values[instruction.result.0 as usize];
                ensure!(
                    returned.semantic == contract.signature.output,
                    "private call result semantic differs from actual target"
                );
                let components =
                    &program.representations[returned.representation as usize].components;
                ensure!(
                    components.len() == declaration.abi.returns.len(),
                    "private call result physical arity differs"
                );
                for (&component, expected) in components.iter().zip(&declaration.abi.returns) {
                    let (ty, representation, _) = physical(
                        component,
                        PrivateParameterAccess::ConsumeOwner,
                        &table,
                        sequence,
                        task_loan,
                    )?;
                    ensure!(
                        ty == expected.ty && representation == expected.representation,
                        "private call result nominal representation differs"
                    );
                }
                let (callee, source_call) = if let Op::Call { origin, .. } = &instruction.operation
                {
                    let callee = operand(program, definition, instruction.inputs[0], 0, None)?;
                    ensure!(
                        callee.nominal_component == C::Function,
                        "private call lost its actual code component"
                    );
                    (Some(callee), Some(origin.clone()))
                } else {
                    (None, None)
                };
                targets.push(PrivateLirCallTarget {
                    definition: *target,
                    callable_contract: declaration.callable_contract.clone(),
                    abi: declaration.abi.clone(),
                    callee,
                    source_call,
                    arguments,
                    result: instruction.result,
                    result_representation: returned.representation,
                });
            }
            ensure!(
                !targets.is_empty(),
                "private LIR call has no admitted actual target"
            );
            result.calls.insert((definition, id), targets);
        }
    }
    Ok((table, result))
}

/// Immutable compiler data only. Forming this view cannot mint an admitted ABI
/// program or install source authority on a LirModule.
pub(super) struct PrivateLirCompilerInputs<'a> {
    transport: &'a super::transport::PrivateTransportProgram,
    report: &'a super::sequence_ownership::PrivateSequenceOwnershipReport,
    layouts: &'a super::capture_layout::PrivateCaptureLayouts,
    reads: &'a super::capture_reads::PrivateCaptureReads,
    representations: &'a ValidatedRepresentationTable,
    abi: &'a PrivateLirAbi,
}
impl<'a> PrivateLirCompilerInputs<'a> {
    pub(super) fn transport(&self) -> &'a super::transport::PrivateTransportProgram { self.transport }
    pub(super) fn report(&self) -> &'a super::sequence_ownership::PrivateSequenceOwnershipReport { self.report }
    pub(super) fn layouts(&self) -> &'a super::capture_layout::PrivateCaptureLayouts { self.layouts }
    pub(super) fn reads(&self) -> &'a super::capture_reads::PrivateCaptureReads { self.reads }
    pub(super) fn representations(&self) -> &'a ValidatedRepresentationTable { self.representations }
    pub(super) fn abi(&self) -> &'a PrivateLirAbi { self.abi }
}
impl PrivateLirAbiProgram {
    pub(super) fn compiler_inputs(&self) -> PrivateLirCompilerInputs<'_> {
        let sequence = self.source.source().source();
        PrivateLirCompilerInputs { transport: sequence.source(), report: sequence.report(),
            layouts: self.source.source().layouts(), reads: self.source.reads(),
            representations: &self.representations, abi: &self.abi }
    }
}

/// A separately typed compiler ABI requirement. It owns no admitted program.
pub(super) struct PrivateLirAbiRequirements<'a> {
    source: super::capture_reads::PrivateCaptureReadRequirements<'a>,
    representations: ValidatedRepresentationTable,
    abi: PrivateLirAbi,
}
impl<'a> PrivateLirAbiRequirements<'a> {
    pub(super) fn materialize(source: super::capture_reads::PrivateCaptureReadRequirements<'a>,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<Self>
    {
        source.validate(source.transport(), limits)?;
        let (representations, abi) = derive_requirements(source.transport().transport(),
            source.report(), source.transport().target())?;
        let result = Self { source, representations, abi };
        result.validate(result.transport(), limits)?;
        Ok(result)
    }
    pub(super) fn validate(&self, source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<()>
    {
        self.source.validate(source, limits)?;
        let (table, abi) = derive_requirements(source.transport(), self.source.report(), source.target())?;
        ensure!(self.abi == abi, "L2 ABI requirements differ from complete source replay");
        ensure!(self.representations.entries.len() == table.entries.len(), "L2 ABI representation population differs");
        let builtins = |b: &crate::lir::module::BuiltinRepresentations| [b.zero_sized, b.machine_i64,
            b.sum_tag, b.boolean, b.function_ref, b.managed_environment, b.borrowed_environment,
            b.static_environment, b.dropping_environment];
        ensure!(builtins(&self.representations.builtins) == builtins(&table.builtins), "L2 ABI builtin identities differ");
        for (id, row) in table.entries.iter() {
            let actual = &self.representations.entries[id];
            ensure!(actual.kind == row.kind && actual.components == row.components
                && actual.aggregate == row.aggregate && actual.size == row.size
                && actual.alignment == row.alignment && actual.passing == row.passing
                && actual.ownership == row.ownership, "L2 ABI physical representation differs");
        }
        Ok(())
    }
    pub(super) fn transport(&self) -> &'a super::transport::PrivateTransportProgram { self.source.transport() }
    pub(super) fn compiler_inputs(&self) -> PrivateLirCompilerInputs<'_> {
        PrivateLirCompilerInputs { transport: self.source.transport(), report: self.source.report(),
            layouts: self.source.layouts(), reads: self.source.reads(),
            representations: &self.representations, abi: &self.abi }
    }
}

#[cfg(test)]
impl PrivateLirAbiRequirements<'_> {
    pub(super) fn corrupt_bridge_for_test(&mut self, case: u8) {
        if case == 2 {
            let row = self.abi.declarations.values_mut().find(|row| !row.abi.params.is_empty()).unwrap();
            row.abi.params.clear();
        } else { self.source.corrupt_bridge_for_test(case); }
    }
}
