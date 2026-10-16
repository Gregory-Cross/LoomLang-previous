//! Source-bound private callable, capture and SSA transport.
//! Every generated Curry and call remains an explicit instruction. This carrier
//! is not LIR and grants no production EA/UL or whole-program ownership token.
use super::monomorphic_graph::PrivateDefinitionKind;
use super::runtime_binding::PrivateRuntimeBoundProgram;
use super::semantic::{
    PrivateMorphismSignature, PrivateOperationAccess, PrivateSolvedProgram, SemanticType,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::ids::BoundId;
use crate::pcg::primitive::PrimitiveId;
use crate::pcg::private_p0_s1::{
    PrivateP0MonoDefId as DefId, PrivateP0MonoId as NodeId, PrivateP0MonoNode as Node,
    PrivateP0S1Operation as P,
};
use anyhow::{Result, anyhow, bail, ensure};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateComponent {
    I64,
    Bool,
    SequenceOwner,
    Function,
    Environment,
    TaskLoan,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateRepresentation {
    pub(crate) semantic: SemanticType,
    pub(crate) components: Vec<PrivateComponent>,
    /// Complete logical fields, including zero-sized Unit and nested products.
    pub(crate) fields: Vec<u32>,
    pub(crate) ranges: Vec<std::ops::Range<u32>>,
    pub(crate) semantic_bytes: Box<[u8]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateParameterAccess {
    Trivial,
    BorrowHiddenEnvironment,
    /// Required private calling convention. Whole-program loan/uniqueness and
    /// exceptional discharge obligations must be proved before executable LIR.
    ConsumeOwner,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateParameter {
    pub(crate) semantic: SemanticType,
    pub(crate) representation: u32,
    pub(crate) source_ordinal: Option<u16>,
    pub(crate) access: PrivateParameterAccess,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateParameterBinding {
    pub(crate) parameter: u32,
    /// Only the declaration's parameter-packing spine. A product inside one
    /// user argument is an opaque whole parameter, including empty Unit fields.
    pub(crate) path: Vec<u16>,
    pub(crate) components: std::ops::Range<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCallableContract {
    pub(crate) definition: DefId,
    pub(crate) kind: PrivateDefinitionKind,
    pub(crate) source_contract: Box<[u8]>,
    pub(crate) signature: PrivateMorphismSignature,
    pub(crate) parameters: Vec<PrivateParameter>,
    pub(crate) input_representation: u32,
    pub(crate) parameter_bindings: Vec<PrivateParameterBinding>,
    pub(crate) result_representation: u32,
    pub(crate) result_contains_owner: bool,
    pub(crate) canonical: Box<[u8]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateCapture {
    /// Diagnostic only. Canonical identity uses the exact source authority.
    pub(crate) binder: BoundId,
    pub(crate) authority: CaptureSourceAuthority,
    pub(crate) source_path: Box<[u16]>,
    pub(crate) semantic: SemanticType,
    pub(crate) representation: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateClosure {
    pub(crate) node: NodeId,
    pub(crate) helper: DefId,
    /// Complete categorical input to Curry. Physical per-capture extraction,
    /// storage selection, acquisition and cleanup are still separate work.
    pub(crate) captured_semantic: SemanticType,
    pub(crate) captured_representation: u32,
    pub(crate) captures: Vec<PrivateCapture>,
    pub(crate) helper_contract: Box<[u8]>,
    pub(crate) canonical: Box<[u8]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PrivateValueId(pub(crate) u32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrivateValueOrigin {
    Parameter,
    Instruction(u32),
    Join(u32),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateValue {
    pub(crate) semantic: SemanticType,
    pub(crate) representation: u32,
    pub(crate) origin: PrivateValueOrigin,
}
/// Source records distinguish whole source grouping from generated local arity.
/// Bound IDs are diagnostic associations checked by retained source replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrivateCallOrigin {
    Direct {
        logical_arguments: usize,
    },
    SourceStage {
        source: BoundId,
        whole_arguments: usize,
        ordinal: u32,
    },
    GeneratedLet {
        source: BoundId,
        occurrence: u32,
        parameter_ordinal: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateWholeField {
    pub(crate) ordinal: u16,
    pub(crate) representation: u32,
    pub(crate) components: std::ops::Range<u32>,
}

/// Local requirements transported with the actual store instruction. Selected
/// and remaining whole fields retain their own representations, even for Unit.
/// This is not evidence that an owner is unique, live or discharged on an exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateStoreContract {
    pub(crate) witness: Box<[u8]>,
    pub(crate) access: PrivateOperationAccess,
    pub(crate) input_representation: u32,
    pub(crate) output_representation: u32,
    pub(crate) selected: Option<PrivateWholeField>,
    pub(crate) remainder: Vec<PrivateWholeField>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrivateOperation {
    Unit,
    Constant(i64),
    Product,
    LogicalField(u16),
    Core(PrimitiveId),
    Store {
        operation: P,
        contract: PrivateStoreContract,
    },
    MakeClosure {
        closure: u32,
    },
    StaticReference {
        definition: DefId,
        contract: Box<[u8]>,
    },
    Call {
        origin: PrivateCallOrigin,
        /// Number of complete logical operands consumed by this stage.
        stage_argument_count: usize,
        protocols: Vec<PrivateMorphismSignature>,
        static_target: Option<DefId>,
    },
    ApplyStatic {
        definition: DefId,
        contract: Box<[u8]>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateInstruction {
    pub(crate) node: NodeId,
    pub(crate) operation: PrivateOperation,
    pub(crate) inputs: Vec<PrivateValueId>,
    pub(crate) result: PrivateValueId,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrivateTerminator {
    Return(PrivateValueId),
    Jump {
        target: u32,
        value: PrivateValueId,
    },
    Branch {
        condition: PrivateValueId,
        then_block: u32,
        else_block: u32,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateBlock {
    pub(crate) parameter: Option<PrivateValueId>,
    pub(crate) instructions: Vec<u32>,
    pub(crate) terminator: Option<PrivateTerminator>,
}
/// The actual declaring source and Inl occurrence that created an exit Jump.
/// Complete owned-source replay binds node identities to this subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateLoopExitOrigin {
    pub(crate) definition: DefId,
    pub(crate) iterate: NodeId,
    pub(crate) inl: NodeId,
    pub(crate) header: u32,
    pub(crate) exit: u32,
    pub(crate) block: u32,
    pub(crate) value: PrivateValueId,
    pub(crate) result_representation: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateFunction {
    pub(crate) definition: DefId,
    pub(crate) contract: PrivateCallableContract,
    pub(crate) entry: PrivateValueId,
    pub(crate) values: Vec<PrivateValue>,
    pub(crate) instructions: Vec<PrivateInstruction>,
    pub(crate) blocks: Vec<PrivateBlock>,
    pub(crate) loop_exit_origins: Vec<PrivateLoopExitOrigin>,
}
/// Target geometry for a complete private representation. These offsets do not
/// issue an ownership token or choose stack/heap storage for an environment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateStorageLayout {
    pub(crate) size: u32,
    pub(crate) alignment: u32,
    pub(crate) component_offsets: Vec<u32>,
    /// Physical starts of whole logical fields, including empty Unit fields.
    pub(crate) field_offsets: Vec<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateTransport {
    pub(crate) representations: Vec<PrivateRepresentation>,
    pub(crate) storage_layouts: Vec<PrivateStorageLayout>,
    pub(crate) native_target_bytes: Box<[u8]>,
    pub(crate) callables: BTreeMap<DefId, PrivateCallableContract>,
    pub(crate) closures: Vec<PrivateClosure>,
    pub(crate) functions: BTreeMap<DefId, PrivateFunction>,
    pub(crate) source_roots: Vec<DefId>,
    /// Source-derived requirements, independently replayed; incomplete rows never authorize SCAN.
    pub(crate) scan_preparations: BTreeMap<DefId, super::scan_preparation::PrivateScanPreparationRequirements>,
}

pub(crate) struct PrivateTransportProgram {
    source: PrivateRuntimeBoundProgram,
    transport: PrivateTransport,
}
impl PrivateTransportProgram {
    pub(crate) fn lower(source: PrivateRuntimeBoundProgram) -> Result<Self> {
        source.validate_target(source.target())?;
        let transport = derive(source.materialized().solved(), source.target())?;
        let result = Self { source, transport };
        result.validate_target(result.target())?;
        Ok(result)
    }
    pub(crate) fn source(&self) -> &PrivateRuntimeBoundProgram {
        &self.source
    }
    pub(crate) fn target(&self) -> &SelectedTarget {
        self.source.target()
    }
    pub(crate) fn transport(&self) -> &PrivateTransport {
        &self.transport
    }
    pub(crate) fn validate_target(&self, target: &SelectedTarget) -> Result<()> {
        // R15: the raw validator below always validates the retained parent
        // target before its complete local replay. Equal immutable targets
        // need that parent replay once; unequal targets retain the original
        // requested-target then retained-target order. No cached authority.
        if target != self.target() {
            self.source.validate_target(target)?;
        }
        self.validate_transport(&self.transport)
    }
    pub(crate) fn validate_transport(&self, raw: &PrivateTransport) -> Result<()> {
        self.source.validate_target(self.target())?;
        let expected = derive(self.source.materialized().solved(), self.target())?;
        ensure!(
            raw == &expected,
            "private transport differs from complete owned-source replay"
        );
        validate_cfg(raw)?;
        super::scan_preparation::validate(raw, &raw.scan_preparations)?;
        Ok(())
    }
}
fn index(n: usize) -> Result<u32> {
    u32::try_from(n).map_err(|_| anyhow!("private transport ordinal overflow"))
}
fn bytes(out: &mut Vec<u8>, input: &[u8]) -> Result<()> {
    out.extend_from_slice(&index(input.len())?.to_le_bytes());
    out.extend_from_slice(input);
    Ok(())
}
fn representation(rows: &mut Vec<PrivateRepresentation>, semantic: &SemanticType) -> Result<u32> {
    if let Some(id) = rows.iter().position(|row| &row.semantic == semantic) {
        return index(id);
    }
    let mut components = Vec::new();
    let mut fields = Vec::new();
    let mut ranges = Vec::new();
    match semantic {
        SemanticType::Unit => {}
        SemanticType::I64 => components.push(PrivateComponent::I64),
        SemanticType::Bool => components.push(PrivateComponent::Bool),
        SemanticType::P0I64Sequence => components.push(PrivateComponent::SequenceOwner),
        SemanticType::P0I64TaskLoan => components.push(PrivateComponent::TaskLoan),
        SemanticType::Environment(_) => components.push(PrivateComponent::Environment),
        SemanticType::Callable { .. } => {
            components.extend([PrivateComponent::Function, PrivateComponent::Environment])
        }
        SemanticType::Product(logical) => {
            for field in logical {
                let id = representation(rows, field)?;
                let start = index(components.len())?;
                components.extend_from_slice(&rows[id as usize].components);
                ranges.push(start..index(components.len())?);
                fields.push(id);
            }
        }
        SemanticType::Variable(_) => bail!("unresolved private semantic variable at transport"),
        SemanticType::Sum(_) => {
            bail!("private sum/iteration representation is not admitted by S1 transport")
        }
    }
    let id = index(rows.len())?;
    rows.push(PrivateRepresentation {
        semantic: semantic.clone(),
        components,
        fields,
        ranges,
        semantic_bytes: semantic.canonical_bytes()?.into_boxed_slice(),
    });
    Ok(id)
}
fn parameters(input: SemanticType, count: usize) -> Result<Vec<SemanticType>> {
    if count == 0 {
        ensure!(
            input == SemanticType::Unit,
            "zero source arguments require logical Unit"
        );
        return Ok(vec![]);
    }
    let mut head = input;
    let mut result = Vec::new();
    for _ in 1..count {
        let SemanticType::Product(mut fields) = head else {
            bail!("private argument packing spine is missing");
        };
        ensure!(
            fields.len() == 2,
            "private argument packing spine is not binary"
        );
        result.push(fields.pop().unwrap());
        head = fields.pop().unwrap();
    }
    result.push(head);
    result.reverse();
    Ok(result)
}

/// T1-1 identifies the selected unary source entry and its exact Iterate helper.
/// It is not a test for a display name, an arbitrary cyclic CFG or a nested
/// recursive lambda. The caller has validated the complete owned source first.
fn task_loop_boundary(
    module: &super::monomorphic_graph::PrivateMonoModule,
    definition: DefId,
) -> Result<Option<(DefId, DefId)>> {
    use crate::pcg::source_entry::SourceEntryRealizationV1;
    let mut selected = None;
    for (&initializer, entry) in &module.source_entries {
        if entry.realization != SourceEntryRealizationV1::SaturatedUnaryIterate
            || (initializer != definition
                && !entry.stages.iter().any(|stage| stage.helper == definition))
        {
            continue;
        }
        ensure!(
            entry.parameter_binders.len() == 1 && entry.stages.len() == 1,
            "X1 task loop entry must retain exactly one unary stage"
        );
        let stage = &entry.stages[0];
        let initial = module
            .definitions
            .get(initializer)
            .ok_or_else(|| anyhow!("X1 task loop initializer missing"))?;
        let helper = module
            .definitions
            .get(stage.helper)
            .ok_or_else(|| anyhow!("X1 task loop helper missing"))?;
        ensure!(
            module.source_root_binders.get(&initializer) == Some(&entry.source_binder)
                && initial.kind == PrivateDefinitionKind::GlobalInitializer
                && initial.root == entry.root
                && stage.construction == entry.root
                && stage.applied_parameters.is_empty()
                && helper.kind == PrivateDefinitionKind::Closure
                && helper.user_parameter_count == 1
                && matches!(module.graph.nodes.get(stage.construction),
                    Some(Node::Curry { func, .. }) if *func == stage.helper)
                && matches!(module.graph.nodes.get(helper.root),
                    Some(Node::Iterate { capture_components: 1, .. })),
            "X1 task loop entry/construction/helper association differs"
        );
        ensure!(selected.is_none(), "X1 task loop boundary is ambiguous");
        selected = Some((initializer, stage.helper));
    }
    Ok(selected)
}

/// Only the first-profile frame: one borrowed task, one arena and plain scalar
/// state. This recursive count never treats a callable protocol or a capture
/// environment as a carried task. Frame/edge invariance and the task endpoint
/// are separate round-3 obligations, not issued by this admission check.
fn task_frame_counts(semantic: &SemanticType) -> Option<(usize, usize, usize)> {
    match semantic {
        SemanticType::P0I64TaskLoan => Some((1, 0, 0)),
        SemanticType::P0I64Sequence => Some((0, 1, 0)),
        SemanticType::I64 => Some((0, 0, 1)),
        SemanticType::Bool | SemanticType::Unit => Some((0, 0, 0)),
        SemanticType::Product(fields) => fields.iter().try_fold(
            (0usize, 0usize, 0usize),
            |(tasks, arenas, integers), field| {
                let (t, a, i) = task_frame_counts(field)?;
                Some((tasks.checked_add(t)?, arenas.checked_add(a)?, integers.checked_add(i)?))
            },
        ),
        _ => None,
    }
}

fn admits_task_loop_signature(source: &PrivateSolvedProgram, definition: DefId) -> Result<bool> {
    let Some((initializer, helper)) = task_loop_boundary(source.module(), definition)? else {
        return Ok(false);
    };
    let helper_signature = source
        .definition_signature(helper)
        .ok_or_else(|| anyhow!("X1 task loop helper signature missing"))?;
    let (captures, arguments) = super::semantic::closure_body_parameters(
        helper_signature.input.clone(), 1,
    )?;
    let [state] = arguments.as_slice() else { return Ok(false); };
    if captures.contains_task_loan() || helper_signature.output.contains_task_loan() {
        return Ok(false);
    }
    if !matches!(task_frame_counts(state), Some((1, 1, integers)) if integers != 0) {
        return Ok(false);
    }
    let initial_signature = source
        .definition_signature(initializer)
        .ok_or_else(|| anyhow!("X1 task loop initializer signature missing"))?;
    let initial_contract = source
        .definition_contract(initializer)
        .ok_or_else(|| anyhow!("X1 task loop initializer contract missing"))?;
    let helper_contract = source
        .definition_contract(helper)
        .ok_or_else(|| anyhow!("X1 task loop helper contract missing"))?;
    use super::source_contract::PrivateDefinitionRole;
    Ok(initial_signature.input == SemanticType::Unit
        && matches!(&initial_signature.output, SemanticType::Callable { domain, codomain }
            if domain.as_ref() == state && codomain.as_ref() == &helper_signature.output)
        && initial_contract.role == PrivateDefinitionRole::Declaration
        && helper_contract.role == (PrivateDefinitionRole::SourceStage { ordinal: 0 })
        && initial_contract.source_declaration == helper_contract.source_declaration)
}

#[cfg(all(test, target_pointer_width = "64"))]
mod x1_task_boundary_tests {
    use super::*;
    use crate::pcg::source_entry::SourceEntryRealizationV1;

    #[test]
    fn x1_r2_task_boundary_requires_the_exact_retained_entry_and_helper() {
        let module = super::super::x1_round2_tests::loop_mono_for_test();
        let (&initializer, entry) = module.source_entries.iter().find(|(_, entry)|
            entry.realization == SourceEntryRealizationV1::SaturatedUnaryIterate
        ).unwrap();
        let helper = entry.stages[0].helper;
        let baseline = Some((initializer, helper));
        assert_eq!(task_loop_boundary(&module, initializer).unwrap(), baseline);
        assert_eq!(task_loop_boundary(&module, helper).unwrap(), baseline);
        for mutation in 0..7 {
            let mut altered = module.clone();
            match mutation {
                0 => altered.definitions[helper].kind = PrivateDefinitionKind::Function,
                1 => altered.definitions[initializer].kind = PrivateDefinitionKind::Closure,
                2 => altered.source_entries.get_mut(&initializer).unwrap().stages[0].construction
                    = altered.definitions[helper].root,
                3 => altered.source_entries.get_mut(&initializer).unwrap().stages[0].applied_parameters
                    = vec![entry.parameter_binders[0]].into_boxed_slice(),
                4 => { altered.source_root_binders.remove(&initializer); },
                5 => altered.definitions[helper].root = altered.definitions[initializer].root,
                _ => altered.definitions[helper].user_parameter_count = 2,
            }
            assert_eq!(task_loop_boundary(&altered, helper).unwrap_err().to_string(),
                "X1 task loop entry/construction/helper association differs", "mutation {mutation}");
        }
        let mut ordinary = module.clone();
        ordinary.source_entries.get_mut(&initializer).unwrap().realization
            = SourceEntryRealizationV1::CurriedStages;
        assert_eq!(task_loop_boundary(&ordinary, helper).unwrap(), None);
        let mut absent = module.clone();
        absent.source_entries.clear();
        assert_eq!(task_loop_boundary(&absent, helper).unwrap(), None);
    }
}

fn derive(source: &PrivateSolvedProgram, target: &SelectedTarget) -> Result<PrivateTransport> {
    source.validate()?;
    target.validate_integrity()?;
    let mut out = PrivateTransport {
        representations: vec![],
        storage_layouts: vec![],
        native_target_bytes: target.native_identity().canonical_encoding().into(),
        callables: BTreeMap::new(),
        closures: vec![],
        functions: BTreeMap::new(),
        source_roots: vec![],
        scan_preparations: BTreeMap::new(),
    };
    for (definition, data) in source.module().definitions.iter() {
        let signature = source
            .definition_signature(definition)
            .ok_or_else(|| anyhow!("private transport missing definition signature"))?
            .clone();
        ensure!(
            (!signature.input.contains_task_loan() && !signature.output.contains_task_loan())
                || admits_task_loop_signature(source, definition)?,
            "S2a task loan cannot cross a source callable boundary or enter a capture"
        );
        let source_contract = source
            .definition_contract(definition)
            .ok_or_else(|| anyhow!("private transport missing declaration/generated contract"))?
            .canonical
            .clone();
        let mut params = Vec::new();
        let user = if data.kind == PrivateDefinitionKind::Closure {
            let (captures, user) = super::semantic::closure_body_parameters(
                signature.input.clone(),
                usize::from(data.user_parameter_count),
            )?;
            let hidden = SemanticType::Environment(captures);
            params.push(PrivateParameter {
                representation: representation(&mut out.representations, &hidden)?,
                semantic: hidden,
                source_ordinal: None,
                access: PrivateParameterAccess::BorrowHiddenEnvironment,
            });
            user
        } else if data.kind == PrivateDefinitionKind::GlobalInitializer {
            // A curried source declaration retains its source parameter count
            // on the Mono definition. Its generated initializer still takes
            // zero arguments and returns the first real Curry value.
            parameters(signature.input.clone(), 0)?
        } else {
            parameters(
                signature.input.clone(),
                usize::from(data.user_parameter_count),
            )?
        };
        for (ordinal, semantic) in user.into_iter().enumerate() {
            params.push(PrivateParameter {
                representation: representation(&mut out.representations, &semantic)?,
                access: if semantic.contains_owner() {
                    PrivateParameterAccess::ConsumeOwner
                } else {
                    PrivateParameterAccess::Trivial
                },
                semantic,
                source_ordinal: Some(
                    u16::try_from(ordinal)
                        .map_err(|_| anyhow!("private parameter ordinal overflow"))?,
                ),
            });
        }
        let input_representation = representation(&mut out.representations, &signature.input)?;
        let parameter_bindings =
            parameter_bindings(&out.representations, input_representation, &params)?;
        let result_representation = representation(&mut out.representations, &signature.output)?;
        let mut canonical = b"LOOM_PRIVATE_P0_S1_CALLABLE_TRANSPORT_V1".to_vec();
        bytes(&mut canonical, &source_contract)?;
        bytes(&mut canonical, &signature.canonical_bytes()?)?;
        canonical.extend_from_slice(&index(params.len())?.to_le_bytes());
        for parameter in &params {
            canonical
                .extend_from_slice(&parameter.source_ordinal.unwrap_or(u16::MAX).to_le_bytes());
            canonical.push(match parameter.access {
                PrivateParameterAccess::Trivial => 0,
                PrivateParameterAccess::BorrowHiddenEnvironment => 1,
                PrivateParameterAccess::ConsumeOwner => 2,
            });
            bytes(&mut canonical, &parameter.semantic.canonical_bytes()?)?;
        }
        out.callables.insert(
            definition,
            PrivateCallableContract {
                definition,
                kind: data.kind,
                source_contract,
                result_contains_owner: signature.output.contains_owner(),
                signature,
                parameters: params,
                input_representation,
                parameter_bindings,
                result_representation,
                canonical: canonical.into_boxed_slice(),
            },
        );
    }
    for (node, data) in source.module().graph.nodes.iter() {
        let Node::Curry { func, captures } = data else {
            continue;
        };
        let input = source
            .node_signature(node)
            .ok_or_else(|| anyhow!("private Curry signature missing"))?
            .input
            .clone();
        // C1 is separate: an owner hidden inside an environment is still owned.
        ensure!(
            !input.contains_owner(),
            "unsupported captured owner: private S1 requires separate C1 transport at {node:?}"
        );
        let mut retained = Vec::new();
        let mut canonical = b"LOOM_PRIVATE_P0_S1_CURRY_TRANSPORT_V2".to_vec();
        let helper_contract = out
            .callables
            .get(func)
            .ok_or_else(|| anyhow!("private Curry helper contract missing"))?
            .canonical
            .clone();
        bytes(&mut canonical, &helper_contract)?;
        bytes(&mut canonical, &input.canonical_bytes()?)?;
        canonical.extend_from_slice(&index(captures.len())?.to_le_bytes());
        for &binder in captures {
            let authority = *source
                .module()
                .capture_source_authorities
                .get(&(node, binder))
                .ok_or_else(|| anyhow!("private Curry capture lacks exact source authority"))?;
            match authority {
                CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal } => {
                    canonical.push(0);
                    canonical.extend_from_slice(&lexical_ordinal.to_le_bytes());
                }
                CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal } => {
                    canonical.push(1);
                    canonical.extend_from_slice(&capture_ordinal.to_le_bytes());
                }
            }
            let path = source
                .module()
                .capture_source_paths
                .get(&(node, binder))
                .ok_or_else(|| {
                    anyhow!("private Curry capture lacks its actual source projection")
                })?;
            let semantic = capture_semantic(&input, path)?;
            ensure!(
                !semantic.contains_owner(),
                "unsupported captured owner requires separate C1 transport"
            );
            canonical.extend_from_slice(&index(path.len())?.to_le_bytes());
            for step in path.iter() {
                canonical.extend_from_slice(&step.to_le_bytes());
            }
            bytes(&mut canonical, &semantic.canonical_bytes()?)?;
            retained.push(PrivateCapture {
                binder,
                authority,
                source_path: path.clone(),
                representation: representation(&mut out.representations, &semantic)?,
                semantic,
            });
        }
        let (expected_capture, _) = super::semantic::closure_body_parameters(
            out.callables[func].signature.input.clone(),
            usize::from(source.module().definitions[*func].user_parameter_count),
        )?;
        ensure!(
            *expected_capture == input,
            "private Curry capture/helper environment protocol mismatch"
        );
        out.closures.push(PrivateClosure {
            node,
            helper: *func,
            captured_representation: representation(&mut out.representations, &input)?,
            captured_semantic: input,
            captures: retained,
            helper_contract,
            canonical: canonical.into_boxed_slice(),
        });
    }
    for &root in &source.module().graph.roots {
        let mut definitions = source
            .module()
            .source_root_binders
            .keys()
            .copied()
            .filter(|definition| source.module().definitions[*definition].root == root);
        let definition = definitions
            .next()
            .ok_or_else(|| anyhow!("private transport root lacks exact source declaration"))?;
        ensure!(
            definitions.next().is_none(),
            "private source root is ambiguous"
        );
        out.source_roots.push(definition);
    }
    for (definition, data) in source.module().definitions.iter() {
        let contract = out.callables[&definition].clone();
        let semantic = contract.signature.input.clone();
        let entry = PrivateValueId(0);
        let mut function = PrivateFunction {
            definition,
            contract,
            entry,
            values: vec![PrivateValue {
                representation: representation(&mut out.representations, &semantic)?,
                semantic,
                origin: PrivateValueOrigin::Parameter,
            }],
            instructions: vec![],
            loop_exit_origins: vec![],
            blocks: vec![PrivateBlock {
                parameter: Some(entry),
                instructions: vec![],
                terminator: None,
            }],
        };
        let mut builder = Builder {
            source,
            transport: &mut out,
            function: &mut function,
        };
        let (block, result) = builder.node(data.root, entry, 0, &mut BTreeSet::new())?;
        builder.terminate(block, PrivateTerminator::Return(result))?;
        out.functions.insert(definition, function);
    }
    for representation in &out.representations {
        // Interning inserts every complete child before its parent. Keep field
        // tail padding: flattening components alone loses nested-product layout.
        let layout = storage_layout(representation, &out.storage_layouts, target)?;
        out.storage_layouts.push(layout);
    }
    validate_cfg(&out)?;
    out.scan_preparations = super::scan_preparation::derive(&out)?;
    super::scan_preparation::validate(&out, &out.scan_preparations)?;
    Ok(out)
}
fn parameter_bindings(
    representations: &[PrivateRepresentation],
    input: u32,
    parameters: &[PrivateParameter],
) -> Result<Vec<PrivateParameterBinding>> {
    let root = &representations[input as usize];
    if parameters.is_empty() {
        ensure!(
            root.semantic == SemanticType::Unit && root.components.is_empty(),
            "private zero-parameter initializer must retain logical Unit"
        );
        return Ok(Vec::new());
    }
    let mut bindings = Vec::new();
    let mut cursor = 0u32;
    for (ordinal, parameter) in parameters.iter().enumerate() {
        let prefix = if ordinal == 0 {
            parameters.len() - 1
        } else {
            parameters.len() - ordinal - 1
        };
        let mut path = vec![0u16; prefix];
        if ordinal > 0 {
            path.push(1);
        }
        let mut selected = input;
        let mut start = 0u32;
        for &field in &path {
            let row = &representations[selected as usize];
            ensure!(
                matches!(row.semantic, SemanticType::Product(_))
                    && row.fields.len() == 2
                    && row.ranges.len() == 2,
                "private declared parameter packing spine differs from representation"
            );
            let range = &row.ranges[usize::from(field)];
            start = start
                .checked_add(range.start)
                .ok_or_else(|| anyhow!("private parameter component offset overflow"))?;
            selected = row.fields[usize::from(field)];
        }
        ensure!(
            selected == parameter.representation
                && representations[selected as usize].semantic == parameter.semantic,
            "private parameter binding split or changed a whole logical argument"
        );
        let end = start
            .checked_add(index(representations[selected as usize].components.len())?)
            .ok_or_else(|| anyhow!("private parameter component extent overflow"))?;
        ensure!(
            start == cursor,
            "private declared parameter component coverage has a gap or overlap"
        );
        cursor = end;
        bindings.push(PrivateParameterBinding {
            parameter: index(ordinal)?,
            path,
            components: start..end,
        });
    }
    ensure!(
        cursor == index(root.components.len())?,
        "private parameters do not cover the complete function input"
    );
    Ok(bindings)
}

pub(super) fn capture_semantic(input: &SemanticType, path: &[u16]) -> Result<SemanticType> {
    let mut current = input;
    for step in path {
        // Source Fst/Snd expose the actual hidden environment payload. This is
        // a logical read obligation, not permission to substitute a raw pointer
        // or to omit the physical environment-schema consumer.
        while let SemanticType::Environment(payload) = current {
            current = payload;
        }
        let SemanticType::Product(fields) = current else {
            bail!("private capture projection does not select a whole product field");
        };
        ensure!(
            fields.len() == 2 && *step < 2,
            "private capture projection changed its binary packing spine"
        );
        current = &fields[usize::from(*step)];
    }
    Ok(current.clone())
}

fn storage_layout(
    representation: &PrivateRepresentation,
    children: &[PrivateStorageLayout],
    target: &SelectedTarget,
) -> Result<PrivateStorageLayout> {
    use crate::compiler::target_layout::align_up;
    use crate::lir::types::LirType;
    let mut result = PrivateStorageLayout {
        size: 0,
        alignment: 1,
        component_offsets: Vec::new(),
        field_offsets: Vec::new(),
    };
    if !representation.fields.is_empty() {
        for &field in &representation.fields {
            let child = children
                .get(field as usize)
                .ok_or_else(|| anyhow!("private logical field layout lacks an earlier child"))?;
            result.size = align_up(result.size, child.alignment)?;
            result.field_offsets.push(result.size);
            for &offset in &child.component_offsets {
                result.component_offsets.push(
                    result
                        .size
                        .checked_add(offset)
                        .ok_or_else(|| anyhow!("private field component offset overflow"))?,
                );
            }
            result.size = result
                .size
                .checked_add(child.size)
                .ok_or_else(|| anyhow!("private logical field storage size overflow"))?;
            result.alignment = result.alignment.max(child.alignment);
        }
        ensure!(
            result.alignment <= target.layout().maximum_aggregate_alignment,
            "private product exceeds selected aggregate alignment"
        );
        result.size = align_up(result.size, result.alignment)?;
        return Ok(result);
    }
    for component in &representation.components {
        let ty = match component {
            PrivateComponent::I64 => LirType::I64,
            PrivateComponent::Bool => LirType::Bool,
            PrivateComponent::SequenceOwner | PrivateComponent::TaskLoan | PrivateComponent::Environment => {
                LirType::EnvironmentRef
            }
            PrivateComponent::Function => LirType::FunctionRef,
        };
        let scalar = target.layout().scalar(&ty)?;
        result.size = align_up(result.size, scalar.alignment)?;
        result.component_offsets.push(result.size);
        result.size = result
            .size
            .checked_add(scalar.size)
            .ok_or_else(|| anyhow!("private representation storage size overflow"))?;
        result.alignment = result.alignment.max(scalar.alignment);
    }
    ensure!(
        result.alignment <= target.layout().maximum_aggregate_alignment,
        "private representation exceeds selected aggregate alignment"
    );
    result.size = align_up(result.size, result.alignment)?;
    Ok(result)
}
fn store_contract(
    source: &PrivateSolvedProgram,
    representations: &mut Vec<PrivateRepresentation>,
    node: NodeId,
    operation: P,
) -> Result<PrivateStoreContract> {
    let witness = source
        .witness(node)
        .ok_or_else(|| anyhow!("private store instruction lacks source witness"))?;
    source.validate_witness(node, witness)?;
    ensure!(
        witness.operation == operation,
        "private store operation differs from its source witness"
    );
    let input_representation = representation(representations, &witness.signature.input)?;
    let output_representation = representation(representations, &witness.signature.output)?;
    let input = &representations[input_representation as usize];
    let mut selected = None;
    let mut remainder = Vec::new();
    if let Some(field) = operation.field() {
        ensure!(
            input.fields.len() == 2 && input.ranges.len() == 2,
            "private S1 projection requires two complete logical fields"
        );
        for (ordinal, (&representation, components)) in
            input.fields.iter().zip(&input.ranges).enumerate()
        {
            let whole = PrivateWholeField {
                ordinal: u16::try_from(ordinal)
                    .map_err(|_| anyhow!("private whole field ordinal overflow"))?,
                representation,
                components: components.clone(),
            };
            if whole.ordinal == field {
                ensure!(
                    representation == output_representation,
                    "private selected field differs from complete output representation"
                );
                selected = Some(whole);
            } else {
                remainder.push(whole);
            }
        }
        ensure!(
            selected.is_some() && remainder.len() == 1,
            "private projection lost selected or remaining logical field"
        );
        let expected_access = if operation.takes_owner() {
            PrivateOperationAccess::TransferWholeField
        } else {
            PrivateOperationAccess::BorrowWholeField
        };
        ensure!(
            witness.access == expected_access,
            "private projection access requirement changed"
        );
    }
    Ok(PrivateStoreContract {
        witness: witness.canonical.clone(),
        access: witness.access,
        input_representation,
        output_representation,
        selected,
        remainder,
    })
}

fn call_origin(
    source: &PrivateSolvedProgram,
    id: NodeId,
    closure: NodeId,
    arguments: &[NodeId],
) -> Result<PrivateCallOrigin> {
    let module = source.module();
    let generated: Vec<_> = module
        .generated_let_bindings
        .iter()
        .filter(|record| record.invocation == id)
        .collect();
    let stages: Vec<_> = module
        .source_applications
        .iter()
        .flat_map(|record| {
            record
                .stage_calls
                .iter()
                .enumerate()
                .filter(move |(_, stage)| **stage == id)
                .map(move |(ordinal, _)| (record, ordinal))
        })
        .collect();
    ensure!(
        generated.len() <= 1 && stages.len() <= 1 && (generated.is_empty() || stages.is_empty()),
        "private call source association is ambiguous"
    );
    if let Some(record) = generated.first() {
        ensure!(
            closure == record.construction
                && arguments == [record.value]
                && record.parameter_ordinal == 0,
            "private generated let call association differs"
        );
        // No inferred count or renamed ordinary application: this is the actual
        // source-bound generated let record, replayed from Bound through Cat/Mono.
        return Ok(PrivateCallOrigin::GeneratedLet {
            source: record.source,
            occurrence: record.occurrence,
            parameter_ordinal: record.parameter_ordinal,
        });
    }
    let count = module
        .graph
        .application_argument_counts
        .get(id)
        .and_then(|count| *count)
        .ok_or_else(|| anyhow!("private call lacks retained logical argument count"))?;
    ensure!(
        count == arguments.len(),
        "private local argument grouping differs"
    );
    if let Some((record, ordinal)) = stages.first() {
        ensure!(
            record.stage_calls.len() == record.actuals.len()
                && arguments == [record.actuals[*ordinal]],
            "private source stage actuals differ"
        );
        let expected = if *ordinal == 0 {
            record.reference
        } else {
            record.stage_calls[*ordinal - 1]
        };
        ensure!(
            closure == expected,
            "private source stage callable chain differs"
        );
        Ok(PrivateCallOrigin::SourceStage {
            source: record.source,
            whole_arguments: record.actuals.len(),
            ordinal: index(*ordinal)?,
        })
    } else {
        Ok(PrivateCallOrigin::Direct {
            logical_arguments: count,
        })
    }
}
struct Builder<'a, 'b> {
    source: &'a PrivateSolvedProgram,
    transport: &'b mut PrivateTransport,
    function: &'b mut PrivateFunction,
}
/// L1: one lowered `iterate`. The header carries the complete declared state
/// and the exit join the complete result; neither edge carries a Sum value.
struct IterateTargets {
    iterate: NodeId,
    header: u32,
    exit: u32,
    result: SemanticType,
    state: SemanticType,
}
impl Builder<'_, '_> {
    fn value(
        &mut self,
        semantic: SemanticType,
        origin: PrivateValueOrigin,
    ) -> Result<PrivateValueId> {
        let id = PrivateValueId(index(self.function.values.len())?);
        let repr = representation(&mut self.transport.representations, &semantic)?;
        self.function.values.push(PrivateValue {
            semantic,
            representation: repr,
            origin,
        });
        Ok(id)
    }
    fn emit(
        &mut self,
        node: NodeId,
        operation: PrivateOperation,
        inputs: Vec<PrivateValueId>,
        output: SemanticType,
        block: u32,
    ) -> Result<PrivateValueId> {
        ensure!(
            self.function.blocks[block as usize].terminator.is_none(),
            "private instruction appended after terminator"
        );
        let instruction = index(self.function.instructions.len())?;
        let result = self.value(output, PrivateValueOrigin::Instruction(instruction))?;
        self.function.instructions.push(PrivateInstruction {
            node,
            operation,
            inputs,
            result,
        });
        self.function.blocks[block as usize]
            .instructions
            .push(instruction);
        Ok(result)
    }
    fn terminate(&mut self, block: u32, terminal: PrivateTerminator) -> Result<()> {
        ensure!(
            self.function.blocks[block as usize].terminator.is_none(),
            "private block terminated twice"
        );
        self.function.blocks[block as usize].terminator = Some(terminal);
        Ok(())
    }
    fn block(&mut self) -> Result<u32> {
        let id = index(self.function.blocks.len())?;
        self.function.blocks.push(PrivateBlock {
            parameter: None,
            instructions: vec![],
            terminator: None,
        });
        Ok(id)
    }
    fn semantic(&self, id: PrivateValueId) -> Result<&SemanticType> {
        self.function
            .values
            .get(id.0 as usize)
            .map(|value| &value.semantic)
            .ok_or_else(|| anyhow!("private SSA value missing"))
    }
    fn node(
        &mut self,
        id: NodeId,
        input: PrivateValueId,
        block: u32,
        active: &mut BTreeSet<NodeId>,
    ) -> Result<(u32, PrivateValueId)> {
        ensure!(
            active.insert(id),
            "private categorical cycle during SSA lowering"
        );
        let signature = self
            .source
            .node_signature(id)
            .ok_or_else(|| anyhow!("private node signature missing"))?
            .clone();
        ensure!(
            self.semantic(input)? == &signature.input,
            "private SSA input differs from complete semantic tree at {id:?}"
        );
        let node = self.source.module().graph.nodes[id].clone();
        let (block, value) = match node {
            Node::Identity => (block, input),
            Node::Compose { outer, inner } => {
                let (block, value) = self.node(inner, input, block, active)?;
                self.node(outer, value, block, active)?
            }
            Node::Fanout { left, right } => {
                let (block, left) = self.node(left, input, block, active)?;
                let (block, right) = self.node(right, input, block, active)?;
                let value = self.emit(
                    id,
                    PrivateOperation::Product,
                    vec![left, right],
                    signature.output.clone(),
                    block,
                )?;
                (block, value)
            }
            Node::Fst | Node::Snd => {
                let field = u16::from(matches!(node, Node::Snd));
                let value = self.emit(
                    id,
                    PrivateOperation::LogicalField(field),
                    vec![input],
                    signature.output.clone(),
                    block,
                )?;
                (block, value)
            }
            Node::Unit => (
                block,
                self.emit(
                    id,
                    PrivateOperation::Unit,
                    vec![],
                    signature.output.clone(),
                    block,
                )?,
            ),
            Node::Constant(text) => {
                let operation = if let Some(definition) = self
                    .source
                    .module()
                    .static_definition_targets
                    .get(id)
                    .and_then(|target| *target)
                {
                    let contract = self.transport.callables[&definition].canonical.clone();
                    if self.source.module().definitions[definition].kind
                        == PrivateDefinitionKind::GlobalInitializer
                    {
                        PrivateOperation::ApplyStatic {
                            definition,
                            contract,
                        }
                    } else {
                        PrivateOperation::StaticReference {
                            definition,
                            contract,
                        }
                    }
                } else {
                    PrivateOperation::Constant(
                        text.parse()
                            .map_err(|_| anyhow!("private SSA non-integer constant"))?,
                    )
                };
                (
                    block,
                    self.emit(id, operation, vec![], signature.output.clone(), block)?,
                )
            }
            Node::Curry { .. } => {
                let closure = index(
                    self.transport
                        .closures
                        .iter()
                        .position(|closure| closure.node == id)
                        .ok_or_else(|| anyhow!("private Curry plan missing"))?,
                )?;
                (
                    block,
                    self.emit(
                        id,
                        PrivateOperation::MakeClosure { closure },
                        vec![input],
                        signature.output.clone(),
                        block,
                    )?,
                )
            }
            Node::Eval { closure, arguments } => {
                let origin = call_origin(self.source, id, closure, &arguments)?;
                let stage_argument_count = arguments.len();
                let (mut block, callable) = self.node(closure, input, block, active)?;
                let mut inputs = vec![callable];
                for argument in arguments {
                    let (next, value) = self.node(argument, input, block, active)?;
                    block = next;
                    inputs.push(value);
                }
                let static_target = self
                    .source
                    .module()
                    .static_definition_targets
                    .get(closure)
                    .and_then(|target| *target)
                    .filter(|target| {
                        self.source.module().definitions[*target].kind
                            == PrivateDefinitionKind::Function
                    });
                let mut protocols = Vec::new();
                if let Some(target) = static_target {
                    let contract = &self.transport.callables[&target];
                    ensure!(
                        contract.parameters.len() == inputs.len() - 1,
                        "private static call differs from declared logical arity"
                    );
                    for (parameter, actual) in contract.parameters.iter().zip(&inputs[1..]) {
                        ensure!(
                            &parameter.semantic == self.semantic(*actual)?,
                            "private static call differs from complete parameter type"
                        );
                    }
                    ensure!(
                        contract.signature.output == signature.output,
                        "private static call differs from complete result type"
                    );
                    protocols.push(contract.signature.clone());
                } else {
                    let mut current = self.semantic(callable)?.clone();
                    for argument in &inputs[1..] {
                        let SemanticType::Callable { domain, codomain } = current else {
                            bail!("private source call lacks complete callable protocol");
                        };
                        ensure!(
                            domain.as_ref() == self.semantic(*argument)?,
                            "private source call argument protocol mismatch"
                        );
                        protocols.push(PrivateMorphismSignature {
                            input: *domain,
                            output: (*codomain).clone(),
                        });
                        current = *codomain;
                    }
                    ensure!(
                        current == signature.output,
                        "private source call result protocol mismatch"
                    );
                    ensure!(
                        !protocols.is_empty(),
                        "private zero-argument callable application has no invocation protocol"
                    );
                }
                (
                    block,
                    self.emit(
                        id,
                        PrivateOperation::Call {
                            origin,
                            stage_argument_count,
                            protocols,
                            static_target,
                        },
                        inputs,
                        signature.output.clone(),
                        block,
                    )?,
                )
            }
            Node::ApplyStatic { callee, args } => {
                let (block, args) = self.node(args, input, block, active)?;
                let contract = self.transport.callables[&callee].clone();
                ensure!(
                    self.semantic(args)? == &contract.signature.input
                        && signature.output == contract.signature.output,
                    "private explicit ApplyStatic source protocol differs"
                );
                (
                    block,
                    self.emit(
                        id,
                        PrivateOperation::ApplyStatic {
                            definition: callee,
                            contract: contract.canonical,
                        },
                        vec![args],
                        signature.output.clone(),
                        block,
                    )?,
                )
            }
            Node::Primitive { primitive, arity } => {
                ensure!(
                    arity == primitive.primitive().semantic_arity(),
                    "private core arity changed"
                );
                (
                    block,
                    self.emit(
                        id,
                        PrivateOperation::Core(primitive.primitive()),
                        vec![input],
                        signature.output.clone(),
                        block,
                    )?,
                )
            }
            Node::P0 { operation, arity } => {
                ensure!(arity == 1, "private operation arity changed");
                let contract = store_contract(
                    self.source,
                    &mut self.transport.representations,
                    id,
                    operation,
                )?;
                (
                    block,
                    self.emit(
                        id,
                        PrivateOperation::Store {
                            operation,
                            contract,
                        },
                        vec![input],
                        signature.output.clone(),
                        block,
                    )?,
                )
            }
            Node::If {
                cond,
                then_branch,
                else_branch,
            }
            | Node::Select {
                cond,
                then_branch,
                else_branch,
            } => {
                let (block, condition) = self.node(cond, input, block, active)?;
                ensure!(
                    self.semantic(condition)? == &SemanticType::Bool,
                    "private branch condition is not Bool"
                );
                let then_block = self.block()?;
                let else_block = self.block()?;
                let join = self.block()?;
                self.terminate(
                    block,
                    PrivateTerminator::Branch {
                        condition,
                        then_block,
                        else_block,
                    },
                )?;
                let (then_end, then_value) = self.node(then_branch, input, then_block, active)?;
                let (else_end, else_value) = self.node(else_branch, input, else_block, active)?;
                self.terminate(
                    then_end,
                    PrivateTerminator::Jump {
                        target: join,
                        value: then_value,
                    },
                )?;
                self.terminate(
                    else_end,
                    PrivateTerminator::Jump {
                        target: join,
                        value: else_value,
                    },
                )?;
                let result =
                    self.value(signature.output.clone(), PrivateValueOrigin::Join(join))?;
                self.function.blocks[join as usize].parameter = Some(result);
                (join, result)
            }
            Node::Metadata { target, .. } => self.node(target, input, block, active)?,
            Node::Iterate {
                step,
                capture_components,
            } => {
                // L1 (P0-L-v1): the selected unary frame only. The hidden
                // environment is loop-invariant and is projected once before
                // the header; the complete declared state is the header value.
                ensure!(
                    capture_components == 1,
                    "private Iterate must reserve exactly its hidden environment at {id:?}"
                );
                let SemanticType::Product(fields) = &signature.input else {
                    bail!("private Iterate input is not an environment and a state at {id:?}");
                };
                ensure!(
                    fields.len() == 2 && matches!(fields[0], SemanticType::Environment(_)),
                    "private Iterate input is not one environment and one state at {id:?}"
                );
                let (environment, state) = (fields[0].clone(), fields[1].clone());
                let prefix = self.emit(
                    id,
                    PrivateOperation::LogicalField(0),
                    vec![input],
                    environment,
                    block,
                )?;
                let initial = self.emit(
                    id,
                    PrivateOperation::LogicalField(1),
                    vec![input],
                    state.clone(),
                    block,
                )?;
                let header = self.block()?;
                let exit = self.block()?;
                self.terminate(
                    block,
                    PrivateTerminator::Jump {
                        target: header,
                        value: initial,
                    },
                )?;
                let current = self.value(state.clone(), PrivateValueOrigin::Join(header))?;
                self.function.blocks[header as usize].parameter = Some(current);
                let step_input = self.emit(
                    id,
                    PrivateOperation::Product,
                    vec![prefix, current],
                    signature.input.clone(),
                    header,
                )?;
                let targets = IterateTargets {
                    iterate: id,
                    header,
                    exit,
                    result: signature.output.clone(),
                    state,
                };
                self.continuation(step, step_input, header, &targets, active)?;
                let result =
                    self.value(signature.output.clone(), PrivateValueOrigin::Join(exit))?;
                self.function.blocks[exit as usize].parameter = Some(result);
                (exit, result)
            }
            Node::Case { .. }
            | Node::Inl
            | Node::Inr
            | Node::Fix { .. }
            | Node::TailRec { .. }
            | Node::CurrentClosure
            | Node::Uncurry { .. }
            | Node::CaptureAccess { .. }
            | Node::Drop { .. }
            | Node::RcInc { .. }
            | Node::EvidenceOperation { .. } => {
                bail!("private S1 SSA unsupported recursive/sum/ownership-lowered node at {id:?}")
            }
        };
        ensure!(
            self.semantic(value)? == &signature.output,
            "private SSA output differs from complete semantic tree at {id:?}"
        );
        active.remove(&id);
        Ok((block, value))
    }
    /// L1: lowers an Iterate step in continuation position. Each `inl` jumps
    /// to the exit join and each `inr` back to the header, so no Sum value is
    /// materialized. Any other step form refuses; general Case stays refused.
    fn continuation(
        &mut self,
        id: NodeId,
        input: PrivateValueId,
        block: u32,
        targets: &IterateTargets,
        active: &mut BTreeSet<NodeId>,
    ) -> Result<()> {
        ensure!(
            active.insert(id),
            "private categorical cycle during SSA lowering"
        );
        let signature = self
            .source
            .node_signature(id)
            .ok_or_else(|| anyhow!("private node signature missing"))?
            .clone();
        ensure!(
            self.semantic(input)? == &signature.input,
            "private SSA input differs from complete semantic tree at {id:?}"
        );
        ensure!(
            signature.output
                == SemanticType::Sum(vec![targets.result.clone(), targets.state.clone()]),
            "private Iterate continuation differs from its exit and state at {id:?}"
        );
        let node = self.source.module().graph.nodes[id].clone();
        match node {
            Node::Metadata { target, .. } => {
                self.continuation(target, input, block, targets, active)?
            }
            Node::Compose { outer, inner } => {
                let (block, value) = self.node(inner, input, block, active)?;
                self.continuation(outer, value, block, targets, active)?
            }
            Node::Inl => {
                ensure!(
                    signature.input == targets.result,
                    "private loop exit differs from the complete result at {id:?}"
                );
                self.terminate(
                    block,
                    PrivateTerminator::Jump {
                        target: targets.exit,
                        value: input,
                    },
                )?;
                self.function.loop_exit_origins.push(PrivateLoopExitOrigin {
                    definition: self.function.definition,
                    iterate: targets.iterate,
                    inl: id,
                    header: targets.header,
                    exit: targets.exit,
                    block,
                    value: input,
                    result_representation: self.function.values[input.0 as usize].representation,
                });
            }
            Node::Inr => {
                ensure!(
                    signature.input == targets.state,
                    "private loop continuation differs from the declared state at {id:?}"
                );
                self.terminate(
                    block,
                    PrivateTerminator::Jump {
                        target: targets.header,
                        value: input,
                    },
                )?
            }
            Node::If {
                cond,
                then_branch,
                else_branch,
            }
            | Node::Select {
                cond,
                then_branch,
                else_branch,
            } => {
                let (block, condition) = self.node(cond, input, block, active)?;
                ensure!(
                    self.semantic(condition)? == &SemanticType::Bool,
                    "private branch condition is not Bool"
                );
                let then_block = self.block()?;
                let else_block = self.block()?;
                self.terminate(
                    block,
                    PrivateTerminator::Branch {
                        condition,
                        then_block,
                        else_block,
                    },
                )?;
                self.continuation(then_branch, input, then_block, targets, active)?;
                self.continuation(else_branch, input, else_block, targets, active)?;
            }
            _ => bail!("private Iterate step is not a direct exit or continue at {id:?}"),
        }
        active.remove(&id);
        Ok(())
    }
}
/// Bounded structural CFG validation. This is not a full operation type checker,
/// source provenance seal, ownership capability or executable LIR validation.
#[cfg(test)]
pub(super) fn validate_cfg_for_test(program: &PrivateTransport) -> Result<()> {
    validate_cfg(program)
}

fn validate_cfg(program: &PrivateTransport) -> Result<()> {
    for (definition, function) in &program.functions {
        ensure!(
            definition == &function.definition
                && program.callables.get(definition) == Some(&function.contract),
            "private function contract association changed"
        );
        ensure!(
            !function.blocks.is_empty(),
            "private SSA function has no entry block"
        );
        ensure!(
            function.blocks[0].parameter == Some(function.entry),
            "private entry parameter missing"
        );
        let entry = function
            .values
            .get(function.entry.0 as usize)
            .ok_or_else(|| anyhow!("private entry value missing"))?;
        ensure!(
            entry.origin == PrivateValueOrigin::Parameter
                && entry.semantic == function.contract.signature.input,
            "private entry origin or semantic type changed"
        );
        let mut exit_blocks = BTreeSet::new();
        let mut exit_targets = BTreeMap::new();
        for origin in &function.loop_exit_origins {
            ensure!(
                origin.definition == *definition && origin.header != origin.exit
                    && exit_blocks.insert(origin.block),
                "private loop exit origin has a wrong declaration or duplicate source block"
            );
            let source = function.blocks.get(origin.block as usize)
                .ok_or_else(|| anyhow!("private loop exit origin source block absent"))?;
            ensure!(
                source.terminator == Some(PrivateTerminator::Jump {
                    target: origin.exit, value: origin.value,
                }),
                "private loop exit origin differs from its actual Jump"
            );
            let result = function.values.get(origin.value.0 as usize)
                .ok_or_else(|| anyhow!("private loop exit origin result absent"))?;
            let destination = function.blocks.get(origin.exit as usize)
                .and_then(|block| block.parameter)
                .and_then(|value| function.values.get(value.0 as usize))
                .ok_or_else(|| anyhow!("private loop exit origin join absent"))?;
            ensure!(
                result.representation == origin.result_representation
                    && destination.representation == origin.result_representation
                    && result.semantic == destination.semantic
                    && destination.origin == PrivateValueOrigin::Join(origin.exit),
                "private loop exit origin result schema differs from its join"
            );
            ensure!(
                function.blocks.get(origin.header as usize).and_then(|block| block.parameter)
                    .is_some_and(|value| function.values[value.0 as usize].origin
                        == PrivateValueOrigin::Join(origin.header)),
                "private loop exit origin header absent"
            );
            let association = (origin.iterate, origin.header, origin.result_representation);
            if let Some(previous) = exit_targets.insert(origin.exit, association) {
                ensure!(previous == association, "private loop exit join names different loops");
            }
        }
        for target in exit_targets.keys() {
            let actual = function.blocks.iter().enumerate().filter_map(|(block, data)| {
                matches!(data.terminator, Some(PrivateTerminator::Jump { target: to, .. }) if to == *target)
                    .then_some(block as u32)
            }).collect::<BTreeSet<_>>();
            let recorded = function.loop_exit_origins.iter().filter(|origin| origin.exit == *target)
                .map(|origin| origin.block).collect::<BTreeSet<_>>();
            ensure!(actual == recorded, "private loop exit origin set differs from incoming Jumps");
        }
        let mut locations = BTreeMap::new();
        for (block_id, block) in function.blocks.iter().enumerate() {
            if let Some(parameter) = block.parameter {
                let parameter_data = function
                    .values
                    .get(parameter.0 as usize)
                    .ok_or_else(|| anyhow!("private block parameter missing"))?;
                let expected_origin = if block_id == 0 {
                    PrivateValueOrigin::Parameter
                } else {
                    PrivateValueOrigin::Join(
                        u32::try_from(block_id)
                            .map_err(|_| anyhow!("private block ordinal overflow"))?,
                    )
                };
                ensure!(
                    parameter_data.origin == expected_origin,
                    "private block parameter origin changed"
                );
                ensure!(
                    locations.insert(parameter, (block_id, None)).is_none(),
                    "private SSA value defined twice"
                );
            }
            for (position, &instruction) in block.instructions.iter().enumerate() {
                let data = function
                    .instructions
                    .get(instruction as usize)
                    .ok_or_else(|| anyhow!("private block instruction missing"))?;
                ensure!(
                    function.values.get(data.result.0 as usize).is_some(),
                    "private instruction result missing"
                );
                ensure!(
                    function.values[data.result.0 as usize].origin
                        == PrivateValueOrigin::Instruction(instruction),
                    "private result producer changed"
                );
                ensure!(
                    locations
                        .insert(data.result, (block_id, Some(position)))
                        .is_none(),
                    "private SSA result defined twice"
                );
            }
            ensure!(
                block.terminator.is_some(),
                "private SSA block is unterminated"
            );
        }
        ensure!(
            locations.len() == function.values.len(),
            "private SSA contains unassociated values"
        );
        let mut predecessors = vec![BTreeSet::new(); function.blocks.len()];
        for (source, block) in function.blocks.iter().enumerate() {
            let mut edge = |target: u32| -> Result<()> {
                let set = predecessors
                    .get_mut(target as usize)
                    .ok_or_else(|| anyhow!("private CFG target missing"))?;
                set.insert(source);
                Ok(())
            };
            match block.terminator.as_ref().unwrap() {
                PrivateTerminator::Return(value) => ensure!(
                    function
                        .values
                        .get(value.0 as usize)
                        .ok_or_else(|| anyhow!("private return value missing"))?
                        .semantic
                        == function.contract.signature.output,
                    "private return signature changed"
                ),
                PrivateTerminator::Jump { target, value } => {
                    edge(*target)?;
                    let parameter = function.blocks[*target as usize]
                        .parameter
                        .ok_or_else(|| anyhow!("private join parameter missing"))?;
                    ensure!(
                        function
                            .values
                            .get(value.0 as usize)
                            .ok_or_else(|| anyhow!("private jump value missing"))?
                            .semantic
                            == function
                                .values
                                .get(parameter.0 as usize)
                                .ok_or_else(|| anyhow!("private join value missing"))?
                                .semantic,
                        "private join semantic type changed"
                    );
                }
                PrivateTerminator::Branch {
                    condition,
                    then_block,
                    else_block,
                } => {
                    ensure!(
                        function
                            .values
                            .get(condition.0 as usize)
                            .ok_or_else(|| anyhow!("private branch condition missing"))?
                            .semantic
                            == SemanticType::Bool,
                        "private branch condition type changed"
                    );
                    edge(*then_block)?;
                    edge(*else_block)?;
                    ensure!(
                        function.blocks[*then_block as usize].parameter.is_none()
                            && function.blocks[*else_block as usize].parameter.is_none(),
                        "private branch cannot supply a block parameter"
                    );
                }
            }
        }
        ensure!(
            predecessors[0].is_empty(),
            "private entry block has an incoming edge"
        );
        let mut reachable = BTreeSet::new();
        let mut pending = vec![0usize];
        while let Some(block) = pending.pop() {
            if !reachable.insert(block) {
                continue;
            }
            match function.blocks[block].terminator.as_ref().unwrap() {
                PrivateTerminator::Return(_) => {}
                PrivateTerminator::Jump { target, .. } => pending.push(*target as usize),
                PrivateTerminator::Branch {
                    then_block,
                    else_block,
                    ..
                } => {
                    pending.push(*then_block as usize);
                    pending.push(*else_block as usize);
                }
            }
        }
        ensure!(
            reachable.len() == function.blocks.len(),
            "private CFG has blocks unreachable from its entry"
        );
        let all: BTreeSet<_> = (0..function.blocks.len()).collect();
        let mut dominators = vec![all; function.blocks.len()];
        dominators[0] = [0].into_iter().collect();
        loop {
            let mut changed = false;
            for block in 1..function.blocks.len() {
                ensure!(
                    !predecessors[block].is_empty(),
                    "private CFG contains unreachable block"
                );
                let mut set = dominators[*predecessors[block].iter().next().unwrap()].clone();
                for parent in &predecessors[block] {
                    set = set.intersection(&dominators[*parent]).copied().collect();
                }
                set.insert(block);
                if set != dominators[block] {
                    dominators[block] = set;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let use_value = |value: PrivateValueId, block: usize, position: usize| -> Result<()> {
            let (producer, offset) = locations
                .get(&value)
                .ok_or_else(|| anyhow!("private use of missing value"))?;
            ensure!(
                dominators[block].contains(producer),
                "private SSA definition does not dominate use"
            );
            if *producer == block {
                ensure!(
                    offset.is_none_or(|offset| offset < position),
                    "private SSA forward use"
                );
            }
            Ok(())
        };
        let mut instruction_count = 0usize;
        for (block_id, block) in function.blocks.iter().enumerate() {
            for (position, &instruction) in block.instructions.iter().enumerate() {
                instruction_count += 1;
                for &value in &function.instructions[instruction as usize].inputs {
                    use_value(value, block_id, position)?;
                }
            }
            let position = block.instructions.len();
            match block.terminator.as_ref().unwrap() {
                PrivateTerminator::Return(value) | PrivateTerminator::Jump { value, .. } => {
                    use_value(*value, block_id, position)?
                }
                PrivateTerminator::Branch { condition, .. } => {
                    use_value(*condition, block_id, position)?
                }
            }
        }
        ensure!(
            instruction_count == function.instructions.len(),
            "private SSA contains detached instructions"
        );
        for value in &function.values {
            let rep = program
                .representations
                .get(value.representation as usize)
                .ok_or_else(|| anyhow!("private value representation missing"))?;
            let semantic_bytes = value.semantic.canonical_bytes()?;
            ensure!(
                rep.semantic == value.semantic
                    && rep.semantic_bytes.as_ref() == semantic_bytes.as_slice(),
                "private representation lost complete semantic identity"
            );
        }
    }
    Ok(())
}
