#[path = "native_l1_plan.rs"]
pub(crate) mod native_l1_plan;

#[path = "native_s2_plan.rs"]
pub(crate) mod native_s2_plan;

use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::target_layout::{
    SelectedTarget, TargetLayoutFingerprint, align_up, fingerprint_layout,
};
use crate::lir::function::{
    FunctionOrigin, LirCallingConvention, NativeEnvironmentOrigin, ValueOwnership,
};
use crate::lir::ids::{
    AbiSignatureId, BackendBlockId, BackendInstId, BackendValueId, BlockId, BorrowRegionId,
    CaptureFieldId, CleanupPlanId, ClosureLayoutId, DictionaryCleanupPlanId, InstId, LirFunctionId,
    MaterializedSumLayoutId, OwnershipAtomId, OwnershipFrameId, RcAllocationDescriptorId,
    StackDictionarySlot, StackEnvironmentSlot, StaticDictionaryId, StaticEnvironmentId, ValueId,
};
use crate::lir::inst::{IntCondition, PoisonReason, SumVariant};
use crate::lir::ownership_validator::{
    ExceptionalTerminalKind, FailureAtomicity, FailureSite, OwnershipValidationReport,
};
use crate::lir::provenance::CleanupAction;
use crate::lir::status::BackendStatusIdentity;
use crate::lir::types::{
    AbiParameterRole, AbiSignature, LirType, ParameterOwnership, ResultOwnership,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::CallableEntrySignatureId;
use cranelift_entity::{PrimaryMap, SecondaryMap};
use smallvec::SmallVec;
use std::collections::{HashMap, HashSet};

pub struct BackendLegalLirModule {
    pub selected_target: SelectedTarget,
    pub functions: PrimaryMap<LirFunctionId, BackendLegalFunction>,
    pub frame_plans: FunctionFramePlanTable,
    pub descriptors: RcAllocationDescriptorTable,
    pub descriptor_by_layout: SecondaryMap<ClosureLayoutId, Option<RcAllocationDescriptorId>>,
    pub dictionary_descriptors:
        HashMap<crate::compiler::dictionary::DictionaryDescriptorKey, RcAllocationDescriptorId>,
    pub static_environments: StaticEnvironmentTable,
    pub static_dictionaries:
        PrimaryMap<StaticDictionaryId, crate::compiler::dictionary::MaterializedStaticDictionary>,
    pub dictionary_cleanup_plans: crate::compiler::dictionary::StackDictionaryCleanupPlanTable,
    pub dictionary_layouts: PrimaryMap<
        crate::pcg::ids::DictionarySchemaId,
        crate::compiler::dictionary::DictionaryLayout,
    >,
    pub physical_layouts: PrimaryMap<ClosureLayoutId, crate::lir::types::PhysicalClosureLayout>,
    pub representations: PrimaryMap<RepresentationId, crate::lir::module::Representation>,
    pub materialized_sum_layouts: PrimaryMap<
        MaterializedSumLayoutId,
        crate::compiler::representation_classifier::MaterializedSumLayout,
    >,
    pub abi_signatures: PrimaryMap<AbiSignatureId, AbiSignature>,
    /// Target-legal physical contracts indexed by the exact semantic ABI ID.
    /// Indirect calls consult this table directly; they never search for a
    /// function whose shape happens to resemble the requested protocol.
    pub physical_abi_signatures: PrimaryMap<AbiSignatureId, BackendAbiSignature>,
    pub function_ref_representation: RepresentationId,
    pub managed_environment_representation: RepresentationId,
    pub borrowed_environment_representation: RepresentationId,
    pub entry_point: Option<LirFunctionId>,
    native_callable_authority: Option<NativeCallableAuthority>,
    logical_ownership_report: OwnershipValidationReport,
    cleanup_validation_report: Option<BackendCleanupValidationReport>,
    private_p0_s1_source: Option<Box<crate::lir::module::LirModule>>,
    private_p0_s1_backend: Option<PrivateP0S1BackendBody>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeLocalSumCleanup {
    pub(crate) atom: OwnershipAtomId,
    pub(crate) tag: BackendValueId,
    pub(crate) bundle: crate::lir::ids::ValueBundleId,
    pub(crate) layout: MaterializedSumLayoutId,
    pub(crate) variant: SumVariant,
    pub(crate) payload: Box<[BackendValueId]>,
}

/// Native callable identity and its storage contract are published together.
/// Only storage legalization can construct the publication capability. Public
/// backend tables cannot rewrite this retained copy after legalization.
struct NativeCallableAuthority {
    functions: SecondaryMap<LirFunctionId, Option<NativeCallableContract>>,
    function_count: usize,
    representations: Vec<(RepresentationId, crate::lir::module::Representation)>,
    abi_signatures: Vec<(AbiSignatureId, AbiSignature)>,
    physical_abi_signatures: Vec<(AbiSignatureId, BackendAbiSignature)>,
    target: TargetLayoutFingerprint,
    builtin_representations: [RepresentationId; 3],
    local_sum_cleanups: HashMap<LirFunctionId, HashMap<BackendValueId, NativeLocalSumCleanup>>,
    local_sum_bodies: Vec<(LirFunctionId, PrivateP0S1BackendFunction)>,
    local_sum_layouts: Vec<(
        MaterializedSumLayoutId,
        crate::compiler::representation_classifier::MaterializedSumLayout,
    )>,
}

#[derive(Clone)]
struct NativeCallableContract {
    empty_unused_environment: bool,
    origin: FunctionOrigin,
    calling_convention: LirCallingConvention,
    abi_signature: AbiSignature,
    physical_abi: BackendAbiSignature,
    entry: Option<CallableEntrySignatureId>,
    parameters: Box<[Option<CallableEntrySignatureId>]>,
    result: Option<CallableEntrySignatureId>,
}

impl BackendLegalLirModule {
    pub(crate) fn retain_native_callable_authority(
        &mut self,
        source: &crate::lir::module::LirModule,
        _access: crate::compiler::storage_legalizer::StorageLegalizationAccess,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.native_callable_authority.is_none()
                && self.functions.len() == source.functions.len(),
            "native callable authority may be published only once for the complete storage result"
        );
        let mut functions = SecondaryMap::new();
        for (id, original) in source.functions.iter() {
            let emitted = self
                .functions
                .get(id)
                .ok_or_else(|| anyhow::anyhow!("native callable source function is absent"))?;
            anyhow::ensure!(
                emitted.origin == original.origin
                    && emitted.calling_convention == original.calling_convention
                    && emitted.abi_signature == original.abi_signature,
                "native callable function origin or ABI differs from source at publication"
            );
            let parameters = original
                .abi_signature
                .params
                .iter()
                .filter(|parameter| parameter.role == AbiParameterRole::User)
                .map(|parameter| {
                    source.representations.entries[parameter.representation]
                        .kind
                        .callable_signature()
                })
                .collect();
            let result = match original.abi_signature.returns.as_slice() {
                [result] => source.representations.entries[result.representation]
                    .kind
                    .callable_signature(),
                _ => None,
            };
            functions[id] = Some(NativeCallableContract {
                empty_unused_environment: match original.origin {
                    FunctionOrigin::ClosureHelper { helper } => {
                        source
                            .closure_planning
                            .helper_schema(helper)
                            .is_some_and(|schema| schema.fields.is_empty())
                            && hidden_environment_unused(emitted)
                    }
                    _ => false,
                },
                origin: original.origin,
                calling_convention: original.calling_convention,
                abi_signature: original.abi_signature.clone(),
                physical_abi: emitted.physical_abi.clone(),
                entry: original
                    .source_def_id()
                    .and_then(|definition| source.callable_signatures.by_definition[definition]),
                parameters,
                result,
            });
        }
        let mut local_sum_cleanups = HashMap::new();
        let mut sum_layouts = HashSet::new();
        for (id, original) in source.functions.iter() {
            let report = self.cleanup_validation_report().functions[id]
                .as_ref()
                .ok_or_else(|| {
                    anyhow::anyhow!("local sum cleanup lacks storage origin authority")
                })?;
            let live_tags = report
                .recoverable_instructions
                .iter()
                .filter_map(|site| site.cleanup.as_ref())
                .chain(
                    report
                        .exceptional_terminals
                        .iter()
                        .filter_map(|site| site.cleanup.as_ref()),
                )
                .flat_map(|binding| binding.actions.iter())
                .filter_map(|action| match action.physical {
                    BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => {
                        Some(operand)
                    }
                    _ => None,
                })
                .collect::<HashSet<_>>();
            let mut groups = HashMap::new();
            let mut memo = crate::lir::provenance::LocalSumCleanupMemo::default();
            for (tag, value) in original.values.iter() {
                if value.lir_type != LirType::I8
                    || !matches!(value.ownership, ValueOwnership::Owned { .. })
                {
                    continue;
                }
                let Some(atom) = value.ownership_atom.expand() else {
                    continue;
                };
                let Some(backend_tag) = report.origin.values[tag] else {
                    continue;
                };
                if !live_tags.contains(&backend_tag) {
                    continue;
                }
                if let Some((bundle, layout, variant)) =
                    crate::lir::provenance::local_sum_cleanup_in(
                        source, original, tag, atom, &mut memo,
                    )
                    .map_err(anyhow::Error::msg)?
                {
                    let record = &original.ownership_provenance.bundles[bundle];
                    let region =
                        &source.materialized_sum_layouts[layout].variant_regions[variant.ordinal()];
                    let payload = region
                        .owned_components
                        .iter()
                        .map(|component| {
                            report.origin.values[record.values
                                [region.component_range.start + usize::from(*component)]]
                            .ok_or_else(|| {
                                anyhow::anyhow!("local sum payload lacks exact storage origin")
                            })
                        })
                        .collect::<anyhow::Result<Vec<_>>>()?;
                    let group = NativeLocalSumCleanup {
                        atom,
                        tag: backend_tag,
                        bundle,
                        layout,
                        variant,
                        payload: payload.into_boxed_slice(),
                    };
                    if let Some(previous) = groups.insert(backend_tag, group.clone()) {
                        anyhow::ensure!(
                            previous == group,
                            "local sum storage origins alias different groups"
                        );
                    }
                    sum_layouts.insert(layout);
                }
            }
            // Every scalar release carrier must have a retained semantic
            // group. An origin gap is a refused lineage, never env fallback.
            for tag in &live_tags {
                if matches!(
                    self.functions[id].values[*tag].kind,
                    BackendValueKind::Scalar(LirType::I8)
                ) && !groups.contains_key(tag)
                {
                    anyhow::bail!(
                        "CG047UnsupportedLocalSumLineage: storage release lacks complete group origin"
                    );
                }
            }
            if !groups.is_empty() {
                local_sum_cleanups.insert(id, groups);
            }
        }
        self.native_callable_authority = Some(NativeCallableAuthority {
            local_sum_bodies: self
                .functions
                .iter()
                .filter(|(id, _)| local_sum_cleanups.contains_key(id))
                .map(|(id, body)| (id, PrivateP0S1BackendFunction::capture(body)))
                .collect(),
            local_sum_layouts: self
                .materialized_sum_layouts
                .iter()
                .filter(|(id, _)| sum_layouts.contains(id))
                .map(|(id, layout)| (id, layout.clone()))
                .collect(),
            local_sum_cleanups,
            functions,
            function_count: self.functions.len(),
            representations: self
                .representations
                .iter()
                .map(|(id, r)| (id, r.clone()))
                .collect(),
            abi_signatures: self
                .abi_signatures
                .iter()
                .map(|(id, a)| (id, a.clone()))
                .collect(),
            physical_abi_signatures: self
                .physical_abi_signatures
                .iter()
                .map(|(id, a)| (id, a.clone()))
                .collect(),
            target: self.target_fingerprint(),
            builtin_representations: [
                self.function_ref_representation,
                self.managed_environment_representation,
                self.borrowed_environment_representation,
            ],
        });
        Ok(())
    }

    pub(crate) fn validate_native_callable_authority(&self) -> anyhow::Result<()> {
        let retained = self
            .native_callable_authority
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("native callable authority is absent"))?;
        anyhow::ensure!(
            retained.function_count == self.functions.len()
                && retained.target == self.target_fingerprint()
                && retained.builtin_representations
                    == [
                        self.function_ref_representation,
                        self.managed_environment_representation,
                        self.borrowed_environment_representation,
                    ]
                && retained.representations.len() == self.representations.len()
                && retained.abi_signatures.len() == self.abi_signatures.len()
                && retained.physical_abi_signatures.len() == self.physical_abi_signatures.len(),
            "native callable storage contract table or target identity differs from trusted storage result"
        );
        for (id, retained) in retained.functions.iter() {
            let Some(retained) = retained else { continue };
            let current = self
                .functions
                .get(id)
                .ok_or_else(|| anyhow::anyhow!("native callable retained function is absent"))?;
            anyhow::ensure!(
                retained.origin == current.origin
                    && retained.calling_convention == current.calling_convention
                    && retained.abi_signature == current.abi_signature
                    && retained.physical_abi == current.physical_abi,
                "native callable function origin or ABI differs from trusted storage result"
            );
        }
        for (id, contract) in retained.functions.iter() {
            if let Some(contract) = contract {
                anyhow::ensure!(
                    !contract.empty_unused_environment
                        || hidden_environment_unused(&self.functions[id]),
                    "native callable helper environment differs from trusted storage result"
                );
            }
        }
        for (id, body) in &retained.local_sum_bodies {
            anyhow::ensure!(
                self.functions
                    .get(*id)
                    .is_some_and(|current| body.matches(current)),
                "local sum cleanup body differs from trusted storage result"
            );
        }
        for (id, layout) in &retained.local_sum_layouts {
            anyhow::ensure!(
                self.materialized_sum_layouts.get(*id) == Some(layout),
                "local sum cleanup layout differs from trusted storage result"
            );
        }
        for (id, groups) in &retained.local_sum_cleanups {
            let function = &self.functions[*id];
            for (tag, group) in groups {
                anyhow::ensure!(
                    group.tag == *tag
                        && function.values.get(*tag).is_some_and(|value| value
                            .ownership_atom
                            .expand()
                            == Some(group.atom)
                            && matches!(value.kind, BackendValueKind::Scalar(LirType::I8)))
                        && self
                            .materialized_sum_layouts
                            .get(group.layout)
                            .is_some_and(|layout| layout.variant_regions[group.variant.ordinal()]
                                .owned_components
                                .len()
                                == group.payload.len())
                        && group
                            .payload
                            .iter()
                            .all(|value| function.values.get(*value).is_some()),
                    "local sum cleanup descriptor differs for logical bundle {:?}",
                    group.bundle
                );
            }
        }
        for (id, original) in &retained.representations {
            let current = self.representations.get(*id).ok_or_else(|| {
                anyhow::anyhow!("native callable retained representation is absent")
            })?;
            anyhow::ensure!(
                current.kind == original.kind
                    && current.components == original.components
                    && current.aggregate == original.aggregate
                    && current.size == original.size
                    && current.alignment == original.alignment
                    && current.passing == original.passing
                    && current.ownership == original.ownership,
                "native callable representation differs from trusted storage result"
            );
        }
        for (id, original) in &retained.abi_signatures {
            anyhow::ensure!(
                self.abi_signatures.get(*id) == Some(original),
                "native callable indirect ABI differs from trusted storage result"
            );
        }
        for (id, original) in &retained.physical_abi_signatures {
            anyhow::ensure!(
                self.physical_abi_signatures.get(*id) == Some(original),
                "native callable indirect physical ABI differs from trusted storage result"
            );
        }
        Ok(())
    }

    fn native_callable_contract(&self, function: LirFunctionId) -> &NativeCallableContract {
        self.native_callable_authority
            .as_ref()
            .and_then(|authority| authority.functions.get(function))
            .and_then(Option::as_ref)
            .expect("native preflight requires complete trusted callable contracts")
    }

    /// The schema fact is retained only by storage publication. Recheck the
    /// public backend body so later edits cannot turn a safe helper into an
    /// environment consumer while keeping its flat host export.
    pub(crate) fn closure_helper_host_export(&self, function: LirFunctionId) -> bool {
        self.native_callable_contract(function)
            .empty_unused_environment
            && self
                .functions
                .get(function)
                .is_some_and(hidden_environment_unused)
    }

    pub(crate) fn local_sum_cleanups(
        &self,
        function: LirFunctionId,
    ) -> Option<&HashMap<BackendValueId, NativeLocalSumCleanup>> {
        self.native_callable_authority
            .as_ref()?
            .local_sum_cleanups
            .get(&function)
    }

    pub(crate) fn callable_parameters(
        &self,
        function: LirFunctionId,
    ) -> &[Option<CallableEntrySignatureId>] {
        &self.native_callable_contract(function).parameters
    }

    pub(crate) fn callable_result(
        &self,
        function: LirFunctionId,
    ) -> Option<CallableEntrySignatureId> {
        self.native_callable_contract(function).result
    }
}

