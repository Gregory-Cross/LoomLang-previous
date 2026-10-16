//! Source-bound physical reads for scalar/Unit captures and helper projections.
//! These are operands for a future LIR producer, not emitted loads or an
//! environment lifetime/ownership proof. No ordinary phase token is published.
use super::capture_layout::{PrivateCaptureLayoutProgram, PrivateCaptureLayouts};
use super::semantic::SemanticType;
use super::transport::{
    PrivateComponent, PrivateFunction, PrivateOperation as Op, PrivateTransport,
    PrivateValueId as ValueId, PrivateValueOrigin,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId, PrivateP0MonoId as NodeId};
use anyhow::{Result, anyhow, ensure};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrivateCaptureRead {
    /// Logical Unit contributes neither a load nor a fabricated component.
    Elided,
    /// An actual scalar SSA component, including complete parameter geometry.
    Value {
        value: ValueId,
        component: u32,
        byte_offset: u32,
    },
    /// A load from this function's actual borrowed hidden environment.
    /// `source_path` is interpreted against that helper's retained logical
    /// payload, then matched to its complete physical capture schema.
    Environment {
        helper: DefId,
        entry: ValueId,
        environment_component: u32,
        environment_byte_offset: u32,
        source_path: Box<[u16]>,
        capture_ordinal: u32,
        field_component: u32,
        payload_offset: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCaptureReadBinding {
    pub(crate) definition: DefId,
    pub(crate) instruction: u32,
    pub(crate) source_value: ValueId,
    pub(crate) source_path: Box<[u16]>,
    pub(crate) semantic: SemanticType,
    pub(crate) representation: u32,
    pub(crate) read: PrivateCaptureRead,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCaptureReads {
    pub(crate) native_target_bytes: Box<[u8]>,
    /// Key is the real definition/instruction, not merely a source node: a
    /// retained construction can have more than one executable occurrence.
    pub(crate) constructions:
        BTreeMap<(DefId, u32), (NodeId, DefId, Vec<PrivateCaptureReadBinding>)>,
    /// Scalar/Unit projections in actual helper bodies, not only Curry sites.
    pub(crate) projections: BTreeMap<(DefId, u32), PrivateCaptureReadBinding>,
}

pub(crate) struct PrivateCaptureReadProgram {
    source: PrivateCaptureLayoutProgram,
    reads: PrivateCaptureReads,
}

impl PrivateCaptureReadProgram {
    pub(crate) fn bind(source: PrivateCaptureLayoutProgram) -> Result<Self> {
        source.validate_target(source.source().source().target())?;
        let reads = derive(source.source().source().transport(), source.layouts())?;
        Ok(Self { source, reads })
    }

    pub(crate) fn source(&self) -> &PrivateCaptureLayoutProgram {
        &self.source
    }

    pub(crate) fn reads(&self) -> &PrivateCaptureReads {
        &self.reads
    }

    pub(crate) fn validate_target(&self, target: &SelectedTarget) -> Result<()> {
        // R15: the raw validator below always validates the retained parent
        // target before its complete local replay. Equal immutable targets
        // need that parent replay once; unequal targets retain the original
        // requested-target then retained-target order. No cached authority.
        if target != self.source.source().source().target() {
            self.source.validate_target(target)?;
        }
        self.validate_reads(&self.reads)
    }

    pub(crate) fn validate_reads(&self, raw: &PrivateCaptureReads) -> Result<()> {
        self.source
            .validate_target(self.source.source().source().target())?;
        let expected = derive(
            self.source.source().source().transport(),
            self.source.layouts(),
        )?;
        ensure!(
            raw == &expected,
            "private capture reads differ from owned source/schema replay"
        );
        Ok(())
    }
}

fn scalar(semantic: &SemanticType) -> bool {
    matches!(
        semantic,
        SemanticType::Unit | SemanticType::I64 | SemanticType::Bool
    )
}

fn binding(
    program: &PrivateTransport,
    layouts: &PrivateCaptureLayouts,
    function: &PrivateFunction,
    instruction: u32,
    value: ValueId,
    path: &[u16],
    semantic: &SemanticType,
    representation: u32,
) -> Result<PrivateCaptureReadBinding> {
    ensure!(
        scalar(semantic),
        "private physical capture read is not scalar/Unit"
    );
    let actual =
        super::transport::capture_semantic(&function.values[value.0 as usize].semantic, path)?;
    ensure!(
        &actual == semantic,
        "private physical capture source semantic differs"
    );
    let read = resolve(program, layouts, function, value, path, semantic)?;
    Ok(PrivateCaptureReadBinding {
        definition: function.definition,
        instruction,
        source_value: value,
        source_path: path.to_vec().into_boxed_slice(),
        semantic: semantic.clone(),
        representation,
        read,
    })
}

fn resolve(
    program: &PrivateTransport,
    layouts: &PrivateCaptureLayouts,
    function: &PrivateFunction,
    value: ValueId,
    path: &[u16],
    semantic: &SemanticType,
) -> Result<PrivateCaptureRead> {
    let data = &function.values[value.0 as usize];
    // Follow only real structural aliases. In particular, an Environment value
    // obtained by logical Fst is not a newly loaded raw pointer. Its entire
    // logical path must remain attached to the original helper environment.
    if let PrivateValueOrigin::Instruction(id) = data.origin {
        let instruction = &function.instructions[id as usize];
        let projection = match &instruction.operation {
            Op::LogicalField(field) => Some(*field),
            Op::Store { operation, .. } => operation.field(),
            _ => None,
        };
        if let Some(field) = projection {
            let mut whole = vec![field];
            whole.extend_from_slice(path);
            return resolve(
                program,
                layouts,
                function,
                instruction.inputs[0],
                &whole,
                semantic,
            );
        }
        if matches!(instruction.operation, Op::Product) && !path.is_empty() {
            let selected = *instruction
                .inputs
                .get(usize::from(path[0]))
                .ok_or_else(|| anyhow!("private capture product source field missing"))?;
            return resolve(program, layouts, function, selected, &path[1..], semantic);
        }
    }

    let mut representation = data.representation;
    let mut component = 0u32;
    let mut byte_offset = 0u32;
    for (position, &field) in path.iter().enumerate() {
        let row = &program.representations[representation as usize];
        if let SemanticType::Environment(payload) = &row.semantic {
            ensure!(
                value == function.entry && matches!(data.origin, PrivateValueOrigin::Parameter),
                "private capture environment has no actual hidden-parameter origin"
            );
            let hidden_end = component
                .checked_add(1)
                .ok_or_else(|| anyhow!("private hidden component overflow"))?;
            let hidden = function
                .contract
                .parameter_bindings
                .iter()
                .find(|binding| {
                    let parameter = &function.contract.parameters[binding.parameter as usize];
                    parameter.source_ordinal.is_none()
                        && parameter.access
                            == super::transport::PrivateParameterAccess::BorrowHiddenEnvironment
                        && binding.components == (component..hidden_end)
                })
                .ok_or_else(|| {
                    anyhow!("private capture read lacks the exact borrowed hidden parameter")
                })?;
            ensure!(
                hidden.components.start == component,
                "private hidden component changed"
            );
            let schema = layouts
                .by_helper
                .get(&function.definition)
                .ok_or_else(|| anyhow!("private helper has no physical capture schema"))?;
            ensure!(
                schema.captured_semantic_bytes.as_ref() == payload.canonical_bytes()?.as_slice(),
                "private hidden environment payload differs from its actual helper schema"
            );
            let remaining = &path[position..];
            let semantic_bytes = semantic.canonical_bytes()?;
            let mut candidates = schema.fields.iter().filter(|capture| {
                capture.source_path.as_ref() == remaining
                    && capture.semantic_bytes.as_ref() == semantic_bytes.as_slice()
            });
            let capture = candidates.next().ok_or_else(|| {
                anyhow!("private logical environment path has no stored capture field")
            })?;
            ensure!(
                candidates.next().is_none(),
                "private environment capture path is ambiguous"
            );
            if *semantic == SemanticType::Unit {
                ensure!(
                    capture.offset.is_none() && capture.components.is_empty(),
                    "private Unit capture has bytes"
                );
                return Ok(PrivateCaptureRead::Elided);
            }
            ensure!(
                capture.components.len() == 1,
                "private scalar capture must have one physical component"
            );
            let physical = &capture.components[0];
            ensure!(
                matches!(
                    (semantic, physical.kind),
                    (SemanticType::I64, PrivateComponent::I64)
                        | (SemanticType::Bool, PrivateComponent::Bool)
                ),
                "private capture read kind differs from nominal scalar"
            );
            let full_layout = &program.storage_layouts[data.representation as usize];
            ensure!(
                full_layout.component_offsets.get(component as usize) == Some(&byte_offset),
                "private hidden environment component geometry differs"
            );
            return Ok(PrivateCaptureRead::Environment {
                helper: function.definition,
                entry: value,
                environment_component: component,
                environment_byte_offset: byte_offset,
                source_path: remaining.to_vec().into_boxed_slice(),
                capture_ordinal: capture.ordinal,
                field_component: physical.component,
                payload_offset: physical.offset,
            });
        }
        ensure!(
            matches!(row.semantic, SemanticType::Product(_)) && field < 2,
            "private physical projection requires a whole binary product"
        );
        let selected = usize::from(field);
        component = component
            .checked_add(
                row.ranges
                    .get(selected)
                    .ok_or_else(|| anyhow!("private capture component range absent"))?
                    .start,
            )
            .ok_or_else(|| anyhow!("private capture component overflow"))?;
        byte_offset = byte_offset
            .checked_add(
                *program.storage_layouts[representation as usize]
                    .field_offsets
                    .get(selected)
                    .ok_or_else(|| anyhow!("private capture field offset absent"))?,
            )
            .ok_or_else(|| anyhow!("private capture source offset overflow"))?;
        representation = *row
            .fields
            .get(selected)
            .ok_or_else(|| anyhow!("private capture whole field absent"))?;
    }
    let selected = &program.representations[representation as usize];
    ensure!(
        &selected.semantic == semantic,
        "private physical capture lost selected semantic identity"
    );
    if *semantic == SemanticType::Unit {
        ensure!(
            selected.components.is_empty(),
            "private Unit source acquired a component"
        );
        return Ok(PrivateCaptureRead::Elided);
    }
    ensure!(
        matches!(
            (semantic, selected.components.as_slice()),
            (SemanticType::I64, [PrivateComponent::I64])
                | (SemanticType::Bool, [PrivateComponent::Bool])
        ),
        "private capture source is not a complete nominal scalar"
    );
    ensure!(
        program.storage_layouts[data.representation as usize]
            .component_offsets
            .get(component as usize)
            == Some(&byte_offset),
        "private scalar source component geometry differs"
    );
    Ok(PrivateCaptureRead::Value {
        value,
        component,
        byte_offset,
    })
}

fn derive(
    program: &PrivateTransport,
    layouts: &PrivateCaptureLayouts,
) -> Result<PrivateCaptureReads> {
    ensure!(
        program.native_target_bytes == layouts.native_target_bytes,
        "private capture-read runtime/target identity differs"
    );
    let mut reads = PrivateCaptureReads {
        native_target_bytes: program.native_target_bytes.clone(),
        constructions: BTreeMap::new(),
        projections: BTreeMap::new(),
    };
    for (&definition, function) in &program.functions {
        for (ordinal, instruction) in function.instructions.iter().enumerate() {
            let id = u32::try_from(ordinal)
                .map_err(|_| anyhow!("private capture instruction ordinal overflow"))?;
            match &instruction.operation {
                Op::MakeClosure { closure } => {
                    let closure = &program.closures[*closure as usize];
                    ensure!(
                        layouts.by_construction.get(&closure.node) == Some(&closure.helper),
                        "private physical construction/helper association changed"
                    );
                    let mut fields = Vec::new();
                    for capture in &closure.captures {
                        fields.push(binding(
                            program,
                            layouts,
                            function,
                            id,
                            instruction.inputs[0],
                            &capture.source_path,
                            &capture.semantic,
                            capture.representation,
                        )?);
                    }
                    ensure!(
                        reads
                            .constructions
                            .insert((definition, id), (closure.node, closure.helper, fields))
                            .is_none(),
                        "private capture instruction repeated"
                    );
                }
                Op::LogicalField(_) | Op::Store { .. } => {
                    let selected = &function.values[instruction.result.0 as usize];
                    let is_projection = matches!(instruction.operation, Op::LogicalField(_))
                        || matches!(&instruction.operation, Op::Store { operation, .. } if operation.field().is_some());
                    if is_projection && scalar(&selected.semantic) {
                        let read = binding(
                            program,
                            layouts,
                            function,
                            id,
                            instruction.result,
                            &[],
                            &selected.semantic,
                            selected.representation,
                        )?;
                        reads.projections.insert((definition, id), read);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(reads)
}

/// A checked compiler read census, never PrivateCaptureReadProgram admission.
pub(super) struct PrivateCaptureReadRequirements<'a> {
    source: super::capture_layout::PrivateCaptureLayoutRequirements<'a>,
    reads: PrivateCaptureReads,
}
impl<'a> PrivateCaptureReadRequirements<'a> {
    pub(super) fn bind(source: super::capture_layout::PrivateCaptureLayoutRequirements<'a>,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<Self>
    {
        source.validate(source.transport(), limits)?;
        let reads = derive(source.transport().transport(), source.layouts())?;
        let result = Self { source, reads };
        result.validate(result.transport(), limits)?;
        Ok(result)
    }
    pub(super) fn validate(&self, source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<()>
    {
        self.source.validate(source, limits)?;
        ensure!(self.reads == derive(source.transport(), self.source.layouts())?,
            "L2 capture read requirements differ from complete source replay");
        Ok(())
    }
    pub(super) fn transport(&self) -> &'a super::transport::PrivateTransportProgram { self.source.transport() }
    pub(super) fn report(&self) -> &super::sequence_ownership::PrivateSequenceOwnershipReport { self.source.report() }
    pub(super) fn layouts(&self) -> &PrivateCaptureLayouts { self.source.layouts() }
    pub(super) fn reads(&self) -> &PrivateCaptureReads { &self.reads }
}

#[cfg(test)]
impl PrivateCaptureReadRequirements<'_> {
    pub(super) fn corrupt_bridge_for_test(&mut self, case: u8) {
        match case {
            0 => self.source.delete_layouts_for_test(),
            1 => { assert!(!self.reads.constructions.is_empty()); self.reads.constructions.clear(); }
            3 => self.source.change_limits_for_test(),
            _ => panic!("unknown bridge corruption case"),
        }
    }
}
