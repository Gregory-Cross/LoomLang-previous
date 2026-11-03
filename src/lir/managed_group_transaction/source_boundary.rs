// PROPOSED T3 first split: checked UNKNOWN-TAG IDENTITY BODY SHAPE only.
// No caller frame, invocation epoch, group custody or result publication is issued.
use super::{
    CheckedCustodyAbi, CheckedCustodyOwnership, CheckedRoots, CustodyAbiCheck, CustodyRequirement,
    CustodyRoots, check_custody_abi,
};
use crate::lir::function::{
    BlockOrigin, EnvironmentOrigin, FunctionOrigin, LirCallingConvention, OwnedOrigin,
    ValueDefinition, ValueOwnership,
};
use crate::lir::ids::{BlockId, LirFunctionId, ValueId};
use crate::lir::inst::Terminator;
use crate::lir::module::LirModule;
use crate::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};
use crate::lir::types::{ParameterOwnership, SumGroupBoundary, SumGroupDescriptor};
use crate::pcg::ids::CallableEntrySignatureId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdentityBodyMissing {
    CustodyProfile,
    SupportedCustodyProfile,
    SupportedIdentityBody,
    CallerOrderedFrames,
    CallSiteLineage,
    InvocationEpoch,
    WholeParentAndEmptyRecipe,
    FreshResultPublication,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum IdentityBodyError {
    Unavailable(IdentityBodyMissing),
    Function,
    SourceIdentity,
    Protocol,
    CompleteAbi,
    Custody(String),
    GroupIdentity,
    Parameter { lane: usize },
    Return { lane: usize },
    Provenance,
}
// SOURCE: private fields; every borrowed view stays tied to one immutable module.
// This is not a validated-module token or a checked ownership boundary.
pub(crate) struct CheckedIdentityBodyShape<'a> {
    module: &'a LirModule,
    function: LirFunctionId,
    protocol: CallableEntrySignatureId,
    entry: BlockId,
    checked_abi: CheckedCustodyAbi<'a>,
    parameter: &'a SumGroupDescriptor,
    result: &'a SumGroupDescriptor,
}
impl std::fmt::Debug for CheckedIdentityBodyShape<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckedIdentityBodyShape")
            .field("function", &self.function)
            .field("entry", &self.entry)
            .finish_non_exhaustive()
    }
}
impl CheckedIdentityBodyShape<'_> {
    pub(crate) fn module(&self) -> &LirModule {
        self.module
    }
    pub(crate) fn function(&self) -> LirFunctionId {
        self.function
    }
    pub(crate) fn protocol(&self) -> CallableEntrySignatureId {
        self.protocol
    }
    pub(crate) fn entry(&self) -> BlockId {
        self.entry
    }
    pub(crate) fn checked_abi(&self) -> &CheckedCustodyAbi<'_> {
        &self.checked_abi
    }
    pub(crate) fn parameter_group(&self) -> &SumGroupDescriptor {
        self.parameter
    }
    pub(crate) fn result_group(&self) -> &SumGroupDescriptor {
        self.result
    }
    pub(crate) fn complete_return_lineage(&self) -> &[ValueId] {
        // SOURCE: constructor proved actual Return == ALL actual entry parameters.
        &self.module.functions[self.function].blocks[self.entry].params
    }
    pub(crate) fn unknown_tag_parameter(&self) -> ValueId {
        self.complete_return_lineage()[self.parameter.tag_position]
    }
    pub(crate) fn required_caller_bindings(&self) -> [IdentityBodyMissing; 5] {
        [
            IdentityBodyMissing::CallerOrderedFrames,
            IdentityBodyMissing::CallSiteLineage,
            IdentityBodyMissing::InvocationEpoch,
            IdentityBodyMissing::WholeParentAndEmptyRecipe,
            IdentityBodyMissing::FreshResultPublication,
        ]
    }
}
/// SOURCE: exact flat-group identity BODY only, on the original function.
/// Unsupported helpers remain unavailable. No old K entry point is broadened.
pub(crate) fn check_unknown_tag_identity_body(
    module: &LirModule,
    function_id: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<CheckedIdentityBodyShape<'_>, IdentityBodyError> {
    use IdentityBodyError as E;
    let function = module.functions.get(function_id).ok_or(E::Function)?;
    let FunctionOrigin::Source(definition) = function.origin else {
        return Err(E::SourceIdentity);
    };
    if function.calling_convention != LirCallingConvention::LoomInternal
        || function.semantic_signature.is_none()
        || module
            .functions
            .values()
            .filter(|f| f.source_def_id() == Some(definition))
            .count()
            != 1
    {
        return Err(E::SourceIdentity);
    }
    if module
        .callable_signatures
        .by_definition
        .get(definition)
        .copied()
        .flatten()
        != Some(protocol)
    {
        return Err(E::Protocol);
    }
    let abi_id = module
        .callable_signatures
        .abi(protocol)
        .map_err(|_| E::Protocol)?;
    if module.abi_signatures.get(abi_id) != Some(&function.abi_signature) {
        return Err(E::CompleteAbi);
    }
    let checked = match check_custody_abi(
        module,
        &function.abi_signature,
        CustodyRoots::Protocol(protocol),
        CustodyRequirement::Optional,
    )
    .map_err(|e| E::Custody(e.to_string()))?
    {
        CustodyAbiCheck::Absent => return Err(E::Unavailable(IdentityBodyMissing::CustodyProfile)),
        CustodyAbiCheck::Unsupported(_) => {
            return Err(E::Unavailable(IdentityBodyMissing::SupportedCustodyProfile));
        }
        CustodyAbiCheck::Checked(c) => c,
    };
    if checked.roots() != CheckedRoots::Protocol(protocol) {
        return Err(E::Protocol);
    }
    if checked.group_count() != 2 {
        return Err(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody));
    }
    let p = checked.group(0).ok_or(E::GroupIdentity)?;
    let r = checked.group(1).ok_or(E::GroupIdentity)?;
    if p.boundary() != SumGroupBoundary::Parameter
        || r.boundary() != SumGroupBoundary::Result
        || p.ownership() != CheckedCustodyOwnership::Consumed
        || r.ownership() != CheckedCustodyOwnership::Produced
    {
        return Err(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody));
    }
    let p = p.descriptor();
    let r = r.descriptor();
    let abi = &function.abi_signature;
    // SOURCE: exact semantic root/path/layout/logical/physical identity, not fingerprint equality.
    if p.semantic_root != r.semantic_root
        || p.semantic_sum != r.semantic_sum
        || p.path != r.path
        || p.layout != r.layout
        || p.logical != r.logical
        || p.physical != r.physical
        || p.tag_position != r.tag_position
        || p.logical_range != r.logical_range
        || p.logical_range != (0..abi.params.len())
        || r.logical_range != (0..abi.returns.len())
    {
        return Err(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody));
    }
    let entry = function
        .entry_block
        .ok_or(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody))?;
    let block = function
        .blocks
        .get(entry)
        .ok_or(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody))?;
    if function.blocks.len() != 1
        || block.origin != BlockOrigin::Semantic
        || !function.instructions.is_empty()
        || !block.instructions.is_empty()
    {
        return Err(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody));
    }
    let Some(term) = block.terminator.as_ref() else {
        return Err(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody));
    };
    let Terminator::Return { values } = &term.operation else {
        return Err(E::Unavailable(IdentityBodyMissing::SupportedIdentityBody));
    };
    if block.params.len() != abi.params.len()
        || function.values.len() != block.params.len()
        || values.len() != abi.returns.len()
    {
        return Err(E::GroupIdentity);
    }
    let mut owned = 0;
    for (lane, (&value, parameter)) in block.params.iter().zip(&abi.params).enumerate() {
        let data = function.values.get(value).ok_or(E::Parameter { lane })?;
        let index = u16::try_from(lane).map_err(|_| E::Parameter { lane })?;
        if data.definition
            != (ValueDefinition::BlockParameter {
                block: entry,
                index,
            })
            || data.lir_type != parameter.ty
            || data.representation != parameter.representation
        {
            return Err(E::Parameter { lane });
        }
        let atom = match parameter.ownership {
            ParameterOwnership::Trivial => {
                if data.ownership != ValueOwnership::Trivial
                    || data.ownership_atom.is_some()
                    || data.environment_origin.is_some()
                {
                    return Err(E::Parameter { lane });
                }
                None
            }
            ParameterOwnership::Consumed => {
                if data.ownership
                    != (ValueOwnership::Owned {
                        origin: OwnedOrigin::Parameter(index),
                    })
                    || data.environment_origin != Some(EnvironmentOrigin::RcHeap)
                {
                    return Err(E::Parameter { lane });
                }
                let atom = data.ownership_atom.expand().ok_or(E::Parameter { lane })?;
                let record = function
                    .ownership_provenance
                    .atoms
                    .get(atom)
                    .ok_or(E::Parameter { lane })?;
                let OwnershipAtomOrigin::Owned { token, source } = record.origin else {
                    return Err(E::Parameter { lane });
                };
                if record.representation != Some(parameter.representation)
                    || source != OwnershipAtomSource::Parameter(index)
                    || function
                        .ownership_provenance
                        .tokens
                        .get(token)
                        .map(|t| t.source)
                        != Some(source)
                {
                    return Err(E::Parameter { lane });
                }
                owned += 1;
                Some(atom)
            }
            ParameterOwnership::Borrowed => return Err(E::GroupIdentity),
        };
        if function
            .ownership_provenance
            .bundles
            .values()
            .filter(|b| {
                b.values.as_slice() == [value]
                    && b.representation == parameter.representation
                    && b.ownership_atom.expand() == atom
                    && b.field_atoms.len() == 1
                    && b.field_atoms[0].expand() == atom
            })
            .count()
            != 1
        {
            return Err(E::Parameter { lane });
        }
        if values[lane] != value {
            return Err(E::Return { lane });
        }
        let result = &abi.returns[lane];
        if data.lir_type != result.ty || data.representation != result.representation {
            return Err(E::Return { lane });
        }
    }
    let immortal =
        &function.ownership_provenance.atoms[function.ownership_provenance.immortal_static()];
    if immortal.origin != OwnershipAtomOrigin::ImmortalStatic
        || immortal.representation.is_some()
        || !function.ownership_provenance.regions.is_empty()
        || !function.ownership_provenance.aggregate_consumes.is_empty()
        || function.ownership_provenance.atoms.len() != owned + 1
        || function.ownership_provenance.tokens.len() != owned
        || function.ownership_provenance.bundles.len() != block.params.len()
        || !function.ownership_provenance.phis.is_empty()
        || !function.ownership_provenance.edge_plans.is_empty()
        || !function.ownership_provenance.sum_consumes.is_empty()
        || !function
            .ownership_provenance
            .same_variant_sum_phis
            .is_empty()
    {
        return Err(E::Provenance);
    }
    Ok(CheckedIdentityBodyShape {
        module,
        function: function_id,
        protocol,
        entry,
        checked_abi: checked,
        parameter: p,
        result: r,
    })
}

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::analyze_helper_call_source;

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::profiled_whole_sum::{
    check_decided_call_result_group, check_decided_entry_group, check_decided_identity_body,
    check_decided_identity_return, check_decided_return_reading, decided_entry_frame,
};

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::profiled_whole_sum::check_decided_call_payload_tag;

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::profiled_whole_sum::validate_decided_identity_after_shapes;

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::profiled_whole_sum::ordinary_after_shapes_probe;

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::profiled_whole_sum::{
    check_decided_call_arguments, check_decided_entry_first_call_consumption,
};

#[cfg(test)]
pub(crate) use crate::lir::ownership_validator::{
    DecidedConditionalCallSource, analyze_decided_conditional_call_source,
};