/// No use of the hidden parameter also excludes aliases, CFG forwarding,
/// captures, calls and returns: each would first have to consume that value.
/// These exhaustive operand visitors are shared with backend validation.
fn hidden_environment_unused(function: &BackendLegalFunction) -> bool {
    if !matches!(function.origin, FunctionOrigin::ClosureHelper { .. }) {
        return false;
    }
    let hidden = function
        .abi_signature
        .params
        .iter()
        .enumerate()
        .filter(|(_, parameter)| parameter.role == AbiParameterRole::HiddenEnvironment)
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    let [index] = hidden.as_slice() else {
        return false;
    };
    let Some(environment) = function
        .entry_block
        .and_then(|entry| function.blocks.get(entry))
        .and_then(|block| block.params.get(*index))
        .copied()
    else {
        return false;
    };
    function
        .instructions
        .values()
        .all(|instruction| !backend_operands(&instruction.operation).contains(&environment))
        && function.blocks.values().all(|block| {
            block.terminator.as_ref().is_none_or(|terminator| {
                !backend_terminator_operands(terminator).contains(&environment)
            })
        })
}

/// Exact trusted storage result, captured once with the retained logical source.
/// Public backend tables may still be inspected or mutated, but they cannot
/// acquire private source authority after differing from this immutable body.
struct PrivateP0S1BackendBody {
    entry_point: Option<LirFunctionId>,
    functions: Vec<(LirFunctionId, PrivateP0S1BackendFunction)>,
}

struct PrivateP0S1BackendFunction {
    origin: FunctionOrigin,
    calling_convention: LirCallingConvention,
    name: String,
    abi_signature: AbiSignature,
    physical_abi: BackendAbiSignature,
    provenance: SourceAnchor,
    blocks: Vec<(BackendBlockId, BackendBlock)>,
    instructions: Vec<(BackendInstId, BackendInstructionData)>,
    values: Vec<(BackendValueId, BackendValueData)>,
    provenance_dataflow: BackendProvenanceDataflow,
    entry_ownership: FunctionEntryOwnershipPlan,
    declared_edge_plans: Vec<BackendDeclaredEdgePlan>,
    entry_block: Option<BackendBlockId>,
    source_values: HashMap<ValueId, BackendValueId>,
}

impl PrivateP0S1BackendFunction {
    fn capture(function: &BackendLegalFunction) -> Self {
        Self {
            origin: function.origin,
            calling_convention: function.calling_convention,
            name: function.name.clone(),
            abi_signature: function.abi_signature.clone(),
            physical_abi: function.physical_abi.clone(),
            provenance: function.provenance.clone(),
            blocks: function
                .blocks
                .iter()
                .map(|(id, b)| (id, b.clone()))
                .collect(),
            instructions: function
                .instructions
                .iter()
                .map(|(id, i)| (id, i.clone()))
                .collect(),
            values: function
                .values
                .iter()
                .map(|(id, v)| (id, v.clone()))
                .collect(),
            provenance_dataflow: function.provenance_dataflow.clone(),
            entry_ownership: function.entry_ownership.clone(),
            declared_edge_plans: function.declared_edge_plans.clone(),
            entry_block: function.entry_block,
            source_values: function.p0_s1_source_values.clone(),
        }
    }

    fn matches(&self, function: &BackendLegalFunction) -> bool {
        self.origin == function.origin
            && self.calling_convention == function.calling_convention
            && self.name == function.name
            && self.abi_signature == function.abi_signature
            && self.physical_abi == function.physical_abi
            && self.provenance == function.provenance
            && self.blocks.len() == function.blocks.len()
            && self
                .blocks
                .iter()
                .zip(function.blocks.iter())
                .all(|((id, b), (current_id, current))| *id == current_id && b == current)
            && self.instructions.len() == function.instructions.len()
            && self
                .instructions
                .iter()
                .zip(function.instructions.iter())
                .all(|((id, i), (current_id, current))| *id == current_id && i == current)
            && self.values.len() == function.values.len()
            && self
                .values
                .iter()
                .zip(function.values.iter())
                .all(|((id, v), (current_id, current))| *id == current_id && v == current)
            && self.provenance_dataflow == function.provenance_dataflow
            && self.entry_ownership == function.entry_ownership
            && self.declared_edge_plans == function.declared_edge_plans
            && self.entry_block == function.entry_block
            && self.source_values == function.p0_s1_source_values
    }
}

/// Exact backend-neutral proof authority retained after native code emission.
/// The reports remain inseparable from their selected target and cannot be
/// independently replaced by native consumers.
pub(crate) struct BackendLegalRetainedAuthority {
    selected_target: SelectedTarget,
    logical_ownership_report: OwnershipValidationReport,
    cleanup_validation_report: BackendCleanupValidationReport,
    result_ownership: SecondaryMap<LirFunctionId, Option<Box<[ResultOwnership]>>>,
    native_callable_authority: Option<NativeCallableAuthority>,
    private_p0_s1_source: Option<Box<crate::lir::module::LirModule>>,
    native_s2_plans: Vec<native_s2_plan::NativeS2SourcePlan>,
    native_l1_plans: Vec<native_l1_plan::NativeL1SourcePlan>,
}

impl BackendLegalRetainedAuthority {
    pub(crate) fn private_p0_s1_native_bound(
        &self,
        entry: LirFunctionId,
    ) -> anyhow::Result<Option<(usize, usize)>> {
        self.validate_private_p0_s1_identity()?;
        let Some(source) = self.private_p0_s1_source.as_ref() else {
            return Ok(None);
        };
        let private = source
            .private_p0_s1
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("private native reserve lacks retained source"))?;
        let bound = private.interpreter_bound(entry)?;
        // Componentwise maxima cannot be subtracted to count scalar stores:
        // two call candidates may maximize environment and capture counts on
        // different paths. Bound stores by the largest actual heap layout.
        let captures_per_environment = private
            .closures()
            .filter(|closure| {
                closure.storage == crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap
            })
            .map(|closure| closure.scalar_representations.len())
            .max()
            .unwrap_or(0);
        let scalar_capture_stores = bound
            .environments
            .checked_mul(captures_per_environment)
            .ok_or_else(|| anyhow::anyhow!("private native capture-store reserve overflow"))?;
        Ok(Some((bound.environments, scalar_capture_stores)))
    }

    pub(crate) fn validate_private_p0_s1_identity(&self) -> anyhow::Result<()> {
        if let Some(source) = self.private_p0_s1_source.as_ref() {
            anyhow::ensure!(
                source.selected_target == self.selected_target
                    && source.private_p0_s1.is_some()
                    && self
                        .selected_target
                        .runtime_abi_identity()
                        .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION),
                "retained private native source has a different runtime identity"
            );
        }
        Ok(())
    }

    pub(crate) fn selected_target(&self) -> &SelectedTarget {
        &self.selected_target
    }

    pub(crate) fn logical_ownership_report(&self) -> &OwnershipValidationReport {
        &self.logical_ownership_report
    }

    pub(crate) fn cleanup_validation_report(&self) -> &BackendCleanupValidationReport {
        &self.cleanup_validation_report
    }

    pub(crate) fn callable_entry(
        &self,
        function: LirFunctionId,
    ) -> Option<CallableEntrySignatureId> {
        self.native_callable_authority
            .as_ref()
            .and_then(|authority| authority.functions.get(function))
            .and_then(Option::as_ref)
            .and_then(|contract| contract.entry)
    }

    pub(crate) fn result_ownership(&self, function: LirFunctionId) -> Option<&[ResultOwnership]> {
        self.result_ownership
            .get(function)
            .and_then(Option::as_deref)
    }
}

impl BackendLegalLirModule {
    pub(crate) fn new(
        selected_target: SelectedTarget,
        function_ref_representation: RepresentationId,
        managed_environment_representation: RepresentationId,
        borrowed_environment_representation: RepresentationId,
        logical_ownership_report: OwnershipValidationReport,
    ) -> Self {
        Self {
            selected_target,
            functions: PrimaryMap::new(),
            frame_plans: SecondaryMap::new(),
            descriptors: PrimaryMap::new(),
            descriptor_by_layout: SecondaryMap::new(),
            dictionary_descriptors: HashMap::new(),
            static_environments: PrimaryMap::new(),
            static_dictionaries: PrimaryMap::new(),
            dictionary_cleanup_plans:
                crate::compiler::dictionary::StackDictionaryCleanupPlanTable::default(),
            dictionary_layouts: PrimaryMap::new(),
            physical_layouts: PrimaryMap::new(),
            representations: PrimaryMap::new(),
            materialized_sum_layouts: PrimaryMap::new(),
            abi_signatures: PrimaryMap::new(),
            physical_abi_signatures: PrimaryMap::new(),
            function_ref_representation,
            managed_environment_representation,
            borrowed_environment_representation,
            entry_point: None,
            native_callable_authority: None,
            logical_ownership_report,
            cleanup_validation_report: None,
            private_p0_s1_source: None,
            private_p0_s1_backend: None,
        }
    }

    pub(crate) fn logical_ownership_report(&self) -> &OwnershipValidationReport {
        &self.logical_ownership_report
    }

    pub(crate) fn cleanup_validation_report(&self) -> &BackendCleanupValidationReport {
        self.cleanup_validation_report
            .as_ref()
            .expect("published backend-legal modules have cleanup authority")
    }

    pub(crate) fn publish_cleanup_validation_report(
        &mut self,
        report: BackendCleanupValidationReport,
    ) {
        assert!(
            self.cleanup_validation_report.replace(report).is_none(),
            "backend cleanup authority may be published only once"
        );
    }

    pub(crate) fn retain_private_p0_s1_source(
        &mut self,
        source: crate::lir::module::LirModule,
        _access: crate::compiler::storage_legalizer::StorageLegalizationAccess,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.private_p0_s1_source.is_none()
                && self.private_p0_s1_backend.is_none()
                && source.private_p0_s1.is_some(),
            "private native source may be retained only once"
        );
        self.private_p0_s1_backend = Some(PrivateP0S1BackendBody {
            entry_point: self.entry_point,
            functions: self
                .functions
                .iter()
                .map(|(id, function)| (id, PrivateP0S1BackendFunction::capture(function)))
                .collect(),
        });
        self.private_p0_s1_source = Some(Box::new(source));
        Ok(())
    }

    pub(crate) fn private_p0_s1_source(&self) -> Option<&crate::lir::module::LirModule> {
        self.private_p0_s1_source.as_deref()
    }

    pub(crate) fn private_p0_s1_function(&self, id: LirFunctionId) -> bool {
        let original = self
            .private_p0_s1_source()
            .and_then(|source| source.functions.get(id));
        let emitted = self.functions.get(id);
        match (original, emitted) {
            (Some(original), Some(emitted)) => {
                matches!(original.origin, FunctionOrigin::PrivateP0S1(_))
                    && original.origin == emitted.origin
                    && original.calling_convention == emitted.calling_convention
                    && original.abi_signature == emitted.abi_signature
            }
            _ => false,
        }
    }

    /// Flat host calls supply an immortal empty hidden context. Captured private
    /// entries and callable/owner transport therefore have no flat host export.
    pub(crate) fn private_p0_s1_scalar_export(&self, id: LirFunctionId) -> bool {
        if !self.private_p0_s1_function(id) {
            return false;
        }
        let Some(source) = self.private_p0_s1_source() else {
            return false;
        };
        let Some(private) = source.private_p0_s1.as_ref() else {
            return false;
        };
        let function = &source.functions[id];
        let empty_context = if function
            .abi_signature
            .params
            .iter()
            .any(|parameter| parameter.role == AbiParameterRole::HiddenEnvironment)
        {
            private
                .closure_for_function(id)
                .is_some_and(|closure| closure.scalar_representations.is_empty())
        } else {
            true
        };
        empty_context
            && function.abi_signature.params.iter().all(|parameter| {
                parameter.role == AbiParameterRole::HiddenEnvironment
                    || matches!(parameter.ty, LirType::I64 | LirType::Bool)
            })
            && function
                .abi_signature
                .returns
                .iter()
                .all(|result| matches!(result.ty, LirType::I64 | LirType::Bool))
    }

    pub(crate) fn private_copy_only_rc_layout(&self, layout: ClosureLayoutId) -> bool {
        let Some(source) = self.private_p0_s1_source() else {
            return false;
        };
        let Some(private) = source.private_p0_s1.as_ref() else {
            return false;
        };
        private.copy_only_rc_layout(layout).is_some()
            && self.physical_layouts.get(layout) == source.closure_planning.layouts.get(layout)
            && self.physical_layouts.get(layout).is_some_and(|layout| {
                layout
                    .fields
                    .iter()
                    .all(|field| field.ownership == crate::lir::types::FieldOwnership::Trivial)
            })
    }

    fn validate_private_p0_s1_source(&self) -> anyhow::Result<()> {
        let Some(source) = self.private_p0_s1_source() else {
            anyhow::ensure!(
                self.functions
                    .values()
                    .all(|function| !matches!(function.origin, FunctionOrigin::PrivateP0S1(_))),
                "private native function lacks retained source"
            );
            return Ok(());
        };
        anyhow::ensure!(
            source.selected_target == self.selected_target
                && self
                    .selected_target
                    .runtime_abi_identity()
                    .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION),
            "private native target/runtime identity differs: expected exact private runtime ABI identity"
        );
        let private = source
            .private_p0_s1
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("private native source replay is absent"))?;
        private.validate_module(source)?;
        self.logical_ownership_report
            .validate_module_consistency(source)?;
        anyhow::ensure!(
            self.functions.len() == source.functions.len()
                && self.abi_signatures == source.abi_signatures
                && self.representations.len() == source.representations.entries.len()
                && self.physical_layouts == source.closure_planning.layouts,
            "private native tables differ from retained source"
        );
        for (id, original) in source.representations.entries.iter() {
            let emitted = self
                .representations
                .get(id)
                .ok_or_else(|| anyhow::anyhow!("private native representation is absent"))?;
            anyhow::ensure!(
                emitted.kind == original.kind
                    && emitted.components == original.components
                    && emitted.aggregate == original.aggregate
                    && emitted.size == original.size
                    && emitted.alignment == original.alignment
                    && emitted.passing == original.passing
                    && emitted.ownership == original.ownership,
                "private native representation differs from source"
            );
        }
        for (id, original) in source.functions.iter() {
            let emitted = self
                .functions
                .get(id)
                .ok_or_else(|| anyhow::anyhow!("private native source function is absent"))?;
            anyhow::ensure!(
                emitted.origin == original.origin
                    && emitted.calling_convention == original.calling_convention
                    && emitted.abi_signature == original.abi_signature,
                "private native function origin or ABI differs from source"
            );
        }
        Ok(())
    }

    pub fn target_fingerprint(&self) -> TargetLayoutFingerprint {
        self.selected_target.compact_fingerprint()
    }

    pub fn validate_for_target(&self, target: &SelectedTarget) -> anyhow::Result<()> {
        self.validate_private_p0_s1_source()?;
        BackendLegalValidator::validate(self, target)?;
        self.cleanup_validation_report()
            .validate_module_consistency(self)?;
        if self.private_p0_s1_source.is_some() {
            let body = self.private_p0_s1_backend.as_ref().ok_or_else(|| {
                anyhow::anyhow!("private native trusted executable body is absent")
            })?;
            anyhow::ensure!(
                body.entry_point == self.entry_point
                    && body.functions.len() == self.functions.len()
                    && body.functions.iter().zip(self.functions.iter()).all(
                        |((id, retained), (current_id, current))| {
                            *id == current_id && retained.matches(current)
                        }
                    ),
                "private native executable body differs from trusted storage result"
            );
        }
        Ok(())
    }

    pub(crate) fn into_retained_authority(self) -> anyhow::Result<BackendLegalRetainedAuthority> {
        self.validate_native_callable_authority()?;
        let native_l1_plans = self.native_l1_plans()?;
        let native_s2_plans = self.native_s2_plans()?;
        if self.private_p0_s1_source.is_some() {
            self.validate_for_target(&self.selected_target)?;
        }
        let cleanup_validation_report = self
            .cleanup_validation_report
            .ok_or_else(|| anyhow::anyhow!("backend cleanup authority is not published"))?;
        let mut result_ownership = SecondaryMap::new();
        for (function_id, function) in self.functions.iter() {
            result_ownership[function_id] = Some(
                function
                    .physical_abi
                    .returns
                    .iter()
                    .flat_map(|result| {
                        std::iter::repeat(result.ownership).take(result.components.len())
                    })
                    .collect(),
            );
        }
        Ok(BackendLegalRetainedAuthority {
            selected_target: self.selected_target,
            logical_ownership_report: self.logical_ownership_report,
            cleanup_validation_report,
            result_ownership,
            native_callable_authority: self.native_callable_authority,
            private_p0_s1_source: self.private_p0_s1_source,
            native_s2_plans,
            native_l1_plans,
        })
    }
}

