//! Exact target payload schemas for admitted scalar/Unit Curry captures.
//! Storage selection, allocation headers, reference counts and executable loads
//! are deliberately not supplied by a payload schema.
use super::sequence_ownership::PrivateSequenceOwnershipProgram;
use super::transport::{PrivateComponent, PrivateTransport};
use crate::compiler::target_layout::{SelectedTarget, align_up};
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::ids::BoundId;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId, PrivateP0MonoId as NodeId};
use anyhow::{Result, anyhow, ensure};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCaptureComponent {
    /// Component within one complete logical capture; never a new binder.
    pub(crate) component: u32,
    pub(crate) kind: PrivateComponent,
    pub(crate) offset: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCaptureField {
    pub(crate) ordinal: u32,
    pub(crate) binder: BoundId,
    pub(crate) authority: CaptureSourceAuthority,
    pub(crate) source_path: Box<[u16]>,
    pub(crate) representation: u32,
    pub(crate) semantic_bytes: Box<[u8]>,
    /// Empty captures still have a logical field, but no physical component.
    pub(crate) offset: Option<u32>,
    pub(crate) size: u32,
    pub(crate) alignment: u32,
    pub(crate) components: Vec<PrivateCaptureComponent>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCaptureSchema {
    pub(crate) helper: DefId,
    pub(crate) helper_contract: Box<[u8]>,
    pub(crate) captured_semantic_bytes: Box<[u8]>,
    pub(crate) fields: Vec<PrivateCaptureField>,
    pub(crate) payload_size: u32,
    pub(crate) payload_alignment: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCaptureLayouts {
    pub(crate) native_target_bytes: Box<[u8]>,
    pub(crate) by_helper: BTreeMap<DefId, PrivateCaptureSchema>,
    pub(crate) by_construction: BTreeMap<NodeId, DefId>,
}
pub(crate) struct PrivateCaptureLayoutProgram {
    source: PrivateSequenceOwnershipProgram,
    layouts: PrivateCaptureLayouts,
}
impl PrivateCaptureLayoutProgram {
    pub(crate) fn plan(source: PrivateSequenceOwnershipProgram) -> Result<Self> {
        source.validate_target(source.source().target())?;
        let layouts = derive(source.source().transport(), source.source().target())?;
        Ok(Self { source, layouts })
    }
    pub(crate) fn source(&self) -> &PrivateSequenceOwnershipProgram {
        &self.source
    }
    pub(crate) fn layouts(&self) -> &PrivateCaptureLayouts {
        &self.layouts
    }
    pub(crate) fn validate_target(&self, target: &SelectedTarget) -> Result<()> {
        // R15: the raw validator below always validates the retained parent
        // target before its complete local replay. Equal immutable targets
        // need that parent replay once; unequal targets retain the original
        // requested-target then retained-target order. No cached authority.
        if target != self.source.source().target() {
            self.source.validate_target(target)?;
        }
        self.validate_layouts(&self.layouts)
    }
    pub(crate) fn validate_layouts(&self, raw: &PrivateCaptureLayouts) -> Result<()> {
        self.source.validate_target(self.source.source().target())?;
        let expected = derive(
            self.source.source().transport(),
            self.source.source().target(),
        )?;
        ensure!(
            raw == &expected,
            "private capture layouts differ from owned-source/target replay"
        );
        Ok(())
    }
}
fn index(n: usize) -> Result<u32> {
    u32::try_from(n).map_err(|_| anyhow!("private capture ordinal overflow"))
}
fn derive(program: &PrivateTransport, target: &SelectedTarget) -> Result<PrivateCaptureLayouts> {
    target.validate_integrity()?;
    ensure!(
        program.native_target_bytes.as_ref() == target.native_identity().canonical_encoding(),
        "private capture target identity differs"
    );
    let mut result = PrivateCaptureLayouts {
        native_target_bytes: program.native_target_bytes.clone(),
        by_helper: BTreeMap::new(),
        by_construction: BTreeMap::new(),
    };
    for closure in &program.closures {
        let mut fields = Vec::new();
        for (ordinal, capture) in closure.captures.iter().enumerate() {
            ensure!(
                matches!(
                    capture.semantic,
                    super::semantic::SemanticType::Unit
                        | super::semantic::SemanticType::I64
                        | super::semantic::SemanticType::Bool
                ),
                "generic aggregate capture remains outside S1 physical transport"
            );
            let representation = &program.representations[capture.representation as usize];
            let layout = &program.storage_layouts[capture.representation as usize];
            ensure!(
                !capture.semantic.contains_owner(),
                "private capture layout requires separate C1 ownership for a managed capture"
            );
            // An environment reference itself needs lifetime/retention evidence,
            // even if its logical payload contains no sequence or callable.
            ensure!(
                representation.components.iter().all(|component| matches!(
                    component,
                    PrivateComponent::I64 | PrivateComponent::Bool
                )),
                "private capture layout cannot copy an unowned environment/function pointer"
            );
            ensure!(
                representation.semantic == capture.semantic
                    && representation.components.len() == layout.component_offsets.len(),
                "private capture representation association changed"
            );
            fields.push(PrivateCaptureField {
                ordinal: index(ordinal)?,
                binder: capture.binder,
                authority: capture.authority,
                source_path: capture.source_path.clone(),
                representation: capture.representation,
                semantic_bytes: representation.semantic_bytes.clone(),
                offset: None,
                size: layout.size,
                alignment: layout.alignment,
                components: Vec::new(),
            });
        }
        // Match the established whole-capture packing order: descending
        // alignment, then complete size, then logical capture ordinal. Unit
        // fields remain present in source order and occupy no payload bytes.
        let mut order: Vec<_> = (0..fields.len()).filter(|i| fields[*i].size != 0).collect();
        order.sort_by(|a, b| {
            fields[*b]
                .alignment
                .cmp(&fields[*a].alignment)
                .then(fields[*b].size.cmp(&fields[*a].size))
                .then(a.cmp(b))
        });
        let mut size = 0u32;
        let mut alignment = 1u32;
        for ordinal in order {
            let field = &mut fields[ordinal];
            size = align_up(size, field.alignment)?;
            field.offset = Some(size);
            let representation = &program.representations[field.representation as usize];
            let layout = &program.storage_layouts[field.representation as usize];
            for (component, (kind, relative)) in representation
                .components
                .iter()
                .zip(&layout.component_offsets)
                .enumerate()
            {
                let offset = size
                    .checked_add(*relative)
                    .ok_or_else(|| anyhow!("private capture component offset overflow"))?;
                field.components.push(PrivateCaptureComponent {
                    component: index(component)?,
                    kind: *kind,
                    offset,
                });
            }
            size = size
                .checked_add(field.size)
                .ok_or_else(|| anyhow!("private capture payload size overflow"))?;
            alignment = alignment.max(field.alignment);
        }
        ensure!(
            alignment <= target.layout().maximum_aggregate_alignment,
            "private capture payload exceeds selected target alignment"
        );
        let schema = PrivateCaptureSchema {
            helper: closure.helper,
            helper_contract: closure.helper_contract.clone(),
            captured_semantic_bytes: closure
                .captured_semantic
                .canonical_bytes()?
                .into_boxed_slice(),
            fields,
            payload_size: align_up(size, alignment)?,
            payload_alignment: alignment,
        };
        validate_schema(&schema, program, target)?;
        if let Some(existing) = result.by_helper.get(&closure.helper) {
            ensure!(
                existing == &schema,
                "private helper has inconsistent capture construction schemas"
            );
        } else {
            result.by_helper.insert(closure.helper, schema);
        }
        ensure!(
            result
                .by_construction
                .insert(closure.node, closure.helper)
                .is_none(),
            "private capture construction repeated"
        );
    }
    Ok(result)
}
fn validate_schema(
    schema: &PrivateCaptureSchema,
    program: &PrivateTransport,
    target: &SelectedTarget,
) -> Result<()> {
    use crate::lir::types::LirType;
    let mut units = Vec::new();
    let mut components = Vec::new();
    for (ordinal, field) in schema.fields.iter().enumerate() {
        ensure!(
            field.ordinal == index(ordinal)?,
            "private capture logical ordinal changed"
        );
        let representation = &program.representations[field.representation as usize];
        let layout = &program.storage_layouts[field.representation as usize];
        ensure!(
            field.semantic_bytes == representation.semantic_bytes
                && field.size == layout.size
                && field.alignment == layout.alignment,
            "private capture whole semantic/layout identity differs"
        );
        if field.size == 0 {
            ensure!(
                field.offset.is_none()
                    && field.components.is_empty()
                    && representation.components.is_empty(),
                "private Unit capture acquired a physical field"
            );
            continue;
        }
        let base = field
            .offset
            .ok_or_else(|| anyhow!("private capture storage location absent"))?;
        let end = base
            .checked_add(field.size)
            .ok_or_else(|| anyhow!("private capture extent overflow"))?;
        ensure!(
            base % field.alignment == 0 && end <= schema.payload_size,
            "private capture whole field exceeds or misaligns its payload"
        );
        units.push(base..end);
        ensure!(
            field.components.len() == representation.components.len(),
            "private capture dropped a physical component"
        );
        for (ordinal, component) in field.components.iter().enumerate() {
            ensure!(
                component.component == index(ordinal)?
                    && component.kind == representation.components[ordinal]
                    && component.offset
                        == base
                            .checked_add(layout.component_offsets[ordinal])
                            .ok_or_else(|| anyhow!("private capture offset overflow"))?,
                "private capture component differs from its complete field"
            );
            let ty = match component.kind {
                PrivateComponent::I64 => LirType::I64,
                PrivateComponent::Bool => LirType::Bool,
                _ => {
                    return Err(anyhow!(
                        "private capture component needs managed storage evidence"
                    ));
                }
            };
            let scalar = target.layout().scalar(&ty)?;
            let component_end = component
                .offset
                .checked_add(scalar.size)
                .ok_or_else(|| anyhow!("private capture scalar extent overflow"))?;
            ensure!(
                component.offset % scalar.alignment == 0
                    && component.offset >= base
                    && component_end <= end,
                "private capture component exceeds its whole field"
            );
            components.push(component.offset..component_end);
        }
    }
    units.sort_by_key(|range| range.start);
    components.sort_by_key(|range| range.start);
    ensure!(
        units.windows(2).all(|pair| pair[0].end <= pair[1].start)
            && components
                .windows(2)
                .all(|pair| pair[0].end <= pair[1].start),
        "private capture physical fields overlap"
    );
    ensure!(
        schema.payload_alignment != 0 && schema.payload_size % schema.payload_alignment == 0,
        "private capture payload tail padding differs"
    );
    Ok(())
}

/// Compiler requirements only; distinct from PrivateCaptureLayoutProgram.
/// The retained owner is borrowed immutably. No admitted ownership token exists.
pub(super) struct PrivateCaptureLayoutRequirements<'a> {
    source: &'a super::transport::PrivateTransportProgram,
    source_requirements: super::scan_realization::PrivateScanSourceRealization,
    limits: super::sequence_ownership::PrivateSequenceAnalysisLimits,
    layouts: PrivateCaptureLayouts,
}
impl<'a> PrivateCaptureLayoutRequirements<'a> {
    pub(super) fn plan(source: &'a super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<Self>
    {
        let source_requirements = super::scan_realization::PrivateScanSourceRealization::for_source(source, limits)?;
        let layouts = derive(source.transport(), source.target())?;
        let result = Self { source, source_requirements, limits, layouts };
        result.validate(source, limits)?;
        Ok(result)
    }
    pub(super) fn validate(&self, source: &super::transport::PrivateTransportProgram,
        limits: super::sequence_ownership::PrivateSequenceAnalysisLimits) -> Result<()>
    {
        source.validate_target(source.target())?;
        source.validate_transport(self.source.transport())?;
        ensure!(self.limits == limits, "L2 layout requirements analysis limits differ");
        self.source_requirements.validate_owned_source(source, limits)?;
        ensure!(self.layouts == derive(source.transport(), source.target())?,
            "L2 layout requirements differ from complete source replay");
        Ok(())
    }
    pub(super) fn transport(&self) -> &'a super::transport::PrivateTransportProgram { self.source }
    pub(super) fn report(&self) -> &super::sequence_ownership::PrivateSequenceOwnershipReport {
        self.source_requirements.custody()
    }
    pub(super) fn layouts(&self) -> &PrivateCaptureLayouts { &self.layouts }
}

#[cfg(test)]
impl PrivateCaptureLayoutRequirements<'_> {
    pub(super) fn delete_layouts_for_test(&mut self) {
        assert!(!self.layouts.by_helper.is_empty()); self.layouts.by_helper.clear();
    }
    pub(super) fn change_limits_for_test(&mut self) { self.limits.steps += 1; }
}