pub type FunctionFramePlanTable = SecondaryMap<LirFunctionId, Option<BackendFramePlan>>;
pub type RcAllocationDescriptorTable = PrimaryMap<RcAllocationDescriptorId, RcAllocationDescriptor>;
pub type StaticEnvironmentTable = PrimaryMap<StaticEnvironmentId, StaticEnvironment>;

#[derive(Clone, Debug)]
pub struct BackendFramePlan {
    pub slots: SecondaryMap<StackEnvironmentSlot, Option<StackEnvironmentSlotLayout>>,
    pub dictionary_slots: SecondaryMap<
        StackDictionarySlot,
        Option<crate::compiler::dictionary::StackDictionarySlotLayout>,
    >,
}

impl BackendFramePlan {
    pub fn new() -> Self {
        Self {
            slots: SecondaryMap::new(),
            dictionary_slots: SecondaryMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackEnvironmentSlotLayout {
    pub layout: ClosureLayoutId,
    pub size: u32,
    pub alignment: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RcAllocationDescriptor {
    pub payload: RcPayloadLayout,
    pub payload_size: u32,
    pub payload_alignment: u32,
    pub drop_glue: Option<LirFunctionId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RcPayloadLayout {
    Closure(ClosureLayoutId),
    Dictionary(crate::pcg::ids::DictionarySchemaId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticEnvironment {
    /// The bootstrap backend uses one runtime-owned immortal, zero-payload
    /// environment for all noncapturing callables.
    pub payload_size: u32,
}

pub struct BackendLegalFunction {
    pub origin: FunctionOrigin,
    pub calling_convention: LirCallingConvention,
    pub name: String,
    pub abi_signature: AbiSignature,
    /// Fully physical boundary contract. User callables occupy two native
    /// components even while SSA keeps them grouped as a `Callable` capability.
    pub physical_abi: BackendAbiSignature,
    pub provenance: SourceAnchor,
    pub blocks: PrimaryMap<BackendBlockId, BackendBlock>,
    pub instructions: PrimaryMap<BackendInstId, BackendInstructionData>,
    pub values: PrimaryMap<BackendValueId, BackendValueData>,
    /// Ownership and cleanup facts are finalized before native emission. The
    /// backend consumes these tables; it never reconstructs ownership by
    /// walking already-emitted Cranelift values.
    pub provenance_dataflow: BackendProvenanceDataflow,
    /// Ownership acquired from consumed ABI parameters before any fallible
    /// prologue operation. Native entry guards use this precomputed binding;
    /// they never infer cleanup obligations from physical parameter shapes.
    pub entry_ownership: FunctionEntryOwnershipPlan,
    /// Explicit ownership intent copied from semantic LIR. Generated retain
    /// placement is validated against this table rather than inferred from
    /// use-def shape.
    pub declared_edge_plans: Vec<BackendDeclaredEdgePlan>,
    pub entry_block: Option<BackendBlockId>,
    // Cold compiler evidence, separate from the invocation's finite root arena.
    // Retained only for functions that actually consume the private P0 seam.
    p0_s1_source_provenance: Option<crate::lir::provenance::OwnershipProvenance>,
    p0_s1_source_values: HashMap<crate::lir::ids::ValueId, BackendValueId>,
}

impl BackendLegalFunction {
    pub(crate) fn new_from(
        source: &crate::lir::function::LirFunction,
        function_ref_representation: RepresentationId,
        managed_environment_representation: RepresentationId,
        representations: &PrimaryMap<RepresentationId, crate::lir::module::Representation>,
        target: &SelectedTarget,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            origin: source.origin,
            calling_convention: source.calling_convention,
            name: source.name.clone(),
            abi_signature: source.abi_signature.clone(),
            physical_abi: BackendAbiSignature::from_logical(
                &source.abi_signature,
                function_ref_representation,
                managed_environment_representation,
                representations,
                target,
            )?,
            provenance: source.provenance.clone(),
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            provenance_dataflow: BackendProvenanceDataflow::default(),
            entry_ownership: FunctionEntryOwnershipPlan::default(),
            declared_edge_plans: Vec::new(),
            entry_block: None,
            p0_s1_source_provenance: source
                .instructions
                .values()
                .any(|i| {
                    matches!(
                        i.operation,
                        crate::lir::inst::Instruction::P0Project { .. }
                            | crate::lir::inst::Instruction::P0S1 { .. }
                            | crate::lir::inst::Instruction::P0S2 { .. }
                    )
                })
                .then(|| source.ownership_provenance.clone()),
            p0_s1_source_values: HashMap::new(),
        })
    }

    pub(crate) fn retain_p0_s1_source_value(
        &mut self,
        source: crate::lir::ids::ValueId,
        value: BackendValueId,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.p0_s1_source_provenance.is_some(),
            "P0-S1 source authority missing"
        );
        if let Some(previous) = self.p0_s1_source_values.insert(source, value) {
            anyhow::ensure!(
                previous == value,
                "P0-S1 source value remapped during legalization"
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendDeclaredEdgeAction {
    PromoteBorrowToOwned {
        source_value: BackendValueId,
        source_atom: OwnershipAtomId,
        source_region: BorrowRegionId,
        retained_value: BackendValueId,
        result_atom: OwnershipAtomId,
        destination_parameter: u16,
    },
    MoveOwnedIntoPhi {
        source_atom: OwnershipAtomId,
        result_phi: OwnershipAtomId,
        destination_parameter: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendDeclaredEdgePlan {
    pub original_source: BackendBlockId,
    pub successor_ordinal: u16,
    pub trampoline: Option<BackendBlockId>,
    pub destination: BackendBlockId,
    pub actions: Box<[BackendDeclaredEdgeAction]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BackendCleanupAction {
    ReleaseOwnedEnvironment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendCleanupPlan {
    /// Ordered action schema. Dynamic values live in `CleanupBinding`, which
    /// allows sibling paths to share one cold cleanup pad without requiring
    /// their SSA values to be identical.
    pub actions: Box<[BackendCleanupAction]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupBinding {
    pub plan: CleanupPlanId,
    pub operands: Box<[BackendValueId]>,
}

/// Exact immutable semantic-to-storage origin authority. IDs remain in the
/// logical/backend-neutral namespaces and are usable by either JIT or AOT.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendOriginMap {
    pub(crate) functions: SecondaryMap<LirFunctionId, Option<BackendFunctionOriginMap>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendFunctionOriginMap {
    pub(crate) logical_function: LirFunctionId,
    pub(crate) backend_function: LirFunctionId,
    pub(crate) blocks: SecondaryMap<BlockId, Option<BackendBlockId>>,
    pub(crate) instructions: SecondaryMap<InstId, Option<BackendInstructionExpansion>>,
    pub(crate) values: SecondaryMap<ValueId, Option<BackendValueId>>,
    pub(crate) terminals: SecondaryMap<BlockId, Option<BackendTerminalOrigin>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendInstructionExpansion {
    pub(crate) emitted: Box<[BackendInstId]>,
    /// Exact backend operation carrying the recoverable status contract, when
    /// the logical instruction is fallible. This is recorded while lowering,
    /// never rediscovered by scanning opcode shape.
    pub(crate) recoverable_instruction: Option<BackendInstId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BackendTerminalOrigin {
    pub(crate) logical_block: BlockId,
    pub(crate) backend_block: BackendBlockId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackendCleanupDisposition {
    EmittedRuntimeRelease {
        atom: OwnershipAtomId,
        operand: BackendValueId,
        representation: RepresentationId,
    },
    EmittedRawEnvironmentDestruction {
        resource: crate::lir::ids::RawEnvironmentId,
    },
    ValidatedStackEnvironmentLifetimeEnd {
        slot: StackEnvironmentSlot,
    },
    EmittedRawDictionaryDestruction {
        allocation: InstId,
        backend_allocation: BackendInstId,
        cleanup: DictionaryCleanupPlanId,
    },
    EmittedStackDictionaryDestruction {
        slot: StackDictionarySlot,
        cleanup: DictionaryCleanupPlanId,
    },
    ValidatedStackDictionaryLifetimeEnd {
        slot: StackDictionarySlot,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendCleanupActionBinding {
    pub(crate) logical_action: CleanupAction,
    pub(crate) physical: BackendCleanupDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendCleanupBinding {
    pub(crate) actions: Box<[BackendCleanupActionBinding]>,
    /// Runtime operands in exact logical action order. Proof-only actions do
    /// not contribute an operand.
    pub(crate) dynamic_operands: Box<[BackendValueId]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackendFailureSite {
    Instruction {
        block: BackendBlockId,
        instruction: BackendInstId,
    },
    Terminal {
        block: BackendBlockId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendFailureBinding {
    pub(crate) logical_site: FailureSite,
    pub(crate) backend_site: BackendFailureSite,
    pub(crate) atomicity: FailureAtomicity,
    /// One logical operation can have multiple exact physical status exits.
    pub(crate) statuses: Box<[BackendStatusIdentity]>,
    pub(crate) cleanup: Option<BackendCleanupBinding>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendExceptionalBinding {
    pub(crate) logical_site: FailureSite,
    pub(crate) backend_site: BackendFailureSite,
    pub(crate) terminal: ExceptionalTerminalKind,
    pub(crate) status: Option<BackendStatusIdentity>,
    pub(crate) cleanup: Option<BackendCleanupBinding>,
    pub(crate) process_fatal: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendFunctionCleanupValidationReport {
    pub(crate) logical_function: LirFunctionId,
    pub(crate) backend_function: LirFunctionId,
    pub(crate) origin: BackendFunctionOriginMap,
    pub(crate) recoverable_instructions: Box<[BackendFailureBinding]>,
    pub(crate) exceptional_terminals: Box<[BackendExceptionalBinding]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackendCleanupValidationReport {
    pub(crate) origin_map: BackendOriginMap,
    pub(crate) functions:
        SecondaryMap<LirFunctionId, Option<BackendFunctionCleanupValidationReport>>,
}

impl BackendCleanupValidationReport {
    fn validate_module_consistency(&self, module: &BackendLegalLirModule) -> anyhow::Result<()> {
        anyhow::ensure!(
            module.logical_ownership_report.function_count() == module.functions.len(),
            "logical ownership report does not cover every backend function"
        );
        let report_count = self
            .functions
            .values()
            .filter(|report| report.is_some())
            .count();
        anyhow::ensure!(
            report_count == module.functions.len(),
            "backend cleanup report does not cover every backend function"
        );
        let mut constant_statuses = HashMap::new();
        for (function_id, function) in module.functions.iter() {
            let report = self
                .functions
                .get(function_id)
                .and_then(Option::as_ref)
                .ok_or_else(|| anyhow::anyhow!("backend cleanup function report is missing"))?;
            anyhow::ensure!(
                report.logical_function == function_id
                    && report.backend_function == function_id
                    && report.origin.logical_function == function_id
                    && report.origin.backend_function == function_id,
                "backend cleanup report has the wrong function identity"
            );
            let global_origin = self
                .origin_map
                .functions
                .get(function_id)
                .and_then(Option::as_ref)
                .ok_or_else(|| anyhow::anyhow!("global backend origin map is incomplete"))?;
            anyhow::ensure!(
                global_origin == &report.origin,
                "function cleanup report disagrees with the global origin map"
            );
            for (_, expansion) in report.origin.instructions.iter() {
                let Some(expansion) = expansion else { continue };
                for instruction in expansion.emitted.iter().copied() {
                    anyhow::ensure!(
                        function.instructions.get(instruction).is_some(),
                        "origin expansion references a missing backend instruction"
                    );
                }
                if let Some(recoverable) = expansion.recoverable_instruction {
                    anyhow::ensure!(
                        expansion.emitted.contains(&recoverable),
                        "recoverable site is outside its logical expansion"
                    );
                }
            }
            for binding in &report.recoverable_instructions {
                validate_backend_failure_site(function, binding.backend_site)?;
                anyhow::ensure!(
                    binding.atomicity != FailureAtomicity::Infallible,
                    "infallible logical instruction has backend failure authority"
                );
                for status in binding.statuses.iter().copied() {
                    validate_status_injectivity(&mut constant_statuses, status)?;
                }
                validate_exact_cleanup_binding(function, binding.cleanup.as_ref())?;
            }
            for (instruction, data) in function.instructions.iter() {
                if crate::compiler::storage_legalizer::backend_instruction_can_fail_for_report(
                    &data.operation,
                ) {
                    anyhow::ensure!(
                        report.recoverable_instructions.iter().any(|binding| {
                            matches!(
                                binding.backend_site,
                                BackendFailureSite::Instruction {
                                    instruction: candidate,
                                    ..
                                } if candidate == instruction
                            )
                        }),
                        "function {} fallible backend instruction {} ({:?}) lacks exact cleanup/status authority; report sites: {:?}",
                        function_id.as_u32(),
                        instruction.as_u32(),
                        data.operation,
                        report
                            .recoverable_instructions
                            .iter()
                            .map(|binding| binding.backend_site)
                            .collect::<Vec<_>>()
                    );
                }
            }
            for binding in &report.exceptional_terminals {
                validate_backend_failure_site(function, binding.backend_site)?;
                match (binding.process_fatal, binding.status, &binding.cleanup) {
                    (true, None, None) => {}
                    (false, Some(status), _) => {
                        validate_status_injectivity(&mut constant_statuses, status)?;
                    }
                    _ => anyhow::bail!("exceptional cleanup binding has inconsistent fatality"),
                }
                validate_exact_cleanup_binding(function, binding.cleanup.as_ref())?;
            }
        }
        Ok(())
    }
}

fn validate_status_injectivity(
    encoded: &mut HashMap<i32, BackendStatusIdentity>,
    identity: BackendStatusIdentity,
) -> anyhow::Result<()> {
    if identity == BackendStatusIdentity::CallReturnedStatus {
        return Ok(());
    }
    let status = identity.encode()?;
    if let Some(previous) = encoded.insert(status, identity) {
        if previous != identity {
            return Err(
                crate::lir::status::BackendStatusEncodingError::DuplicateBackendStatusEncoding {
                    status,
                }
                .into(),
            );
        }
    }
    Ok(())
}

fn validate_backend_failure_site(
    function: &BackendLegalFunction,
    site: BackendFailureSite,
) -> anyhow::Result<()> {
    match site {
        BackendFailureSite::Instruction { block, instruction } => {
            anyhow::ensure!(
                function
                    .blocks
                    .get(block)
                    .is_some_and(|block| block.instructions.contains(&instruction))
                    && function.instructions.get(instruction).is_some(),
                "backend failure binding references an instruction outside its block"
            );
        }
        BackendFailureSite::Terminal { block } => anyhow::ensure!(
            function
                .blocks
                .get(block)
                .is_some_and(|block| block.terminator.is_some()),
            "backend failure binding references a missing terminal"
        ),
    }
    Ok(())
}

fn validate_exact_cleanup_binding(
    function: &BackendLegalFunction,
    binding: Option<&BackendCleanupBinding>,
) -> anyhow::Result<()> {
    let Some(binding) = binding else {
        return Ok(());
    };
    anyhow::ensure!(
        !binding.actions.is_empty(),
        "explicit cleanup binding is empty"
    );
    let expected_operands = binding
        .actions
        .iter()
        .filter_map(|action| match action.physical {
            BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => Some(operand),
            BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. }
            | BackendCleanupDisposition::ValidatedStackEnvironmentLifetimeEnd { .. }
            | BackendCleanupDisposition::EmittedRawDictionaryDestruction { .. }
            | BackendCleanupDisposition::EmittedStackDictionaryDestruction { .. }
            | BackendCleanupDisposition::ValidatedStackDictionaryLifetimeEnd { .. } => None,
        })
        .collect::<Vec<_>>();
    anyhow::ensure!(
        expected_operands.as_slice() == binding.dynamic_operands.as_ref(),
        "cleanup dynamic operands do not preserve logical action order"
    );
    for action in &binding.actions {
        if let BackendCleanupDisposition::EmittedRuntimeRelease {
            atom,
            operand,
            representation,
        } = action.physical
        {
            let value = function
                .values
                .get(operand)
                .ok_or_else(|| anyhow::anyhow!("cleanup release operand is missing"))?;
            anyhow::ensure!(
                action.logical_action == CleanupAction::ReleaseAtom(atom)
                    && value.ownership_atom.expand() == Some(atom)
                    && value.representation == representation,
                "cleanup release disposition changed semantic ownership identity"
            );
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryOwnershipBinding {
    /// Logical ABI parameter ordinal, excluding native-only result/runtime
    /// parameters.
    pub parameter: u16,
    /// Physical component carrying the managed environment pointer.
    pub component: u16,
    pub atom: OwnershipAtomId,
    pub convention: ParameterOwnership,
    /// Backend-legal entry value supplying the cleanup operand.
    pub value: BackendValueId,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FunctionEntryOwnershipPlan {
    pub parameters: Box<[EntryOwnershipBinding]>,
    pub initial_cleanup: Option<CleanupBinding>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackendOwnershipBinding {
    pub atom: OwnershipAtomId,
    pub value: BackendValueId,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BackendOwnershipFrame {
    /// Acquisition order. Cleanup executes the reverse ordered sequence.
    pub active: Vec<BackendOwnershipBinding>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendEdgeOwnershipAction {
    MoveIntoPhi {
        source: OwnershipAtomId,
        result: OwnershipAtomId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendProvenanceEdgePlan {
    pub predecessor: BackendBlockId,
    /// Stable identity within the predecessor terminator: branch true is 0,
    /// branch false is 1, switch arms retain source order, and default is last.
    pub successor_ordinal: u16,
    pub successor: BackendBlockId,
    /// Retains are ordinary legalized instructions in a single-successor
    /// trampoline. Edge plans retain only the semantic transfers into phis.
    pub actions: Box<[BackendEdgeOwnershipAction]>,
    pub outgoing_frame: OwnershipFrameId,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BackendProvenanceDataflow {
    pub frames: PrimaryMap<OwnershipFrameId, BackendOwnershipFrame>,
    pub block_entries: SecondaryMap<BackendBlockId, Option<OwnershipFrameId>>,
    pub block_exits: SecondaryMap<BackendBlockId, Option<OwnershipFrameId>>,
    /// Deterministic source-block/successor-ordinal order. A vector also keeps
    /// parallel edges to the same destination distinct.
    pub edge_plans: Vec<BackendProvenanceEdgePlan>,
    pub instruction_cleanup: SecondaryMap<BackendInstId, Option<CleanupBinding>>,
    pub terminator_cleanup: SecondaryMap<BackendBlockId, Option<CleanupBinding>>,
    pub cleanup_plans: PrimaryMap<CleanupPlanId, BackendCleanupPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendAbiSignature {
    pub params: Vec<BackendAbiParameter>,
    pub returns: Vec<BackendAbiResult>,
    /// Finalized, target-specific layouts for the two host buffers. These are
    /// produced during storage legalization so native emission only executes
    /// flat loads and stores; it never discovers aggregate layout recursively.
    pub host_parameters: FlatMemoryPlan,
    pub host_results: FlatMemoryPlan,
    /// Host invocation of a returned closure prefixes the ordinary closure
    /// entry parameters with the callable's code pointer.
    pub closure_invocation_parameters: FlatMemoryPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatMemoryPlan {
    pub target: TargetLayoutFingerprint,
    pub payload_size: u32,
    pub payload_alignment: u32,
    pub components: Vec<FlatMemoryComponent>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatMemoryComponent {
    pub component: u16,
    pub ty: LirType,
    pub offset: u32,
    pub alignment: u32,
    pub path: SmallVec<[u16; 4]>,
    pub ownership: MemoryComponentOwnership,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryComponentOwnership {
    Trivial,
    Borrowed,
    OwnedTransfer,
}

impl BackendAbiSignature {
    pub(crate) fn from_logical(
        signature: &AbiSignature,
        function_ref: RepresentationId,
        managed_environment: RepresentationId,
        representations: &PrimaryMap<RepresentationId, crate::lir::module::Representation>,
        target: &SelectedTarget,
    ) -> anyhow::Result<Self> {
        let params = signature
            .params
            .iter()
            .map(|parameter| BackendAbiParameter {
                components: physical_components(
                    parameter.ty,
                    parameter.representation,
                    representations[parameter.representation]
                        .kind
                        .callable_signature()
                        .is_some(),
                    function_ref,
                    managed_environment,
                ),
                role: parameter.role.clone(),
                ownership: parameter.ownership,
            })
            .collect::<Vec<_>>();
        let returns = signature
            .returns
            .iter()
            .map(|result| BackendAbiResult {
                components: physical_components(
                    result.ty,
                    result.representation,
                    representations[result.representation]
                        .kind
                        .callable_signature()
                        .is_some(),
                    function_ref,
                    managed_environment,
                ),
                ownership: result.ownership,
            })
            .collect::<Vec<_>>();
        let host_parameter_components = params
            .iter()
            .filter(|parameter| parameter.role == AbiParameterRole::User)
            .flat_map(|parameter| parameter.components.iter().copied())
            .collect::<Vec<_>>();
        let result_components = returns
            .iter()
            .flat_map(|result| result.components.iter().copied())
            .collect::<Vec<_>>();
        let mut closure_components = vec![BackendAbiComponent {
            ty: LirType::FunctionRef,
            representation: function_ref,
        }];
        closure_components.extend(
            params
                .iter()
                .flat_map(|parameter| parameter.components.iter().copied()),
        );
        Ok(Self {
            params,
            returns,
            host_parameters: flat_memory_plan(&host_parameter_components, representations, target)?,
            host_results: flat_memory_plan(&result_components, representations, target)?,
            closure_invocation_parameters: flat_memory_plan(
                &closure_components,
                representations,
                target,
            )?,
        })
    }
}

fn flat_memory_plan(
    components: &[BackendAbiComponent],
    representations: &PrimaryMap<RepresentationId, crate::lir::module::Representation>,
    target: &SelectedTarget,
) -> anyhow::Result<FlatMemoryPlan> {
    let mut offset = 0_u32;
    let mut payload_alignment = 1_u32;
    let mut flattened = Vec::with_capacity(components.len());
    for (index, component) in components.iter().enumerate() {
        let scalar = target.layout().scalar(&component.ty)?;
        offset = align_up(offset, scalar.alignment)?;
        let representation = representations
            .get(component.representation)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "missing representation {} while finalizing host memory plan",
                    component.representation.as_u32()
                )
            })?;
        let ownership = match representation.ownership {
            crate::lir::module::OwnershipClass::Trivial => MemoryComponentOwnership::Trivial,
            crate::lir::module::OwnershipClass::BorrowableReference => {
                MemoryComponentOwnership::Borrowed
            }
            crate::lir::module::OwnershipClass::Managed => MemoryComponentOwnership::OwnedTransfer,
        };
        flattened.push(FlatMemoryComponent {
            component: u16::try_from(index)?,
            ty: component.ty,
            offset,
            alignment: scalar.alignment,
            path: smallvec::smallvec![u16::try_from(index)?],
            ownership,
        });
        offset = offset
            .checked_add(scalar.size)
            .ok_or_else(|| anyhow::anyhow!("host memory plan size overflow"))?;
        payload_alignment = payload_alignment.max(scalar.alignment);
    }
    payload_alignment = payload_alignment.min(target.layout().maximum_aggregate_alignment);
    Ok(FlatMemoryPlan {
        target: target.compact_fingerprint(),
        payload_size: align_up(offset, payload_alignment)?,
        payload_alignment,
        components: flattened,
    })
}

fn physical_components(
    ty: LirType,
    representation: RepresentationId,
    callable: bool,
    function_ref: RepresentationId,
    managed_environment: RepresentationId,
) -> SmallVec<[BackendAbiComponent; 2]> {
    if ty == LirType::EnvironmentRef && callable {
        let environment_representation = managed_environment;
        smallvec::smallvec![
            BackendAbiComponent {
                ty: LirType::FunctionRef,
                representation: function_ref,
            },
            BackendAbiComponent {
                ty,
                representation: environment_representation,
            },
        ]
    } else {
        smallvec::smallvec![BackendAbiComponent { ty, representation }]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackendAbiComponent {
    pub ty: LirType,
    pub representation: RepresentationId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendAbiParameter {
    pub components: SmallVec<[BackendAbiComponent; 2]>,
    pub role: AbiParameterRole,
    pub ownership: ParameterOwnership,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendAbiResult {
    pub components: SmallVec<[BackendAbiComponent; 2]>,
    pub ownership: ResultOwnership,
}

#[derive(Clone, PartialEq, Eq)]
pub struct BackendBlock {
    pub origin: BackendBlockOrigin,
    pub params: SmallVec<[BackendValueId; 4]>,
    pub instructions: Vec<BackendInstId>,
    pub terminator: Option<BackendTerminator>,
}

impl BackendBlock {
    pub(crate) fn new() -> Self {
        Self {
            origin: BackendBlockOrigin::Semantic,
            params: SmallVec::new(),
            instructions: Vec::new(),
            terminator: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendBlockOrigin {
    Semantic,
    OwnershipTrampoline {
        original_source: BackendBlockId,
        successor_ordinal: u16,
        destination: BackendBlockId,
    },
    CleanupPad {
        plan: CleanupPlanId,
    },
}

#[derive(Clone, PartialEq, Eq)]
pub struct BackendInstructionData {
    pub operation: BackendInstruction,
    pub results: SmallVec<[BackendValueId; 2]>,
    pub provenance: SourceAnchor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendValueKind {
    Scalar(LirType),
    FunctionRef,
    DictionaryRef {
        schema: crate::pcg::ids::DictionarySchemaId,
    },
    Callable {
        origin: Option<NativeEnvironmentOrigin>,
    },
    RawHeapEnvironment {
        descriptor: RcAllocationDescriptorId,
        layout: ClosureLayoutId,
    },
    RawStackEnvironment {
        slot: StackEnvironmentSlot,
        layout: ClosureLayoutId,
    },
    RawStackDictionary {
        slot: StackDictionarySlot,
        schema: crate::pcg::ids::DictionarySchemaId,
    },
    RawHeapDictionary {
        descriptor: RcAllocationDescriptorId,
        schema: crate::pcg::ids::DictionarySchemaId,
    },
    PublishedDictionary {
        storage: crate::compiler::dictionary::DictionaryStorage,
        slot: Option<StackDictionarySlot>,
        schema: crate::pcg::ids::DictionarySchemaId,
    },
    PublishedEnvironment {
        origin: Option<NativeEnvironmentOrigin>,
    },
    DroppingEnvironment {
        layout: ClosureLayoutId,
    },
    SumDroppingEnvironment {
        layout: MaterializedSumLayoutId,
    },
    DictionaryDroppingEnvironment {
        schema: crate::pcg::ids::DictionarySchemaId,
        cleanup: DictionaryCleanupPlanId,
    },
}

#[derive(Clone, PartialEq, Eq)]
pub struct BackendValueData {
    pub representation: RepresentationId,
    pub kind: BackendValueKind,
    pub ownership: ValueOwnership,
    pub ownership_atom:
        cranelift_entity::packed_option::PackedOption<crate::lir::ids::OwnershipAtomId>,
    pub definition: BackendValueDefinition,
    pub provenance: SourceAnchor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendValueDefinition {
    BlockParameter {
        block: BackendBlockId,
        index: u16,
    },
    InstructionResult {
        instruction: BackendInstId,
        index: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendInstruction {
    P0Project {
        source: crate::lir::ids::ValueBundleId,
        schema: RepresentationId,
        primitive: crate::pcg::private_p0_s1::PrivateP0S1Operation,
        field: u16,
        whole_values: SmallVec<[BackendValueId; 4]>,
        values: SmallVec<[BackendValueId; 4]>,
        owner: Option<BackendValueId>,
    },
    P0S1 {
        operation: crate::lir::types::P0S1Operation,
        input: BackendValueId,
    },
    P0S2 {
        operation: crate::lir::types::P0S2Operation,
        operands: SmallVec<[BackendValueId; 4]>,
    },
    Poison {
        ty: LirType,
        reason: PoisonReason,
    },
    /// Backend-legal direct carrier construction. The operation contains only
    /// the active semantic payload; inactive variant regions have no store
    /// operands and cannot be materialized accidentally.
    ConstructSum {
        layout: MaterializedSumLayoutId,
        variant: SumVariant,
        payload: SmallVec<[BackendValueId; 4]>,
    },
    IConst {
        value: i64,
    },
    IAddChecked {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IAddWrapping {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IAddSaturating {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    ISubChecked {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    ISubWrapping {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    ISubSaturating {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IMulChecked {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IMulWrapping {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IMulSaturating {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    INegChecked {
        value: BackendValueId,
    },
    INegWrapping {
        value: BackendValueId,
    },
    INegSaturating {
        value: BackendValueId,
    },
    IDivChecked {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IModChecked {
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    IShiftLeftChecked {
        value: BackendValueId,
        count: BackendValueId,
    },
    IShiftRightChecked {
        value: BackendValueId,
        count: BackendValueId,
    },
    ICmp {
        cond: IntCondition,
        lhs: BackendValueId,
        rhs: BackendValueId,
    },
    Load {
        address: BackendValueId,
        offset: i32,
        ty: LirType,
    },
    Store {
        address: BackendValueId,
        offset: i32,
        value: BackendValueId,
    },
    CallStatic {
        function: LirFunctionId,
        args: SmallVec<[BackendValueId; 4]>,
    },
    CallIndirect {
        callee: BackendValueId,
        signature: AbiSignatureId,
        arguments: SmallVec<[BackendValueId; 4]>,
    },
    FunctionRef {
        function: LirFunctionId,
    },
    StaticDictionaryRef {
        dictionary: StaticDictionaryId,
    },
    LoadDictionaryMethod {
        dictionary: BackendValueId,
        schema: crate::pcg::ids::DictionarySchemaId,
        method: u16,
        function_offset: u32,
        environment_offset: u32,
        load_policy: crate::compiler::dictionary::DictionaryLoadPolicy,
    },
    BeginStackDictionary {
        slot: StackDictionarySlot,
        schema: crate::pcg::ids::DictionarySchemaId,
    },
    AllocateHeapDictionary {
        descriptor: RcAllocationDescriptorId,
        schema: crate::pcg::ids::DictionarySchemaId,
    },
    StoreDictionaryMethod {
        raw: BackendValueId,
        schema: crate::pcg::ids::DictionarySchemaId,
        method: u16,
        function_offset: u32,
        environment_offset: u32,
        function: BackendValueId,
        environment: BackendValueId,
        ownership: crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership,
    },
    PublishStackDictionary {
        raw: BackendValueId,
        slot: StackDictionarySlot,
    },
    PublishHeapDictionary {
        raw: BackendValueId,
        descriptor: RcAllocationDescriptorId,
    },
    DestroyStackDictionary {
        dictionary: BackendValueId,
        cleanup: DictionaryCleanupPlanId,
    },
    EndStackDictionaryLifetime {
        slot: StackDictionarySlot,
    },
    ImmortalStaticEnvironment {
        static_environment: StaticEnvironmentId,
    },
    BeginStackEnvironment {
        slot: StackEnvironmentSlot,
        layout: ClosureLayoutId,
    },
    AllocateEnvironment {
        descriptor: RcAllocationDescriptorId,
    },
    StoreOwnedCapture {
        raw: BackendValueId,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
        value: BackendValueId,
    },
    StoreBorrowedCapture {
        raw: BackendValueId,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
        value: BackendValueId,
    },
    StoreTrivialCapture {
        raw: BackendValueId,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
        value: BackendValueId,
    },
    PublishHeapEnvironment {
        raw: BackendValueId,
        descriptor: RcAllocationDescriptorId,
    },
    PublishStackEnvironment {
        raw: BackendValueId,
        slot: StackEnvironmentSlot,
    },
    EndStackEnvironment {
        slot: StackEnvironmentSlot,
    },
    AssembleCallable {
        function: BackendValueId,
        environment: BackendValueId,
    },
    CallableCode {
        callable: BackendValueId,
    },
    CallableEnvironment {
        callable: BackendValueId,
    },
    BorrowProjection {
        value: BackendValueId,
    },
    ConsumeAggregate {
        values: SmallVec<[BackendValueId; 4]>,
        consumed_atoms: Box<[OwnershipAtomId]>,
    },
    ConsumeSumVariant {
        values: SmallVec<[BackendValueId; 4]>,
        parent_atom: OwnershipAtomId,
    },
    LoadEnvironmentField {
        environment: BackendValueId,
        layout: ClosureLayoutId,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
    },
    TakeOwnedCaptureForDrop {
        environment: BackendValueId,
        layout: ClosureLayoutId,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
    },
    TakeOwnedSumFieldForDrop {
        environment: BackendValueId,
        layout: MaterializedSumLayoutId,
        variant: SumVariant,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
    },
    TakeOwnedDictionaryFieldForDrop {
        dictionary: BackendValueId,
        field: CaptureFieldId,
        offset: u32,
        representation: RepresentationId,
    },
    Retain {
        value: BackendValueId,
    },
    Release {
        value: BackendValueId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendTerminator {
    Return {
        values: SmallVec<[BackendValueId; 4]>,
    },
    Jump {
        target: BackendBlockId,
        args: SmallVec<[BackendValueId; 4]>,
    },
    Branch {
        condition: BackendValueId,
        then_target: BackendBlockId,
        then_args: SmallVec<[BackendValueId; 4]>,
        else_target: BackendBlockId,
        else_args: SmallVec<[BackendValueId; 4]>,
    },
    Switch {
        discriminant: BackendValueId,
        arms: Vec<BackendSwitchArm>,
        default_target: BackendBlockId,
        default_args: SmallVec<[BackendValueId; 4]>,
    },
    Trap {
        code: u32,
    },
    AbortInvalidSumTag {
        layout: MaterializedSumLayoutId,
        observed_tag: BackendValueId,
    },
    Unreachable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendSwitchArm {
    pub value: u64,
    pub target: BackendBlockId,
    pub args: SmallVec<[BackendValueId; 4]>,
}

struct RawState {
    layout: ClosureLayoutId,
    initialized: HashSet<CaptureFieldId>,
    published: bool,
}

/// Implements `impl:DICT-DYNAMIC-DISPATCH-VALIDATOR`.
/// Requirements: `DICT-DYNAMIC-DISPATCH-001`.
fn validate_dictionary_method_projection(
    result_count: usize,
    pointer_size: u32,
    function_offset: u32,
    environment_offset: u32,
    load_policy: crate::compiler::dictionary::DictionaryLoadPolicy,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        result_count == 2
            && function_offset % pointer_size == 0
            && environment_offset % pointer_size == 0
            && function_offset != environment_offset,
        "dictionary projection is not one aligned callable pair"
    );
    anyhow::ensure!(
        load_policy.is_valid(),
        "dictionary projection carries an invalid memory proof"
    );
    Ok(())
}

pub struct BackendLegalValidator;

impl BackendLegalValidator {
    pub fn validate(module: &BackendLegalLirModule, target: &SelectedTarget) -> anyhow::Result<()> {
        module.selected_target.validate_integrity()?;
        target.validate_integrity()?;
        anyhow::ensure!(
            target.runtime_abi_identity().is_supported_native_jit(),
            "backend-legal LIR has an unsupported native runtime ABI identity"
        );
        let has_p0 = module.representations.values().any(|r| {
            r.kind.is_p0_i64_sequence()
                || r.aggregate
                    .as_ref()
                    .is_some_and(|aggregate| aggregate.logical_field_ranges.is_some())
        }) || module.functions.values().any(|f| {
            f.instructions.values().any(|i| {
                matches!(
                    &i.operation,
                    BackendInstruction::P0S1 { .. } | BackendInstruction::P0S2 { .. } | BackendInstruction::P0Project { .. }
                )
            })
        });
        anyhow::ensure!(
            !has_p0
                || target
                    .runtime_abi_identity()
                    .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION),
            "P0 backend-legal LIR requires the exact private runtime ABI identity"
        );
        anyhow::ensure!(
            module.selected_target == *target,
            "backend-legal selected target does not match emission target"
        );
        for (_, descriptor) in module.descriptors.iter() {
            let (size, alignment) =
                match descriptor.payload {
                    RcPayloadLayout::Closure(layout) => {
                        let layout = module.physical_layouts.get(layout).ok_or_else(|| {
                            anyhow::anyhow!("RC descriptor has no closure layout")
                        })?;
                        (layout.payload_size, layout.payload_alignment)
                    }
                    RcPayloadLayout::Dictionary(schema) => {
                        let layout = module.dictionary_layouts.get(schema).ok_or_else(|| {
                            anyhow::anyhow!("RC descriptor has no dictionary layout")
                        })?;
                        (layout.size, layout.alignment)
                    }
                };
            anyhow::ensure!(
                descriptor.payload_size == size && descriptor.payload_alignment == alignment,
                "RC descriptor size/alignment disagrees with its physical layout"
            );
            if descriptor.drop_glue.is_none()
                && matches!(descriptor.payload, RcPayloadLayout::Closure(layout)
                    if module.private_copy_only_rc_layout(layout))
            {
                continue;
            }
            let drop_glue = descriptor.drop_glue.ok_or_else(|| {
                anyhow::anyhow!("bootstrap RC descriptor has no generated drop callback")
            })?;
            if let RcPayloadLayout::Closure(layout) = descriptor.payload {
                anyhow::ensure!(
                    matches!(
                        module.functions.get(drop_glue).map(|function| function.origin),
                        Some(FunctionOrigin::DropGlue { layout: drop_layout, .. }) if drop_layout == layout
                    ),
                    "RC descriptor drop callback has the wrong function origin/layout"
                );
            }
        }
        anyhow::ensure!(
            module
                .static_environments
                .iter()
                .all(|(_, environment)| environment.payload_size == 0),
            "bootstrap immortal environment must have zero payload"
        );
        for (function_id, function) in module.functions.iter() {
            anyhow::ensure!(
                function.physical_abi
                    == BackendAbiSignature::from_logical(
                        &function.abi_signature,
                        module.function_ref_representation,
                        module.managed_environment_representation,
                        &module.representations,
                        &module.selected_target,
                    )?,
                "backend function physical ABI disagrees with its logical signature"
            );
            Self::validate_function(module, function_id, function)?;
        }
        Ok(())
    }

    fn validate_function(
        module: &BackendLegalLirModule,
        function_id: LirFunctionId,
        function: &BackendLegalFunction,
    ) -> anyhow::Result<()> {
        for (_, value) in function.values.iter() {
            let representation = module
                .representations
                .get(value.representation)
                .ok_or_else(|| {
                    anyhow::anyhow!("backend value references an unavailable representation")
                })?;
            let value_schema = match value.kind {
                BackendValueKind::DictionaryRef { schema }
                | BackendValueKind::RawStackDictionary { schema, .. }
                | BackendValueKind::RawHeapDictionary { schema, .. }
                | BackendValueKind::PublishedDictionary { schema, .. } => Some(schema),
                _ => None,
            };
            anyhow::ensure!(
                value_schema == representation.kind.dictionary_schema(),
                "backend dictionary kind/representation schema mismatch"
            );
        }
        let mut active_stack_slots = HashSet::new();
        for (_, block) in function.blocks.iter() {
            let mut raw_states: HashMap<BackendValueId, RawState> = HashMap::new();
            for instruction_id in &block.instructions {
                let instruction = &function.instructions[*instruction_id];
                if raw_states.values().any(|state| !state.published) {
                    let is_infallible_initialization = matches!(
                        &instruction.operation,
                        BackendInstruction::StoreOwnedCapture { .. }
                            | BackendInstruction::StoreBorrowedCapture { .. }
                            | BackendInstruction::StoreTrivialCapture { .. }
                            | BackendInstruction::Retain { .. }
                            | BackendInstruction::CallableCode { .. }
                            | BackendInstruction::CallableEnvironment { .. }
                            | BackendInstruction::PublishHeapEnvironment { .. }
                            | BackendInstruction::PublishStackEnvironment { .. }
                    );
                    anyhow::ensure!(
                        is_infallible_initialization,
                        "raw environment initialization region contains a fallible or unrelated operation"
                    );
                }
                for operand in backend_operands(&instruction.operation) {
                    if let Some(state) = raw_states.get(&operand) {
                        let permitted = matches!(
                            instruction.operation,
                            BackendInstruction::StoreOwnedCapture { raw, .. }
                                | BackendInstruction::StoreBorrowedCapture { raw, .. }
                                | BackendInstruction::StoreTrivialCapture { raw, .. }
                                | BackendInstruction::PublishHeapEnvironment { raw, .. }
                                | BackendInstruction::PublishStackEnvironment { raw, .. }
                                if raw == operand
                        );
                        anyhow::ensure!(
                            permitted && !state.published,
                            "raw environment has an illegal or post-publication use"
                        );
                    }
                    if let BackendValueKind::PublishedEnvironment {
                        origin: Some(NativeEnvironmentOrigin::Stack { slot, .. }),
                    }
                    | BackendValueKind::Callable {
                        origin: Some(NativeEnvironmentOrigin::Stack { slot, .. }),
                    } = function.values[operand].kind
                    {
                        anyhow::ensure!(
                            active_stack_slots.contains(&slot),
                            "published stack environment is used outside its slot lifetime by {:?}",
                            instruction.operation
                        );
                        let permitted = match &instruction.operation {
                            BackendInstruction::BorrowProjection { value } => *value == operand,
                            BackendInstruction::AssembleCallable { environment, .. } => {
                                *environment == operand
                            }
                            BackendInstruction::CallableCode { callable }
                            | BackendInstruction::CallableEnvironment { callable } => {
                                *callable == operand
                            }
                            BackendInstruction::CallStatic {
                                function: callee,
                                args,
                            } => args
                                .iter()
                                .position(|value| *value == operand)
                                .and_then(|index| {
                                    module.functions.get(*callee).and_then(|function| {
                                        function.abi_signature.params.get(index)
                                    })
                                })
                                .is_some_and(|parameter| {
                                    parameter.role
                                        == crate::lir::types::AbiParameterRole::HiddenEnvironment
                                }),
                            BackendInstruction::CallIndirect {
                                signature,
                                arguments,
                                ..
                            } => arguments
                                .iter()
                                .position(|value| *value == operand)
                                .and_then(|index| {
                                    module
                                        .abi_signatures
                                        .get(*signature)
                                        .and_then(|signature| signature.params.get(index))
                                })
                                .is_some_and(|parameter| {
                                    parameter.role
                                        == crate::lir::types::AbiParameterRole::HiddenEnvironment
                                }),
                            _ => false,
                        };
                        anyhow::ensure!(
                            permitted,
                            "stack environment reaches a non-hidden or ownership-bearing operation"
                        );
                    }
                }

                match &instruction.operation {
                    BackendInstruction::P0S1 { .. } | BackendInstruction::P0S2 { .. } | BackendInstruction::P0Project { .. } => {
                        validate_p0_backend_instruction(module, function, instruction)?
                    }
                    BackendInstruction::Retain { value }
                        if module.representations[function.values[*value].representation]
                            .kind
                            .is_p0_i64_sequence() =>
                    {
                        anyhow::bail!("P0-S1 owner cannot be retained or copied")
                    }
                    BackendInstruction::AllocateEnvironment { descriptor } => {
                        let raw = instruction.results[0];
                        let BackendValueKind::RawHeapEnvironment {
                            descriptor: result_descriptor,
                            layout,
                        } = function.values[raw].kind
                        else {
                            anyhow::bail!("heap allocation did not produce a raw heap capability")
                        };
                        let descriptor_data = module
                            .descriptors
                            .get(*descriptor)
                            .ok_or_else(|| anyhow::anyhow!("heap allocation has no descriptor"))?;
                        anyhow::ensure!(
                            result_descriptor == *descriptor
                                && descriptor_data.payload == RcPayloadLayout::Closure(layout),
                            "heap raw capability disagrees with its descriptor"
                        );
                        raw_states.insert(
                            raw,
                            RawState {
                                layout,
                                initialized: HashSet::new(),
                                published: false,
                            },
                        );
                    }
                    BackendInstruction::BeginStackEnvironment { slot, layout } => {
                        let raw = instruction.results[0];
                        anyhow::ensure!(
                            matches!(
                                function.values[raw].kind,
                                BackendValueKind::RawStackEnvironment {
                                    slot: result_slot,
                                    layout: result_layout,
                                } if result_slot == *slot && result_layout == *layout
                            ),
                            "stack begin did not produce its declared raw capability"
                        );
                        let declared = module.frame_plans[function_id]
                            .as_ref()
                            .and_then(|frame| frame.slots.get(*slot))
                            .and_then(|layout| *layout)
                            .ok_or_else(|| {
                                anyhow::anyhow!("stack begin references an undeclared frame slot")
                            })?;
                        anyhow::ensure!(
                            declared.layout == *layout,
                            "stack begin layout disagrees with its frame slot"
                        );
                        anyhow::ensure!(
                            active_stack_slots.insert(*slot),
                            "stack environment slot lifetime overlaps"
                        );
                        raw_states.insert(
                            raw,
                            RawState {
                                layout: *layout,
                                initialized: HashSet::new(),
                                published: false,
                            },
                        );
                    }
                    BackendInstruction::StoreOwnedCapture { raw, field, .. }
                    | BackendInstruction::StoreBorrowedCapture { raw, field, .. }
                    | BackendInstruction::StoreTrivialCapture { raw, field, .. } => {
                        let state = raw_states.get_mut(raw).ok_or_else(|| {
                            anyhow::anyhow!("capture store has no local raw environment")
                        })?;
                        let field_data = module_layout_field(module, state.layout, *field)?;
                        let stored_offset = match &instruction.operation {
                            BackendInstruction::StoreOwnedCapture { offset, .. }
                            | BackendInstruction::StoreBorrowedCapture { offset, .. }
                            | BackendInstruction::StoreTrivialCapture { offset, .. } => *offset,
                            _ => unreachable!(),
                        };
                        let stored_representation = match &instruction.operation {
                            BackendInstruction::StoreOwnedCapture { representation, .. }
                            | BackendInstruction::StoreBorrowedCapture { representation, .. }
                            | BackendInstruction::StoreTrivialCapture { representation, .. } => {
                                *representation
                            }
                            _ => unreachable!(),
                        };
                        let ownership_matches = matches!(
                            (&instruction.operation, &field_data.ownership),
                            (
                                BackendInstruction::StoreOwnedCapture { .. },
                                crate::lir::types::FieldOwnership::Owned
                            ) | (
                                BackendInstruction::StoreBorrowedCapture { .. },
                                crate::lir::types::FieldOwnership::Borrowed
                            ) | (
                                BackendInstruction::StoreTrivialCapture { .. },
                                crate::lir::types::FieldOwnership::Trivial
                            )
                        );
                        anyhow::ensure!(
                            ownership_matches,
                            "capture store ownership disagrees with layout"
                        );
                        anyhow::ensure!(
                            stored_offset == field_data.offset
                                && stored_representation == field_data.representation,
                            "capture store offset/representation disagrees with layout"
                        );
                        anyhow::ensure!(
                            state.initialized.insert(*field),
                            "capture field initialized twice"
                        );
                    }
                    BackendInstruction::PublishHeapEnvironment { raw, descriptor } => {
                        let state = raw_states.get_mut(raw).ok_or_else(|| {
                            anyhow::anyhow!("publication has no local raw environment")
                        })?;
                        let expected = module_layout_fields(module, state.layout)?;
                        anyhow::ensure!(
                            state.initialized == expected,
                            "environment published before exact initialization"
                        );
                        anyhow::ensure!(!state.published, "raw environment published twice");
                        let descriptor_data = module
                            .descriptors
                            .get(*descriptor)
                            .ok_or_else(|| anyhow::anyhow!("heap publication has no descriptor"))?;
                        anyhow::ensure!(
                            descriptor_data.payload == RcPayloadLayout::Closure(state.layout)
                                && matches!(
                                    function.values[instruction.results[0]].kind,
                                    BackendValueKind::PublishedEnvironment {
                                        origin: Some(NativeEnvironmentOrigin::RcHeap)
                                    }
                                ),
                            "heap publication disagrees with its descriptor or provenance"
                        );
                        state.published = true;
                    }
                    BackendInstruction::ImmortalStaticEnvironment { static_environment } => {
                        anyhow::ensure!(
                            module
                                .static_environments
                                .get(*static_environment)
                                .is_some()
                                && matches!(
                                    function.values[instruction.results[0]].kind,
                                    BackendValueKind::PublishedEnvironment {
                                        origin: Some(NativeEnvironmentOrigin::ImmortalStatic)
                                    }
                                ),
                            "immortal environment reference has no artifact-owned singleton"
                        );
                    }
                    BackendInstruction::StaticDictionaryRef { dictionary } => {
                        let dictionary =
                            module.static_dictionaries.get(*dictionary).ok_or_else(|| {
                                anyhow::anyhow!("static dictionary reference is undeclared")
                            })?;
                        let layout = module
                            .dictionary_layouts
                            .get(dictionary.layout)
                            .ok_or_else(|| {
                                anyhow::anyhow!("static dictionary has no finalized layout")
                            })?;
                        anyhow::ensure!(
                            dictionary.size == layout.size
                                && dictionary.alignment == layout.alignment,
                            "static dictionary bytes disagree with finalized layout"
                        );
                        let result = instruction.results[0];
                        anyhow::ensure!(
                            matches!(
                                function.values[result].kind,
                                BackendValueKind::DictionaryRef { schema }
                                    if schema == dictionary.layout
                            ),
                            "static dictionary result loses schema authority"
                        );
                    }
                    BackendInstruction::LoadDictionaryMethod {
                        dictionary,
                        schema,
                        function_offset,
                        environment_offset,
                        load_policy,
                        ..
                    } => {
                        anyhow::ensure!(
                            matches!(
                                function.values[*dictionary].kind,
                                BackendValueKind::DictionaryRef { schema: value_schema }
                                    | BackendValueKind::PublishedDictionary { schema: value_schema, .. }
                                    if value_schema == *schema
                            ),
                            "dictionary method load schema disagrees with its value"
                        );
                        let pointer = module.selected_target.layout().pointer_size;
                        validate_dictionary_method_projection(
                            instruction.results.len(),
                            pointer,
                            *function_offset,
                            *environment_offset,
                            *load_policy,
                        )?;
                    }
                    BackendInstruction::BeginStackDictionary { slot, schema } => {
                        let result = instruction.results[0];
                        anyhow::ensure!(
                            matches!(
                                function.values[result].kind,
                                BackendValueKind::RawStackDictionary {
                                    slot: result_slot,
                                    schema: result_schema,
                                } if result_slot == *slot && result_schema == *schema
                            ),
                            "stack dictionary begin loses schema or slot authority"
                        );
                    }
                    BackendInstruction::AllocateHeapDictionary { descriptor, schema } => {
                        let result = instruction.results[0];
                        anyhow::ensure!(
                            matches!(
                                function.values[result].kind,
                                BackendValueKind::RawHeapDictionary {
                                    descriptor: result_descriptor,
                                    schema: result_schema,
                                } if result_descriptor == *descriptor && result_schema == *schema
                            ),
                            "heap dictionary allocation loses schema or descriptor authority"
                        );
                    }
                    BackendInstruction::PublishStackDictionary { raw, slot } => {
                        let BackendValueKind::RawStackDictionary {
                            slot: raw_slot,
                            schema,
                        } = function.values[*raw].kind
                        else {
                            anyhow::bail!(
                                "stack dictionary publication has no raw schema authority"
                            )
                        };
                        anyhow::ensure!(
                            raw_slot == *slot,
                            "stack dictionary publication changes slot"
                        );
                        anyhow::ensure!(
                            matches!(
                                function.values[instruction.results[0]].kind,
                                BackendValueKind::PublishedDictionary {
                                    storage: crate::compiler::dictionary::DictionaryStorage::StackCandidate,
                                    slot: Some(result_slot),
                                    schema: result_schema,
                                } if result_slot == *slot && result_schema == schema
                            ),
                            "stack dictionary publication changes schema"
                        );
                    }
                    BackendInstruction::PublishHeapDictionary { raw, descriptor } => {
                        let BackendValueKind::RawHeapDictionary {
                            descriptor: raw_descriptor,
                            schema,
                        } = function.values[*raw].kind
                        else {
                            anyhow::bail!("heap dictionary publication has no raw schema authority")
                        };
                        anyhow::ensure!(
                            raw_descriptor == *descriptor,
                            "heap dictionary publication changes descriptor"
                        );
                        anyhow::ensure!(
                            matches!(
                                function.values[instruction.results[0]].kind,
                                BackendValueKind::PublishedDictionary {
                                    storage: crate::compiler::dictionary::DictionaryStorage::RcHeap,
                                    slot: None,
                                    schema: result_schema,
                                } if result_schema == schema
                            ),
                            "heap dictionary publication changes schema"
                        );
                    }
                    BackendInstruction::DestroyStackDictionary {
                        dictionary,
                        cleanup,
                    } => {
                        let plan = module
                            .dictionary_cleanup_plans
                            .entries
                            .get(*cleanup)
                            .ok_or_else(|| anyhow::anyhow!("dictionary cleanup plan is missing"))?;
                        anyhow::ensure!(
                            matches!(
                                function.values[*dictionary].kind,
                                BackendValueKind::PublishedDictionary { schema, .. }
                                    if schema == plan.schema
                            ),
                            "dictionary destruction uses a different schema cleanup"
                        );
                    }
                    BackendInstruction::PublishStackEnvironment { raw, slot } => {
                        let state = raw_states.get_mut(raw).ok_or_else(|| {
                            anyhow::anyhow!("publication has no local raw environment")
                        })?;
                        let expected = module_layout_fields(module, state.layout)?;
                        anyhow::ensure!(
                            state.initialized == expected,
                            "environment published before exact initialization"
                        );
                        anyhow::ensure!(!state.published, "raw environment published twice");
                        anyhow::ensure!(
                            matches!(
                                function.values[instruction.results[0]].kind,
                                BackendValueKind::PublishedEnvironment {
                                    origin: Some(NativeEnvironmentOrigin::Stack {
                                        owner,
                                        slot: result_slot,
                                    })
                                } if owner == function_id && result_slot == *slot
                            ),
                            "stack publication loses its owner/slot provenance"
                        );
                        state.published = true;
                    }
                    BackendInstruction::EndStackEnvironment { slot } => {
                        anyhow::ensure!(
                            active_stack_slots.remove(slot),
                            "stack slot ended while inactive"
                        );
                    }
                    BackendInstruction::Retain { value }
                    | BackendInstruction::Release { value } => {
                        anyhow::ensure!(
                            !matches!(
                                function.values[*value].kind,
                                BackendValueKind::PublishedEnvironment {
                                    origin: Some(NativeEnvironmentOrigin::Stack { .. })
                                }
                            ),
                            "RC operation applied to a stack environment"
                        );
                    }
                    BackendInstruction::TakeOwnedCaptureForDrop {
                        environment,
                        layout,
                        field,
                        offset,
                        representation,
                        ..
                    } => {
                        anyhow::ensure!(
                            matches!(
                                function.origin,
                                FunctionOrigin::DropGlue {
                                    layout: origin_layout,
                                    ..
                                } if origin_layout == *layout
                            ),
                            "destructive field take appears outside matching drop glue"
                        );
                        let field_data = module_layout_field(module, *layout, *field)?;
                        anyhow::ensure!(
                            field_data.ownership == crate::lir::types::FieldOwnership::Owned
                                && field_data.offset == *offset,
                            "destructive field take disagrees with the owned layout field"
                        );
                        anyhow::ensure!(
                            field_data.representation == *representation
                                && matches!(
                                    function.values[*environment].kind,
                                    BackendValueKind::DroppingEnvironment {
                                        layout: dropping_layout
                                    } if dropping_layout == *layout
                                ),
                            "destructive field take has the wrong representation/capability"
                        );
                    }
                    BackendInstruction::TakeOwnedSumFieldForDrop {
                        environment,
                        layout,
                        variant,
                        offset,
                        representation,
                        ..
                    } => {
                        anyhow::ensure!(
                            matches!(
                                function.origin,
                                FunctionOrigin::SumDropGlue { layout: origin_layout }
                                    if origin_layout == *layout
                            ),
                            "sum destructive field take appears outside matching drop glue"
                        );
                        let region = &module.materialized_sum_layouts[*layout].variant_regions
                            [variant.ordinal()];
                        anyhow::ensure!(
                            region.memory.iter().any(|field| {
                                field.offset == *offset
                                    && field.representation == *representation
                                    && field.ty == crate::lir::types::LirType::EnvironmentRef
                            }) && matches!(
                                function.values[*environment].kind,
                                BackendValueKind::SumDroppingEnvironment {
                                    layout: dropping_layout
                                } if dropping_layout == *layout
                            ),
                            "sum destructive field take has the wrong layout/capability"
                        );
                    }
                    BackendInstruction::LoadEnvironmentField {
                        environment,
                        layout,
                        field,
                        offset,
                        representation,
                    } => {
                        let field_data = module_layout_field(module, *layout, *field)?;
                        anyhow::ensure!(
                            field_data.offset == *offset
                                && field_data.representation == *representation
                                && matches!(
                                    function.values[*environment].kind,
                                    BackendValueKind::PublishedEnvironment { .. }
                                ),
                            "environment field load disagrees with its physical layout"
                        );
                    }
                    _ => {}
                }
            }
            anyhow::ensure!(
                raw_states.values().all(|state| state.published),
                "raw environment was not published in its initialization block"
            );
            anyhow::ensure!(
                active_stack_slots.is_empty(),
                "stack slot lifetime crosses a block boundary"
            );
            if let Some(terminator) = &block.terminator {
                for operand in backend_terminator_operands(terminator) {
                    anyhow::ensure!(
                        !matches!(
                            function.values[operand].kind,
                            BackendValueKind::RawHeapEnvironment { .. }
                                | BackendValueKind::RawStackEnvironment { .. }
                        ),
                        "raw environment crosses a CFG edge"
                    );
                    anyhow::ensure!(
                        !matches!(
                            function.values[operand].kind,
                            BackendValueKind::PublishedEnvironment {
                                origin: Some(NativeEnvironmentOrigin::Stack { .. })
                            } | BackendValueKind::Callable {
                                origin: Some(NativeEnvironmentOrigin::Stack { .. })
                            }
                        ),
                        "stack environment crosses a CFG edge or return"
                    );
                }
            }
        }
        if !matches!(
            function.origin,
            FunctionOrigin::DropGlue { .. } | FunctionOrigin::SumDropGlue { .. }
        ) {
            Self::validate_provenance_dataflow(function)?;
        }
        Ok(())
    }

    fn validate_provenance_dataflow(function: &BackendLegalFunction) -> anyhow::Result<()> {
        let entry = function
            .entry_block
            .ok_or_else(|| anyhow::anyhow!("backend function has no entry block"))?;
        anyhow::ensure!(
            function.provenance_dataflow.block_entries[entry].is_some(),
            "entry block has no finalized provenance frame"
        );

        for binding in function.entry_ownership.parameters.iter() {
            let parameter = function
                .physical_abi
                .params
                .get(usize::from(binding.parameter))
                .ok_or_else(|| anyhow::anyhow!("entry ownership parameter is out of range"))?;
            let component = parameter
                .components
                .get(usize::from(binding.component))
                .ok_or_else(|| anyhow::anyhow!("entry ownership component is out of range"))?;
            anyhow::ensure!(
                binding.convention == ParameterOwnership::Consumed
                    && parameter.ownership == ParameterOwnership::Consumed,
                "entry ownership binding is not consumed"
            );
            anyhow::ensure!(
                component.ty == LirType::EnvironmentRef,
                "entry cleanup component is not an environment reference"
            );
            anyhow::ensure!(
                function.blocks[entry]
                    .params
                    .get(usize::from(binding.parameter))
                    .copied()
                    == Some(binding.value),
                "entry ownership binding does not reference its ABI parameter"
            );
            anyhow::ensure!(
                function.values[binding.value].ownership_atom.expand() == Some(binding.atom)
                    && matches!(
                        function.values[binding.value].ownership,
                        ValueOwnership::Owned { .. }
                    ),
                "entry ownership binding does not identify an owned atom"
            );
        }
        let expected_entry_operands = function
            .entry_ownership
            .parameters
            .iter()
            .rev()
            .map(|binding| binding.value)
            .collect::<Vec<_>>();
        match &function.entry_ownership.initial_cleanup {
            Some(binding) => anyhow::ensure!(
                binding.operands.as_ref() == expected_entry_operands.as_slice(),
                "initial cleanup binding does not exactly cover consumed entry atoms"
            ),
            None => anyhow::ensure!(
                expected_entry_operands.is_empty(),
                "consumed managed entry atoms have no initial cleanup binding"
            ),
        }

        for (plan_id, plan) in function.provenance_dataflow.cleanup_plans.iter() {
            anyhow::ensure!(
                !plan.actions.is_empty(),
                "cleanup plan {} is empty instead of using the direct status exit",
                plan_id.as_u32()
            );
        }
        for binding in function
            .provenance_dataflow
            .instruction_cleanup
            .iter()
            .map(|(_, binding)| binding)
            .chain(
                function
                    .provenance_dataflow
                    .terminator_cleanup
                    .iter()
                    .map(|(_, binding)| binding),
            )
            .chain(std::iter::once(&function.entry_ownership.initial_cleanup))
        {
            let Some(binding) = binding else {
                continue;
            };
            let plan = function
                .provenance_dataflow
                .cleanup_plans
                .get(binding.plan)
                .ok_or_else(|| anyhow::anyhow!("cleanup binding references an unknown plan"))?;
            anyhow::ensure!(
                plan.actions.len() == binding.operands.len(),
                "cleanup action/operand arity mismatch"
            );
            for operand in binding.operands.iter().copied() {
                anyhow::ensure!(
                    matches!(
                        function.values[operand].ownership,
                        ValueOwnership::Owned { .. }
                    ) && function.values[operand].ownership_atom.is_some(),
                    "cleanup operand is not an explicitly identified owned value"
                );
            }
        }

        for (block_id, block) in function.blocks.iter() {
            if function.provenance_dataflow.block_entries[block_id].is_none() {
                continue;
            }
            let Some(terminator) = &block.terminator else {
                continue;
            };
            let edges = backend_successor_arguments(terminator);
            for (successor_ordinal, (successor, _)) in edges.iter().enumerate() {
                anyhow::ensure!(
                    function
                        .provenance_dataflow
                        .edge_plans
                        .iter()
                        .any(|plan| plan.predecessor == block_id
                            && usize::from(plan.successor_ordinal) == successor_ordinal
                            && plan.successor == *successor),
                    "CFG edge has no finalized provenance plan"
                );
            }

            if edges.len() <= 1 {
                continue;
            }
            for instruction_id in &block.instructions {
                let instruction = &function.instructions[*instruction_id];
                if !matches!(instruction.operation, BackendInstruction::Retain { .. }) {
                    continue;
                }
                let Some(result) = instruction.results.first().copied() else {
                    continue;
                };
                let used_edges = edges
                    .iter()
                    .filter(|(_, arguments)| arguments.contains(&result))
                    .count();
                let local_use = block
                    .instructions
                    .iter()
                    .copied()
                    .filter(|candidate| candidate != instruction_id)
                    .any(|candidate| {
                        backend_operands(&function.instructions[candidate].operation)
                            .contains(&result)
                    });
                let cleanup_use = block
                    .instructions
                    .iter()
                    .copied()
                    .skip_while(|candidate| candidate != instruction_id)
                    .skip(1)
                    .filter_map(|candidate| {
                        function.provenance_dataflow.instruction_cleanup[candidate].as_ref()
                    })
                    .chain(function.provenance_dataflow.terminator_cleanup[block_id].as_ref())
                    .any(|binding| binding.operands.contains(&result));
                anyhow::ensure!(
                    used_edges == edges.len() || local_use || cleanup_use,
                    "retain in a multi-successor block has no explicit block-wide classification or edge-promotion plan"
                );
            }
        }
        Ok(())
    }
}

pub struct BackendLegalPrinter;

impl BackendLegalPrinter {
    pub fn print(module: &BackendLegalLirModule) -> String {
        let mut out = format!(
            "; Backend-Legal LIR\n; target-fingerprint: {:016x}\n\n",
            fingerprint_layout(module.selected_target.layout()).0
        );
        for (descriptor, data) in module.descriptors.iter() {
            out.push_str(&format!(
                "descriptor {}: payload={:?} size={} align={} drop={:?}\n",
                descriptor.as_u32(),
                data.payload,
                data.payload_size,
                data.payload_alignment,
                data.drop_glue.map(|function| function.as_u32())
            ));
        }
        for (function, frame) in module.frame_plans.iter() {
            let Some(frame) = frame else { continue };
            for (slot, layout) in frame.slots.iter() {
                let Some(layout) = layout else { continue };
                out.push_str(&format!(
                    "frame {} slot {}: layout={} size={} align={}\n",
                    function.as_u32(),
                    slot.as_u32(),
                    layout.layout.as_u32(),
                    layout.size,
                    layout.alignment
                ));
            }
        }
        out.push('\n');
        for (function_id, function) in module.functions.iter() {
            out.push_str(&format!(
                "function {} %{} origin={:?} cc={:?}\n",
                function_id.as_u32(),
                function.name,
                function.origin,
                function.calling_convention
            ));
            // Flat host memory plans are target metadata validated separately;
            // keep the textual program fixture focused on the callable ABI.
            out.push_str(&format!(
                "  physical-abi: BackendAbiSignature {{ params: {:?}, returns: {:?} }}\n",
                function.physical_abi.params, function.physical_abi.returns
            ));
            for (block_id, block) in function.blocks.iter() {
                out.push_str(&format!("  block {}", block_id.as_u32()));
                for parameter in &block.params {
                    out.push_str(&format!(
                        " %{}:{:?}",
                        parameter.as_u32(),
                        function.values[*parameter].kind
                    ));
                }
                out.push('\n');
                for instruction in &block.instructions {
                    let data = &function.instructions[*instruction];
                    let results = data
                        .results
                        .iter()
                        .map(|value| {
                            format!("%{}:{:?}", value.as_u32(), function.values[*value].kind)
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    if results.is_empty() {
                        out.push_str(&format!("    {:?}\n", data.operation));
                    } else {
                        out.push_str(&format!("    {} = {:?}\n", results, data.operation));
                    }
                }
                out.push_str(&format!("    {:?}\n", block.terminator));
            }
            out.push('\n');
        }
        while out.ends_with("\n\n") {
            out.pop();
        }
        out
    }
}

#[cfg(test)]
mod cleanup_authority_tests {
    use crate::compiler::storage_legalizer::legalize_storage;
    use crate::lir::module::LirModule;
    use crate::lir::validated::OwnershipValidatedLirModule;

    #[test]
    fn storage_legalization_retains_both_cleanup_reports() {
        let logical = LirModule::new();
        let target = logical.selected_target.clone();
        let validated = OwnershipValidatedLirModule::validate(logical).unwrap();
        let backend = legalize_storage(validated, &target).unwrap();
        assert_eq!(backend.logical_ownership_report().function_count(), 0);
        assert_eq!(
            backend
                .cleanup_validation_report()
                .functions
                .values()
                .filter(|report| report.is_some())
                .count(),
            0
        );
        backend.validate_for_target(&target).unwrap();
    }

    #[test]
    fn cleanup_authority_has_no_public_fabrication_or_mutation_surface() {
        let source = include_str!("backend_legal.rs");
        let module_impl = source
            .split_once("impl BackendLegalLirModule {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(!module_impl.contains("pub fn publish_cleanup_validation_report"));
        assert!(!module_impl.contains("pub fn cleanup_validation_report_mut"));
        assert!(!module_impl.contains("pub fn from_reports"));

        let legalizer = include_str!("../compiler/storage_legalizer.rs");
        assert!(legalizer.contains("validate_backend_cleanup_bindings"));
        assert!(!legalizer.contains("drop(ownership_report)"));
        assert!(!legalizer.contains("cranelift_codegen::ir::"));
        assert!(!legalizer.contains("cranelift_jit::"));
    }
}

fn module_layout_field(
    module: &BackendLegalLirModule,
    layout: ClosureLayoutId,
    field: CaptureFieldId,
) -> anyhow::Result<crate::lir::types::ClosureField> {
    module
        .physical_layouts
        .get(layout)
        .and_then(|layout| layout.fields.get(field.as_u32() as usize))
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("backend-legal layout field is unavailable"))
}

fn module_layout_fields(
    module: &BackendLegalLirModule,
    layout: ClosureLayoutId,
) -> anyhow::Result<HashSet<CaptureFieldId>> {
    module
        .physical_layouts
        .get(layout)
        .map(|layout| layout.fields.iter().map(|field| field.capture).collect())
        .ok_or_else(|| anyhow::anyhow!("backend-legal layout is unavailable"))
}

pub(crate) fn backend_operands(instruction: &BackendInstruction) -> Vec<BackendValueId> {
    match instruction {
        BackendInstruction::P0S1 { input, .. } => vec![*input],
        BackendInstruction::P0S2 { operands, .. } => operands.to_vec(),
        BackendInstruction::P0Project { values, owner, .. } => values
            .iter()
            .copied()
            .chain(owner.iter().copied())
            .collect(),
        BackendInstruction::Poison { .. }
        | BackendInstruction::IConst { .. }
        | BackendInstruction::FunctionRef { .. }
        | BackendInstruction::StaticDictionaryRef { .. }
        | BackendInstruction::ImmortalStaticEnvironment { .. }
        | BackendInstruction::BeginStackEnvironment { .. }
        | BackendInstruction::AllocateEnvironment { .. }
        | BackendInstruction::EndStackEnvironment { .. }
        | BackendInstruction::BeginStackDictionary { .. }
        | BackendInstruction::AllocateHeapDictionary { .. }
        | BackendInstruction::EndStackDictionaryLifetime { .. } => Vec::new(),
        BackendInstruction::IAddChecked { lhs, rhs }
        | BackendInstruction::IAddWrapping { lhs, rhs }
        | BackendInstruction::IAddSaturating { lhs, rhs }
        | BackendInstruction::ISubChecked { lhs, rhs }
        | BackendInstruction::ISubWrapping { lhs, rhs }
        | BackendInstruction::ISubSaturating { lhs, rhs }
        | BackendInstruction::IMulChecked { lhs, rhs }
        | BackendInstruction::IMulWrapping { lhs, rhs }
        | BackendInstruction::IMulSaturating { lhs, rhs }
        | BackendInstruction::IDivChecked { lhs, rhs }
        | BackendInstruction::IModChecked { lhs, rhs }
        | BackendInstruction::ICmp { lhs, rhs, .. } => vec![*lhs, *rhs],
        BackendInstruction::INegChecked { value }
        | BackendInstruction::INegWrapping { value }
        | BackendInstruction::INegSaturating { value } => vec![*value],
        BackendInstruction::IShiftLeftChecked { value, count }
        | BackendInstruction::IShiftRightChecked { value, count } => vec![*value, *count],
        BackendInstruction::Load { address, .. } => vec![*address],
        BackendInstruction::Store { address, value, .. } => vec![*address, *value],
        BackendInstruction::CallStatic { args, .. } => args.to_vec(),
        BackendInstruction::CallIndirect {
            callee, arguments, ..
        } => std::iter::once(*callee)
            .chain(arguments.iter().copied())
            .collect(),
        BackendInstruction::StoreOwnedCapture { raw, value, .. }
        | BackendInstruction::StoreBorrowedCapture { raw, value, .. }
        | BackendInstruction::StoreTrivialCapture { raw, value, .. } => vec![*raw, *value],
        BackendInstruction::PublishHeapEnvironment { raw, .. }
        | BackendInstruction::PublishStackEnvironment { raw, .. } => vec![*raw],
        BackendInstruction::StoreDictionaryMethod {
            raw,
            function,
            environment,
            ..
        } => vec![*raw, *function, *environment],
        BackendInstruction::PublishStackDictionary { raw, .. }
        | BackendInstruction::PublishHeapDictionary { raw, .. } => vec![*raw],
        BackendInstruction::DestroyStackDictionary { dictionary, .. } => vec![*dictionary],
        BackendInstruction::AssembleCallable {
            function,
            environment,
        } => vec![*function, *environment],
        BackendInstruction::CallableCode { callable }
        | BackendInstruction::CallableEnvironment { callable } => vec![*callable],
        BackendInstruction::BorrowProjection { value } => vec![*value],
        BackendInstruction::ConsumeAggregate { values, .. } => values.to_vec(),
        BackendInstruction::ConstructSum { payload, .. } => payload.to_vec(),
        BackendInstruction::ConsumeSumVariant { values, .. } => values.to_vec(),
        BackendInstruction::LoadEnvironmentField { environment, .. }
        | BackendInstruction::LoadDictionaryMethod {
            dictionary: environment,
            ..
        }
        | BackendInstruction::TakeOwnedCaptureForDrop { environment, .. }
        | BackendInstruction::TakeOwnedSumFieldForDrop { environment, .. } => vec![*environment],
        BackendInstruction::TakeOwnedDictionaryFieldForDrop { dictionary, .. } => vec![*dictionary],
        BackendInstruction::Retain { value } | BackendInstruction::Release { value } => {
            vec![*value]
        }
    }
}

fn backend_terminator_operands(terminator: &BackendTerminator) -> Vec<BackendValueId> {
    match terminator {
        BackendTerminator::Return { values } => values.to_vec(),
        BackendTerminator::Jump { args, .. } => args.to_vec(),
        BackendTerminator::Branch {
            condition,
            then_args,
            else_args,
            ..
        } => std::iter::once(*condition)
            .chain(then_args.iter().copied())
            .chain(else_args.iter().copied())
            .collect(),
        BackendTerminator::Switch {
            discriminant,
            arms,
            default_args,
            ..
        } => std::iter::once(*discriminant)
            .chain(arms.iter().flat_map(|arm| arm.args.iter().copied()))
            .chain(default_args.iter().copied())
            .collect(),
        BackendTerminator::AbortInvalidSumTag { observed_tag, .. } => vec![*observed_tag],
        BackendTerminator::Trap { .. } | BackendTerminator::Unreachable => Vec::new(),
    }
}

fn backend_successor_arguments(
    terminator: &BackendTerminator,
) -> Vec<(BackendBlockId, &[BackendValueId])> {
    match terminator {
        BackendTerminator::Jump { target, args } => vec![(*target, args)],
        BackendTerminator::Branch {
            then_target,
            then_args,
            else_target,
            else_args,
            ..
        } => vec![(*then_target, then_args), (*else_target, else_args)],
        BackendTerminator::Switch {
            arms,
            default_target,
            default_args,
            ..
        } => arms
            .iter()
            .map(|arm| (arm.target, arm.args.as_slice()))
            .chain(std::iter::once((*default_target, default_args.as_slice())))
            .collect(),
        BackendTerminator::Return { .. }
        | BackendTerminator::AbortInvalidSumTag { .. }
        | BackendTerminator::Trap { .. }
        | BackendTerminator::Unreachable => Vec::new(),
    }
}

/// Private P0 metadata is retained through storage legalization and checked
/// independently of emitted pointer/register shape.
pub(crate) fn validate_p0_backend_instruction(
    module: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    instruction: &BackendInstructionData,
) -> anyhow::Result<()> {
    if matches!(instruction.operation, BackendInstruction::P0S2 { .. }) {
        return validate_native_s2_instruction(module, function, instruction);
    }
    use crate::lir::provenance::{
        BorrowOrigin, BorrowRoot, OwnershipAtomOrigin, OwnershipAtomSource,
    };
    use crate::lir::types::P0S1Operation as P;
    let source_provenance = function
        .p0_s1_source_provenance
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("P0-S1 source provenance missing"))?;
    let root_of = |value: BackendValueId| -> anyhow::Result<OwnershipAtomId> {
        let atom = function.values[value]
            .ownership_atom
            .expand()
            .ok_or_else(|| anyhow::anyhow!("P0-S1 backend operand has no atom"))?;
        let origin = source_provenance
            .atoms
            .get(atom)
            .ok_or_else(|| anyhow::anyhow!("P0-S1 backend atom has no source authority"))?
            .origin;
        match origin {
            OwnershipAtomOrigin::Owned { .. } => Ok(atom),
            OwnershipAtomOrigin::Borrowed { region } => match source_provenance
                .regions
                .get(region)
                .ok_or_else(|| anyhow::anyhow!("P0-S1 backend region missing"))?
                .root
            {
                BorrowRoot::OwnedAtom(root) => Ok(root),
                _ => anyhow::bail!("P0-S1 backend owner has lexical/shared authority"),
            },
            _ => anyhow::bail!("P0-S1 backend owner has immortal authority"),
        }
    };
    let sequence = |value: BackendValueId| {
        module.representations[function.values[value].representation]
            .kind
            .is_p0_i64_sequence()
    };
    let produced = |value: BackendValueId| {
        matches!(
            function.values[value].ownership,
            ValueOwnership::Owned {
                origin: crate::lir::function::OwnedOrigin::CallResult
            }
        ) && function.values[value]
            .ownership_atom
            .expand()
            .is_some_and(|atom| {
                source_provenance.atoms.get(atom).is_some_and(|record| {
                    record.representation == Some(function.values[value].representation)
                        && matches!(
                            record.origin,
                            OwnershipAtomOrigin::Owned {
                                source: OwnershipAtomSource::CallResult,
                                ..
                            }
                        )
                })
            })
    };
    match &instruction.operation {
        BackendInstruction::P0S1 { operation, input } => {
            anyhow::ensure!(
                instruction.results.len() == if *operation == P::Drop { 0 } else { 1 },
                "P0-S1 result arity mismatch"
            );
            if *operation == P::NewZero {
                anyhow::ensure!(
                    matches!(
                        function.values[*input].kind,
                        BackendValueKind::Scalar(LirType::I64)
                    ),
                    "P0-S1 constructor length is not I64"
                );
            } else {
                anyhow::ensure!(sequence(*input), "P0-S1 operation lacks nominal input");
            }
            match operation {
                P::NewZero | P::Transfer => anyhow::ensure!(
                    sequence(instruction.results[0]) && produced(instruction.results[0]),
                    "P0-S1 producer has no distinct owner"
                ),
                P::Length => anyhow::ensure!(
                    matches!(
                        function.values[instruction.results[0]].kind,
                        BackendValueKind::Scalar(LirType::I64)
                    ) && function.values[instruction.results[0]].ownership
                        == ValueOwnership::Trivial,
                    "P0-S1 length is not a trivial scalar"
                ),
                P::Drop => {}
            }
            if matches!(operation, P::Drop | P::Transfer) {
                anyhow::ensure!(
                    matches!(
                        function.values[*input].ownership,
                        ValueOwnership::Owned { .. }
                    ),
                    "P0-S1 consuming call is not owning"
                );
                anyhow::ensure!(
                    function.values[*input].ownership_atom.expand() == Some(root_of(*input)?),
                    "P0-S1 consuming call lacks its exact owning atom"
                );
                if *operation == P::Transfer {
                    anyhow::ensure!(
                        function.values[*input].ownership_atom
                            != function.values[instruction.results[0]].ownership_atom,
                        "P0-S1 transfer reused its owner atom"
                    );
                }
            }
        }
        BackendInstruction::P0Project {
            source,
            schema,
            primitive,
            field,
            whole_values,
            values,
            owner,
        } => {
            use crate::pcg::private_p0_s1::PrivateP0S1Operation as Q;
            let (ordinal, taking) = match primitive {
                Q::BorrowField0 => (0, false),
                Q::BorrowField1 => (1, false),
                Q::TakeField0 => (0, true),
                Q::TakeField1 => (1, true),
                _ => anyhow::bail!("P0-S1 unresolved backend selector"),
            };
            anyhow::ensure!(
                *field == ordinal && owner.is_some() == taking,
                "P0-S1 selector witness disagrees"
            );
            let bundle = source_provenance
                .bundles
                .get(*source)
                .ok_or_else(|| anyhow::anyhow!("P0-S1 backend source bundle missing"))?;
            anyhow::ensure!(
                bundle.representation == *schema
                    && bundle.values.len() == whole_values.len()
                    && bundle
                        .values
                        .iter()
                        .zip(whole_values)
                        .all(|(source, value)| function.p0_s1_source_values.get(source)
                            == Some(value))
                    && bundle
                        .field_atoms
                        .iter()
                        .zip(whole_values)
                        .all(|(atom, value)| *atom == function.values[*value].ownership_atom)
                    && bundle.field_atoms.len() == whole_values.len(),
                "P0-S1 backend source/value/atom binding differs"
            );
            let r = &module.representations[*schema];
            let a = r
                .aggregate
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("P0-S1 backend schema missing"))?;
            anyhow::ensure!(
                a.fields.len() == 2 && r.components.len() == whole_values.len(),
                "P0-S1 backend binary census differs"
            );
            // Native W1 mirrors the committed logical gate: only recursively
            // binary I64/Bool fields widen. Managed arena/task tuples stay refused.
            fn number_child(
                module: &BackendLegalLirModule,
                child: RepresentationId,
                parent: RepresentationId,
            ) -> bool {
                let Some(r) = module.representations.get(child) else {
                    return false;
                };
                match &r.aggregate {
                    None => matches!(r.components.as_slice(), [LirType::I64] | [LirType::Bool]),
                    Some(product) => child.as_u32() < parent.as_u32()
                        && product.fields.len() == 2
                        && product.fields.iter().all(|field| number_child(module, *field, child)),
                }
            }
            for &field_representation in &a.fields {
                if module.representations[field_representation].aggregate.is_some() {
                    anyhow::ensure!(
                        number_child(module, field_representation, *schema),
                        "P0-S1 admits only a scalar pair as a multi-register field"
                    );
                }
            }
            let left = module.representations[a.fields[0]].components.len();
            let right = module.representations[a.fields[1]].components.len();
            let ranges = a.logical_field_ranges.as_ref().ok_or_else(|| {
                anyhow::anyhow!("P0-S1 backend schema has no checked logical field ranges")
            })?;
            anyhow::ensure!(
                ranges.as_slice() == [0..left, left..left + right],
                "P0-S1 backend retained logical ranges differ from whole fields"
            );
            let start = ranges[*field as usize].start;
            let count = module.representations[a.fields[*field as usize]]
                .components
                .len();
            anyhow::ensure!(
                count <= 1 || !values.iter().any(|v| sequence(*v)),
                "P0-S1 nested managed selected field is unsupported"
            );
            anyhow::ensure!(
                whole_values.get(start..start + count) == Some(values.as_slice()),
                "P0-S1 backend selection is not the complete logical field"
            );
            fn check(
                module: &BackendLegalLirModule,
                function: &BackendLegalFunction,
                id: RepresentationId,
                values: &[BackendValueId],
                cursor: &mut usize,
            ) -> anyhow::Result<()> {
                let r = &module.representations[id];
                if let Some(a) = &r.aggregate {
                    for &field in &a.fields {
                        anyhow::ensure!(
                            field.as_u32() < id.as_u32(),
                            "P0-S1 cyclic logical schema"
                        );
                        check(module, function, field, values, cursor)?;
                    }
                } else if !r.is_zero_sized() {
                    anyhow::ensure!(
                        r.kind.is_p0_i64_sequence()
                            || (r.kind.is_plain()
                                && matches!(
                                    r.components.as_slice(),
                                    [LirType::I64] | [LirType::Bool]
                                )),
                        "P0-S1 unsupported logical field"
                    );
                    let v = *values
                        .get(*cursor)
                        .ok_or_else(|| anyhow::anyhow!("P0-S1 backend field absent"))?;
                    anyhow::ensure!(
                        function.values[v].representation == id,
                        "P0-S1 backend carrier identity was flattened away"
                    );
                    *cursor += 1;
                }
                Ok(())
            }
            let mut cursor = 0;
            check(module, function, *schema, whole_values, &mut cursor)?;
            anyhow::ensure!(
                cursor == whole_values.len() && instruction.results.len() == values.len(),
                "P0-S1 complete field result census differs"
            );
            for (&input, &result) in values.iter().zip(&instruction.results) {
                anyhow::ensure!(
                    function.values[input].representation == function.values[result].representation,
                    "P0-S1 selected field changed carrier"
                );
            }
            if let Some(owner) = owner {
                anyhow::ensure!(
                    values.len() == 1
                        && sequence(*owner)
                        && sequence(values[0])
                        && produced(instruction.results[0])
                        && matches!(
                            function.values[*owner].ownership,
                            ValueOwnership::Owned { .. }
                        )
                        && function.values[*owner].ownership_atom
                            != function.values[instruction.results[0]].ownership_atom,
                    "P0-S1 taking selection lacks its distinct owner"
                );
                let root = root_of(*owner)?;
                anyhow::ensure!(
                    function.values[*owner].ownership_atom.expand() == Some(root)
                        && root_of(values[0])? == root,
                    "P0-S1 backend selected owner is not the exact source root"
                );
                for (index, &value) in whole_values.iter().enumerate() {
                    if !(start..start + count).contains(&index) && sequence(value) {
                        anyhow::ensure!(
                            root_of(value)? != root,
                            "P0-S1 backend selected owner overlaps the remainder"
                        );
                    }
                }
            } else {
                for (offset, (&input, &result)) in
                    values.iter().zip(&instruction.results).enumerate()
                {
                    if sequence(result) {
                        let atom =
                            function.values[result]
                                .ownership_atom
                                .expand()
                                .ok_or_else(|| {
                                    anyhow::anyhow!("P0-S1 backend projection loan missing")
                                })?;
                        let OwnershipAtomOrigin::Borrowed { region } = source_provenance
                            .atoms
                            .get(atom)
                            .ok_or_else(|| anyhow::anyhow!("P0-S1 backend loan atom missing"))?
                            .origin
                        else {
                            anyhow::bail!("P0-S1 backend projection did not retain a loan");
                        };
                        let loan = source_provenance
                            .regions
                            .get(region)
                            .ok_or_else(|| anyhow::anyhow!("P0-S1 backend loan region missing"))?;
                        anyhow::ensure!(
                            loan.root == BorrowRoot::OwnedAtom(root_of(input)?)
                                && loan.origin
                                    == (BorrowOrigin::Projection {
                                        source: *source,
                                        component: (start + offset) as u16
                                    }),
                            "P0-S1 backend projection loan lost its source field"
                        );
                    }
                    anyhow::ensure!(
                        if sequence(result) {
                            matches!(
                                function.values[result].ownership,
                                ValueOwnership::Borrowed { .. }
                            )
                        } else {
                            function.values[result].ownership == ValueOwnership::Trivial
                        },
                        "P0-S1 non-owning projection changed ownership"
                    );
                }
            }
        }
        _ => anyhow::bail!("P0-S1 backend check has the wrong instruction"),
    }
    Ok(())
}

impl BackendLegalLirModule {
    pub(crate) fn has_native_s2_operations(&self) -> bool {
        self.functions.values().any(|f| f.instructions.values()
            .any(|i| matches!(i.operation, BackendInstruction::P0S2 { .. })))
    }
    pub(crate) fn native_s2_plans(&self) -> anyhow::Result<Vec<native_s2_plan::NativeS2SourcePlan>> {
        if !self.has_native_s2_operations() { return Ok(Vec::new()); }
        self.validate_for_target(&self.selected_target)?;
        let loop_plans = self.native_l1_plans()?;
        let mut plans=Vec::new();
        for (id, _) in self.functions.iter() {
            if self.private_p0_s1_scalar_export(id) && !loop_plans.iter().any(|p| p.entry == id) {
                if let Some(plan)=native_s2_plan::NativeS2SourcePlan::derive(self,id)? { plans.push(plan); }
            }
        }
        for (id,function) in self.functions.iter() {
            if function.instructions.values().any(|i| matches!(i.operation,BackendInstruction::P0S2 { .. })) {
                anyhow::ensure!(plans.iter().any(|p| p.function_occurrences.iter().any(|(f,_)| *f==id))
                    || loop_plans.iter().any(|p| p.call_occurrences.iter().any(|(f,_)| *f == id)),
                    "native S2 worker has no retained scalar-entry plan");
            }
        }
        Ok(plans)
    }
}
impl BackendLegalRetainedAuthority {
    pub(crate) fn has_native_s2_plan(&self) -> bool { !self.native_s2_plans.is_empty() }
    #[cfg(test)]
    pub(crate) fn native_s2_plan(&self, entry: LirFunctionId)
        -> Option<&native_s2_plan::NativeS2SourcePlan> {
        self.native_s2_plans.iter().find(|plan| plan.entry==entry)
    }
}

/// Exact logical/source operand and result association, not a shape-only marker.
fn validate_native_s2_instruction(module:&BackendLegalLirModule,function:&BackendLegalFunction,
    data:&BackendInstructionData) -> anyhow::Result<()> {
    let BackendInstruction::P0S2 { operation,operands }=&data.operation else {
        anyhow::bail!("native S2 validation received another instruction");
    };
    let id=module.functions.iter().find_map(|(id,current)| std::ptr::eq(current,function).then_some(id))
        .ok_or_else(|| anyhow::anyhow!("native S2 function is not this module's function"))?;
    let source=module.private_p0_s1_source().ok_or_else(|| anyhow::anyhow!("native S2 source absent"))?;
    let logical=source.functions.get(id).ok_or_else(|| anyhow::anyhow!("native S2 source worker absent"))?;
    anyhow::ensure!(module.private_p0_s1_function(id),"native S2 origin/ABI source differs");
    let mapped=|value| function.p0_s1_source_values.get(&value).copied();
    let exact=logical.instructions.values().any(|original| {
        let crate::lir::inst::Instruction::P0S2 { operation:op,operands:args }=&original.operation else { return false; };
        op==operation && args.len()==operands.len() && original.results.len()==data.results.len()
            && args.iter().zip(operands).all(|(a,b)| mapped(*a)==Some(*b))
            && original.results.iter().zip(&data.results).all(|(a,b)| mapped(*a)==Some(*b))
            && original.provenance==data.provenance
    });
    anyhow::ensure!(exact,"native S2 exact source/operand/result association differs");
    Ok(())
}


impl BackendLegalLirModule {
    pub(crate) fn native_l1_plans(&self) -> anyhow::Result<Vec<native_l1_plan::NativeL1SourcePlan>> {
        let Some(source) = self.private_p0_s1_source() else { return Ok(Vec::new()); };
        let private = source.private_p0_s1.as_ref()
            .ok_or_else(|| anyhow::anyhow!("native L1 retained source is absent"))?;
        // J-1 must refuse even in a loop-free, store-free private module.
        anyhow::ensure!(!private.has_acyclic_scalar_joins()?,
            "native HELD: J-1 scalar acyclic join (contract section 2.2b)");
        if !private.has_native_l1_loops() { return Ok(Vec::new()); }
        // S-1 (contract section 2.2a): a module with a scalar-frame loop stays
        // HELD on native until separately reviewed.
        anyhow::ensure!(!private.has_s1_scalar_loops()?,
            "native L1 HELD: S-1 scalar loop (contract section 2.2a)");
        self.validate_for_target(&self.selected_target)?;
        let mut plans = Vec::new();
        for (id, _) in self.functions.iter() {
            if self.private_p0_s1_scalar_export(id) {
                if let Some(plan) = native_l1_plan::NativeL1SourcePlan::derive(self, id)? {
                    plans.push(plan);
                }
            }
        }
        anyhow::ensure!(!plans.is_empty(),
            "native L1 R0 requires one constructor-bearing flat scalar entry and one loop");
        Ok(plans)
    }
}
impl BackendLegalRetainedAuthority {
    pub(crate) fn has_native_l1_plan(&self) -> bool { !self.native_l1_plans.is_empty() }
    pub(crate) fn has_native_l1_s2_helpers(&self) -> bool {
        self.native_l1_plans.iter().any(|plan| plan.requires_s2_helpers)
    }
    #[cfg(test)]
    pub(crate) fn native_l1_plan(&self, entry: LirFunctionId)
        -> Option<&native_l1_plan::NativeL1SourcePlan> {
        self.native_l1_plans.iter().find(|plan| plan.entry == entry)
    }
}
