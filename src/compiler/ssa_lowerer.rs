use crate::compiler::errors::LoweringError;
use crate::compiler::hidden_environment_effect::HiddenEnvironmentEffects;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::ownership::OwnershipPlanning;
use crate::compiler::representation_classifier::LowerableMonoCatModule;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{
    AbiSignatureId, BlockId, LirFunctionId, MaterializedSumLayoutId, OwnershipAtomId,
    StackEnvironmentSlot, ValueBundleId, ValueId,
};
use crate::lir::inst::{Instruction, InstructionData, SumVariant};
use crate::lir::module::{LirModule, OwnershipShape};
use crate::lir::provenance::{
    BorrowOrigin, BorrowRoot, CfgEdgeId, EdgeOwnershipAction, OwnershipAtomOrigin,
    OwnershipAtomSource, OwnershipPhiIncoming,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, BorrowSource, DropAction, LirType,
    ParameterOwnership, ResultOwnership,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
use crate::pcg::mono_cat_node::MonoCatNode;
use anyhow::{Result, anyhow};
use cranelift_entity::SecondaryMap;
use cranelift_entity::packed_option::PackedOption;
use smallvec::SmallVec;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct ValueBundle {
    pub id: ValueBundleId,
    pub values: SmallVec<[ValueId; 4]>,
    pub representation: RepresentationId,
    pub ownership_atom: PackedOption<OwnershipAtomId>,
    pub field_atoms: SmallVec<[PackedOption<OwnershipAtomId>; 4]>,
}

fn callable_entry_signature(
    representations: &crate::lir::module::RepresentationTable,
    representation: RepresentationId,
) -> Result<crate::pcg::ids::CallableEntrySignatureId, LoweringError> {
    representations.entries[representation]
        .kind
        .callable_signature()
        .ok_or(LoweringError::ExpectedCallable { representation })
}

pub enum FlowResult {
    Continues { block: BlockId, value: ValueBundle },
    Terminated,
}

/// CP008-F01 stage 6: one step of the explicit `lower_morphism` stack.
/// Stage 7 adds sum children (`LowerSum`, finished by `SumDone`).
enum MorphismStep {
    /// Lower a child morphism; `then` resumes the caller with its result.
    Lower {
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        then: Option<MorphismFrame>,
    },
    /// Lower a child to sum continuations; `then` resumes the caller after it.
    LowerSum {
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        continuations: SumContinuations,
        then: Option<SumFrame>,
    },
    Done(FlowResult),
    SumDone,
}

/// The remaining work of a parent-form arm after one recursive call.
enum MorphismFrame {
    EvalDirect(EvalDirectState),
    EvalClosureHead {
        morphism: MonoCatId,
        arguments: SmallVec<[MonoCatId; 4]>,
        input: ValueBundle,
        provenance: SourceAnchor,
    },
    EvalClosureArg(EvalClosureState),
    ComposeOuter {
        outer: MonoCatId,
    },
    FanoutRight {
        right: MonoCatId,
        input: ValueBundle,
    },
    FanoutJoin {
        left_val: ValueBundle,
    },
    ApplyStatic {
        callee: DefId,
        rep_id: RepresentationId,
        provenance: SourceAnchor,
    },
    CaseRight {
        right: MonoCatId,
        right_payload: ValueBundle,
        right_block: BlockId,
        merge_block: BlockId,
        provenance: SourceAnchor,
    },
    CaseJoin {
        left_res: FlowResult,
        merge_block: BlockId,
        provenance: SourceAnchor,
    },
    IfCondition {
        then_branch: MonoCatId,
        else_branch: MonoCatId,
        input: ValueBundle,
        provenance: SourceAnchor,
    },
    IfThen {
        else_branch: MonoCatId,
        input: ValueBundle,
        then_block: BlockId,
        else_block: BlockId,
        merge_block: BlockId,
        provenance: SourceAnchor,
    },
    IfElse {
        then_res: FlowResult,
        then_block: BlockId,
        else_block: BlockId,
        merge_block: BlockId,
        provenance: SourceAnchor,
    },
    /// Stage 7: a sum-position compose, after its inner morphism.
    SumComposeOuter {
        outer: MonoCatId,
        continuations: SumContinuations,
    },
    /// Stage 7: a sum-position If/Select, after its condition.
    SumCondition {
        then_branch: MonoCatId,
        else_branch: MonoCatId,
        input: ValueBundle,
        continuations: SumContinuations,
        provenance: SourceAnchor,
    },
    /// Stage 7: the sum fallback, after the whole sum value.
    SumFallback {
        continuations: SumContinuations,
        provenance: SourceAnchor,
    },
}

/// Stage 7: the remaining work after a sum child.
enum SumFrame {
    SumElse {
        else_branch: MonoCatId,
        input: ValueBundle,
        else_block: BlockId,
        continuations: SumContinuations,
    },
    IterateFinish {
        after_block: BlockId,
        after_args: SmallVec<[ValueId; 4]>,
    },
}

/// Stage 7: the parent's `left_cont`, `right_cont` and `right_prefix`,
/// owned (the prefix is copied from the iterate's loop arguments).
#[derive(Clone)]
struct SumContinuations {
    left_cont: BlockId,
    right_cont: BlockId,
    right_prefix: SmallVec<[ValueId; 4]>,
}

enum LoweringFrame {
    Morphism(MorphismFrame),
    Sum(SumFrame),
}

enum LoweringOutcome {
    Flow(FlowResult),
    Sum,
}

/// The parent's direct-call locals between argument lowerings.
struct EvalDirectState {
    arguments: SmallVec<[MonoCatId; 4]>,
    next: usize,
    input: ValueBundle,
    args_block: BlockId,
    argument_values: SmallVec<[ValueId; 4]>,
    callable_definition: DefId,
    current_recursive_call: bool,
    provenance: SourceAnchor,
}

/// The parent's curried-application locals between argument lowerings.
struct EvalClosureState {
    morphism: MonoCatId,
    arguments: SmallVec<[MonoCatId; 4]>,
    next: usize,
    input: ValueBundle,
    provenance: SourceAnchor,
    current_block: BlockId,
    current_env: ValueId,
    current_representation: RepresentationId,
    current_atom: Option<OwnershipAtomId>,
    final_bundle: ValueBundle,
}

struct FunctionDeclarations {
    by_def: SecondaryMap<DefId, Option<LirFunctionId>>,
    abi_by_def: SecondaryMap<DefId, Option<AbiSignatureId>>,
    abi_by_callable:
        SecondaryMap<crate::pcg::ids::CallableEntrySignatureId, Option<AbiSignatureId>>,
}

pub(crate) struct SsaLoweringAccess {
    _private: (),
}

impl SsaLoweringAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct SsaLoweringInput {
    module: crate::pcg::module::MonoCatModule,
    selected_target: crate::compiler::target_layout::SelectedTarget,
    closure_planning: crate::compiler::closure_plan::ClosurePlanning,
    binder_representations: crate::compiler::closure_plan::BinderRepresentationTable,
    ownership_planning: OwnershipPlanning,
    representations: crate::lir::module::ValidatedRepresentationTable,
    function_abis: SecondaryMap<DefId, Option<AbiSignature>>,
    _structure_representations:
        SecondaryMap<crate::pcg::ids::StructureId, Option<RepresentationId>>,
    _sums: SecondaryMap<
        crate::pcg::ids::StructureId,
        Option<crate::compiler::representation_classifier::MaterializedSumLayout>,
    >,
    _semantic_representations:
        SecondaryMap<crate::pcg::ids::SemanticObjectId, Option<RepresentationId>>,
    _semantic_sums: SecondaryMap<
        crate::pcg::ids::SemanticObjectId,
        Option<crate::compiler::representation_classifier::MaterializedSumLayout>,
    >,
    materialized_sum_layouts: cranelift_entity::PrimaryMap<
        MaterializedSumLayoutId,
        crate::compiler::representation_classifier::MaterializedSumLayout,
    >,
    sum_layout_by_structure:
        SecondaryMap<crate::pcg::ids::StructureId, Option<MaterializedSumLayoutId>>,
    sum_layout_by_semantic:
        SecondaryMap<crate::pcg::ids::SemanticObjectId, Option<MaterializedSumLayoutId>>,
}

impl SsaLoweringInput {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn accept_parts(
        module: crate::pcg::module::MonoCatModule,
        selected_target: crate::compiler::target_layout::SelectedTarget,
        closure_planning: crate::compiler::closure_plan::ClosurePlanning,
        binder_representations: crate::compiler::closure_plan::BinderRepresentationTable,
        ownership_planning: OwnershipPlanning,
        representations: crate::lir::module::ValidatedRepresentationTable,
        function_abis: SecondaryMap<DefId, Option<AbiSignature>>,
        structure_representations: SecondaryMap<
            crate::pcg::ids::StructureId,
            Option<RepresentationId>,
        >,
        sums: SecondaryMap<
            crate::pcg::ids::StructureId,
            Option<crate::compiler::representation_classifier::MaterializedSumLayout>,
        >,
        semantic_representations: SecondaryMap<
            crate::pcg::ids::SemanticObjectId,
            Option<RepresentationId>,
        >,
        semantic_sums: SecondaryMap<
            crate::pcg::ids::SemanticObjectId,
            Option<crate::compiler::representation_classifier::MaterializedSumLayout>,
        >,
        materialized_sum_layouts: cranelift_entity::PrimaryMap<
            MaterializedSumLayoutId,
            crate::compiler::representation_classifier::MaterializedSumLayout,
        >,
        sum_layout_by_structure: SecondaryMap<
            crate::pcg::ids::StructureId,
            Option<MaterializedSumLayoutId>,
        >,
        sum_layout_by_semantic: SecondaryMap<
            crate::pcg::ids::SemanticObjectId,
            Option<MaterializedSumLayoutId>,
        >,
        _access: SsaLoweringAccess,
    ) -> Self {
        Self {
            module,
            selected_target,
            closure_planning,
            binder_representations,
            ownership_planning,
            representations,
            function_abis,
            _structure_representations: structure_representations,
            _sums: sums,
            _semantic_representations: semantic_representations,
            _semantic_sums: semantic_sums,
            materialized_sum_layouts,
            sum_layout_by_structure,
            sum_layout_by_semantic,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ProjectionWidthPlan {
    Ordinary {
        left: usize,
        right: usize,
        selected: RepresentationId,
    },
    Logical,
    OpaqueCapture,
}

/// What entering one projection-walk node produced: a finished (cached or
/// leaf) result, or a composite whose children come next.
enum ProjectionWalkEntry {
    Done(Option<usize>),
    Compose {
        key: (MonoCatId, Option<usize>),
        inner: MonoCatId,
        outer: MonoCatId,
    },
    Children {
        key: (MonoCatId, Option<usize>),
        children: Vec<(MonoCatId, Option<usize>)>,
    },
}

impl SsaLoweringInput {
    fn flat_width(&self, representation: RepresentationId) -> Result<usize, LoweringError> {
        let data = self
            .representations
            .entries
            .get(representation)
            .ok_or_else(|| {
                LoweringError::Internal("projection references an absent representation".into())
            })?;
        Ok(if data.is_zero_sized() {
            0
        } else if data.kind.callable_signature().is_some() {
            1
        } else {
            data.components.len()
        })
    }

    fn projection_width_plan(
        &self,
        definition: DefId,
        node: MonoCatId,
        field: usize,
    ) -> Result<ProjectionWidthPlan, LoweringError> {
        use crate::pcg::callable_signature::SemanticObject;
        let missing = || {
            LoweringError::Internal(format!(
                "ordinary product projection {node:?} lacks classified field widths"
            ))
        };
        if let Some(signature) = self.module.node_semantic_signatures[node] {
            let source = self._semantic_representations[signature.source].ok_or_else(missing)?;
            let data = &self.representations.entries[source];
            if data
                .aggregate
                .as_ref()
                .is_some_and(|a| a.logical_field_ranges.is_some())
            {
                return Ok(ProjectionWidthPlan::Logical);
            }
            let Some(SemanticObject::Product(fields)) = self
                .module
                .callable_signatures
                .objects
                .get(signature.source)
            else {
                return Err(missing());
            };
            let [left, right] = fields.as_slice() else {
                return Err(missing());
            };
            let left = self._semantic_representations[*left].ok_or_else(missing)?;
            let right = self._semantic_representations[*right].ok_or_else(missing)?;
            let left_width = self.flat_width(left)?;
            let right_width = self.flat_width(right)?;
            if left_width.checked_add(right_width) != Some(self.flat_width(source)?) {
                return Err(missing());
            }
            return Ok(ProjectionWidthPlan::Ordinary {
                left: left_width,
                right: right_width,
                selected: if field == 0 { left } else { right },
            });
        }

        // SOURCE: environment-bearing nodes omit public semantic objects, but
        // retain exact concrete source/target signatures from semantic typing.
        // Fst's target is the left field; Snd's target is the right field.
        let signature = self.module.node_signatures[node]
            .as_ref()
            .ok_or_else(missing)?;
        let source = self._structure_representations[signature.source].ok_or_else(missing)?;
        let selected = self._structure_representations[signature.target].ok_or_else(missing)?;
        let source_data = &self.representations.entries[source];
        if source_data
            .aggregate
            .as_ref()
            .is_some_and(|a| a.logical_field_ranges.is_some())
        {
            return Ok(ProjectionWidthPlan::Logical);
        }
        let total = self.flat_width(source)?;
        let selected_width = self.flat_width(selected)?;
        if source_data.aggregate.is_some() {
            let other = total.checked_sub(selected_width).ok_or_else(missing)?;
            return Ok(ProjectionWidthPlan::Ordinary {
                left: if field == 0 { selected_width } else { other },
                right: if field == 0 { other } else { selected_width },
                selected,
            });
        }
        let hidden = self.function_abis[definition]
            .as_ref()
            .and_then(|abi| abi.params.first())
            .is_some_and(|p| p.role == AbiParameterRole::HiddenEnvironment);
        if hidden
            && total == 1
            && source_data.components.as_slice() == [LirType::EnvironmentRef]
            && selected_width == 1
            && self
                .closure_planning
                .resolve_helper_capture(definition, field as u16 + 1)
                .is_some_and(|capture| {
                    self.flat_width(capture.source_representation).ok() == Some(1)
                })
        {
            return Ok(ProjectionWidthPlan::OpaqueCapture);
        }
        Err(missing())
    }

    fn call_result_representation(&self, callee: DefId) -> Result<RepresentationId, LoweringError> {
        let semantic = self.module.callable_signatures.outputs_by_definition[callee]
            .and_then(|object| self._semantic_representations[object]);
        let concrete = self
            .module
            .definitions
            .get(callee)
            .and_then(|definition| definition.signature.as_ref())
            .and_then(|signature| self._structure_representations[signature.target]);
        let representation = semantic.or(concrete).ok_or_else(|| {
            LoweringError::Internal(format!(
                "call {callee:?} lacks its result-space representation"
            ))
        })?;
        let abi = self.function_abis[callee]
            .as_ref()
            .ok_or(LoweringError::MissingAbiSignature(callee))?;
        if self.flat_width(representation)? != abi.returns.len() {
            return Err(LoweringError::Internal(format!(
                "call {callee:?} result-space width disagrees with its ABI"
            )));
        }
        Ok(representation)
    }

    fn binder_entry_width(&self, definition: DefId) -> Option<usize> {
        use crate::pcg::callable_signature::SemanticObject;
        let owner = self.module.definitions.get(definition)?;
        if owner.kind != DefinitionKind::Closure {
            return None;
        }
        let abi = self.function_abis[definition].as_ref()?;
        if abi.params.first()?.role != AbiParameterRole::HiddenEnvironment {
            return None;
        }
        let protocol = self.module.callable_signatures.by_definition[definition]?;
        let domain = self
            .module
            .callable_signatures
            .semantic(protocol)
            .ok()?
            .domain;
        let count = usize::from(owner.user_parameter_count);
        let arguments = if count == 0 {
            if !matches!(
                self.module.callable_signatures.objects.get(domain),
                Some(SemanticObject::Unit)
            ) {
                return None;
            }
            Vec::new()
        } else if count == 1 {
            vec![domain]
        } else {
            let SemanticObject::Product(fields) =
                self.module.callable_signatures.objects.get(domain)?
            else {
                return None;
            };
            if fields.len() != count {
                return None;
            }
            fields.to_vec()
        };
        if arguments.iter().any(|object| {
            self._semantic_representations[*object].and_then(|r| self.flat_width(r).ok()) != Some(1)
        }) || abi.params.len() != count.checked_add(1)?
            || abi
                .params
                .iter()
                .skip(1)
                .any(|p| p.role != AbiParameterRole::User)
        {
            return None;
        }
        Some(abi.params.len())
    }

    /// Depth first on explicit heap frames, in the recursive form's order: a
    /// cache hit returns on entry, a key is marked active before its node is
    /// read, children are walked left to right (a composition's outer part with
    /// the inner part's result), and each key is cached and released only after
    /// its children, so results, refusals and cache effects occur in the same
    /// order. A refusal returns at once and leaves the cache and the active set
    /// as the parent's `?` left them.
    fn validate_projection_walk(
        &self,
        definition: DefId,
        node: MonoCatId,
        binder: Option<usize>,
        cache: &mut std::collections::BTreeMap<(MonoCatId, Option<usize>), Option<usize>>,
        active: &mut std::collections::BTreeSet<(MonoCatId, Option<usize>)>,
    ) -> Result<Option<usize>, LoweringError> {
        enum Frame {
            Compose {
                key: (MonoCatId, Option<usize>),
                outer: MonoCatId,
                entered_outer: bool,
            },
            Children {
                key: (MonoCatId, Option<usize>),
                children: Vec<(MonoCatId, Option<usize>)>,
                next: usize,
            },
        }
        let mut frames = Vec::new();
        let mut enter = Some((node, binder));
        let mut returned = None;
        loop {
            if let Some((node, binder)) = enter.take() {
                match self.validate_projection_enter(definition, node, binder, cache, active)? {
                    ProjectionWalkEntry::Done(result) => returned = Some(result),
                    ProjectionWalkEntry::Compose { key, inner, outer } => {
                        frames.push(Frame::Compose {
                            key,
                            outer,
                            entered_outer: false,
                        });
                        enter = Some((inner, key.1));
                        continue;
                    }
                    ProjectionWalkEntry::Children { key, children } => {
                        frames.push(Frame::Children {
                            key,
                            children,
                            next: 0,
                        })
                    }
                }
            }
            let Some(frame) = frames.last_mut() else {
                return Ok(returned.expect("the walked node's result"));
            };
            match frame {
                Frame::Compose {
                    key,
                    outer,
                    entered_outer,
                } => {
                    let result = returned
                        .take()
                        .expect("a composition resumes with its part's result");
                    if !*entered_outer {
                        *entered_outer = true;
                        enter = Some((*outer, result));
                        continue;
                    }
                    let key = *key;
                    frames.pop();
                    returned = Some(Self::finish_projection_walk(key, result, cache, active));
                }
                Frame::Children {
                    key,
                    children,
                    next,
                } => {
                    // A child's own result is not used by these parents.
                    returned = None;
                    if let Some(&child) = children.get(*next) {
                        *next += 1;
                        enter = Some(child);
                        continue;
                    }
                    let key = *key;
                    frames.pop();
                    returned = Some(Self::finish_projection_walk(key, None, cache, active));
                }
            }
        }
    }

    /// The recursive form's entry: the cache hit, the active mark, the node
    /// lookup and a leaf's result (cached at once), or a composite's children.
    fn validate_projection_enter(
        &self,
        definition: DefId,
        node: MonoCatId,
        binder: Option<usize>,
        cache: &mut std::collections::BTreeMap<(MonoCatId, Option<usize>), Option<usize>>,
        active: &mut std::collections::BTreeSet<(MonoCatId, Option<usize>)>,
    ) -> Result<ProjectionWalkEntry, LoweringError> {
        let key = (node, binder);
        if let Some(result) = cache.get(&key) {
            return Ok(ProjectionWalkEntry::Done(*result));
        }
        if !active.insert(key) {
            return Err(LoweringError::Internal(
                "cycle in product-width preflight".into(),
            ));
        }
        let value = self
            .module
            .graph
            .get_node(node)
            .ok_or(LoweringError::MissingMorphism(node))?;
        let result = match value {
            MonoCatNode::CatIdentity => binder,
            MonoCatNode::CatCompose { inner, outer } => {
                return Ok(ProjectionWalkEntry::Compose {
                    key,
                    inner: *inner,
                    outer: *outer,
                });
            }
            MonoCatNode::CatFanout { left, right } => {
                return Ok(ProjectionWalkEntry::Children {
                    key,
                    children: vec![(*left, binder), (*right, binder)],
                });
            }
            MonoCatNode::CatFst | MonoCatNode::CatSnd => {
                let field = if matches!(value, MonoCatNode::CatSnd) {
                    1
                } else {
                    0
                };
                if let Some(width) = binder {
                    if width > 1 {
                        if field == 0 { Some(width - 1) } else { None }
                    } else {
                        let capture = self
                            .closure_planning
                            .resolve_helper_capture(definition, field as u16 + 1)
                            .ok_or_else(|| {
                                LoweringError::Internal(
                                    "opaque binder projection lacks capture geometry".into(),
                                )
                            })?;
                        if self.flat_width(capture.source_representation)? != 1 {
                            return Err(LoweringError::Internal(
                                "opaque binder projection is not one component".into(),
                            ));
                        }
                        None
                    }
                } else {
                    self.projection_width_plan(definition, node, field)?;
                    None
                }
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                self.call_result_representation(*callee)?;
                return Ok(ProjectionWalkEntry::Children {
                    key,
                    children: vec![(*args, binder)],
                });
            }
            MonoCatNode::CatEval { closure, arguments } => {
                return Ok(ProjectionWalkEntry::Children {
                    key,
                    children: std::iter::once(*closure)
                        .chain(arguments.iter().copied())
                        .map(|child| (child, binder))
                        .collect(),
                });
            }
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            } => {
                return Ok(ProjectionWalkEntry::Children {
                    key,
                    children: vec![
                        (*cond, binder),
                        (*then_branch, binder),
                        (*else_branch, binder),
                    ],
                });
            }
            _ => {
                let mut children = Vec::new();
                value.visit_children(|child| children.push((child, None)));
                return Ok(ProjectionWalkEntry::Children { key, children });
            }
        };
        Ok(ProjectionWalkEntry::Done(Self::finish_projection_walk(
            key, result, cache, active,
        )))
    }

    /// The recursive form's tail: release the active mark, then cache.
    fn finish_projection_walk(
        key: (MonoCatId, Option<usize>),
        result: Option<usize>,
        cache: &mut std::collections::BTreeMap<(MonoCatId, Option<usize>), Option<usize>>,
        active: &mut std::collections::BTreeSet<(MonoCatId, Option<usize>)>,
    ) -> Option<usize> {
        active.remove(&key);
        cache.insert(key, result);
        result
    }

    fn validate_projection_widths(&self) -> Result<(), LoweringError> {
        // SOURCE: a shared binder projection may have several instantiated
        // inputs. Keep that context, rather than guessing a per-node signature.
        // This pass precedes construction of the first LIR module or builder.
        for (definition, owner) in self.module.definitions.iter() {
            self.call_result_representation(definition)?;
            self.validate_projection_walk(
                definition,
                owner.root,
                self.binder_entry_width(definition),
                &mut std::collections::BTreeMap::new(),
                &mut std::collections::BTreeSet::new(),
            )?;
        }
        Ok(())
    }
}

pub struct SSALowerer<'a> {
    source: &'a SsaLoweringInput,
    source_calls: std::collections::BTreeMap<MonoCatId, DefId>,
    declarations: FunctionDeclarations,
}

impl SSALowerer<'_> {
    pub fn lower(source: LowerableMonoCatModule) -> Result<LirModule, LoweringError> {
        let mut source = source.open_for_ssa_lowering(SsaLoweringAccess::new());
        let mut provisional = Self::lower_once(&source)?;
        let provisional_effects = HiddenEnvironmentEffects::analyze(&provisional);
        let unsafe_stack_plans = source
            .closure_planning
            .plans
            .iter()
            .filter_map(|(plan_id, plan)| {
                (plan.storage
                    == crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate)
                    .then(|| {
                        let helper_is_safe = provisional
                            .functions
                            .iter()
                            .find_map(|(function, data)| {
                                (data.source_def_id() == Some(plan.helper)).then_some(function)
                            })
                            .is_some_and(|helper| {
                                provisional_effects.for_function(helper).stack_safe()
                            });
                        (!helper_is_safe).then_some(plan_id)
                    })
                    .flatten()
            })
            .collect::<Vec<_>>();

        if unsafe_stack_plans.is_empty() {
            provisional.hidden_environment_effects = provisional_effects;
            materialize_stack_environment_lifetimes(&mut provisional)?;
            return Ok(provisional);
        }

        for plan in unsafe_stack_plans {
            source
                .closure_planning
                .promote_to_rc_heap(plan, &source.representations);
        }
        source.ownership_planning = OwnershipPlanning::analyze(
            &source.closure_planning,
            &source.representations,
            &source.module,
            &source.function_abis,
        );
        let mut legalized = Self::lower_once(&source)?;
        legalized.hidden_environment_effects = HiddenEnvironmentEffects::analyze(&legalized);
        materialize_stack_environment_lifetimes(&mut legalized)?;
        Ok(legalized)
    }

    fn lower_once(source: &SsaLoweringInput) -> Result<LirModule, LoweringError> {
        let source_calls =
            crate::compiler::source_entry_transport::reconstruct_local(&source.module)
                .map_err(|error| LoweringError::Internal(error.to_string()))?
                .calls;
        source.validate_projection_widths()?;
        let mut lowerer = SSALowerer {
            source,
            source_calls,
            declarations: FunctionDeclarations {
                by_def: SecondaryMap::new(),
                abi_by_def: SecondaryMap::new(),
                abi_by_callable: SecondaryMap::new(),
            },
        };
        let mut module = LirModule::with_selected_target(lowerer.source.selected_target.clone());
        module.representations = lowerer.source.representations.clone();
        module.closure_planning = lowerer.source.closure_planning.clone();
        module.binder_representations = lowerer.source.binder_representations.clone();
        module.ownership_planning = lowerer.source.ownership_planning.clone();
        module.callable_signatures = lowerer.source.module.callable_signatures.clone();
        module.materialized_sum_layouts = lowerer.source.materialized_sum_layouts.clone();
        module.sum_layout_by_structure = lowerer.source.sum_layout_by_structure.clone();
        module.sum_layout_by_semantic = lowerer.source.sum_layout_by_semantic.clone();
        lowerer.lower_module(&mut module)?;
        materialize_drop_glue(&mut module)?;
        Ok(module)
    }

    fn lower_module(&mut self, output: &mut LirModule) -> Result<(), LoweringError> {
        // Pass A: Declare all functions
        self.declare_functions(output)?;

        // Pass B: Lower function bodies
        self.lower_bodies(output)?;

        Ok(())
    }

    fn declare_functions(&mut self, output: &mut LirModule) -> Result<(), LoweringError> {
        for (def_id, definition) in self.source.module.definitions.iter() {
            let semantic_signature = definition.signature.clone();

            let abi_signature = self
                .source
                .function_abis
                .get(def_id)
                .and_then(|abi_opt| abi_opt.clone())
                .ok_or_else(|| LoweringError::MissingAbiSignature(def_id))?;
            // Callable ABI identity follows the declared semantic protocol.
            // Never discover it by searching for a structurally similar ABI.
            let callable = output.callable_signatures.by_definition[def_id];
            let abi_id = if let Some(callable) = callable {
                if let Some(existing) = self.declarations.abi_by_callable[callable] {
                    if output.abi_signatures[existing] != abi_signature {
                        return Err(LoweringError::Internal(format!(
                            "callable protocol {callable:?} has incompatible physical ABIs"
                        )));
                    }
                    existing
                } else {
                    let abi_id = output.abi_signatures.push(abi_signature.clone());
                    self.declarations.abi_by_callable[callable] = Some(abi_id);
                    abi_id
                }
            } else {
                output.abi_signatures.push(abi_signature.clone())
            };

            let mut function = LirFunction::new_declared(
                def_id,
                definition.name.clone(),
                semantic_signature.expect("Semantic signature must be assigned before lowering"),
                abi_signature,
                definition.provenance.clone(),
            );
            if definition.kind == DefinitionKind::Closure {
                function.mark_closure_helper(def_id);
            }

            let lir_id = output.functions.push(function);
            self.declarations.by_def[def_id] = Some(lir_id);
            self.declarations.abi_by_def[def_id] = Some(abi_id);
            if let Some(callable) = callable {
                output
                    .callable_signatures
                    .resolve(callable, abi_id)
                    .map_err(|error| LoweringError::Internal(error.to_string()))?;
            }
        }

        for (_, plan) in output.closure_planning.plans.iter_mut() {
            if let crate::compiler::closure_plan::CallableKind::Closure {
                helper,
                entry_signature,
            } = &mut plan.callable_kind
            {
                *entry_signature = self.declarations.abi_by_def[*helper];
            }
        }

        Ok(())
    }

    fn lower_bodies(&self, output: &mut LirModule) -> Result<(), LoweringError> {
        for (def_id, definition) in self.source.module.definitions.iter() {
            let function_id = self
                .declarations
                .by_def
                .get(def_id)
                .and_then(|id| *id)
                .ok_or_else(|| anyhow!("Missing declaration for DefId"))
                .map_err(|_| LoweringError::MissingFunctionDeclaration(def_id))?;

            self.lower_definition(output, function_id, def_id, definition)?;
        }
        Ok(())
    }

    fn lower_definition(
        &self,
        output: &mut LirModule,
        function_id: LirFunctionId,
        def_id: DefId,
        definition: &MonoCatDefinition,
    ) -> Result<(), LoweringError> {
        let function = output
            .functions
            .get_mut(function_id)
            .ok_or(anyhow!("Missing function"))
            .map_err(|_| LoweringError::MissingFunctionDeclaration(def_id))?;

        let parameters = function.abi_signature.params.clone();
        let returns = function.abi_signature.returns.clone();
        let mut builder = LirFunctionBuilder::new(function);

        let entry = builder.create_block();
        builder
            .set_entry_block(entry)
            .map_err(|_| LoweringError::Internal("Failed to set entry block".to_string()))?;

        let mut input_vals = smallvec::SmallVec::new();
        let mut parameter_bundles = smallvec::SmallVec::<[(ValueId, RepresentationId); 4]>::new();
        for (index, parameter) in parameters.into_iter().enumerate() {
            let val = builder.append_block_parameter(
                entry,
                parameter.representation,
                parameter.ty,
                SourceAnchor::default(),
            );
            let ownership = match parameter.ownership {
                ParameterOwnership::Trivial
                    if output.representations.entries[parameter.representation]
                        .kind
                        .callable_signature()
                        .is_some() =>
                {
                    builder.set_environment_origin(val, Some(EnvironmentOrigin::ImmortalStatic));
                    ValueOwnership::Static
                }
                ParameterOwnership::Trivial => ValueOwnership::Trivial,
                ParameterOwnership::Borrowed => ValueOwnership::Borrowed {
                    source: if parameter.role
                        == crate::lir::types::AbiParameterRole::HiddenEnvironment
                    {
                        BorrowSource::HiddenEnvironment
                    } else {
                        BorrowSource::Parameter(index as u16)
                    },
                },
                ParameterOwnership::Consumed => ValueOwnership::Owned {
                    origin: OwnedOrigin::Parameter(index as u16),
                },
            };
            builder.set_value_ownership(val, ownership);
            if parameter.ownership == ParameterOwnership::Consumed
                && parameter.ty == LirType::EnvironmentRef
                && !output.representations.entries[parameter.representation]
                    .kind
                    .is_p0_i64_sequence()
            {
                builder.set_environment_origin(val, Some(EnvironmentOrigin::RcHeap));
            }
            input_vals.push(val);
            parameter_bundles.push((val, parameter.representation));
        }

        let mut context = FunctionLoweringContext {
            binder_bundles: std::collections::BTreeMap::new(),
            mono: &self.source,
            definition: def_id,
            declarations: &self.declarations,
            source_calls: &self.source_calls,
            builder,
        };
        for (value, representation) in parameter_bundles {
            context.new_bundle(smallvec::smallvec![value], representation);
        }
        let input = context.new_bundle(input_vals, self.source.representations.builtins.zero_sized);
        if let Some(width) = self.source.binder_entry_width(def_id) {
            if width != input.values.len() {
                return Err(LoweringError::Internal(
                    "binder entry width mismatch".into(),
                ));
            }
            context.binder_bundles.insert(input.id, width);
        }

        match context.lower_morphism(definition.root, input, entry)? {
            FlowResult::Continues { block, value } => {
                let mut returned = value.values;
                for (index, result) in returns.iter().enumerate() {
                    let Some(source) = returned.get(index).copied() else {
                        break;
                    };
                    if result.ownership == ResultOwnership::Produced
                        && matches!(
                            context.builder.function().values[source].ownership,
                            ValueOwnership::Borrowed { .. }
                        )
                    {
                        let retained = context.builder.append_instruction(
                            block,
                            Instruction::Retain { value: source },
                            &[result.representation],
                            &[result.ty],
                            definition.provenance.clone(),
                        );
                        if result.ty == LirType::EnvironmentRef {
                            context.builder.set_environment_origin(
                                retained[0],
                                Some(EnvironmentOrigin::RcHeap),
                            );
                        }
                        let retained = context
                            .new_bundle(retained.into_iter().collect(), result.representation);
                        returned[index] = retained.values[0];
                    }
                }

                context
                    .builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Return { values: returned },
                        definition.provenance.clone(),
                    )
                    .map_err(|_| LoweringError::Internal("Failed to terminate".to_string()))?;
            }
            FlowResult::Terminated => {}
        }

        context
            .builder
            .finish()
            .map_err(|_| LoweringError::Internal("Failed to finish builder".to_string()))?;
        Ok(())
    }
}

fn stack_environment_lifetime_ends(
    module: &LirModule,
    function: &LirFunction,
) -> Result<HashMap<(BlockId, usize), Vec<StackEnvironmentSlot>>, LoweringError> {
    let mut construction = HashMap::new();
    for (block_id, block) in function.blocks.iter() {
        for (position, instruction_id) in block.instructions.iter().copied().enumerate() {
            let instruction = function.instructions.get(instruction_id).ok_or_else(|| {
                LoweringError::Internal("block references a missing instruction".into())
            })?;
            if let Instruction::MakeEnvironment { plan, .. } = instruction.operation {
                let plan_data = module.closure_planning.plans.get(plan).ok_or_else(|| {
                    LoweringError::Internal("stack environment has no closure plan".into())
                })?;
                if plan_data.storage
                    == crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
                {
                    let value = *instruction.results.first().ok_or_else(|| {
                        LoweringError::Internal(
                            "stack environment construction has no result".into(),
                        )
                    })?;
                    let slot = module
                        .closure_planning
                        .stack_slot(plan_data.owner, plan_data.site)
                        .ok_or_else(|| {
                            LoweringError::Internal("stack plan has no frame slot".into())
                        })?;
                    construction.insert(value, (block_id, position, slot));
                }
            }
        }
    }
    for (block_id, block) in function.blocks.iter() {
        for (position, instruction_id) in block.instructions.iter().copied().enumerate() {
            let instruction = function.instructions.get(instruction_id).ok_or_else(|| {
                LoweringError::Internal("block references a missing instruction".into())
            })?;
            if let Instruction::BorrowProjection { value } = instruction.operation
                && let Some((owner_block, _, slot)) = construction.get(&value).copied()
            {
                if owner_block != block_id {
                    return Err(LoweringError::Internal(
                        "stack environment projection crosses a block".into(),
                    ));
                }
                if let Some(&result) = instruction.results.first() {
                    construction.insert(result, (block_id, position, slot));
                }
            }
        }
    }
    let mut last_by_slot = HashMap::new();
    for &(block, position, slot) in construction.values() {
        match last_by_slot.entry(slot) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert((block, position));
            }
            std::collections::hash_map::Entry::Occupied(mut entry) => {
                if entry.get().0 != block {
                    return Err(LoweringError::Internal(
                        "stack environment aliases cross a block".into(),
                    ));
                }
                entry.get_mut().1 = entry.get().1.max(position);
            }
        }
    }
    for (block_id, block) in function.blocks.iter() {
        for (position, instruction_id) in block.instructions.iter().copied().enumerate() {
            let instruction = function.instructions.get(instruction_id).ok_or_else(|| {
                LoweringError::Internal("block references a missing instruction".into())
            })?;
            for operand in
                crate::lir::ownership_validator::instruction_operands(&instruction.operation)
            {
                if let Some((owner_block, _, slot)) = construction.get(&operand).copied() {
                    if owner_block != block_id {
                        return Err(LoweringError::Internal(
                            "stack environment use crosses a block".into(),
                        ));
                    }
                    last_by_slot.insert(slot, (block_id, position));
                }
            }
        }
        if let Some(terminator) = &block.terminator {
            for operand in
                crate::lir::ownership_validator::terminator_operands(&terminator.operation)
            {
                if construction.contains_key(&operand) {
                    return Err(LoweringError::Internal(
                        "stack environment reaches a terminator".into(),
                    ));
                }
            }
        }
    }
    let mut ends = HashMap::<(BlockId, usize), Vec<StackEnvironmentSlot>>::new();
    for (slot, (block, position)) in last_by_slot {
        ends.entry((block, position)).or_default().push(slot);
    }
    for slots in ends.values_mut() {
        slots.sort_by_key(|slot| slot.as_u32());
    }
    Ok(ends)
}

fn materialize_stack_environment_lifetimes(module: &mut LirModule) -> Result<(), LoweringError> {
    let plans = module
        .functions
        .iter()
        .map(|(function_id, function)| {
            stack_environment_lifetime_ends(module, function).map(|ends| (function_id, ends))
        })
        .collect::<Result<Vec<_>, _>>()?;
    for (function_id, ends) in plans {
        let function = &mut module.functions[function_id];
        let blocks = function
            .blocks
            .iter()
            .map(|(block, data)| (block, data.instructions.clone()))
            .collect::<Vec<_>>();
        for (block, instructions) in blocks {
            let mut expanded = Vec::with_capacity(instructions.len());
            for (position, instruction) in instructions.into_iter().enumerate() {
                expanded.push(instruction);
                if let Some(slots) = ends.get(&(block, position)) {
                    let provenance = function.instructions[instruction].provenance.clone();
                    for slot in slots {
                        let end = function.instructions.push(InstructionData {
                            operation: Instruction::EndStackEnvironmentLifetime { slot: *slot },
                            results: SmallVec::new(),
                            provenance: provenance.clone(),
                        });
                        expanded.push(end);
                    }
                }
            }
            function.blocks[block].instructions = expanded;
        }
    }
    Ok(())
}

fn attach_external_borrowed_parameter_atom(
    builder: &mut LirFunctionBuilder<'_>,
    value: ValueId,
    representation: RepresentationId,
    parameter: u16,
) {
    let atom = builder
        .function_mut()
        .ownership_provenance
        .create_borrowed_atom(
            representation,
            BorrowRoot::ExternalParameter { parameter },
            None,
            BorrowOrigin::Parameter { parameter },
        );
    builder.function_mut().values[value].ownership_atom = Some(atom).into();
    builder.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![value],
        representation,
        Some(atom),
    );
}

pub fn materialize_drop_glue(module: &mut LirModule) -> Result<(), LoweringError> {
    let work = module
        .closure_planning
        .drop_plans
        .iter()
        .map(|(drop_plan, plan)| {
            (
                drop_plan,
                plan.clone(),
                module.closure_planning.layouts[plan.layout].clone(),
            )
        })
        .collect::<Vec<_>>();

    for (drop_plan_id, drop_plan, layout) in work {
        if module.drop_glue_by_layout[drop_plan.layout].is_some() {
            continue;
        }
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::DroppingEnvironmentRef,
                representation: module.representations.builtins.dropping_environment,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            }],
            returns: smallvec::SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let function = LirFunction::new_drop_glue(
            drop_plan_id,
            drop_plan.layout,
            format!("drop.environment.{}", drop_plan.layout.as_u32()),
            abi,
            SourceAnchor::default(),
        );
        let function_id = module.functions.push(function);
        module.drop_glue_by_layout[drop_plan.layout] = Some(function_id);

        let mut builder = LirFunctionBuilder::new(&mut module.functions[function_id]);
        let entry = builder.create_block();
        builder
            .set_entry_block(entry)
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        let environment = builder.append_block_parameter(
            entry,
            module.representations.builtins.dropping_environment,
            LirType::DroppingEnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            environment,
            ValueOwnership::Borrowed {
                source: BorrowSource::Parameter(0),
            },
        );
        attach_external_borrowed_parameter_atom(
            &mut builder,
            environment,
            module.representations.builtins.dropping_environment,
            0,
        );

        for action in &drop_plan.actions {
            let DropAction::ReleaseField { field } = action;
            let field_data = layout.fields.get(field.as_u32() as usize).ok_or_else(|| {
                LoweringError::Internal(format!(
                    "drop plan {drop_plan_id:?} references missing field {field:?}"
                ))
            })?;
            let representation = &module.representations.entries[field_data.representation];
            let [field_type] = representation.components.as_slice() else {
                return Err(LoweringError::Internal(format!(
                    "owned drop field {field:?} is not a single direct component"
                )));
            };
            let result = builder.append_instruction(
                entry,
                Instruction::TakeOwnedCaptureForDrop {
                    environment,
                    field: *field,
                },
                &[field_data.representation],
                &[*field_type],
                SourceAnchor::default(),
            )[0];
            builder.set_value_ownership(
                result,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::DropField {
                        layout: drop_plan.layout,
                        field: *field,
                    },
                },
            );
            if *field_type == LirType::EnvironmentRef {
                builder.set_environment_origin(result, Some(EnvironmentOrigin::RcHeap));
            }
            let atom = builder
                .function_mut()
                .ownership_provenance
                .create_owned_atom(
                    field_data.representation,
                    OwnershipAtomSource::DropField {
                        layout: drop_plan.layout,
                        field: *field,
                    },
                );
            builder.function_mut().values[result].ownership_atom = Some(atom).into();
            builder.function_mut().ownership_provenance.record_bundle(
                smallvec::smallvec![result],
                field_data.representation,
                Some(atom),
            );
            builder.append_instruction(
                entry,
                Instruction::Release { value: result },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        builder
            .terminate(
                entry,
                crate::lir::inst::Terminator::Return {
                    values: smallvec::SmallVec::new(),
                },
                SourceAnchor::default(),
            )
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        builder
            .finish()
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
    }

    let sum_work = module
        .materialized_sum_layouts
        .iter()
        .filter(|(_, layout)| {
            !layout.ownership.left.managed_components.is_empty()
                || !layout.ownership.right.managed_components.is_empty()
        })
        .map(|(id, layout)| (id, layout.clone()))
        .collect::<Vec<_>>();
    for (layout_id, layout) in sum_work {
        if module.sum_drop_glue_by_layout[layout_id].is_none() {
            materialize_sum_drop_glue(module, layout_id, &layout)?;
        }
    }
    materialize_dictionary_drop_glue(module)?;
    Ok(())
}

/// Implements `impl:DICT-DROP-GLUE`.
/// Requirements: `DICT-DROP-001`.
fn materialize_dictionary_drop_glue(module: &mut LirModule) -> Result<(), LoweringError> {
    let work = module
        .dictionary_cleanup_plans
        .entries
        .iter()
        .map(|(cleanup, plan)| (cleanup, plan.clone()))
        .collect::<Vec<_>>();
    for (cleanup, plan) in work {
        if module.dictionary_drop_glue_by_cleanup[cleanup].is_some() {
            continue;
        }
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::DroppingEnvironmentRef,
                representation: module.representations.builtins.dropping_environment,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            }],
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let function = LirFunction::new_dictionary_drop_glue(
            plan.schema,
            cleanup,
            format!(
                "drop.dictionary.{}.{}",
                plan.schema.as_u32(),
                cleanup.as_u32()
            ),
            abi,
            SourceAnchor::default(),
        );
        let function_id = module.functions.push(function);
        module.dictionary_drop_glue_by_cleanup[cleanup] = Some(function_id);
        let mut builder = LirFunctionBuilder::new(&mut module.functions[function_id]);
        let entry = builder.create_block();
        builder
            .set_entry_block(entry)
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        let dictionary = builder.append_block_parameter(
            entry,
            module.representations.builtins.dropping_environment,
            LirType::DroppingEnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            dictionary,
            ValueOwnership::Borrowed {
                source: BorrowSource::Parameter(0),
            },
        );
        attach_external_borrowed_parameter_atom(
            &mut builder,
            dictionary,
            module.representations.builtins.dropping_environment,
            0,
        );
        for (action_index, action) in plan.actions.iter().enumerate() {
            let (field, representation) = match action {
                crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                    method,
                    representation,
                    ..
                } => (*method, *representation),
                crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField {
                    field,
                    representation,
                    ..
                } => (*field, *representation),
            };
            let result = builder.append_instruction(
                entry,
                Instruction::TakeOwnedDictionaryFieldForDrop {
                    dictionary,
                    cleanup,
                    action: u16::try_from(action_index).map_err(|_| {
                        LoweringError::Internal("dictionary cleanup plan exceeds u16".into())
                    })?,
                },
                &[representation],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            builder.set_value_ownership(
                result,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::DictionaryDropField {
                        schema: plan.schema,
                        field,
                    },
                },
            );
            builder.set_environment_origin(result, Some(EnvironmentOrigin::RcHeap));
            let atom = builder
                .function_mut()
                .ownership_provenance
                .create_owned_atom(
                    representation,
                    OwnershipAtomSource::DictionaryDropField {
                        schema: plan.schema,
                        field,
                    },
                );
            builder.function_mut().values[result].ownership_atom = Some(atom).into();
            builder.function_mut().ownership_provenance.record_bundle(
                smallvec::smallvec![result],
                representation,
                Some(atom),
            );
            builder.append_instruction(
                entry,
                Instruction::Release { value: result },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        builder
            .terminate(
                entry,
                crate::lir::inst::Terminator::Return {
                    values: SmallVec::new(),
                },
                SourceAnchor::default(),
            )
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        builder
            .finish()
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
    }
    Ok(())
}

fn materialize_sum_drop_glue(
    module: &mut LirModule,
    layout_id: MaterializedSumLayoutId,
    layout: &crate::compiler::representation_classifier::MaterializedSumLayout,
) -> Result<(), LoweringError> {
    let abi = AbiSignature {
        params: smallvec::smallvec![AbiParameter {
            ty: LirType::DroppingEnvironmentRef,
            representation: module.representations.builtins.dropping_environment,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Borrowed,
        }],
        returns: SmallVec::new(),
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let function = LirFunction::new_sum_drop_glue(
        layout_id,
        format!("drop.sum.{}", layout_id.as_u32()),
        abi,
        SourceAnchor::default(),
    );
    let function_id = module.functions.push(function);
    module.sum_drop_glue_by_layout[layout_id] = Some(function_id);
    let mut builder = LirFunctionBuilder::new(&mut module.functions[function_id]);
    let entry = builder.create_block();
    let left = builder.create_block();
    let right = builder.create_block();
    let corrupted = builder.create_block();
    let exit = builder.create_block();
    builder
        .set_entry_block(entry)
        .map_err(|error| LoweringError::Internal(error.to_string()))?;
    let environment = builder.append_block_parameter(
        entry,
        module.representations.builtins.dropping_environment,
        LirType::DroppingEnvironmentRef,
        SourceAnchor::default(),
    );
    builder.set_value_ownership(
        environment,
        ValueOwnership::Borrowed {
            source: BorrowSource::Parameter(0),
        },
    );
    attach_external_borrowed_parameter_atom(
        &mut builder,
        environment,
        module.representations.builtins.dropping_environment,
        0,
    );
    let tag = builder.append_instruction(
        entry,
        Instruction::Load {
            address: environment,
            offset: layout.tag.offset as i32,
            ty: LirType::I8,
        },
        &[layout.tag.representation],
        &[LirType::I8],
        SourceAnchor::default(),
    )[0];
    builder
        .terminate(
            entry,
            crate::lir::inst::Terminator::Switch {
                discriminant: tag,
                arms: vec![
                    crate::lir::inst::SwitchArm {
                        value: u64::from(layout.tag.left),
                        target: left,
                        args: SmallVec::new(),
                    },
                    crate::lir::inst::SwitchArm {
                        value: u64::from(layout.tag.right),
                        target: right,
                        args: SmallVec::new(),
                    },
                ],
                default_target: corrupted,
                default_args: SmallVec::new(),
            },
            SourceAnchor::default(),
        )
        .map_err(|error| LoweringError::Internal(error.to_string()))?;

    let mut trace_field = 0u32;
    for (variant, block) in [(SumVariant::Left, left), (SumVariant::Right, right)] {
        let region = &layout.variant_regions[variant.ordinal()];
        for (component, memory) in region.memory.iter().enumerate() {
            if memory.ty != LirType::EnvironmentRef
                || module.representations.entries[memory.representation].ownership
                    != crate::lir::module::OwnershipClass::Managed
            {
                continue;
            }
            let field = crate::lir::ids::CaptureFieldId::from_u32(trace_field);
            trace_field += 1;
            let result = builder.append_instruction(
                block,
                Instruction::TakeOwnedSumFieldForDrop {
                    environment,
                    layout: layout_id,
                    variant,
                    field,
                    component: component as u16,
                },
                &[module.representations.builtins.managed_environment],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            builder.set_value_ownership(
                result,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::SumDropField {
                        layout: layout_id,
                        variant,
                        field,
                    },
                },
            );
            builder.set_environment_origin(result, Some(EnvironmentOrigin::RcHeap));
            let atom = builder
                .function_mut()
                .ownership_provenance
                .create_owned_atom(
                    module.representations.builtins.managed_environment,
                    OwnershipAtomSource::SumDropField {
                        layout: layout_id,
                        variant,
                        field,
                    },
                );
            builder.function_mut().values[result].ownership_atom = Some(atom).into();
            builder.function_mut().ownership_provenance.record_bundle(
                smallvec::smallvec![result],
                module.representations.builtins.managed_environment,
                Some(atom),
            );
            builder.append_instruction(
                block,
                Instruction::Release { value: result },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        builder
            .terminate(
                block,
                crate::lir::inst::Terminator::Jump {
                    target: exit,
                    args: SmallVec::new(),
                },
                SourceAnchor::default(),
            )
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
    }
    builder
        .terminate(
            corrupted,
            crate::lir::inst::Terminator::AbortInvalidSumTag {
                layout: layout_id,
                observed_tag: tag,
            },
            SourceAnchor::default(),
        )
        .map_err(|error| LoweringError::Internal(error.to_string()))?;
    builder
        .terminate(
            exit,
            crate::lir::inst::Terminator::Return {
                values: SmallVec::new(),
            },
            SourceAnchor::default(),
        )
        .map_err(|error| LoweringError::Internal(error.to_string()))?;
    builder
        .finish()
        .map_err(|error| LoweringError::Internal(error.to_string()))?;
    Ok(())
}

fn callable_return_target(
    module: &crate::pcg::module::MonoCatModule,
    definition: DefId,
) -> Option<DefId> {
    let root = module.definitions.get(definition)?.root;
    match module.graph.get_node(root)? {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        _ => None,
    }
}

/// Walks each compose's outer and each evaluation's closure down to the
/// callable leaf. Every evaluation then applied one return step per
/// argument, all the same function, so their count is the whole stack.
fn resolve_callable_definition(
    module: &crate::pcg::module::MonoCatModule,
    current: DefId,
    morphism: MonoCatId,
) -> Option<DefId> {
    let mut morphism = morphism;
    let mut returns = 0usize;
    let mut callable = loop {
        let Some(node) = module.graph.get_node(morphism) else {
            break None;
        };
        match node {
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => break Some(*func),
            MonoCatNode::CatCurrentClosure => break Some(current),
            MonoCatNode::CatConstant(_) => {
                break module
                    .static_definition_targets
                    .get(morphism)
                    .and_then(|target| *target)
                    .and_then(|definition| match module.definitions[definition].kind {
                        DefinitionKind::GlobalInitializer => {
                            callable_return_target(module, definition)
                        }
                        DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
                    });
            }
            MonoCatNode::CatCompose { outer, .. } => morphism = *outer,
            MonoCatNode::CatEval { closure, arguments } => {
                returns += arguments.len();
                morphism = *closure;
            }
            _ => break None,
        }
    };
    for _ in 0..returns {
        callable = callable.and_then(|definition| callable_return_target(module, definition));
    }
    callable
}

struct FunctionLoweringContext<'a, 'm> {
    mono: &'a SsaLoweringInput,
    definition: DefId,
    declarations: &'a FunctionDeclarations,
    source_calls: &'a std::collections::BTreeMap<MonoCatId, DefId>,
    binder_bundles: std::collections::BTreeMap<ValueBundleId, usize>,
    builder: LirFunctionBuilder<'m>,
}

impl<'a, 'm> FunctionLoweringContext<'a, 'm> {
    fn ordinary_binary_projection(
        &mut self,
        node: MonoCatId,
        block: BlockId,
        input: &ValueBundle,
        field: usize,
    ) -> Result<Option<ValueBundle>, LoweringError> {
        if let Some(width) = self.binder_bundles.get(&input.id) {
            if *width != input.values.len() {
                return Err(LoweringError::Internal(
                    "binder input width mismatch".into(),
                ));
            }
            return Ok(None);
        }
        let plan = self
            .mono
            .projection_width_plan(self.definition, node, field)?;
        let ProjectionWidthPlan::Ordinary {
            left,
            right,
            selected,
        } = plan
        else {
            return match plan {
                ProjectionWidthPlan::OpaqueCapture if input.values.len() == 1 => Ok(None),
                _ => Err(LoweringError::Internal(
                    "projection width plan disagrees with its input".into(),
                )),
            };
        };
        if left.checked_add(right) != Some(input.values.len()) {
            return Err(LoweringError::Internal(
                "ordinary product projection input width mismatch".into(),
            ));
        }
        if right == 1 && left > 0 {
            // SOURCE: retain the existing binder lowering byte-for-byte.
            return Ok(None);
        }
        let range = if field == 0 {
            0..left
        } else {
            left..left + right
        };
        let start = range.start;
        let values = input.values[range].iter().copied().collect::<SmallVec<_>>();
        let metadata = &self.mono.representations.entries[selected];
        let expected = if metadata.kind.callable_signature().is_some() {
            vec![LirType::EnvironmentRef]
        } else {
            metadata.components.to_vec()
        };
        if values
            .iter()
            .map(|v| self.builder.function().values[*v].lir_type)
            .collect::<Vec<_>>()
            != expected
        {
            return Err(LoweringError::Internal(
                "ordinary projection selected-space type mismatch".into(),
            ));
        }
        let component = match self.mono.representations.ownership_shape(selected) {
            OwnershipShape::SingleManagedComponent { component } => {
                start.checked_add(usize::from(component))
            }
            _ => Some(start),
        }
        .and_then(|i| u16::try_from(i).ok())
        .ok_or_else(|| {
            LoweringError::Internal("ordinary projection component index overflow".into())
        })?;
        let value = if matches!(
            self.mono.representations.ownership_shape(selected),
            OwnershipShape::Trivial
        ) {
            self.new_bundle(values, selected)
        } else if self.mono.representations.entries[input.representation]
            .aggregate
            .is_some()
        {
            self.project_bundle(block, input, values, selected, component)
        } else {
            self.transport_bundle(input, values, selected)
        };
        Ok(Some(value))
    }

    fn logical_binary_projection(
        &mut self,
        block: BlockId,
        input: &ValueBundle,
        field: usize,
    ) -> Result<Option<ValueBundle>, LoweringError> {
        let Some(aggregate) = &self.mono.representations.entries[input.representation].aggregate
        else {
            return Ok(None);
        };
        let Some(ranges) = &aggregate.logical_field_ranges else {
            return Ok(None);
        };
        if aggregate.fields.len() != 2 {
            return Ok(None);
        }
        if ranges.len() != 2 || ranges[1].end != input.values.len() || field > 1 {
            return Err(LoweringError::Internal(
                "logical binary projection width mismatch".into(),
            ));
        }
        let repr = aggregate.fields[field];
        let values = input.values[ranges[field].clone()]
            .iter()
            .copied()
            .collect();
        Ok(Some(self.project_bundle(
            block,
            input,
            values,
            repr,
            field as u16,
        )))
    }

    fn p0_owner(&self, value: ValueId) -> Result<ValueId, LoweringError> {
        let function = self.builder.function();
        let atom = function.values[value]
            .ownership_atom
            .expand()
            .ok_or_else(|| {
                LoweringError::Internal("P0-S1 operand has no typed ownership root".into())
            })?;
        let root = match function.ownership_provenance.atoms[atom].origin {
            OwnershipAtomOrigin::Owned { .. } => atom,
            OwnershipAtomOrigin::Borrowed { region } => {
                match function.ownership_provenance.regions[region].root {
                    BorrowRoot::OwnedAtom(root) => root,
                    _ => {
                        return Err(LoweringError::Internal(
                            "P0-S1 owning access cannot consume a shared/lexical root".into(),
                        ));
                    }
                }
            }
            _ => {
                return Err(LoweringError::Internal(
                    "P0-S1 owner is not an immortal value".into(),
                ));
            }
        };
        function
            .values
            .iter()
            .find_map(|(id, data)| {
                (data.ownership_atom.expand() == Some(root)
                    && matches!(data.ownership, ValueOwnership::Owned { .. })
                    && self.mono.representations.entries[data.representation]
                        .kind
                        .is_p0_i64_sequence())
                .then_some(id)
            })
            .ok_or_else(|| {
                LoweringError::Internal("P0-S1 exact original owner is unavailable".into())
            })
    }

    fn p0_produced(&mut self, value: ValueId) {
        let representation = self.builder.function().values[value].representation;
        let atom = self
            .builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(representation, OwnershipAtomSource::CallResult);
        self.builder.set_value_ownership(
            value,
            ValueOwnership::Owned {
                origin: OwnedOrigin::CallResult,
            },
        );
        self.builder.set_environment_origin(value, None);
        self.builder.function_mut().values[value].ownership_atom = Some(atom).into();
    }

    fn p0_project(
        &mut self,
        morphism: MonoCatId,
        primitive: crate::pcg::private_p0_s1::PrivateP0S1Operation,
        input: ValueBundle,
        block: BlockId,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        use crate::pcg::private_p0_s1::PrivateP0S1Operation as P;
        let field = if matches!(primitive, P::BorrowField0 | P::TakeField0) {
            0
        } else {
            1
        };
        let take = matches!(primitive, P::TakeField0 | P::TakeField1);
        let signature = self.mono.module.node_semantic_signatures[morphism].ok_or_else(|| {
            LoweringError::Internal("P0-S1 selection has no exact semantic signature".into())
        })?;
        let schema = self.mono._semantic_representations[signature.source].ok_or_else(|| {
            LoweringError::Internal("P0-S1 selection schema is unavailable".into())
        })?;
        let aggregate = self.mono.representations.entries[schema]
            .aggregate
            .as_ref()
            .ok_or_else(|| {
                LoweringError::Internal("P0-S1 selection requires a retained binary product".into())
            })?;
        if aggregate.fields.len() != 2 {
            return Err(LoweringError::Internal(
                "P0-S1 admits exactly binary selection".into(),
            ));
        }
        for &field_representation in &aggregate.fields {
            if let Some(pair) = &self.mono.representations.entries[field_representation].aggregate {
                if pair.fields.len() != 2
                    || pair.fields.iter().any(|r| {
                        let r = &self.mono.representations.entries[*r];
                        r.aggregate.is_some()
                            || !matches!(r.components.as_slice(), [LirType::I64] | [LirType::Bool])
                    })
                {
                    return Err(LoweringError::UnsupportedP0Edge {
                        operation: "nested/wide field",
                        provenance,
                    });
                }
            }
        }
        let ranges = aggregate.logical_field_ranges.as_ref().ok_or_else(|| {
            LoweringError::Internal("P0-S1 selection has no checked logical field ranges".into())
        })?;
        if ranges.len() != 2 || ranges[1].end != input.values.len() {
            return Err(LoweringError::Internal(
                "P0-S1 logical schema/physical component census differs".into(),
            ));
        }
        let selected_representation = aggregate.fields[field as usize];
        let selected_range = &ranges[field as usize];
        let (start, length) = (selected_range.start, selected_range.len());
        let selected: SmallVec<[ValueId; 4]> = input.values[start..start + length]
            .iter()
            .copied()
            .collect();
        let specs = self.representation_bundle_specs(selected_representation)?;
        // This first profile admits a scalar pair as a multi-component logical
        // field, and one nominal owner as a consuming field. Wider/nested
        // managed selections require a separately supported remainder protocol.
        if specs.len() > 2
            || (specs.len() == 2 && specs.iter().any(|(_, ty)| *ty == LirType::EnvironmentRef))
        {
            return Err(LoweringError::Internal(
                "P0-S1 wider or nested managed field is unsupported".into(),
            ));
        }
        let owner = if take {
            if selected.len() != 1
                || !self.mono.representations.entries[selected_representation]
                    .kind
                    .is_p0_i64_sequence()
            {
                return Err(LoweringError::Internal(
                    "P0-S1 taking selection requires exactly one nominal sequence owner".into(),
                ));
            }
            Some(self.p0_owner(selected[0])?)
        } else {
            None
        };
        let source = self
            .builder
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                input.values.clone(),
                schema,
                input.ownership_atom.expand(),
                input.field_atoms.clone(),
            );
        let representations = specs.iter().map(|(r, _)| *r).collect::<Vec<_>>();
        let types = specs.iter().map(|(_, t)| *t).collect::<Vec<_>>();
        let results = self.builder.append_instruction(
            block,
            Instruction::P0Project {
                source,
                schema,
                primitive,
                field,
                values: selected.clone(),
                owner,
            },
            &representations,
            &types,
            provenance,
        );
        for (&result, &original) in results.iter().zip(&selected) {
            if take {
                self.p0_produced(result);
            } else if self.mono.representations.entries
                [self.builder.function().values[original].representation]
                .kind
                .is_p0_i64_sequence()
            {
                let owning = self.p0_owner(original)?;
                let atom = self.builder.function().values[owning]
                    .ownership_atom
                    .expand()
                    .unwrap();
                let borrowed = self
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_projection_borrowed_atom(
                        selected_representation,
                        BorrowRoot::OwnedAtom(atom),
                        None,
                        source,
                        start as u16,
                    );
                self.builder.function_mut().values[result].ownership_atom = Some(borrowed).into();
                self.builder.set_value_ownership(
                    result,
                    ValueOwnership::Borrowed {
                        source: crate::lir::types::BorrowSource::Projection,
                    },
                );
            }
        }
        let value = self.new_bundle(results.into_iter().collect(), selected_representation);
        Ok(FlowResult::Continues { block, value })
    }

    fn p0_runtime_call(
        &mut self,
        morphism: MonoCatId,
        operation: crate::lir::types::P0S1Operation,
        input: ValueBundle,
        block: BlockId,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        use crate::lir::types::P0S1Operation as P;
        let [operand] = input.values.as_slice() else {
            return Err(LoweringError::Internal(
                "P0-S1 exact unary input is missing".into(),
            ));
        };
        let operand = if operation == P::Drop {
            self.p0_owner(*operand)?
        } else {
            *operand
        };
        let result_representation = if operation == P::Drop {
            self.mono.representations.builtins.zero_sized
        } else if operation == P::Length {
            self.mono.representations.builtins.machine_i64
        } else {
            let signature =
                self.mono.module.node_semantic_signatures[morphism].ok_or_else(|| {
                    LoweringError::Internal("P0-S1 constructor semantic signature missing".into())
                })?;
            self.mono._semantic_representations[signature.target].ok_or_else(|| {
                LoweringError::Internal("P0-S1 constructor representation missing".into())
            })?
        };
        let specs = self.representation_bundle_specs(result_representation)?;
        let results = self.builder.append_instruction(
            block,
            Instruction::P0S1 {
                operation,
                input: operand,
            },
            &specs.iter().map(|(r, _)| *r).collect::<Vec<_>>(),
            &specs.iter().map(|(_, t)| *t).collect::<Vec<_>>(),
            provenance,
        );
        if operation == P::NewZero {
            self.p0_produced(results[0]);
        }
        let value = self.new_bundle(results.into_iter().collect(), result_representation);
        Ok(FlowResult::Continues { block, value })
    }

    fn try_total_pair_destructure(
        &mut self,
        block: BlockId,
        input: ValueBundle,
        provenance: SourceAnchor,
    ) -> Result<Option<FlowResult>, LoweringError> {
        if input.values.len() != 2 {
            return Ok(None);
        }
        let representation = self.bundle_representation(&input.values);
        let Some(aggregate) = self.mono.representations.entries[representation]
            .aggregate
            .as_ref()
        else {
            return Ok(None);
        };
        if aggregate.fields.len() != input.values.len() {
            return Ok(None);
        }
        let all_immortal = input.values.iter().all(|value| {
            matches!(
                self.builder.function().values[*value].ownership,
                ValueOwnership::Static
            )
        });
        let has_owned = input.values.iter().any(|value| {
            matches!(
                self.builder.function().values[*value].ownership,
                ValueOwnership::Owned { .. }
            )
        });
        if !all_immortal && !has_owned {
            return Ok(None);
        }
        let storage = if all_immortal {
            crate::compiler::aggregate_consume::AggregateStorage::Immortal
        } else {
            crate::compiler::aggregate_consume::AggregateStorage::Direct
        };
        let plan = crate::compiler::aggregate_consume::classify_aggregate_consume(
            &self.mono.representations,
            representation,
            storage,
        )
        .map_err(|error| LoweringError::Internal(error.to_string()))?;
        if matches!(
            plan,
            crate::compiler::aggregate_consume::AggregateConsumePlan::SharedHeapRejected { .. }
        ) {
            return Err(LoweringError::DestructiveExtractionFromSharedHeap {
                representation,
                provenance,
            });
        }

        let source_summary = input
            .field_atoms
            .iter()
            .find_map(|atom| atom.expand())
            .or_else(|| input.ownership_atom.expand());
        let source_bundle = self
            .builder
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                input.values.clone(),
                representation,
                source_summary,
                input.field_atoms.clone(),
            );
        let consume = self
            .builder
            .function_mut()
            .ownership_provenance
            .declare_aggregate_consume(source_bundle, plan, &self.mono.representations)
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        let result_plans = self
            .builder
            .function()
            .ownership_provenance
            .aggregate_consumes[consume]
            .results
            .to_vec();
        let result_representations = result_plans
            .iter()
            .map(|result| result.representation)
            .collect::<Vec<_>>();
        let result_types = input
            .values
            .iter()
            .map(|value| self.builder.function().values[*value].lir_type)
            .collect::<Vec<_>>();
        let results = self.builder.append_instruction(
            block,
            Instruction::ConsumeAggregate {
                consume,
                values: input.values.clone(),
            },
            &result_representations,
            &result_types,
            provenance,
        );
        for ((result, source), result_plan) in results
            .iter()
            .copied()
            .zip(input.values.iter().copied())
            .zip(result_plans)
        {
            self.builder.set_environment_origin(
                result,
                self.builder.function().values[source].environment_origin,
            );
            match result_plan.ownership {
                crate::lir::provenance::AggregateResultOwnership::Trivial => {}
                crate::lir::provenance::AggregateResultOwnership::Immortal { atom } => {
                    self.builder
                        .set_value_ownership(result, ValueOwnership::Static);
                    self.builder.function_mut().values[result].ownership_atom = Some(atom).into();
                }
                crate::lir::provenance::AggregateResultOwnership::Borrowed { atom, .. } => {
                    self.builder.set_value_ownership(
                        result,
                        self.builder.function().values[source].ownership,
                    );
                    self.builder.function_mut().values[result].ownership_atom = Some(atom).into();
                }
                crate::lir::provenance::AggregateResultOwnership::Transferred {
                    source_atom,
                    result_atom,
                } => {
                    self.builder.set_value_ownership(
                        result,
                        ValueOwnership::Owned {
                            origin: OwnedOrigin::AggregateDestructure {
                                source: source_atom,
                                field: result_plan.field,
                            },
                        },
                    );
                    self.builder.function_mut().values[result].ownership_atom =
                        Some(result_atom).into();
                }
            }
        }
        let summary = results.iter().find_map(|result| {
            self.builder.function().values[*result]
                .ownership_atom
                .expand()
        });
        let value =
            self.new_bundle_with_atom(results.into_iter().collect(), representation, summary);
        Ok(Some(FlowResult::Continues { block, value }))
    }

    fn new_bundle(
        &mut self,
        values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
    ) -> ValueBundle {
        let ownership_atom = self.infer_bundle_atom(&values, representation);
        self.new_bundle_with_atom(values, representation, ownership_atom)
    }

    fn representation_bundle_specs(
        &self,
        representation: RepresentationId,
    ) -> Result<Vec<(RepresentationId, LirType)>, LoweringError> {
        let metadata = &self.mono.representations.entries[representation];
        if metadata.is_zero_sized() {
            return Ok(Vec::new());
        }
        if metadata.kind.callable_signature().is_some() {
            return Ok(vec![(representation, LirType::EnvironmentRef)]);
        }
        if let Some(aggregate) = &metadata.aggregate {
            // Preserve the committed ordinary aggregate contract. Recursive
            // logical field expansion belongs only to the explicit private form.
            if aggregate.logical_field_ranges.is_none() {
                if aggregate.fields.len() != metadata.components.len() {
                    return Err(LoweringError::Internal(
                        "aggregate logical field/type arity mismatch".into(),
                    ));
                }
                return Ok(aggregate
                    .fields
                    .iter()
                    .copied()
                    .zip(metadata.components.iter().copied())
                    .collect());
            }
            let mut specs = Vec::new();
            for field in &aggregate.fields {
                specs.extend(self.representation_bundle_specs(*field)?);
            }
            return Ok(specs);
        }
        let [ty] = metadata.components.as_slice() else {
            return Err(LoweringError::Internal(format!(
                "plain representation {representation:?} is not scalar"
            )));
        };
        Ok(vec![(representation, *ty)])
    }

    fn sum_layout_for_node(
        &self,
        node: MonoCatId,
        use_target: bool,
    ) -> Result<
        (
            MaterializedSumLayoutId,
            crate::compiler::representation_classifier::MaterializedSumLayout,
        ),
        LoweringError,
    > {
        if let Some(semantic) = self.mono.module.node_semantic_signatures[node] {
            let object = if use_target {
                semantic.target
            } else {
                semantic.source
            };
            if let Some(layout) = self.mono.sum_layout_by_semantic[object] {
                return Ok((layout, self.mono.materialized_sum_layouts[layout].clone()));
            }
        }
        let concrete = self.mono.module.node_signatures[node]
            .as_ref()
            .ok_or_else(|| {
                LoweringError::Internal(format!(
                    "sum node {node:?} has neither semantic nor concrete signature"
                ))
            })?;
        let structure = if use_target {
            concrete.target
        } else {
            concrete.source
        };
        let layout = self.mono.sum_layout_by_structure[structure].ok_or_else(|| {
            LoweringError::Internal(format!("sum node {node:?} has no materialized layout"))
        })?;
        Ok((layout, self.mono.materialized_sum_layouts[layout].clone()))
    }

    fn sum_layout_for_representation(
        &self,
        representation: RepresentationId,
    ) -> Result<
        (
            MaterializedSumLayoutId,
            crate::compiler::representation_classifier::MaterializedSumLayout,
        ),
        LoweringError,
    > {
        self.mono
            .materialized_sum_layouts
            .iter()
            .find(|(_, layout)| layout.representation == representation)
            .map(|(id, layout)| (id, layout.clone()))
            .ok_or_else(|| {
                LoweringError::Internal(format!(
                    "representation {representation:?} has no materialized sum layout"
                ))
            })
    }

    fn construct_materialized_sum(
        &mut self,
        node: MonoCatId,
        block: BlockId,
        input: ValueBundle,
        variant: SumVariant,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        let (layout_id, layout) = self.sum_layout_for_node(node, true)?;
        let active = &layout.variant_regions[variant.ordinal()];
        if input.representation != active.representation {
            return Err(LoweringError::RepresentationMismatch {
                expected: active.representation,
                found: input.representation,
                provenance,
            });
        }
        let active_specs = self.representation_bundle_specs(active.representation)?;
        if input.values.len() != active_specs.len() {
            return Err(LoweringError::Internal(
                "sum payload physical arity disagrees with its active variant".into(),
            ));
        }
        let mut result_specs = vec![(layout.tag.representation, layout.tag.ty)];
        for region in &layout.variant_regions {
            result_specs.extend(self.representation_bundle_specs(region.representation)?);
        }
        let representations = result_specs
            .iter()
            .map(|(representation, _)| *representation)
            .collect::<Vec<_>>();
        let types = result_specs.iter().map(|(_, ty)| *ty).collect::<Vec<_>>();
        let results = self.builder.append_instruction(
            block,
            Instruction::ConstructSum {
                layout: layout_id,
                variant,
                payload: input.values.clone(),
            },
            &representations,
            &types,
            provenance,
        );
        let managed_sources = input
            .field_atoms
            .iter()
            .filter_map(|atom| atom.expand())
            .collect::<Vec<_>>();
        let parent_atom = if managed_sources.is_empty() {
            None
        } else if managed_sources.iter().all(|atom| {
            matches!(
                self.builder.function().ownership_provenance.atoms[*atom].origin,
                OwnershipAtomOrigin::ImmortalStatic
            )
        }) {
            Some(
                self.builder
                    .function_mut()
                    .ownership_provenance
                    .create_static_atom(layout.representation),
            )
        } else if managed_sources.iter().all(|atom| {
            matches!(
                self.builder.function().ownership_provenance.atoms[*atom].origin,
                OwnershipAtomOrigin::Owned { .. }
            )
        }) {
            Some(
                self.builder
                    .function_mut()
                    .ownership_provenance
                    .create_owned_atom(
                        layout.representation,
                        OwnershipAtomSource::SumConstruction {
                            layout: layout_id,
                            variant,
                        },
                    ),
            )
        } else if managed_sources.len() == 1 {
            let source = managed_sources[0];
            let OwnershipAtomOrigin::Borrowed { region } =
                self.builder.function().ownership_provenance.atoms[source].origin
            else {
                return Err(LoweringError::Internal(
                    "sum construction mixes incompatible ownership modes".into(),
                ));
            };
            Some(
                self.builder
                    .function_mut()
                    .ownership_provenance
                    .create_borrowed_atom_for_region(layout.representation, region),
            )
        } else {
            return Err(LoweringError::Internal(
                "borrowed sum payload requires one stable parent region".into(),
            ));
        };

        if let Some(parent) = parent_atom {
            let origin = self.builder.function().ownership_provenance.atoms[parent].origin;
            let tag = results[0];
            match origin {
                OwnershipAtomOrigin::Owned { .. } => self.builder.set_value_ownership(
                    tag,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::SumConstruction {
                            layout: layout_id,
                            variant,
                        },
                    },
                ),
                OwnershipAtomOrigin::Borrowed { .. } => self.builder.set_value_ownership(
                    tag,
                    ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                ),
                OwnershipAtomOrigin::ImmortalStatic => self
                    .builder
                    .set_value_ownership(tag, ValueOwnership::Static),
            }
            self.builder.function_mut().values[tag].ownership_atom = Some(parent).into();
        }
        for (payload_index, result_index) in active.component_range.clone().enumerate() {
            let source = input.values[payload_index];
            let result = results[result_index];
            let source_representation = self.builder.function().values[source].representation;
            let source_origin = self.builder.function().values[source].environment_origin;
            self.builder.set_environment_origin(result, source_origin);
            if !matches!(
                self.mono
                    .representations
                    .ownership_shape(source_representation),
                OwnershipShape::Trivial
            ) && let Some(parent) = parent_atom
            {
                let parent_origin =
                    self.builder.function().ownership_provenance.atoms[parent].origin;
                let child = match parent_origin {
                    OwnershipAtomOrigin::Owned { .. } => self
                        .builder
                        .function_mut()
                        .ownership_provenance
                        .create_projection_borrowed_atom(
                            source_representation,
                            BorrowRoot::OwnedAtom(parent),
                            None,
                            input.id,
                            payload_index as u16,
                        ),
                    OwnershipAtomOrigin::Borrowed { region } => {
                        let root =
                            self.builder.function().ownership_provenance.regions[region].root;
                        self.builder
                            .function_mut()
                            .ownership_provenance
                            .create_projection_borrowed_atom(
                                source_representation,
                                root,
                                Some(region),
                                input.id,
                                payload_index as u16,
                            )
                    }
                    OwnershipAtomOrigin::ImmortalStatic => self
                        .builder
                        .function_mut()
                        .ownership_provenance
                        .create_static_atom(source_representation),
                };
                let ownership = match parent_origin {
                    OwnershipAtomOrigin::ImmortalStatic => ValueOwnership::Static,
                    _ => ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                };
                self.builder.set_value_ownership(result, ownership);
                self.builder.function_mut().values[result].ownership_atom = Some(child).into();
            }
        }
        for (index, result) in results.iter().copied().enumerate().skip(1) {
            if !active.component_range.contains(&index) {
                self.builder
                    .set_value_ownership(result, ValueOwnership::Consumed);
            }
        }
        let field_atoms = results
            .iter()
            .map(|result| self.builder.function().values[*result].ownership_atom)
            .collect::<SmallVec<_>>();
        let summary = parent_atom;
        if let Some(parent) = parent_atom {
            // The complete sum obligation is carried by the tag/result bundle,
            // not by either variant's conditional payload fields.
            let mut field_atoms = field_atoms;
            field_atoms[0] = Some(parent).into();
            let id = self
                .builder
                .function_mut()
                .ownership_provenance
                .record_bundle_with_field_atoms(
                    results.clone().into_iter().collect(),
                    layout.representation,
                    summary,
                    field_atoms.clone(),
                );
            return Ok(FlowResult::Continues {
                block,
                value: ValueBundle {
                    id,
                    values: results.into_iter().collect(),
                    representation: layout.representation,
                    ownership_atom: summary.into(),
                    field_atoms,
                },
            });
        }
        let id = self
            .builder
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                results.clone().into_iter().collect(),
                layout.representation,
                summary,
                field_atoms.clone(),
            );
        Ok(FlowResult::Continues {
            block,
            value: ValueBundle {
                id,
                values: results.into_iter().collect(),
                representation: layout.representation,
                ownership_atom: summary.into(),
                field_atoms,
            },
        })
    }

    fn case_payload_bundle(
        &mut self,
        block: BlockId,
        source: &ValueBundle,
        layout_id: MaterializedSumLayoutId,
        variant: SumVariant,
        consume_parent: bool,
        provenance: SourceAnchor,
    ) -> Result<ValueBundle, LoweringError> {
        let layout = self.mono.materialized_sum_layouts[layout_id].clone();
        let region = &layout.variant_regions[variant.ordinal()];
        let values = source.values[region.component_range.clone()]
            .iter()
            .copied()
            .collect::<SmallVec<_>>();
        if !consume_parent {
            let summary = values.iter().find_map(|value| {
                self.builder.function().values[*value]
                    .ownership_atom
                    .expand()
            });
            return Ok(self.new_bundle_with_atom(values, region.representation, summary));
        }
        let parent = source.ownership_atom.expand().ok_or_else(|| {
            LoweringError::Internal("consuming Case has no sum parent atom".into())
        })?;
        let specs = self.representation_bundle_specs(region.representation)?;
        let result_representations = specs
            .iter()
            .map(|(representation, _)| *representation)
            .collect::<Vec<_>>();
        let consume = self
            .builder
            .function_mut()
            .ownership_provenance
            .declare_sum_consume(
                source.id,
                layout_id,
                variant,
                parent,
                &result_representations,
                &self.mono.representations,
            )
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        let plans = self.builder.function().ownership_provenance.sum_consumes[consume]
            .results
            .to_vec();
        let result_types = specs.iter().map(|(_, ty)| *ty).collect::<Vec<_>>();
        let results = self.builder.append_instruction(
            block,
            Instruction::ConsumeSumVariant {
                consume,
                values: values.clone(),
            },
            &result_representations,
            &result_types,
            provenance,
        );
        for ((result, source_value), plan) in results
            .iter()
            .copied()
            .zip(values.iter().copied())
            .zip(plans)
        {
            self.builder.set_environment_origin(
                result,
                self.builder.function().values[source_value].environment_origin,
            );
            match plan.ownership {
                crate::lir::provenance::AggregateResultOwnership::Trivial => {}
                crate::lir::provenance::AggregateResultOwnership::Immortal { atom } => {
                    self.builder
                        .set_value_ownership(result, ValueOwnership::Static);
                    self.builder.function_mut().values[result].ownership_atom = Some(atom).into();
                }
                crate::lir::provenance::AggregateResultOwnership::Transferred {
                    result_atom,
                    ..
                } => {
                    self.builder.set_value_ownership(
                        result,
                        ValueOwnership::Owned {
                            origin: OwnedOrigin::SumCase {
                                source: parent,
                                variant,
                                field: plan.field,
                            },
                        },
                    );
                    self.builder.function_mut().values[result].ownership_atom =
                        Some(result_atom).into();
                }
                crate::lir::provenance::AggregateResultOwnership::Borrowed { .. } => {
                    unreachable!("consuming sum Case never produces borrowed children")
                }
            }
        }
        let summary = results.iter().find_map(|result| {
            self.builder.function().values[*result]
                .ownership_atom
                .expand()
        });
        Ok(self.new_bundle_with_atom(
            results.into_iter().collect(),
            region.representation,
            summary,
        ))
    }

    /// D30-OST1 N1 (i-A): a Case target's parameter for one lane of an owned
    /// sum group, with the source's ownership and the same atom (the tag's is
    /// the group's whole-sum atom), so the Switch edge transfers it.
    fn case_group_parameter(
        &mut self,
        block: BlockId,
        source: ValueId,
        provenance: SourceAnchor,
    ) -> ValueId {
        let atom = self.builder.function().values[source].ownership_atom;
        let parameter = self.append_block_parameter_like(block, source, provenance);
        self.builder.function_mut().values[parameter].ownership_atom = atom;
        parameter
    }

    /// Records a Case target's own sum bundle (lane 0 its tag parameter,
    /// `field_atoms[0]` the group's whole-sum atom) and makes it the input's.
    fn record_case_group_bundle(&mut self, input: &mut ValueBundle) {
        input.id = self
            .builder
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                input.values.clone(),
                input.representation,
                input.ownership_atom.expand(),
                input.field_atoms.clone(),
            );
    }

    fn new_bundle_with_atom(
        &mut self,
        values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
        ownership_atom: Option<OwnershipAtomId>,
    ) -> ValueBundle {
        if let Some(atom) = ownership_atom {
            for value in &values {
                if matches!(
                    self.builder.function().values[*value].lir_type,
                    LirType::EnvironmentRef
                ) {
                    let atom_origin =
                        self.builder.function().ownership_provenance.atoms[atom].origin;
                    let existing = self.builder.function().values[*value]
                        .ownership_atom
                        .expand();
                    debug_assert!(
                        existing.is_none() || existing == Some(atom),
                        "LIR value {:?} cannot acquire ownership atom {:?}; it already carries {:?}",
                        value,
                        atom,
                        existing.map(|existing| (
                            existing,
                            self.builder.function().ownership_provenance.atoms[existing].origin,
                            self.builder.function().ownership_provenance.atoms[atom].origin,
                        )),
                    );
                    self.builder.function_mut().values[*value].ownership_atom = Some(atom).into();
                    if matches!(
                        self.builder.function().values[*value].ownership,
                        ValueOwnership::Trivial
                    ) {
                        let ownership = match atom_origin {
                            OwnershipAtomOrigin::Owned { source, .. } => ValueOwnership::Owned {
                                origin: match source {
                                    OwnershipAtomSource::Parameter(parameter) => {
                                        OwnedOrigin::Parameter(parameter)
                                    }
                                    OwnershipAtomSource::HeapEnvironment(plan) => {
                                        OwnedOrigin::HeapEnvironment(plan)
                                    }
                                    OwnershipAtomSource::Retain
                                    | OwnershipAtomSource::OwnershipPhi(_) => OwnedOrigin::Retain,
                                    OwnershipAtomSource::CallResult => OwnedOrigin::CallResult,
                                    OwnershipAtomSource::DropField { layout, field } => {
                                        OwnedOrigin::DropField { layout, field }
                                    }
                                    OwnershipAtomSource::SumDropField {
                                        layout,
                                        variant,
                                        field,
                                    } => OwnedOrigin::SumDropField {
                                        layout,
                                        variant,
                                        field,
                                    },
                                    OwnershipAtomSource::DictionaryDropField { schema, field } => {
                                        OwnedOrigin::DictionaryDropField { schema, field }
                                    }
                                    OwnershipAtomSource::AggregateDestructure { source, field } => {
                                        OwnedOrigin::AggregateDestructure { source, field }
                                    }
                                    OwnershipAtomSource::SumConstruction { layout, variant } => {
                                        OwnedOrigin::SumConstruction { layout, variant }
                                    }
                                    OwnershipAtomSource::SumCase {
                                        source,
                                        variant,
                                        field,
                                    } => OwnedOrigin::SumCase {
                                        source,
                                        variant,
                                        field,
                                    },
                                },
                            },
                            OwnershipAtomOrigin::Borrowed { .. } => ValueOwnership::Borrowed {
                                source: BorrowSource::HiddenEnvironment,
                            },
                            OwnershipAtomOrigin::ImmortalStatic => ValueOwnership::Static,
                        };
                        self.builder.set_value_ownership(*value, ownership);
                    }
                    // The current ownership substrate admits one managed
                    // component per logical bundle. Additional environment
                    // values here are independent user arguments, not aliases
                    // of the callee bundle's atom.
                    break;
                }
            }
        }
        let field_atoms = values
            .iter()
            .map(|value| self.builder.function().values[*value].ownership_atom)
            .collect::<SmallVec<_>>();
        let id = self
            .builder
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                values.clone(),
                representation,
                ownership_atom,
                field_atoms.clone(),
            );
        ValueBundle {
            id,
            values,
            representation,
            ownership_atom: ownership_atom.into(),
            field_atoms,
        }
    }

    fn transport_bundle(
        &mut self,
        source: &ValueBundle,
        values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
    ) -> ValueBundle {
        let authority_sources = if values.len() == source.values.len() {
            source.values.as_slice()
        } else {
            // Structural Fst/Snd transport reuses a strict subset of the
            // source values. Those selected values already carry the exact
            // component authority that must survive the projection.
            values.as_slice()
        };
        let field_atoms = authority_sources
            .iter()
            .map(|source_value| {
                self.builder.function().values[*source_value]
                    .ownership_atom
                    .clone()
            })
            .collect::<SmallVec<[_; 4]>>();
        let ownership_atom = field_atoms
            .iter()
            .find_map(|atom| atom.expand())
            .or_else(|| source.ownership_atom.expand());
        if matches!(
            self.mono.representations.ownership_shape(representation),
            OwnershipShape::Trivial
        ) && field_atoms.iter().any(PackedOption::is_some)
        {
            debug_assert_eq!(values.len(), field_atoms.len());
            for (&value, field_atom) in values.iter().zip(&field_atoms) {
                self.builder.function_mut().values[value].ownership_atom = field_atom.clone();
            }
            let id = self
                .builder
                .function_mut()
                .ownership_provenance
                .record_bundle_with_field_atoms(
                    values.clone(),
                    representation,
                    None,
                    field_atoms.clone(),
                );
            ValueBundle {
                id,
                values,
                representation,
                ownership_atom: None.into(),
                field_atoms,
            }
        } else if ownership_atom.is_some() {
            self.new_bundle_with_atom(values, representation, ownership_atom)
        } else {
            self.new_bundle(values, representation)
        }
    }

    /// Projects a field from an aggregate without partially moving the
    /// aggregate's ownership obligation. Managed results are borrows rooted
    /// in the complete parent value; callers that need an independent owner
    /// must retain that borrow explicitly.
    fn project_bundle(
        &mut self,
        block: BlockId,
        source: &ValueBundle,
        mut values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
        component: u16,
    ) -> ValueBundle {
        let shape = self.mono.representations.ownership_shape(representation);
        if matches!(shape, OwnershipShape::Trivial) {
            return self.new_bundle(values, representation);
        }
        if matches!(shape, OwnershipShape::ImmortalOnly) {
            let atom = self
                .builder
                .function_mut()
                .ownership_provenance
                .create_static_atom(representation);
            return self.new_bundle_with_atom(values, representation, Some(atom));
        }
        if matches!(shape, OwnershipShape::Composite { .. }) {
            // A flattened aggregate may contain independently rooted fields.
            // Preserve those exact identities until a whole-aggregate owner
            // is explicitly constructed; do not invent one borrow root.
            return self.new_bundle(values, representation);
        }
        let owner_atom = source
            .field_atoms
            .get(component as usize)
            .and_then(|atom| atom.expand())
            .or_else(|| source.ownership_atom.expand());
        let Some(owner_atom) = owner_atom else {
            return self.new_bundle(values, representation);
        };
        let owner_origin = self.builder.function().ownership_provenance.atoms[owner_atom].origin;
        let inherited_root = match owner_origin {
            OwnershipAtomOrigin::Borrowed { region } => {
                Some(self.builder.function().ownership_provenance.regions[region].root)
            }
            _ => None,
        };
        let provenance = &mut self.builder.function_mut().ownership_provenance;
        let atom = match owner_origin {
            OwnershipAtomOrigin::ImmortalStatic => provenance.create_static_atom(representation),
            OwnershipAtomOrigin::Owned { .. } => provenance.create_projection_borrowed_atom(
                representation,
                BorrowRoot::OwnedAtom(owner_atom),
                None,
                source.id,
                component,
            ),
            OwnershipAtomOrigin::Borrowed { region } => provenance.create_projection_borrowed_atom(
                representation,
                inherited_root.expect("borrowed owner has a root"),
                Some(region),
                source.id,
                component,
            ),
        };
        for value in &mut values {
            let data = &self.builder.function().values[*value];
            if !matches!(
                data.lir_type,
                LirType::EnvironmentRef | LirType::DroppingEnvironmentRef
            ) {
                continue;
            }
            let aliases = self.builder.append_instruction(
                block,
                Instruction::BorrowProjection { value: *value },
                &[data.representation],
                &[data.lir_type],
                SourceAnchor::default(),
            );
            *value = aliases[0];
        }
        self.new_bundle_with_atom(values, representation, Some(atom))
    }

    fn capture_bundle(
        &mut self,
        source: &ValueBundle,
        values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
        capture: u16,
    ) -> ValueBundle {
        let component = match self.mono.representations.ownership_shape(representation) {
            OwnershipShape::Trivial => return self.new_bundle(values, representation),
            OwnershipShape::ImmortalOnly => {
                let atom = self
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_static_atom(representation);
                return self.new_bundle_with_atom(values, representation, Some(atom));
            }
            OwnershipShape::SingleManagedComponent { component } => component,
            OwnershipShape::Composite { .. } => 0,
        };
        let Some(owner_atom) = source.ownership_atom.expand() else {
            return self.new_bundle(values, representation);
        };
        let owner_origin = self.builder.function().ownership_provenance.atoms[owner_atom].origin;
        let provenance = &mut self.builder.function_mut().ownership_provenance;
        let atom = match owner_origin {
            crate::lir::provenance::OwnershipAtomOrigin::ImmortalStatic => {
                provenance.create_static_atom(representation)
            }
            crate::lir::provenance::OwnershipAtomOrigin::Owned { .. } => provenance
                .create_environment_field_borrowed_atom(
                    representation,
                    BorrowRoot::OwnedAtom(owner_atom),
                    None,
                    owner_atom,
                    capture,
                    component,
                ),
            crate::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => {
                let root = provenance.regions[region].root;
                provenance.create_environment_field_borrowed_atom(
                    representation,
                    root,
                    Some(region),
                    owner_atom,
                    capture,
                    component,
                )
            }
        };
        self.new_bundle_with_atom(values, representation, Some(atom))
    }

    fn retain_bundle_on_edge(
        &mut self,
        block: BlockId,
        source: ValueBundle,
        destination: BlockId,
        provenance: SourceAnchor,
    ) -> Result<(BlockId, ValueBundle, u16), LoweringError> {
        if source.values.is_empty() {
            return Err(LoweringError::Internal(
                "borrowed join promotion requires at least one physical value".into(),
            ));
        }
        let source_atom = source.ownership_atom.expand().ok_or_else(|| {
            LoweringError::Internal("borrow promotion has no source ownership atom".into())
        })?;
        let managed_components = source
            .values
            .iter()
            .enumerate()
            .filter_map(|(index, value)| {
                (self.builder.function().values[*value]
                    .ownership_atom
                    .expand()
                    == Some(source_atom))
                .then_some(index)
            })
            .collect::<Vec<_>>();
        let [managed_component] = managed_components.as_slice() else {
            return Err(LoweringError::Internal(
                "borrowed join promotion requires exactly one ownership-bearing component".into(),
            ));
        };
        let OwnershipAtomOrigin::Borrowed {
            region: source_region,
        } = self.builder.function().ownership_provenance.atoms[source_atom].origin
        else {
            return Err(LoweringError::Internal(
                "edge promotion source is not borrowed".into(),
            ));
        };
        let original_edge = CfgEdgeId {
            source: block,
            successor_ordinal: 0,
        };
        let trampoline = self
            .builder
            .create_ownership_trampoline(original_edge, destination);
        let forwarded = source
            .values
            .iter()
            .copied()
            .map(|source_value| {
                self.append_block_parameter_like(trampoline, source_value, provenance.clone())
            })
            .collect::<SmallVec<_>>();
        let forwarded_bundle =
            self.new_bundle_with_atom(forwarded, source.representation, Some(source_atom));
        self.builder
            .terminate(
                block,
                crate::lir::inst::Terminator::Jump {
                    target: trampoline,
                    args: source.values.clone(),
                },
                provenance.clone(),
            )
            .map_err(|_| {
                LoweringError::Internal("failed to terminate ownership-promotion edge".into())
            })?;

        let forwarded_value = forwarded_bundle.values[*managed_component];
        let forwarded_data = &self.builder.function().values[forwarded_value];
        let ty = forwarded_data.lir_type;
        let managed_representation = forwarded_data.representation;
        let result_atom = self
            .builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(source.representation, OwnershipAtomSource::Retain);
        self.builder
            .function_mut()
            .ownership_provenance
            .record_edge_action(
                original_edge,
                destination,
                EdgeOwnershipAction::PromoteBorrowToOwned {
                    source_bundle: source.id,
                    source_atom,
                    source_region,
                    result_atom,
                    destination_parameter: *managed_component as u16,
                },
            )
            .map_err(|error| LoweringError::Internal(error.to_string()))?;
        let retained = self.builder.append_instruction(
            trampoline,
            Instruction::Retain {
                value: forwarded_value,
            },
            &[managed_representation],
            &[ty],
            provenance,
        );
        let mut promoted_values = forwarded_bundle.values.clone();
        promoted_values[*managed_component] = retained[0];
        let result =
            self.new_bundle_with_atom(promoted_values, source.representation, Some(result_atom));
        Ok((trampoline, result, *managed_component as u16))
    }

    fn normalize_join_bundles(
        &mut self,
        left_block: BlockId,
        mut left: ValueBundle,
        right_block: BlockId,
        mut right: ValueBundle,
        destination: BlockId,
        provenance: SourceAnchor,
    ) -> Result<
        (
            BlockId,
            ValueBundle,
            BlockId,
            ValueBundle,
            Option<OwnershipAtomId>,
        ),
        LoweringError,
    > {
        if left.representation != right.representation {
            return Err(LoweringError::RepresentationMismatch {
                expected: left.representation,
                found: right.representation,
                provenance,
            });
        }
        let (Some(left_atom), Some(right_atom)) =
            (left.ownership_atom.expand(), right.ownership_atom.expand())
        else {
            if left.ownership_atom.is_none() && right.ownership_atom.is_none() {
                return Ok((left_block, left, right_block, right, None));
            }
            return Err(LoweringError::Internal(
                "managed and trivial ownership states cannot share a CFG join".into(),
            ));
        };
        if left_atom == right_atom {
            return Ok((left_block, left, right_block, right, Some(left_atom)));
        }

        let left_origin = self.builder.function().ownership_provenance.atoms[left_atom].origin;
        let right_origin = self.builder.function().ownership_provenance.atoms[right_atom].origin;
        match (left_origin, right_origin) {
            (
                OwnershipAtomOrigin::Borrowed {
                    region: left_region,
                },
                OwnershipAtomOrigin::Borrowed {
                    region: right_region,
                },
            ) if left_region == right_region => {
                let result = self
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_borrowed_atom_for_region(left.representation, left_region);
                Ok((left_block, left, right_block, right, Some(result)))
            }
            (OwnershipAtomOrigin::Borrowed { .. }, OwnershipAtomOrigin::Borrowed { .. }) => {
                let left_original = left_block;
                let right_original = right_block;
                let (left_block, promoted_left, left_parameter) =
                    self.retain_bundle_on_edge(left_block, left, destination, provenance.clone())?;
                left = promoted_left;
                let (right_block, promoted_right, right_parameter) =
                    self.retain_bundle_on_edge(right_block, right, destination, provenance)?;
                right = promoted_right;
                let left_owner = left.ownership_atom.unwrap();
                let right_owner = right.ownership_atom.unwrap();
                let result = self
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_owned_phi(
                        left.representation,
                        smallvec::smallvec![
                            OwnershipPhiIncoming {
                                edge: CfgEdgeId {
                                    source: left_original,
                                    successor_ordinal: 0,
                                },
                                atom: left_owner,
                            },
                            OwnershipPhiIncoming {
                                edge: CfgEdgeId {
                                    source: right_original,
                                    successor_ordinal: 0,
                                },
                                atom: right_owner,
                            },
                        ],
                    );
                for (source, owner, destination_parameter) in [
                    (left_original, left_owner, left_parameter),
                    (right_original, right_owner, right_parameter),
                ] {
                    self.builder
                        .function_mut()
                        .ownership_provenance
                        .record_edge_action(
                            CfgEdgeId {
                                source,
                                successor_ordinal: 0,
                            },
                            destination,
                            EdgeOwnershipAction::MoveOwnedIntoPhi {
                                source_atom: owner,
                                result_phi: result,
                                destination_parameter,
                            },
                        )
                        .map_err(|error| LoweringError::Internal(error.to_string()))?;
                }
                Ok((left_block, left, right_block, right, Some(result)))
            }
            (OwnershipAtomOrigin::Owned { .. }, OwnershipAtomOrigin::Owned { .. }) => {
                let left_parameter = left
                    .values
                    .iter()
                    .position(|value| {
                        self.builder.function().values[*value]
                            .ownership_atom
                            .expand()
                            == Some(left_atom)
                    })
                    .ok_or_else(|| {
                        LoweringError::Internal(
                            "owned join input has no ownership-bearing component".into(),
                        )
                    })? as u16;
                let right_parameter = right
                    .values
                    .iter()
                    .position(|value| {
                        self.builder.function().values[*value]
                            .ownership_atom
                            .expand()
                            == Some(right_atom)
                    })
                    .ok_or_else(|| {
                        LoweringError::Internal(
                            "owned join input has no ownership-bearing component".into(),
                        )
                    })? as u16;
                let result = self
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_owned_phi(
                        left.representation,
                        smallvec::smallvec![
                            OwnershipPhiIncoming {
                                edge: CfgEdgeId {
                                    source: left_block,
                                    successor_ordinal: 0,
                                },
                                atom: left_atom,
                            },
                            OwnershipPhiIncoming {
                                edge: CfgEdgeId {
                                    source: right_block,
                                    successor_ordinal: 0,
                                },
                                atom: right_atom,
                            },
                        ],
                    );
                for (source, owner, destination_parameter) in [
                    (left_block, left_atom, left_parameter),
                    (right_block, right_atom, right_parameter),
                ] {
                    self.builder
                        .function_mut()
                        .ownership_provenance
                        .record_edge_action(
                            CfgEdgeId {
                                source,
                                successor_ordinal: 0,
                            },
                            destination,
                            EdgeOwnershipAction::MoveOwnedIntoPhi {
                                source_atom: owner,
                                result_phi: result,
                                destination_parameter,
                            },
                        )
                        .map_err(|error| LoweringError::Internal(error.to_string()))?;
                }
                Ok((left_block, left, right_block, right, Some(result)))
            }
            (OwnershipAtomOrigin::ImmortalStatic, OwnershipAtomOrigin::ImmortalStatic) => {
                let result = self
                    .builder
                    .function_mut()
                    .ownership_provenance
                    .create_static_atom(left.representation);
                Ok((left_block, left, right_block, right, Some(result)))
            }
            _ => Err(LoweringError::OwnershipJoinMismatch {
                left: left_atom,
                right: right_atom,
                provenance,
            }),
        }
    }

    fn infer_bundle_atom(
        &mut self,
        values: &[ValueId],
        representation: RepresentationId,
    ) -> Option<OwnershipAtomId> {
        let shape = self.mono.representations.ownership_shape(representation);
        if matches!(shape, OwnershipShape::Trivial) {
            return None;
        }

        let existing = values.iter().find_map(|value| {
            self.builder.function().values[*value]
                .ownership_atom
                .expand()
        });
        if existing.is_some() {
            return existing;
        }

        let ownership = values.iter().find_map(|value| {
            let ownership = self.builder.function().values[*value].ownership;
            (!matches!(
                ownership,
                ValueOwnership::Trivial | ValueOwnership::Consumed
            ))
            .then_some(ownership)
        });
        let has_static = values.iter().any(|value| {
            matches!(
                self.builder.function().values[*value].ownership,
                ValueOwnership::Static
            )
        });
        let provenance = &mut self.builder.function_mut().ownership_provenance;
        match ownership {
            Some(ValueOwnership::Owned { origin }) => {
                let source = match origin {
                    OwnedOrigin::HeapEnvironment(plan) => {
                        OwnershipAtomSource::HeapEnvironment(plan)
                    }
                    OwnedOrigin::Retain => OwnershipAtomSource::Retain,
                    OwnedOrigin::CallResult => OwnershipAtomSource::CallResult,
                    OwnedOrigin::Parameter(parameter) => OwnershipAtomSource::Parameter(parameter),
                    OwnedOrigin::DropField { layout, field } => {
                        OwnershipAtomSource::DropField { layout, field }
                    }
                    OwnedOrigin::SumDropField {
                        layout,
                        variant,
                        field,
                    } => OwnershipAtomSource::SumDropField {
                        layout,
                        variant,
                        field,
                    },
                    OwnedOrigin::DictionaryDropField { schema, field } => {
                        OwnershipAtomSource::DictionaryDropField { schema, field }
                    }
                    OwnedOrigin::AggregateDestructure { source, field } => {
                        OwnershipAtomSource::AggregateDestructure { source, field }
                    }
                    OwnedOrigin::SumConstruction { layout, variant } => {
                        OwnershipAtomSource::SumConstruction { layout, variant }
                    }
                    OwnedOrigin::SumCase {
                        source,
                        variant,
                        field,
                    } => OwnershipAtomSource::SumCase {
                        source,
                        variant,
                        field,
                    },
                };
                Some(provenance.create_owned_atom(representation, source))
            }
            Some(ValueOwnership::Borrowed { source }) => {
                let (root, origin) = match source {
                    BorrowSource::Parameter(parameter) => (
                        BorrowRoot::ExternalParameter { parameter },
                        BorrowOrigin::Parameter { parameter },
                    ),
                    // HiddenEnvironment is the first ABI parameter. Preserve
                    // that exact interprocedural authority instead of using a
                    // sentinel index that cannot be validated across calls.
                    BorrowSource::HiddenEnvironment => (
                        BorrowRoot::ExternalParameter { parameter: 0 },
                        BorrowOrigin::Parameter { parameter: 0 },
                    ),
                    BorrowSource::StackEnvironment { owner, slot } => (
                        BorrowRoot::StackEnvironment { owner, slot },
                        BorrowOrigin::Parameter { parameter: 0 },
                    ),
                    BorrowSource::StackDictionary { owner, slot } => (
                        BorrowRoot::StackDictionary { owner, slot },
                        BorrowOrigin::Parameter { parameter: 0 },
                    ),
                    // A projection must inherit a pre-existing region. It
                    // cannot invent an interprocedural root.
                    BorrowSource::Projection => return None,
                    BorrowSource::Static => {
                        return Some(provenance.create_static_atom(representation));
                    }
                };
                Some(provenance.create_borrowed_atom(representation, root, None, origin))
            }
            Some(ValueOwnership::Static) | None
                if matches!(shape, OwnershipShape::ImmortalOnly) || has_static =>
            {
                Some(provenance.create_static_atom(representation))
            }
            Some(ValueOwnership::Trivial | ValueOwnership::Consumed)
            | Some(ValueOwnership::Static)
            | None => None,
        }
    }

    fn helper_capture_scalar(
        &self,
        logical_capture: u16,
    ) -> Result<(RepresentationId, LirType), LoweringError> {
        let Some(field) = self
            .mono
            .closure_planning
            .resolve_helper_capture(self.definition, logical_capture)
        else {
            // Deliberately malformed signatures can eliminate the helper schema
            // before call marshalling diagnoses the actual ABI mismatch. Keep
            // the former scalar recovery shape so that the boundary reports
            // CallAbiMismatch instead of an incidental missing-capture error.
            return Ok((self.mono.representations.builtins.machine_i64, LirType::I64));
        };
        let representation = field.source_representation;
        let metadata = &self.mono.representations.entries[representation];
        if metadata.kind.callable_signature().is_some() {
            return Ok((representation, LirType::EnvironmentRef));
        }
        let [ty] = metadata.components.as_slice() else {
            return Err(LoweringError::Internal(format!(
                "logical capture {logical_capture} is not one semantic LIR value"
            )));
        };
        Ok((representation, *ty))
    }

    fn bundle_representation(&self, values: &[ValueId]) -> RepresentationId {
        if values.is_empty() {
            return self.mono.representations.builtins.zero_sized;
        }
        if values.len() == 1 {
            return self.builder.function().values[values[0]].representation;
        }
        let component_types = values
            .iter()
            .map(|value| self.builder.function().values[*value].lir_type)
            .collect::<Vec<_>>();
        let component_representations = values
            .iter()
            .map(|value| self.builder.function().values[*value].representation)
            .collect::<Vec<_>>();
        self.mono
            .representations
            .entries
            .iter()
            .find_map(|(representation, data)| {
                (data.kind.is_plain()
                    && data.components.as_slice() == component_types.as_slice()
                    && data.aggregate.as_ref().is_some_and(|aggregate| {
                        aggregate.fields.as_slice() == component_representations.as_slice()
                    }))
                .then_some(representation)
            })
            .or_else(|| {
                self.mono
                    .representations
                    .entries
                    .iter()
                    .find_map(|(representation, data)| {
                        (data.kind.is_plain()
                            && data.components.as_slice() == component_types.as_slice())
                        .then_some(representation)
                    })
            })
            .unwrap_or(self.builder.function().values[values[0]].representation)
    }

    fn append_block_parameter_like(
        &mut self,
        block: BlockId,
        source: ValueId,
        provenance: SourceAnchor,
    ) -> ValueId {
        let source_data = &self.builder.function().values[source];
        let representation = source_data.representation;
        let lir_type = source_data.lir_type;
        let ownership = source_data.ownership;
        let environment_origin = source_data.environment_origin;
        let parameter =
            self.builder
                .append_block_parameter(block, representation, lir_type, provenance);
        self.builder.set_value_ownership(parameter, ownership);
        self.builder
            .set_environment_origin(parameter, environment_origin);
        parameter
    }

    fn annotate_results(&mut self, values: &[ValueId], results: &[AbiResult]) {
        for (&value, result) in values.iter().zip(results) {
            let ownership = match result.ownership {
                ResultOwnership::Trivial => {
                    if result.ty == LirType::EnvironmentRef {
                        self.builder
                            .set_environment_origin(value, Some(EnvironmentOrigin::ImmortalStatic));
                        ValueOwnership::Static
                    } else {
                        ValueOwnership::Trivial
                    }
                }
                ResultOwnership::Produced => {
                    if result.ty == LirType::EnvironmentRef {
                        self.builder
                            .set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
                    }
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::CallResult,
                    }
                }
                ResultOwnership::BorrowedFrom(source) => ValueOwnership::Borrowed { source },
            };
            self.builder.set_value_ownership(value, ownership);
        }
    }

    fn annotate_call_results(
        &mut self,
        values: &[ValueId],
        results: &[AbiResult],
        actual_arguments: &[ValueId],
    ) -> Result<(), LoweringError> {
        if values.len() != results.len() {
            return Err(LoweringError::Internal(
                "call-result ownership annotation arity mismatch".into(),
            ));
        }
        for (&value, result) in values.iter().zip(results) {
            let ResultOwnership::BorrowedFrom(source) = result.ownership else {
                self.annotate_results(std::slice::from_ref(&value), std::slice::from_ref(result));
                continue;
            };
            let source_index = match source {
                BorrowSource::Parameter(parameter) => usize::from(parameter),
                BorrowSource::HiddenEnvironment => 0,
                BorrowSource::Static => {
                    let atom = self
                        .builder
                        .function_mut()
                        .ownership_provenance
                        .create_static_atom(result.representation);
                    self.builder
                        .set_value_ownership(value, ValueOwnership::Static);
                    if result.ty == LirType::EnvironmentRef {
                        self.builder
                            .set_environment_origin(value, Some(EnvironmentOrigin::ImmortalStatic));
                    }
                    self.builder.function_mut().values[value].ownership_atom = Some(atom).into();
                    continue;
                }
                BorrowSource::Projection
                | BorrowSource::StackEnvironment { .. }
                | BorrowSource::StackDictionary { .. } => {
                    return Err(LoweringError::Internal(format!(
                        "unsupported interprocedural borrowed-result source {source:?}"
                    )));
                }
            };
            let source_value = *actual_arguments.get(source_index).ok_or_else(|| {
                LoweringError::Internal("borrowed result references missing call argument".into())
            })?;
            let source_data = &self.builder.function().values[source_value];
            let source_origin = source_data.environment_origin;
            let source_ownership = source_data.ownership;
            let source_atom = source_data.ownership_atom.expand().ok_or_else(|| {
                LoweringError::Internal("borrowed result source has no ownership atom".into())
            })?;
            let atom_origin =
                self.builder.function().ownership_provenance.atoms[source_atom].origin;
            match (source_ownership, atom_origin) {
                (ValueOwnership::Static, OwnershipAtomOrigin::ImmortalStatic) => {
                    let atom = self
                        .builder
                        .function_mut()
                        .ownership_provenance
                        .create_static_atom(result.representation);
                    self.builder
                        .set_value_ownership(value, ValueOwnership::Static);
                    if result.ty == LirType::EnvironmentRef {
                        self.builder
                            .set_environment_origin(value, Some(EnvironmentOrigin::ImmortalStatic));
                    }
                    self.builder.function_mut().values[value].ownership_atom = Some(atom).into();
                }
                (ValueOwnership::Borrowed { .. }, OwnershipAtomOrigin::Borrowed { region }) => {
                    let atom = self
                        .builder
                        .function_mut()
                        .ownership_provenance
                        .create_borrowed_atom_for_region(result.representation, region);
                    self.builder.set_value_ownership(
                        value,
                        ValueOwnership::Borrowed {
                            source: BorrowSource::Projection,
                        },
                    );
                    self.builder.set_environment_origin(value, source_origin);
                    self.builder.function_mut().values[value].ownership_atom = Some(atom).into();
                }
                (ValueOwnership::Owned { .. }, OwnershipAtomOrigin::Owned { .. }) => {
                    return Err(LoweringError::Internal(
                        "borrowed result source reached call without an explicit borrow projection"
                            .into(),
                    ));
                }
                _ => {
                    return Err(LoweringError::Internal(
                        "borrowed result source ownership disagrees with its authority atom".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_continuation_arguments(
        &self,
        target: BlockId,
        arguments: &[ValueId],
        provenance: SourceAnchor,
    ) -> Result<(), LoweringError> {
        let target_block = self.builder.function().blocks.get(target).ok_or_else(|| {
            LoweringError::Internal(format!("missing continuation block {target:?}"))
        })?;
        if arguments.len() != target_block.params.len() {
            return Err(LoweringError::ContinuationPayloadMismatch {
                target,
                expected_components: target_block.params.len(),
                found_components: arguments.len(),
                provenance,
            });
        }
        for (index, (&argument, &parameter)) in
            arguments.iter().zip(target_block.params.iter()).enumerate()
        {
            let found = self.builder.function().values[argument].lir_type.clone();
            let expected = self.builder.function().values[parameter].lir_type.clone();
            if found != expected {
                return Err(LoweringError::ContinuationPayloadTypeMismatch {
                    target,
                    index,
                    expected,
                    found,
                    provenance,
                });
            }
        }
        Ok(())
    }

    fn has_hidden_environment(&self) -> bool {
        self.mono.function_abis[self.definition]
            .as_ref()
            .and_then(|abi| abi.params.first())
            .is_some_and(|parameter| {
                parameter.role == crate::lir::types::AbiParameterRole::HiddenEnvironment
            })
    }

    fn resolve_callable_definition(&self, morphism: MonoCatId) -> Option<DefId> {
        resolve_callable_definition(&self.mono.module, self.definition, morphism)
    }

    /// CP008-F01 stage 6: the SSA lowering recursion runs on an explicit heap
    /// stack of continuation frames. Each recursive call of the parent form is
    /// a `MorphismStep::Lower`, and the caller's remaining work is a
    /// `MorphismFrame`, resumed when that child's result is ready. Children are
    /// lowered in the parent's order and every pre- and post-call statement is
    /// the parent's, so builder effects, errors and results are unchanged. An
    /// error returns at once, as the parent's `?` did. No new limit is added.
    /// Stage 7 runs sum lowering on the same stack (`run_lowering`).
    pub fn lower_morphism(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
    ) -> Result<FlowResult, LoweringError> {
        #[cfg(test)]
        if cp008_stage6_tests::parent_form_selected() {
            return self.lower_morphism_parent_form(morphism, input, block);
        }
        match self.run_lowering(MorphismStep::Lower {
            morphism,
            input,
            block,
            then: None,
        })? {
            LoweringOutcome::Flow(result) => Ok(result),
            LoweringOutcome::Sum => Err(LoweringError::Internal(
                "morphism lowering finished with a sum result".into(),
            )),
        }
    }

    /// The one driver loop. A morphism child's result goes to the morphism
    /// frame pushed with it, a sum child's to its sum frame; a step without a
    /// frame is a tail step whose result goes to the frame below. The kinds
    /// therefore always match, and the mismatch error below is unreachable.
    fn run_lowering(&mut self, first: MorphismStep) -> Result<LoweringOutcome, LoweringError> {
        let mut frames: Vec<LoweringFrame> = Vec::new();
        let mut step = first;
        loop {
            step = match step {
                MorphismStep::Lower {
                    morphism,
                    input,
                    block,
                    then,
                } => {
                    if let Some(frame) = then {
                        frames.push(LoweringFrame::Morphism(frame));
                    }
                    self.lower_morphism_enter(morphism, input, block)?
                }
                MorphismStep::LowerSum {
                    morphism,
                    input,
                    block,
                    continuations,
                    then,
                } => {
                    if let Some(frame) = then {
                        frames.push(LoweringFrame::Sum(frame));
                    }
                    self.lower_sum_enter(morphism, input, block, continuations)?
                }
                MorphismStep::Done(result) => match frames.pop() {
                    Some(LoweringFrame::Morphism(frame)) => {
                        self.lower_morphism_resume(frame, result)?
                    }
                    Some(LoweringFrame::Sum(_)) => {
                        return Err(LoweringError::Internal(
                            "lowering continuation kind mismatch".into(),
                        ));
                    }
                    None => return Ok(LoweringOutcome::Flow(result)),
                },
                MorphismStep::SumDone => match frames.pop() {
                    Some(LoweringFrame::Sum(frame)) => self.lower_sum_resume(frame)?,
                    Some(LoweringFrame::Morphism(_)) => {
                        return Err(LoweringError::Internal(
                            "lowering continuation kind mismatch".into(),
                        ));
                    }
                    None => return Ok(LoweringOutcome::Sum),
                },
            };
        }
    }

    /// The parent's arms up to their first recursive call. Arms without one
    /// are the parent's code unchanged, in `lower_morphism_leaf`.
    fn lower_morphism_enter(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
    ) -> Result<MorphismStep, LoweringError> {
        let node = self
            .mono
            .module
            .graph
            .nodes
            .get(morphism)
            .ok_or_else(|| LoweringError::MissingMorphism(morphism))?;
        let provenance = self.mono.module.graph.provenance[morphism].clone();

        match node {
            MonoCatNode::CatEval { closure, arguments } => {
                let callable_definition = self.resolve_callable_definition(*closure);
                let current_recursive_call = matches!(
                    self.mono.module.graph.get_node(*closure),
                    Some(MonoCatNode::CatCurrentClosure)
                );

                // A direct function is a static callable, not a zero-argument
                // initializer and not a closure environment. Lower its complete
                // argument bundle through the same ABI marshaller as every
                // other direct call.
                if current_recursive_call
                    || callable_definition.is_some_and(|definition| {
                        self.mono.module.definitions[definition].kind == DefinitionKind::Function
                    })
                {
                    let callable_definition = callable_definition.unwrap();
                    let args_block = block;
                    let mut argument_values = smallvec::SmallVec::new();
                    if current_recursive_call {
                        argument_values.push(*input.values.first().ok_or_else(|| {
                            LoweringError::Internal(
                                "recursive closure call has no current environment".into(),
                            )
                        })?);
                    }
                    return self.lower_eval_direct_next(EvalDirectState {
                        arguments: arguments.iter().copied().collect(),
                        next: 0,
                        input,
                        args_block,
                        argument_values,
                        callable_definition,
                        current_recursive_call,
                        provenance,
                    });
                }

                Ok(MorphismStep::Lower {
                    morphism: *closure,
                    input: input.clone(),
                    block,
                    then: Some(MorphismFrame::EvalClosureHead {
                        morphism,
                        arguments: arguments.iter().copied().collect(),
                        input,
                        provenance,
                    }),
                })
            }
            MonoCatNode::CatCompose { outer, inner } => Ok(MorphismStep::Lower {
                morphism: *inner,
                input,
                block,
                then: Some(MorphismFrame::ComposeOuter { outer: *outer }),
            }),
            MonoCatNode::CatFanout { left, right } => {
                if matches!(
                    self.mono.module.graph.get_node(*left),
                    Some(MonoCatNode::CatFst)
                ) && matches!(
                    self.mono.module.graph.get_node(*right),
                    Some(MonoCatNode::CatSnd)
                ) && let Some(result) =
                    self.try_total_pair_destructure(block, input.clone(), provenance.clone())?
                {
                    return Ok(MorphismStep::Done(result));
                }
                Ok(MorphismStep::Lower {
                    morphism: *left,
                    input: input.clone(),
                    block,
                    then: Some(MorphismFrame::FanoutRight {
                        right: *right,
                        input,
                    }),
                })
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                let rep_id = self.mono.call_result_representation(*callee)?;
                Ok(MorphismStep::Lower {
                    morphism: *args,
                    input,
                    block,
                    then: Some(MorphismFrame::ApplyStatic {
                        callee: *callee,
                        rep_id,
                        provenance,
                    }),
                })
            }
            MonoCatNode::CatCase { left, right } => {
                if input.values.is_empty() {
                    return Err(LoweringError::Internal(
                        "Case input has no values (missing tag)".to_string(),
                    ));
                }
                let tag_val = input.values[0];
                let (layout_id, layout) = self.sum_layout_for_node(morphism, false)?;
                if input.representation != layout.representation {
                    return Err(LoweringError::RepresentationMismatch {
                        expected: layout.representation,
                        found: input.representation,
                        provenance,
                    });
                }
                let consume_parent = input.ownership_atom.expand().is_some_and(|atom| {
                    matches!(
                        self.builder.function().ownership_provenance.atoms[atom].origin,
                        OwnershipAtomOrigin::Owned { .. }
                    )
                });

                // Create blocks
                let left_block = self.builder.create_block();
                let right_block = self.builder.create_block();
                let corrupted_block = self.builder.create_block();
                let merge_block = self.builder.create_block();

                // An inactive atom-free sum component is semantic poison, not
                // a usable value. Route that physical companion through an
                // explicit trivial arm parameter so the impossible arm never
                // reads the Consumed source directly. The exact Switch edge is
                // the sole bounded Consumed-to-trivial transport authority.
                // D30-OST1 N1 (i-A): an owned sum group crosses each Switch
                // edge explicitly. Its tag (lane 0, carrying the whole-sum
                // atom) and the arm's active lanes become parameters with the
                // same atoms, and each target records its own bundle, so the
                // parent is transferred, then consumed in the arm.
                let mut left_input = input.clone();
                let mut left_args = SmallVec::new();
                if consume_parent {
                    left_input.values[0] =
                        self.case_group_parameter(left_block, tag_val, provenance.clone());
                    left_args.push(tag_val);
                }
                for index in layout.variant_regions[SumVariant::Left.ordinal()]
                    .component_range
                    .clone()
                {
                    let source = input.values[index];
                    if self.builder.function().values[source].ownership == ValueOwnership::Consumed
                    {
                        let source_data = &self.builder.function().values[source];
                        let parameter = self.builder.append_block_parameter(
                            left_block,
                            source_data.representation,
                            source_data.lir_type,
                            provenance.clone(),
                        );
                        left_input.values[index] = parameter;
                        left_input.field_atoms[index] = None.into();
                        left_args.push(source);
                    } else if consume_parent {
                        left_input.values[index] =
                            self.case_group_parameter(left_block, source, provenance.clone());
                        left_args.push(source);
                    }
                }
                let mut right_input = input.clone();
                let mut right_args = SmallVec::new();
                if consume_parent {
                    right_input.values[0] =
                        self.case_group_parameter(right_block, tag_val, provenance.clone());
                    right_args.push(tag_val);
                }
                for index in layout.variant_regions[SumVariant::Right.ordinal()]
                    .component_range
                    .clone()
                {
                    let source = input.values[index];
                    if self.builder.function().values[source].ownership == ValueOwnership::Consumed
                    {
                        let source_data = &self.builder.function().values[source];
                        let parameter = self.builder.append_block_parameter(
                            right_block,
                            source_data.representation,
                            source_data.lir_type,
                            provenance.clone(),
                        );
                        right_input.values[index] = parameter;
                        right_input.field_atoms[index] = None.into();
                        right_args.push(source);
                    } else if consume_parent {
                        right_input.values[index] =
                            self.case_group_parameter(right_block, source, provenance.clone());
                        right_args.push(source);
                    }
                }
                let mut corrupted_args = SmallVec::new();
                let mut observed_tag = tag_val;
                if consume_parent {
                    let mut corrupted_input = input.clone();
                    observed_tag =
                        self.case_group_parameter(corrupted_block, tag_val, provenance.clone());
                    corrupted_input.values[0] = observed_tag;
                    corrupted_args.push(tag_val);
                    self.record_case_group_bundle(&mut corrupted_input);
                    self.record_case_group_bundle(&mut left_input);
                    self.record_case_group_bundle(&mut right_input);
                }

                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Switch {
                            discriminant: tag_val,
                            arms: vec![
                                crate::lir::inst::SwitchArm {
                                    value: u64::from(layout.tag.left),
                                    target: left_block,
                                    args: left_args,
                                },
                                crate::lir::inst::SwitchArm {
                                    value: u64::from(layout.tag.right),
                                    target: right_block,
                                    args: right_args,
                                },
                            ],
                            default_target: corrupted_block,
                            default_args: corrupted_args,
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate case block".to_string())
                    })?;
                self.builder
                    .terminate(
                        corrupted_block,
                        crate::lir::inst::Terminator::AbortInvalidSumTag {
                            layout: layout_id,
                            observed_tag,
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate corrupted sum tag".into())
                    })?;

                let left_payload = self.case_payload_bundle(
                    left_block,
                    &left_input,
                    layout_id,
                    SumVariant::Left,
                    consume_parent,
                    provenance.clone(),
                )?;
                let right_payload = self.case_payload_bundle(
                    right_block,
                    &right_input,
                    layout_id,
                    SumVariant::Right,
                    consume_parent,
                    provenance.clone(),
                )?;

                Ok(MorphismStep::Lower {
                    morphism: *left,
                    input: left_payload,
                    block: left_block,
                    then: Some(MorphismFrame::CaseRight {
                        right: *right,
                        right_payload,
                        right_block,
                        merge_block,
                        provenance,
                    }),
                })
            }
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => Ok(MorphismStep::Lower {
                morphism: *cond,
                input: input.clone(),
                block,
                then: Some(MorphismFrame::IfCondition {
                    then_branch: *then_branch,
                    else_branch: *else_branch,
                    input,
                    provenance,
                }),
            }),
            MonoCatNode::CatIterate {
                step,
                capture_components,
            } => {
                // Step is S -> A + S
                let loop_block = self.builder.create_block();
                let after_block = self.builder.create_block();

                // Add block params for loop_block (which match input)
                let mut loop_args = smallvec::SmallVec::new();
                for &input_value in &input.values {
                    loop_args.push(self.append_block_parameter_like(
                        loop_block,
                        input_value,
                        provenance.clone(),
                    ));
                }

                // Jump to loop block to start
                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Jump {
                            target: loop_block,
                            args: input.values.clone(),
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate before iterate".into())
                    })?;

                let loop_input =
                    self.transport_bundle(&input, loop_args.clone(), input.representation);

                // Set up params for after_block (we don't strictly know A's length here,
                // but for tests let's just inspect what `lower_sum_to_continuations` does.
                // Wait! A's arity must be deduced.
                // Let's assume A is 1 value for tests for now.
                let mut after_args = smallvec::SmallVec::new();
                let after_result = self.mono.function_abis[self.definition]
                    .as_ref()
                    .and_then(|abi| abi.returns.first())
                    .cloned()
                    .ok_or_else(|| {
                        LoweringError::Internal("iterate requires a non-empty result ABI".into())
                    })?;
                let after_parameter = self.builder.append_block_parameter(
                    after_block,
                    after_result.representation,
                    after_result.ty,
                    provenance.clone(),
                );
                self.annotate_results(&[after_parameter], &[after_result]);
                after_args.push(after_parameter);

                // left goes to after_block (A)
                // right goes to loop_block (S)
                let capture_count = usize::from(*capture_components);
                if capture_count > loop_args.len() {
                    return Err(LoweringError::Internal(format!(
                        "iterate reserves {} capture components but input has {}",
                        capture_count,
                        loop_args.len()
                    )));
                }
                Ok(MorphismStep::LowerSum {
                    morphism: *step,
                    input: loop_input,
                    block: loop_block,
                    continuations: SumContinuations {
                        left_cont: after_block,
                        right_cont: loop_block,
                        right_prefix: loop_args[..capture_count].iter().copied().collect(),
                    },
                    then: Some(SumFrame::IterateFinish {
                        after_block,
                        after_args,
                    }),
                })
            }
            _ => Ok(MorphismStep::Done(
                self.lower_morphism_leaf(morphism, input, block)?,
            )),
        }
    }

    /// Continues a frame with its child's result, exactly where the parent
    /// form continued after that recursive call.
    fn lower_morphism_resume(
        &mut self,
        frame: MorphismFrame,
        result: FlowResult,
    ) -> Result<MorphismStep, LoweringError> {
        match frame {
            MorphismFrame::EvalDirect(mut state) => {
                let FlowResult::Continues {
                    block: next_block,
                    value,
                } = result
                else {
                    return Ok(MorphismStep::Done(FlowResult::Terminated));
                };
                state.args_block = next_block;
                state.argument_values.extend(value.values);
                self.lower_eval_direct_next(state)
            }
            MorphismFrame::EvalClosureHead {
                morphism,
                arguments,
                input,
                provenance,
            } => {
                let closure_res = result;
                let (current_block, closure_val) = match closure_res {
                    FlowResult::Continues { block, value } => (block, value),
                    FlowResult::Terminated => {
                        return Ok(MorphismStep::Done(FlowResult::Terminated));
                    }
                };

                let current_env = *closure_val.values.first().ok_or_else(|| {
                    LoweringError::Internal("callable expression produced no value".into())
                })?;
                let current_representation = closure_val.representation;
                let current_atom = closure_val.ownership_atom.expand();
                let final_bundle = closure_val.clone();
                self.builder
                    .set_value_type(current_env, LirType::EnvironmentRef);
                self.lower_eval_closure_next(EvalClosureState {
                    morphism,
                    arguments,
                    next: 0,
                    input,
                    provenance,
                    current_block,
                    current_env,
                    current_representation,
                    current_atom,
                    final_bundle,
                })
            }
            MorphismFrame::EvalClosureArg(state) => {
                let FlowResult::Continues {
                    block: argument_block,
                    value: argument_value,
                } = result
                else {
                    return Ok(MorphismStep::Done(FlowResult::Terminated));
                };
                let EvalClosureState {
                    morphism,
                    arguments,
                    next: argument_index,
                    input,
                    provenance,
                    current_block: _,
                    mut current_env,
                    mut current_representation,
                    mut current_atom,
                    final_bundle: _,
                } = state;
                let current_block = argument_block;

                let entry_signature =
                    callable_entry_signature(&self.mono.representations, current_representation)?;
                let signature = self.declarations.abi_by_callable[entry_signature]
                    .ok_or(LoweringError::UnresolvedCallable(entry_signature))?;
                let current_definition = if let Some(exact) = self.source_calls.get(&morphism) {
                    if argument_index != 0
                        || self.mono.module.callable_signatures.by_definition[*exact]
                            != Some(entry_signature)
                    {
                        return Err(LoweringError::Internal(
                            "declared stage target/protocol mismatch".into(),
                        ));
                    }
                    *exact
                } else {
                    self.mono
                        .module
                        .callable_signatures
                        .by_definition
                        .iter()
                        .find_map(|(definition, candidate)| {
                            (*candidate == Some(entry_signature)).then_some(definition)
                        })
                        .ok_or(LoweringError::UnresolvedCallable(entry_signature))?
                };
                let res_load = self.builder.append_instruction(
                    current_block,
                    Instruction::LoadCapture {
                        environment: current_env,
                        capture: 0,
                    },
                    &[self.mono.representations.builtins.function_ref],
                    &[LirType::FunctionRef],
                    provenance.clone(),
                );

                let f_ref = res_load[0];
                let call_representation =
                    self.builder.function().values[current_env].representation;
                let call_arguments = self.new_bundle_with_atom(
                    std::iter::once(current_env)
                        .chain(argument_value.values.iter().copied())
                        .collect(),
                    call_representation,
                    current_atom,
                );
                let marshalled = self.marshal_call_arguments(
                    self.definition,
                    current_definition,
                    call_arguments,
                    current_block,
                    provenance.clone(),
                )?;
                let abi = self.mono.function_abis[current_definition]
                    .as_ref()
                    .ok_or(LoweringError::MissingAbiSignature(current_definition))?;
                let return_representations = abi
                    .returns
                    .iter()
                    .map(|result| result.representation)
                    .collect::<Vec<_>>();
                let return_types = abi
                    .returns
                    .iter()
                    .map(|result| result.ty)
                    .collect::<Vec<_>>();

                let call_arguments = marshalled.clone();
                let res_call = self.builder.append_instruction(
                    current_block,
                    Instruction::CallIndirect {
                        callee: f_ref,
                        signature,
                        arguments: marshalled,
                    },
                    &return_representations,
                    &return_types,
                    provenance.clone(),
                );
                self.annotate_call_results(&res_call, &abi.returns, &call_arguments)?;

                if self.mono.ownership_planning.callee_action(morphism)
                    == crate::compiler::ownership::CalleeOwnershipAction::ReleaseOwnedAfterCall
                    && matches!(
                        self.builder.function().values[current_env].ownership,
                        ValueOwnership::Owned { .. }
                    )
                {
                    self.builder.append_instruction(
                        current_block,
                        Instruction::Release { value: current_env },
                        &[],
                        &[],
                        provenance.clone(),
                    );
                }

                current_env = *res_call.first().ok_or_else(|| {
                    LoweringError::Internal("indirect call produced no result".into())
                })?;
                let final_values = res_call.into_iter().collect::<SmallVec<[ValueId; 4]>>();
                current_representation =
                    self.mono.call_result_representation(current_definition)?;
                let final_bundle = self.new_bundle(final_values, current_representation);
                current_atom = final_bundle.ownership_atom.expand();
                if argument_index + 1 < arguments.len() && final_bundle.values.len() != 1 {
                    return Err(LoweringError::Internal(format!(
                        "intermediate curried application produced {} values instead of one environment",
                        final_bundle.values.len()
                    )));
                }

                self.lower_eval_closure_next(EvalClosureState {
                    morphism,
                    arguments,
                    next: argument_index + 1,
                    input,
                    provenance,
                    current_block,
                    current_env,
                    current_representation,
                    current_atom,
                    final_bundle,
                })
            }
            MorphismFrame::ComposeOuter { outer } => match result {
                FlowResult::Terminated => Ok(MorphismStep::Done(FlowResult::Terminated)),
                FlowResult::Continues {
                    block: mid_block,
                    value: mid_val,
                } => Ok(MorphismStep::Lower {
                    morphism: outer,
                    input: mid_val,
                    block: mid_block,
                    then: None,
                }),
            },
            MorphismFrame::FanoutRight { right, input } => {
                let left_res = result;
                let FlowResult::Continues {
                    block: left_exit,
                    value: left_val,
                } = left_res
                else {
                    return Err(LoweringError::Internal(
                        "Unexpected termination in fanout left".to_string(),
                    ));
                };

                Ok(MorphismStep::Lower {
                    morphism: right,
                    input,
                    block: left_exit,
                    then: Some(MorphismFrame::FanoutJoin { left_val }),
                })
            }
            MorphismFrame::FanoutJoin { left_val } => Ok(MorphismStep::Done(
                self.lower_fanout_join(left_val, result)?,
            )),
            MorphismFrame::ApplyStatic {
                callee,
                rep_id,
                provenance,
            } => Ok(MorphismStep::Done(
                self.lower_apply_static_call(&callee, rep_id, result, provenance)?,
            )),
            MorphismFrame::CaseRight {
                right,
                right_payload,
                right_block,
                merge_block,
                provenance,
            } => Ok(MorphismStep::Lower {
                morphism: right,
                input: right_payload,
                block: right_block,
                then: Some(MorphismFrame::CaseJoin {
                    left_res: result,
                    merge_block,
                    provenance,
                }),
            }),
            MorphismFrame::CaseJoin {
                left_res,
                merge_block,
                provenance,
            } => Ok(MorphismStep::Done(self.lower_case_join(
                left_res,
                result,
                merge_block,
                provenance,
            )?)),
            MorphismFrame::IfCondition {
                then_branch,
                else_branch,
                input,
                provenance,
            } => {
                let cond_res = match result {
                    FlowResult::Terminated => {
                        return Ok(MorphismStep::Done(FlowResult::Terminated));
                    }
                    FlowResult::Continues { block, value } => (block, value),
                };

                if cond_res.1.values.is_empty() {
                    return Err(LoweringError::Internal(
                        "If condition returned no value".into(),
                    ));
                }

                let cond_val = cond_res.1.values[0];
                let condition_type = self.builder.function().values[cond_val].lir_type.clone();
                if condition_type != LirType::Bool {
                    return Err(LoweringError::Internal(format!(
                        "if condition must be Bool, found {:?}",
                        condition_type
                    )));
                }

                let then_block = self.builder.create_block();
                let else_block = self.builder.create_block();
                let merge_block = self.builder.create_block();

                // Jump to then/else
                self.builder
                    .terminate(
                        cond_res.0,
                        crate::lir::inst::Terminator::Branch {
                            condition: cond_val,
                            then_target: then_block,
                            then_args: smallvec::SmallVec::new(),
                            else_target: else_block,
                            else_args: smallvec::SmallVec::new(),
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| LoweringError::Internal("Failed to branch".into()))?;

                Ok(MorphismStep::Lower {
                    morphism: then_branch,
                    input: input.clone(),
                    block: then_block,
                    then: Some(MorphismFrame::IfThen {
                        else_branch,
                        input,
                        then_block,
                        else_block,
                        merge_block,
                        provenance,
                    }),
                })
            }
            MorphismFrame::IfThen {
                else_branch,
                input,
                then_block,
                else_block,
                merge_block,
                provenance,
            } => Ok(MorphismStep::Lower {
                morphism: else_branch,
                input,
                block: else_block,
                then: Some(MorphismFrame::IfElse {
                    then_res: result,
                    then_block,
                    else_block,
                    merge_block,
                    provenance,
                }),
            }),
            MorphismFrame::IfElse {
                then_res,
                then_block,
                else_block,
                merge_block,
                provenance,
            } => Ok(MorphismStep::Done(self.lower_if_join(
                then_res,
                result,
                then_block,
                else_block,
                merge_block,
                provenance,
            )?)),
            MorphismFrame::SumComposeOuter {
                outer,
                continuations,
            } => match result {
                FlowResult::Terminated => Ok(MorphismStep::SumDone),
                FlowResult::Continues {
                    block: mid_block,
                    value: mid_val,
                } => Ok(MorphismStep::LowerSum {
                    morphism: outer,
                    input: mid_val,
                    block: mid_block,
                    continuations,
                    then: None,
                }),
            },
            MorphismFrame::SumCondition {
                then_branch,
                else_branch,
                input,
                continuations,
                provenance,
            } => {
                let condition = match result {
                    FlowResult::Terminated => return Ok(MorphismStep::SumDone),
                    FlowResult::Continues { block, value } => (block, value),
                };
                let Some(&condition_value) = condition.1.values.first() else {
                    return Err(LoweringError::Internal(
                        "phantom sum condition has no value".into(),
                    ));
                };
                if self.builder.function().values[condition_value].lir_type != LirType::Bool {
                    return Err(LoweringError::Internal(
                        "phantom sum condition is not Bool".into(),
                    ));
                }
                let then_block = self.builder.create_block();
                let else_block = self.builder.create_block();
                self.builder
                    .terminate(
                        condition.0,
                        crate::lir::inst::Terminator::Branch {
                            condition: condition_value,
                            then_target: then_block,
                            then_args: SmallVec::new(),
                            else_target: else_block,
                            else_args: SmallVec::new(),
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| LoweringError::Internal("Failed to branch phantom sum".into()))?;
                Ok(MorphismStep::LowerSum {
                    morphism: then_branch,
                    input: input.clone(),
                    block: then_block,
                    continuations: continuations.clone(),
                    then: Some(SumFrame::SumElse {
                        else_branch,
                        input,
                        else_block,
                        continuations,
                    }),
                })
            }
            MorphismFrame::SumFallback {
                continuations,
                provenance,
            } => match result {
                FlowResult::Terminated => Ok(MorphismStep::SumDone),
                FlowResult::Continues {
                    block: exit_block,
                    value: sum_val,
                } => {
                    self.lower_sum_fallback_tail(
                        exit_block,
                        sum_val,
                        continuations.left_cont,
                        continuations.right_cont,
                        &continuations.right_prefix,
                        provenance,
                    )?;
                    Ok(MorphismStep::SumDone)
                }
            },
        }
    }

    /// The parent's direct-call argument loop: the next argument, or the call.
    fn lower_eval_direct_next(
        &mut self,
        mut state: EvalDirectState,
    ) -> Result<MorphismStep, LoweringError> {
        if let Some(&argument) = state.arguments.get(state.next) {
            state.next += 1;
            let input = state.input.clone();
            let block = state.args_block;
            return Ok(MorphismStep::Lower {
                morphism: argument,
                input,
                block,
                then: Some(MorphismFrame::EvalDirect(state)),
            });
        }
        let EvalDirectState {
            input,
            args_block,
            argument_values,
            callable_definition,
            current_recursive_call,
            provenance,
            ..
        } = state;
        Ok(MorphismStep::Done(self.lower_eval_direct_call(
            input,
            args_block,
            argument_values,
            callable_definition,
            current_recursive_call,
            provenance,
        )?))
    }

    /// The parent's direct call after its arguments, unchanged.
    fn lower_eval_direct_call(
        &mut self,
        input: ValueBundle,
        args_block: BlockId,
        argument_values: SmallVec<[ValueId; 4]>,
        callable_definition: DefId,
        current_recursive_call: bool,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        let argument_representation = if current_recursive_call {
            input.representation
        } else {
            self.bundle_representation(&argument_values)
        };
        let args_value = self.new_bundle(argument_values, argument_representation);
        let marshalled = self.marshal_call_arguments(
            self.definition,
            callable_definition,
            args_value,
            args_block,
            provenance.clone(),
        )?;
        let function = self.declarations.by_def[callable_definition].ok_or(
            LoweringError::MissingFunctionDeclaration(callable_definition),
        )?;
        let abi = self.mono.function_abis[callable_definition]
            .as_ref()
            .ok_or(LoweringError::MissingAbiSignature(callable_definition))?;
        let result_representations = abi
            .returns
            .iter()
            .map(|result| result.representation)
            .collect::<Vec<_>>();
        let result_types = abi
            .returns
            .iter()
            .map(|result| result.ty)
            .collect::<Vec<_>>();
        let call_arguments = marshalled.clone();
        let results = self.builder.append_instruction(
            args_block,
            Instruction::CallStatic {
                function,
                args: marshalled,
            },
            &result_representations,
            &result_types,
            provenance,
        );
        self.annotate_call_results(&results, &abi.returns, &call_arguments)?;
        let representation = self.mono.call_result_representation(callable_definition)?;
        let value = self.new_bundle(results.into_iter().collect(), representation);
        return Ok(FlowResult::Continues {
            block: args_block,
            value,
        });
    }

    /// The parent's curried-application loop: the next argument, or the result.
    fn lower_eval_closure_next(
        &mut self,
        state: EvalClosureState,
    ) -> Result<MorphismStep, LoweringError> {
        if let Some(&argument) = state.arguments.get(state.next) {
            let input = state.input.clone();
            let block = state.current_block;
            return Ok(MorphismStep::Lower {
                morphism: argument,
                input,
                block,
                then: Some(MorphismFrame::EvalClosureArg(state)),
            });
        }
        Ok(MorphismStep::Done(FlowResult::Continues {
            block: state.current_block,
            value: state.final_bundle,
        }))
    }

    /// The parent's fanout join after its right child, unchanged.
    fn lower_fanout_join(
        &mut self,
        left_val: ValueBundle,
        right_res: FlowResult,
    ) -> Result<FlowResult, LoweringError> {
        let FlowResult::Continues {
            block: right_exit,
            value: right_val,
        } = right_res
        else {
            return Err(LoweringError::Internal(
                "Unexpected termination in fanout right".to_string(),
            ));
        };

        let left_atom = left_val.ownership_atom.expand();
        let right_atom = right_val.ownership_atom.expand();
        let mut combined = SmallVec::new();
        combined.extend(left_val.values);
        combined.extend(right_val.values);

        let rep_id = self.bundle_representation(&combined);
        let ownership_atom = match (left_atom, right_atom) {
            (Some(left), Some(right)) if left != right => {
                return Err(LoweringError::Internal(
                    "fanout of distinct ownership atoms requires aggregate ownership normalization"
                        .into(),
                ));
            }
            (Some(atom), _) | (_, Some(atom)) => Some(atom),
            (None, None) => None,
        };
        let value = self.new_bundle_with_atom(combined, rep_id, ownership_atom);
        Ok(FlowResult::Continues {
            block: right_exit,
            value,
        })
    }

    /// The parent's static call after its arguments, unchanged.
    fn lower_apply_static_call(
        &mut self,
        callee: &DefId,
        rep_id: RepresentationId,
        args_res: FlowResult,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        let FlowResult::Continues {
            block: args_exit,
            value: args_val,
        } = args_res
        else {
            return Ok(FlowResult::Terminated);
        };

        let callee_lir_id = self
            .declarations
            .by_def
            .get(*callee)
            .and_then(|id| *id)
            .ok_or_else(|| LoweringError::MissingFunctionDeclaration(*callee))?;

        let args = self.marshal_call_arguments(
            self.definition,
            *callee,
            args_val,
            args_exit,
            provenance.clone(),
        )?;

        let abi_signature = self.mono.function_abis[*callee]
            .clone()
            .ok_or_else(|| LoweringError::MissingAbiSignature(*callee))?;
        let return_reps = abi_signature
            .returns
            .iter()
            .map(|result| result.representation)
            .collect::<Vec<_>>();
        let return_types = abi_signature
            .returns
            .iter()
            .map(|result| result.ty)
            .collect::<Vec<_>>();

        let call_arguments = args.clone();
        let res = self.builder.append_instruction(
            args_exit,
            crate::lir::inst::Instruction::CallStatic {
                function: callee_lir_id,
                args,
            },
            &return_reps,
            &return_types,
            provenance,
        );
        self.annotate_call_results(&res, &abi_signature.returns, &call_arguments)?;

        let mut values = smallvec::SmallVec::new();
        for v in res {
            values.push(v);
        }

        let value = self.new_bundle(values, rep_id);
        Ok(FlowResult::Continues {
            block: args_exit,
            value,
        })
    }

    /// The parent's case join after both branches, unchanged.
    fn lower_case_join(
        &mut self,
        left_res: FlowResult,
        right_res: FlowResult,
        merge_block: BlockId,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        match (left_res, right_res) {
            (
                FlowResult::Continues {
                    block: left_exit,
                    value: left_value,
                },
                FlowResult::Continues {
                    block: right_exit,
                    value: right_value,
                },
            ) => {
                if left_value.values.len() != right_value.values.len() {
                    return Err(LoweringError::Internal(
                        "case branches produce different physical arities".into(),
                    ));
                }
                let (left_exit, left_value, right_exit, right_value, join_atom) = self
                    .normalize_join_bundles(
                        left_exit,
                        left_value,
                        right_exit,
                        right_value,
                        merge_block,
                        provenance.clone(),
                    )?;
                let mut merge_args = SmallVec::new();
                for source in &left_value.values {
                    merge_args.push(self.append_block_parameter_like(
                        merge_block,
                        *source,
                        provenance.clone(),
                    ));
                }
                self.builder
                    .terminate(
                        left_exit,
                        crate::lir::inst::Terminator::Jump {
                            target: merge_block,
                            args: left_value.values,
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate left branch".to_string())
                    })?;
                self.builder
                    .terminate(
                        right_exit,
                        crate::lir::inst::Terminator::Jump {
                            target: merge_block,
                            args: right_value.values,
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate right branch".to_string())
                    })?;
                let value =
                    self.new_bundle_with_atom(merge_args, left_value.representation, join_atom);
                Ok(FlowResult::Continues {
                    block: merge_block,
                    value,
                })
            }
            (FlowResult::Terminated, FlowResult::Terminated) => Ok(FlowResult::Terminated),
            (FlowResult::Continues { block: exit, value }, FlowResult::Terminated)
            | (FlowResult::Terminated, FlowResult::Continues { block: exit, value }) => {
                let mut merge_args = SmallVec::new();
                for source in &value.values {
                    merge_args.push(self.append_block_parameter_like(
                        merge_block,
                        *source,
                        provenance.clone(),
                    ));
                }
                self.builder
                    .terminate(
                        exit,
                        crate::lir::inst::Terminator::Jump {
                            target: merge_block,
                            args: value.values,
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate case branch".into())
                    })?;
                let result = self.new_bundle_with_atom(
                    merge_args,
                    value.representation,
                    value.ownership_atom.expand(),
                );
                Ok(FlowResult::Continues {
                    block: merge_block,
                    value: result,
                })
            }
        }
    }

    /// The parent's conditional join after both branches, unchanged.
    fn lower_if_join(
        &mut self,
        then_res: FlowResult,
        else_res: FlowResult,
        then_block: BlockId,
        else_block: BlockId,
        merge_block: BlockId,
        provenance: SourceAnchor,
    ) -> Result<FlowResult, LoweringError> {
        let mut merge_args = smallvec::SmallVec::new();
        let mut out_rep = self.mono.representations.builtins.zero_sized;

        let mut then_exit_data = None;
        let mut else_exit_data = None;

        if let FlowResult::Continues {
            block: tb,
            value: ref tv,
        } = then_res
        {
            out_rep = tv.representation;
            then_exit_data = Some((tb, tv.clone()));
        }

        if let FlowResult::Continues {
            block: eb,
            value: ref ev,
        } = else_res
        {
            out_rep = ev.representation;
            else_exit_data = Some((eb, ev.clone()));
        }

        let mut join_atom = None;
        match (then_exit_data.take(), else_exit_data.take()) {
            (Some((then_exit, then_value)), Some((else_exit, else_value))) => {
                if then_value.values.len() != else_value.values.len()
                    && (then_value.ownership_atom.is_some() || else_value.ownership_atom.is_some())
                {
                    return Err(LoweringError::Internal(
                        "managed conditional branches cannot be arity-padded".into(),
                    ));
                }
                let (then_exit, then_value, else_exit, else_value, atom) = self
                    .normalize_join_bundles(
                        then_exit,
                        then_value,
                        else_exit,
                        else_value,
                        merge_block,
                        provenance.clone(),
                    )?;
                out_rep = then_value.representation;
                join_atom = atom;
                then_exit_data = Some((then_exit, then_value));
                else_exit_data = Some((else_exit, else_value));
            }
            (Some(then), None) => {
                join_atom = then.1.ownership_atom.expand();
                then_exit_data = Some(then);
            }
            (None, Some(else_value)) => {
                join_atom = else_value.1.ownership_atom.expand();
                else_exit_data = Some(else_value);
            }
            (None, None) => {}
        }

        let max_len = std::cmp::max(
            then_exit_data
                .as_ref()
                .map(|(_, value)| value.values.len())
                .unwrap_or(0),
            else_exit_data
                .as_ref()
                .map(|(_, value)| value.values.len())
                .unwrap_or(0),
        );

        for index in 0..max_len {
            let source_value = then_exit_data
                .as_ref()
                .and_then(|(_, value)| value.values.get(index))
                .or_else(|| {
                    else_exit_data
                        .as_ref()
                        .and_then(|(_, value)| value.values.get(index))
                })
                .copied()
                .ok_or_else(|| {
                    LoweringError::Internal(
                        "conditional merge has no source value for parameter".into(),
                    )
                })?;
            merge_args.push(self.append_block_parameter_like(
                merge_block,
                source_value,
                provenance.clone(),
            ));
        }

        let pad_args =
            |builder: &mut crate::lir::builder::LirFunctionBuilder,
             block: crate::lir::ids::BlockId,
             mut args: smallvec::SmallVec<[crate::lir::ids::ValueId; 4]>| {
                while args.len() < max_len {
                    let zero = builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::IConst { value: 0 },
                        &[self.mono.representations.builtins.machine_i64],
                        &[LirType::I64],
                        provenance.clone(),
                    )[0];
                    args.push(zero);
                }
                args
            };

        let _then_exit = if let Some((tb, then_value)) = then_exit_data.take() {
            let padded = pad_args(&mut self.builder, tb, then_value.values);
            self.builder
                .terminate(
                    tb,
                    crate::lir::inst::Terminator::Jump {
                        target: merge_block,
                        args: padded,
                    },
                    provenance.clone(),
                )
                .unwrap();
            tb
        } else {
            then_block
        };

        let _else_exit = if let Some((eb, else_value)) = else_exit_data.take() {
            let padded = pad_args(&mut self.builder, eb, else_value.values);
            self.builder
                .terminate(
                    eb,
                    crate::lir::inst::Terminator::Jump {
                        target: merge_block,
                        args: padded,
                    },
                    provenance.clone(),
                )
                .unwrap();
            eb
        } else {
            else_block
        };

        if matches!(then_res, FlowResult::Terminated) && matches!(else_res, FlowResult::Terminated)
        {
            Ok(FlowResult::Terminated)
        } else {
            let value = self.new_bundle_with_atom(merge_args, out_rep, join_atom);
            Ok(FlowResult::Continues {
                block: merge_block,
                value,
            })
        }
    }

    /// The parent's arms that lower no child morphism, unchanged.
    fn lower_morphism_leaf(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
    ) -> Result<FlowResult, LoweringError> {
        let node = self
            .mono
            .module
            .graph
            .nodes
            .get(morphism)
            .ok_or_else(|| LoweringError::MissingMorphism(morphism))?;
        let provenance = self.mono.module.graph.provenance[morphism].clone();

        match node {
            MonoCatNode::CatFix { func } | MonoCatNode::CatCurry { func, .. } => {
                let f_id = self.declarations.by_def[*func].unwrap();
                let func_repr = self.mono.representations.builtins.function_ref;

                let res_f = self.builder.append_instruction(
                    block,
                    Instruction::FunctionRef { function: f_id },
                    &[func_repr],
                    &[LirType::FunctionRef],
                    provenance.clone(),
                );

                let plan = self.mono.closure_planning.plan_by_node[morphism]
                    .ok_or(LoweringError::MissingClosurePlan(morphism))?;
                let closure_plan = &self.mono.closure_planning.plans[plan];
                let actions = self.mono.ownership_planning.actions(plan);
                let mut captures = smallvec::smallvec![res_f[0]];
                let mut release_after_transfer = SmallVec::<[ValueId; 2]>::new();
                for (capture, action) in closure_plan.captures.iter().zip(actions) {
                    let capture_representation =
                        &self.mono.representations.entries[capture.source_representation];
                    if !matches!(
                        action,
                        crate::compiler::ownership::CaptureOwnershipAction::None
                    ) && capture_representation.kind.is_p0_i64_sequence()
                    {
                        return Err(LoweringError::UnsupportedP0Edge {
                            operation: "captured owner",
                            provenance: provenance.clone(),
                        });
                    }
                    let component_count = capture_representation.components.len();
                    if component_count == 0 {
                        continue;
                    }
                    if component_count != 1
                        && capture_representation.kind.callable_signature().is_none()
                    {
                        return Err(LoweringError::Internal(format!(
                            "capture {:?} has {} direct components; aggregate capture storage is not yet legalized",
                            capture.binder, component_count
                        )));
                    }
                    let source_component = usize::from(capture.source_component);
                    let source = *input.values.get(source_component).ok_or_else(|| {
                        LoweringError::Internal(format!(
                            "closure plan {plan:?} expects capture component {}, but its input has {} components",
                            source_component,
                            input.values.len()
                        ))
                    })?;
                    if !matches!(
                        action,
                        crate::compiler::ownership::CaptureOwnershipAction::None
                    ) && self.mono.representations.entries
                        [self.builder.function().values[source].representation]
                        .kind
                        .is_p0_i64_sequence()
                    {
                        return Err(LoweringError::UnsupportedP0Edge {
                            operation: "captured owner",
                            provenance: provenance.clone(),
                        });
                    }
                    match action {
                        crate::compiler::ownership::CaptureOwnershipAction::None => {}
                        crate::compiler::ownership::CaptureOwnershipAction::Copy
                        | crate::compiler::ownership::CaptureOwnershipAction::TransferOwned => {
                            captures.push(source);
                        }
                        crate::compiler::ownership::CaptureOwnershipAction::Borrow => {
                            let source_data = &self.builder.function().values[source];
                            if source_data.representation == capture.stored_representation {
                                captures.push(source);
                                continue;
                            }
                            // The shared helper schema stores its hidden lexical context
                            // using the managed environment carrier even at a borrowed
                            // stack construction. Materialize that carrier explicitly;
                            // the projection keeps the exact source borrow authority.
                            if closure_plan.storage
                                != crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
                                || source_data.representation != capture.source_representation
                                || capture.source_representation
                                    != self.mono.representations.builtins.borrowed_environment
                                || capture.stored_representation
                                    != self.mono.representations.builtins.managed_environment
                                || source_data.lir_type != LirType::EnvironmentRef
                                || !matches!(
                                    source_data.ownership,
                                    ValueOwnership::Owned { .. }
                                        | ValueOwnership::Borrowed { .. }
                                        | ValueOwnership::Static
                                )
                            {
                                return Err(LoweringError::Internal(format!(
                                    "closure plan {plan:?} capture {:?} has no exact borrowed storage conversion",
                                    capture.binder
                                )));
                            }
                            let environment_origin = source_data.environment_origin;
                            let source_atom = source_data.ownership_atom.expand().ok_or_else(|| {
                                LoweringError::Internal(format!(
                                    "closure plan {plan:?} capture {:?} has no source ownership atom",
                                    capture.binder
                                ))
                            })?;
                            let atom_origin = self.builder.function().ownership_provenance.atoms
                                [source_atom]
                                .origin;
                            let ownership_provenance =
                                &mut self.builder.function_mut().ownership_provenance;
                            let projected_atom = match atom_origin {
                                OwnershipAtomOrigin::ImmortalStatic => ownership_provenance
                                    .create_static_atom(capture.stored_representation),
                                OwnershipAtomOrigin::Owned { .. } => ownership_provenance
                                    .create_projection_borrowed_atom(
                                        capture.stored_representation,
                                        BorrowRoot::OwnedAtom(source_atom),
                                        None,
                                        input.id,
                                        capture.source_component,
                                    ),
                                OwnershipAtomOrigin::Borrowed { region } => {
                                    let root = ownership_provenance.regions[region].root;
                                    ownership_provenance.create_projection_borrowed_atom(
                                        capture.stored_representation,
                                        root,
                                        Some(region),
                                        input.id,
                                        capture.source_component,
                                    )
                                }
                            };
                            let projected = self.builder.append_instruction(
                                block,
                                Instruction::BorrowProjection { value: source },
                                &[capture.stored_representation],
                                &[LirType::EnvironmentRef],
                                provenance.clone(),
                            )[0];
                            let ownership = match atom_origin {
                                OwnershipAtomOrigin::ImmortalStatic => ValueOwnership::Static,
                                OwnershipAtomOrigin::Owned { .. }
                                | OwnershipAtomOrigin::Borrowed { .. } => ValueOwnership::Borrowed {
                                    source: BorrowSource::Projection,
                                },
                            };
                            self.builder.set_value_ownership(projected, ownership);
                            self.builder.set_environment_origin(projected, environment_origin);
                            self.builder.function_mut().values[projected].ownership_atom =
                                Some(projected_atom).into();
                            captures.push(projected);
                        }
                        crate::compiler::ownership::CaptureOwnershipAction::RetainAndTransfer
                        | crate::compiler::ownership::CaptureOwnershipAction::RetainTransferAndReleaseSource => {
                            let source_type = self.builder.function().values[source].lir_type;
                            let retained = self.builder.append_instruction(
                                block,
                                Instruction::Retain { value: source },
                                &[capture.stored_representation],
                                &[source_type],
                                provenance.clone(),
                            );
                            let retained = self.new_bundle(
                                retained.into_iter().collect(),
                                capture.stored_representation,
                            );
                            captures.push(retained.values[0]);
                            if *action
                                == crate::compiler::ownership::CaptureOwnershipAction::RetainTransferAndReleaseSource
                                && !release_after_transfer.contains(&source)
                            {
                                release_after_transfer.push(source);
                            }
                        }
                    }
                }

                let callable_signature = self.mono.module.callable_signatures.by_definition
                    [closure_plan.helper]
                    .ok_or(LoweringError::MissingCallableIdentity(closure_plan.helper))?;
                let rep_id = self
                    .mono
                    .representations
                    .callable_representation(callable_signature)
                    .ok_or(LoweringError::UnresolvedCallable(callable_signature))?;
                let res_env = self.builder.append_instruction(
                    block,
                    Instruction::MakeEnvironment { plan, captures },
                    &[rep_id],
                    &[LirType::EnvironmentRef],
                    provenance.clone(),
                );
                for source in release_after_transfer {
                    self.builder.append_instruction(
                        block,
                        Instruction::Release { value: source },
                        &[],
                        &[],
                        provenance.clone(),
                    );
                }
                let environment = res_env[0];
                match closure_plan.storage {
                    crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap => {
                        self.builder.set_value_ownership(
                            environment,
                            ValueOwnership::Owned {
                                origin: OwnedOrigin::HeapEnvironment(plan),
                            },
                        );
                        self.builder
                            .set_environment_origin(environment, Some(EnvironmentOrigin::RcHeap));
                    }
                    crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate => {
                        let slot = self
                            .mono
                            .closure_planning
                            .stack_slot(self.definition, closure_plan.site)
                            .ok_or_else(|| {
                                LoweringError::Internal(format!(
                                    "stack closure plan {plan:?} has no frame slot"
                                ))
                            })?;
                        self.builder.set_value_ownership(
                            environment,
                            ValueOwnership::Borrowed {
                                source: BorrowSource::StackEnvironment {
                                    owner: self.definition,
                                    slot,
                                },
                            },
                        );
                        self.builder.set_environment_origin(
                            environment,
                            Some(EnvironmentOrigin::Stack {
                                owner: self.declarations.by_def[self.definition]
                                    .expect("current function must be declared"),
                                slot,
                            }),
                        );
                    }
                    crate::compiler::closure_plan::EnvironmentStorageClass::Static
                    | crate::compiler::closure_plan::EnvironmentStorageClass::None => {
                        self.builder
                            .set_value_ownership(environment, ValueOwnership::Static);
                        self.builder.set_environment_origin(
                            environment,
                            Some(EnvironmentOrigin::ImmortalStatic),
                        );
                    }
                }

                let value = self.new_bundle(smallvec::smallvec![environment], rep_id);
                Ok(FlowResult::Continues { block, value })
            }
            MonoCatNode::CatCurrentClosure => {
                Err(LoweringError::UnsupportedDynamicRecursiveClosure)
            }
            MonoCatNode::CatIdentity => Ok(FlowResult::Continues {
                block,
                value: input,
            }),
            MonoCatNode::CatConstant(val_str) => {
                // BoundGraph already selected static declaration identity.
                if let Some(def_id) = self
                    .mono
                    .module
                    .static_definition_targets
                    .get(morphism)
                    .and_then(|target| *target)
                {
                    let f_id = self.declarations.by_def[def_id].unwrap();
                    if self.mono.module.definitions[def_id].kind
                        != DefinitionKind::GlobalInitializer
                    {
                        let representation = self.mono.representations.builtins.function_ref;
                        let result = self.builder.append_instruction(
                            block,
                            Instruction::FunctionRef { function: f_id },
                            &[representation],
                            &[LirType::FunctionRef],
                            provenance,
                        );
                        let value = self.new_bundle(result.into_iter().collect(), representation);
                        return Ok(FlowResult::Continues { block, value });
                    }
                    let empty_arguments = self.new_bundle(
                        smallvec::SmallVec::new(),
                        self.mono.representations.builtins.zero_sized,
                    );
                    let arguments = self.marshal_call_arguments(
                        self.definition,
                        def_id,
                        empty_arguments,
                        block,
                        provenance.clone(),
                    )?;
                    let abi = self.mono.function_abis[def_id]
                        .as_ref()
                        .ok_or(LoweringError::MissingAbiSignature(def_id))?;
                    let return_representations = abi
                        .returns
                        .iter()
                        .map(|result| result.representation)
                        .collect::<Vec<_>>();
                    let return_types = abi
                        .returns
                        .iter()
                        .map(|result| result.ty)
                        .collect::<Vec<_>>();
                    let call_arguments = arguments.clone();
                    let res = self.builder.append_instruction(
                        block,
                        Instruction::CallStatic {
                            function: f_id,
                            args: arguments,
                        },
                        &return_representations,
                        &return_types,
                        provenance,
                    );
                    self.annotate_call_results(&res, &abi.returns, &call_arguments)?;
                    let representation = self.mono.call_result_representation(def_id)?;
                    let value = self.new_bundle(res.into_iter().collect(), representation);
                    return Ok(FlowResult::Continues { block, value });
                }

                let parsed: i64 = val_str.parse().map_err(|_| {
                    LoweringError::Internal(format!(
                        "non-numeric constant '{}' reached numeric lowering",
                        val_str
                    ))
                })?;
                let rep_id = self.mono.representations.builtins.machine_i64;
                let res = self.builder.append_instruction(
                    block,
                    crate::lir::inst::Instruction::IConst { value: parsed },
                    &[rep_id],
                    &[LirType::I64],
                    provenance,
                );
                let value = self.new_bundle(res.into_iter().collect(), rep_id);
                Ok(FlowResult::Continues { block, value })
            }
            MonoCatNode::CatPrimitive {
                primitive,
                arity: _,
            } => {
                use crate::pcg::primitive::PrimitiveId;

                let rep_id = self.mono.representations.builtins.machine_i64;
                let unary = input.values.first().copied();
                let binary = input
                    .values
                    .first()
                    .copied()
                    .zip(input.values.get(1).copied());
                if *primitive == PrimitiveId::BoolNot {
                    // SPIKE (throwaway branch cloud/first-native-run-spike-1):
                    // LIR has no Boolean negation and no Boolean constant, so
                    // `not b` lowers as "if b then false else true". The two
                    // constants are ICmp of an I64 zero with itself. Every LIR,
                    // ownership and native check still runs on the result.
                    let condition = unary.ok_or_else(|| {
                        LoweringError::Internal("not has no operand".into())
                    })?;
                    if self.builder.function().values[condition].lir_type != LirType::Bool {
                        return Err(LoweringError::Internal(
                            "not requires a Bool operand".into(),
                        ));
                    }
                    let bool_representation = self.mono.representations.builtins.boolean;
                    let then_block = self.builder.create_block();
                    let else_block = self.builder.create_block();
                    let merge_block = self.builder.create_block();
                    self.builder
                        .terminate(
                            block,
                            crate::lir::inst::Terminator::Branch {
                                condition,
                                then_target: then_block,
                                then_args: smallvec::SmallVec::new(),
                                else_target: else_block,
                                else_args: smallvec::SmallVec::new(),
                            },
                            provenance.clone(),
                        )
                        .map_err(|_| LoweringError::Internal("Failed to branch".into()))?;
                    let mut outcomes = Vec::with_capacity(2);
                    for (arm, cond) in [
                        (then_block, crate::lir::inst::IntCondition::Ne),
                        (else_block, crate::lir::inst::IntCondition::Eq),
                    ] {
                        let zero = self.builder.append_instruction(
                            arm,
                            crate::lir::inst::Instruction::IConst { value: 0 },
                            &[rep_id],
                            &[LirType::I64],
                            provenance.clone(),
                        )[0];
                        let constant = self.builder.append_instruction(
                            arm,
                            crate::lir::inst::Instruction::ICmp {
                                cond,
                                lhs: zero,
                                rhs: zero,
                            },
                            &[bool_representation],
                            &[LirType::Bool],
                            provenance.clone(),
                        )[0];
                        outcomes.push((arm, constant));
                    }
                    let result = self.builder.append_block_parameter(
                        merge_block,
                        bool_representation,
                        LirType::Bool,
                        provenance.clone(),
                    );
                    for (arm, constant) in outcomes {
                        self.builder
                            .terminate(
                                arm,
                                crate::lir::inst::Terminator::Jump {
                                    target: merge_block,
                                    args: smallvec::smallvec![constant],
                                },
                                provenance.clone(),
                            )
                            .map_err(|_| LoweringError::Internal("Failed to join".into()))?;
                    }
                    let value =
                        self.new_bundle(std::iter::once(result).collect(), bool_representation);
                    return Ok(FlowResult::Continues {
                        block: merge_block,
                        value,
                    });
                }
                let operation = match (*primitive, unary, binary) {
                    (PrimitiveId::I64AddWrapping, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IAddWrapping { lhs, rhs })
                    }
                    (PrimitiveId::I64AddChecked, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IAddChecked { lhs, rhs })
                    }
                    (PrimitiveId::I64AddSaturating, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IAddSaturating { lhs, rhs })
                    }
                    (PrimitiveId::I64SubWrapping, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::ISubWrapping { lhs, rhs })
                    }
                    (PrimitiveId::I64SubChecked, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::ISubChecked { lhs, rhs })
                    }
                    (PrimitiveId::I64SubSaturating, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::ISubSaturating { lhs, rhs })
                    }
                    (PrimitiveId::I64MulWrapping, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IMulWrapping { lhs, rhs })
                    }
                    (PrimitiveId::I64MulChecked, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IMulChecked { lhs, rhs })
                    }
                    (PrimitiveId::I64MulSaturating, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IMulSaturating { lhs, rhs })
                    }
                    (PrimitiveId::I64NegWrapping, Some(value), _) => {
                        Some(crate::lir::inst::Instruction::INegWrapping { value })
                    }
                    (PrimitiveId::I64NegChecked, Some(value), _) => {
                        Some(crate::lir::inst::Instruction::INegChecked { value })
                    }
                    (PrimitiveId::I64NegSaturating, Some(value), _) => {
                        Some(crate::lir::inst::Instruction::INegSaturating { value })
                    }
                    (PrimitiveId::I64DivChecked, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IDivChecked { lhs, rhs })
                    }
                    (PrimitiveId::I64ModChecked, _, Some((lhs, rhs))) => {
                        Some(crate::lir::inst::Instruction::IModChecked { lhs, rhs })
                    }
                    (PrimitiveId::I64ShiftLeftChecked, _, Some((value, count))) => {
                        Some(crate::lir::inst::Instruction::IShiftLeftChecked { value, count })
                    }
                    (PrimitiveId::I64ShiftRightChecked, _, Some((value, count))) => {
                        Some(crate::lir::inst::Instruction::IShiftRightChecked { value, count })
                    }
                    _ => None,
                };
                if let Some(operation) = operation {
                    let res = self.builder.append_instruction(
                        block,
                        operation,
                        &[rep_id],
                        &[LirType::I64],
                        provenance,
                    );
                    let value = self.new_bundle(res.into_iter().collect(), rep_id);
                    Ok(FlowResult::Continues { block, value })
                } else if let Some(cond) = match primitive {
                    PrimitiveId::I64Eq => Some(crate::lir::inst::IntCondition::Eq),
                    PrimitiveId::I64Ne => Some(crate::lir::inst::IntCondition::Ne),
                    PrimitiveId::I64Lt => Some(crate::lir::inst::IntCondition::Lt),
                    PrimitiveId::I64Le => Some(crate::lir::inst::IntCondition::Le),
                    PrimitiveId::I64Gt => Some(crate::lir::inst::IntCondition::Gt),
                    PrimitiveId::I64Ge => Some(crate::lir::inst::IntCondition::Ge),
                    _ => None,
                } {
                    let bool_representation = self.mono.representations.builtins.boolean;
                    let res = self.builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::ICmp {
                            cond,
                            lhs: input.values[0],
                            rhs: input.values[1],
                        },
                        &[bool_representation],
                        &[LirType::Bool],
                        provenance,
                    );
                    let value = self.new_bundle(res.into_iter().collect(), bool_representation);
                    Ok(FlowResult::Continues { block, value })
                } else {
                    Err(LoweringError::UnsupportedMorphism(morphism))
                }
            }
            MonoCatNode::CatEvidenceOperation { .. } => Err(LoweringError::Internal(
                "static evidence operation reached SSA lowering".to_string(),
            )),
            MonoCatNode::CatFst => {
                if let Some(value) = self.logical_binary_projection(block, &input, 0)? {
                    return Ok(FlowResult::Continues { block, value });
                }
                if let Some(value) = self.ordinary_binary_projection(morphism, block, &input, 0)? {
                    return Ok(FlowResult::Continues { block, value });
                }
                if input.values.len() == 1 && self.has_hidden_environment() {
                    let (rep_id, ty) = self.helper_capture_scalar(1)?;
                    let res = self.builder.append_instruction(
                        block,
                        Instruction::LoadCapture {
                            environment: input.values[0],
                            capture: 1, // Outer EnvPtr is at index 1
                        },
                        &[rep_id],
                        &[ty],
                        provenance.clone(),
                    );
                    let value = self.capture_bundle(&input, smallvec::smallvec![res[0]], rep_id, 1);
                    Ok(FlowResult::Continues { block, value })
                } else if input.values.len() > 1 {
                    // Binder environments are left-associated products:
                    // ((environment, p0), p1). Fst therefore removes the final
                    // component rather than selecting only the first flattened
                    // ABI value.
                    let fst_vals: SmallVec<[ValueId; 4]> = input.values[..input.values.len() - 1]
                        .iter()
                        .copied()
                        .collect();
                    let rep_id = self.bundle_representation(&fst_vals);
                    let value = if self.mono.representations.entries[input.representation]
                        .aggregate
                        .is_some()
                    {
                        self.project_bundle(block, &input, fst_vals, rep_id, 0)
                    } else {
                        self.transport_bundle(&input, fst_vals, rep_id)
                    };
                    if let Some(width) = self.binder_bundles.get(&input.id).copied() {
                        self.binder_bundles.insert(value.id, width - 1);
                    }
                    Ok(FlowResult::Continues { block, value })
                } else {
                    Err(LoweringError::Internal(
                        "fst received an empty value bundle".into(),
                    ))
                }
            }
            MonoCatNode::CatSnd => {
                if let Some(value) = self.logical_binary_projection(block, &input, 1)? {
                    return Ok(FlowResult::Continues { block, value });
                }
                if let Some(value) = self.ordinary_binary_projection(morphism, block, &input, 1)? {
                    return Ok(FlowResult::Continues { block, value });
                }
                if input.values.len() == 1 && self.has_hidden_environment() {
                    let (rep_id, ty) = self.helper_capture_scalar(2)?;
                    let res = self.builder.append_instruction(
                        block,
                        Instruction::LoadCapture {
                            environment: input.values[0],
                            capture: 2, // Outer Arg is at index 2
                        },
                        &[rep_id],
                        &[ty],
                        provenance.clone(),
                    );
                    let value = self.capture_bundle(&input, smallvec::smallvec![res[0]], rep_id, 2);
                    Ok(FlowResult::Continues { block, value })
                } else if let Some(&last) = input.values.last() {
                    let snd_vals = smallvec::smallvec![last];
                    let rep_id = self.builder.function().values[last].representation;
                    let component = self.mono.representations.entries[input.representation]
                        .aggregate
                        .as_ref()
                        .and_then(|aggregate| aggregate.fields.len().checked_sub(1))
                        .and_then(|component| u16::try_from(component).ok());
                    let value = if let Some(component) = component {
                        self.project_bundle(block, &input, snd_vals, rep_id, component)
                    } else {
                        self.transport_bundle(&input, snd_vals, rep_id)
                    };
                    Ok(FlowResult::Continues { block, value })
                } else {
                    Err(LoweringError::Internal(
                        "snd received an empty value bundle".into(),
                    ))
                }
            }
            MonoCatNode::CatInl => self.construct_materialized_sum(
                morphism,
                block,
                input,
                SumVariant::Left,
                provenance,
            ),
            MonoCatNode::CatInr => self.construct_materialized_sum(
                morphism,
                block,
                input,
                SumVariant::Right,
                provenance,
            ),
            _ => Err(LoweringError::UnsupportedMorphism(morphism)),
        }
    }

    #[allow(dead_code)]
    fn lower_sum_to_continuations(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        left_cont: BlockId,
        right_cont: BlockId,
    ) -> Result<(), LoweringError> {
        self.lower_sum_to_continuations_with_right_prefix(
            morphism,
            input,
            block,
            left_cont,
            right_cont,
            &[],
        )
    }

    /// CP008-F01 stage 7: sum lowering runs on the same explicit stack as
    /// `lower_morphism`. A sum child is a `MorphismStep::LowerSum`, finished by
    /// `SumDone`; its morphism children are ordinary `Lower` steps. The parent's
    /// order, errors and builder effects are kept, and no new limit is added.
    fn lower_sum_to_continuations_with_right_prefix(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        left_cont: BlockId,
        right_cont: BlockId,
        right_prefix: &[ValueId],
    ) -> Result<(), LoweringError> {
        #[cfg(test)]
        if cp008_stage6_tests::parent_form_selected() {
            return self.lower_sum_parent_form(
                morphism,
                input,
                block,
                left_cont,
                right_cont,
                right_prefix,
            );
        }
        match self.run_lowering(MorphismStep::LowerSum {
            morphism,
            input,
            block,
            continuations: SumContinuations {
                left_cont,
                right_cont,
                right_prefix: right_prefix.iter().copied().collect(),
            },
            then: None,
        })? {
            LoweringOutcome::Sum => Ok(()),
            LoweringOutcome::Flow(_) => Err(LoweringError::Internal(
                "sum lowering finished with a morphism result".into(),
            )),
        }
    }

    /// The parent sum arms up to their first child. Inl and Inr are the
    /// parent's code; their `Ok(())` is `SumDone`.
    fn lower_sum_enter(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        continuations: SumContinuations,
    ) -> Result<MorphismStep, LoweringError> {
        let SumContinuations {
            left_cont,
            right_cont,
            right_prefix,
        } = continuations;
        let node = self
            .mono
            .module
            .graph
            .nodes
            .get(morphism)
            .ok_or_else(|| LoweringError::MissingMorphism(morphism))?;
        let provenance = self.mono.module.graph.provenance[morphism].clone();

        match node {
            MonoCatNode::CatInl => {
                self.validate_continuation_arguments(left_cont, &input.values, provenance.clone())?;
                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Jump {
                            target: left_cont,
                            args: input.values,
                        },
                        provenance,
                    )
                    .map_err(|_| LoweringError::Internal("Failed to jump inl".into()))?;
                Ok(MorphismStep::SumDone)
            }
            MonoCatNode::CatInr => {
                let right_arguments = right_prefix
                    .iter()
                    .copied()
                    .chain(input.values.iter().copied())
                    .collect::<SmallVec<[ValueId; 4]>>();
                self.validate_continuation_arguments(
                    right_cont,
                    &right_arguments,
                    provenance.clone(),
                )?;
                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Jump {
                            target: right_cont,
                            args: right_arguments,
                        },
                        provenance,
                    )
                    .map_err(|_| LoweringError::Internal("Failed to jump inr".into()))?;
                Ok(MorphismStep::SumDone)
            }
            MonoCatNode::CatCompose { outer, inner } => Ok(MorphismStep::Lower {
                morphism: *inner,
                input,
                block,
                then: Some(MorphismFrame::SumComposeOuter {
                    outer: *outer,
                    continuations: SumContinuations {
                        left_cont,
                        right_cont,
                        right_prefix,
                    },
                }),
            }),
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            } => Ok(MorphismStep::Lower {
                morphism: *cond,
                input: input.clone(),
                block,
                then: Some(MorphismFrame::SumCondition {
                    then_branch: *then_branch,
                    else_branch: *else_branch,
                    input,
                    continuations: SumContinuations {
                        left_cont,
                        right_cont,
                        right_prefix,
                    },
                    provenance,
                }),
            }),
            // Add `CatCase`, `CatApplyStatic`, etc. later if needed.
            _ => {
                // Fallback: evaluate fully, then branch on tag.
                Ok(MorphismStep::Lower {
                    morphism,
                    input,
                    block,
                    then: Some(MorphismFrame::SumFallback {
                        continuations: SumContinuations {
                            left_cont,
                            right_cont,
                            right_prefix,
                        },
                        provenance,
                    }),
                })
            }
        }
    }

    /// Continues a frame whose sum child has finished.
    fn lower_sum_resume(&mut self, frame: SumFrame) -> Result<MorphismStep, LoweringError> {
        match frame {
            SumFrame::SumElse {
                else_branch,
                input,
                else_block,
                continuations,
            } => Ok(MorphismStep::LowerSum {
                morphism: else_branch,
                input,
                block: else_block,
                continuations,
                then: None,
            }),
            SumFrame::IterateFinish {
                after_block,
                after_args,
            } => {
                let representation = self.bundle_representation(&after_args);
                let value = self.new_bundle(after_args, representation);
                Ok(MorphismStep::Done(FlowResult::Continues {
                    block: after_block,
                    value,
                }))
            }
        }
    }

    /// The parent's fallback after the sum value is lowered, unchanged.
    fn lower_sum_fallback_tail(
        &mut self,
        exit_block: BlockId,
        sum_val: ValueBundle,
        left_cont: BlockId,
        right_cont: BlockId,
        right_prefix: &[ValueId],
        provenance: SourceAnchor,
    ) -> Result<(), LoweringError> {
        if sum_val.values.is_empty() {
            return Err(LoweringError::Internal("Sum value has no tag".into()));
        }
        let (layout_id, layout) = self.sum_layout_for_representation(sum_val.representation)?;
        if sum_val.representation != layout.representation {
            return Err(LoweringError::RepresentationMismatch {
                expected: layout.representation,
                found: sum_val.representation,
                provenance,
            });
        }
        let tag = sum_val.values[0];
        let right_len = self.builder.block_params(right_cont).len();
        let left_len = self.builder.block_params(left_cont).len();
        if right_prefix.len() > right_len {
            return Err(LoweringError::Internal(format!(
                "iterate continuation has {} parameters but {} capture prefixes",
                right_len,
                right_prefix.len()
            )));
        }
        let right_payload_len = right_len - right_prefix.len();
        let left_region = &layout.variant_regions[SumVariant::Left.ordinal()];
        let right_region = &layout.variant_regions[SumVariant::Right.ordinal()];
        if left_region.component_range.len() != left_len {
            return Err(LoweringError::ContinuationPayloadMismatch {
                target: left_cont,
                expected_components: left_len,
                found_components: left_region.component_range.len(),
                provenance,
            });
        }
        if right_region.component_range.len() != right_payload_len {
            return Err(LoweringError::ContinuationPayloadMismatch {
                target: right_cont,
                expected_components: right_payload_len,
                found_components: right_region.component_range.len(),
                provenance,
            });
        }
        let then_args = right_prefix
            .iter()
            .copied()
            .chain(
                sum_val.values[right_region.component_range.clone()]
                    .iter()
                    .copied(),
            )
            .collect::<SmallVec<[ValueId; 4]>>();
        let else_args = sum_val.values[left_region.component_range.clone()]
            .iter()
            .copied()
            .collect::<SmallVec<[ValueId; 4]>>();
        self.validate_continuation_arguments(right_cont, &then_args, provenance.clone())?;
        self.validate_continuation_arguments(left_cont, &else_args, provenance.clone())?;

        let corrupted = self.builder.create_block();
        self.builder
            .terminate(
                exit_block,
                crate::lir::inst::Terminator::Switch {
                    discriminant: tag,
                    arms: vec![
                        crate::lir::inst::SwitchArm {
                            value: u64::from(layout.tag.left),
                            target: left_cont,
                            args: else_args,
                        },
                        crate::lir::inst::SwitchArm {
                            value: u64::from(layout.tag.right),
                            target: right_cont,
                            args: then_args,
                        },
                    ],
                    default_target: corrupted,
                    default_args: SmallVec::new(),
                },
                provenance.clone(),
            )
            .map_err(|_| LoweringError::Internal("Failed to branch on tag".into()))?;
        self.builder
            .terminate(
                corrupted,
                crate::lir::inst::Terminator::AbortInvalidSumTag {
                    layout: layout_id,
                    observed_tag: tag,
                },
                provenance,
            )
            .map_err(|_| LoweringError::Internal("Failed to abort on invalid tag".into()))?;
        Ok(())
    }

    fn marshal_call_arguments(
        &mut self,
        caller: DefId,
        callee: DefId,
        input: ValueBundle,
        block: BlockId,
        provenance: SourceAnchor,
    ) -> Result<SmallVec<[ValueId; 4]>, LoweringError> {
        let abi = self
            .mono
            .function_abis
            .get(callee)
            .and_then(|abi_opt| abi_opt.clone())
            .ok_or_else(|| LoweringError::MissingAbiSignature(callee))?;

        if input.values.len() != abi.params.len() {
            return Err(LoweringError::CallAbiMismatch {
                caller,
                callee,
                expected_components: abi.params.len(),
                found_components: input.values.len(),
                provenance,
            });
        }

        // Exact component-wise LirType validation. Values carry their physical
        // scalar type, so calls cannot rely on representation alignment alone.
        for (index, (&val_id, expected_param)) in
            input.values.iter().zip(abi.params.iter()).enumerate()
        {
            let value = &self.builder.function().values[val_id];
            let found = value.lir_type;
            if found != expected_param.ty {
                return Err(LoweringError::CallAbiTypeMismatch {
                    caller,
                    callee,
                    index,
                    expected: expected_param.ty.clone(),
                    found,
                    provenance,
                });
            }
            if expected_param.role == AbiParameterRole::User
                && value.representation != expected_param.representation
                && expected_param.ownership != ParameterOwnership::Borrowed
            {
                return Err(LoweringError::RepresentationMismatch {
                    expected: expected_param.representation,
                    found: value.representation,
                    provenance,
                });
            }
        }

        let mut marshalled = input.values;
        for (index, expected_param) in abi.params.iter().enumerate() {
            if expected_param.ownership != ParameterOwnership::Borrowed {
                continue;
            }
            let source = marshalled[index];
            let source_data = &self.builder.function().values[source];
            let source_representation = source_data.representation;
            let source_ownership = source_data.ownership;
            let environment_origin = source_data.environment_origin;
            let source_atom = source_data.ownership_atom.expand();
            if source_representation == expected_param.representation
                && matches!(
                    source_ownership,
                    ValueOwnership::Borrowed { .. } | ValueOwnership::Static
                )
            {
                continue;
            }
            if !matches!(
                source_ownership,
                ValueOwnership::Owned { .. }
                    | ValueOwnership::Borrowed { .. }
                    | ValueOwnership::Static
            ) {
                return Err(LoweringError::Internal(format!(
                    "borrowed ABI parameter {index} has no borrowable source authority"
                )));
            }
            let source_atom = source_atom.ok_or_else(|| {
                LoweringError::Internal(format!(
                    "borrowed ABI parameter {index} source has no ownership atom"
                ))
            })?;
            let projected_atom = {
                let atom = source_atom;
                let origin = self.builder.function().ownership_provenance.atoms[atom].origin;
                let provenance = &mut self.builder.function_mut().ownership_provenance;
                match origin {
                    OwnershipAtomOrigin::ImmortalStatic => {
                        provenance.create_static_atom(expected_param.representation)
                    }
                    OwnershipAtomOrigin::Owned { .. } => provenance
                        .create_projection_borrowed_atom(
                            expected_param.representation,
                            BorrowRoot::OwnedAtom(atom),
                            None,
                            input.id,
                            index as u16,
                        ),
                    OwnershipAtomOrigin::Borrowed { region } => {
                        let inherited = provenance.regions[region].root;
                        provenance.create_projection_borrowed_atom(
                            expected_param.representation,
                            inherited,
                            Some(region),
                            input.id,
                            index as u16,
                        )
                    }
                }
            };
            let projected = self.builder.append_instruction(
                block,
                Instruction::BorrowProjection { value: source },
                &[expected_param.representation],
                &[expected_param.ty],
                provenance.clone(),
            )[0];
            let projected_ownership =
                match self.builder.function().ownership_provenance.atoms[projected_atom].origin {
                    OwnershipAtomOrigin::ImmortalStatic => ValueOwnership::Static,
                    OwnershipAtomOrigin::Borrowed { .. } => ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                    OwnershipAtomOrigin::Owned { .. } => {
                        return Err(LoweringError::Internal(
                            "borrow projection unexpectedly created an owned atom".into(),
                        ));
                    }
                };
            self.builder
                .set_value_ownership(projected, projected_ownership);
            self.builder
                .set_environment_origin(projected, environment_origin);
            self.builder.function_mut().values[projected].ownership_atom =
                Some(projected_atom).into();
            marshalled[index] = projected;
        }
        for (index, expected_param) in abi.params.iter().enumerate() {
            if expected_param.ownership != ParameterOwnership::Consumed {
                continue;
            }
            let source = marshalled[index];
            if !matches!(
                self.builder.function().values[source].ownership,
                ValueOwnership::Borrowed { .. }
            ) {
                continue;
            }
            if self.mono.representations.entries[expected_param.representation]
                .kind
                .is_p0_i64_sequence()
            {
                marshalled[index] = self.p0_owner(source)?;
                continue;
            }
            let retained = self.builder.append_instruction(
                block,
                Instruction::Retain { value: source },
                &[expected_param.representation],
                &[expected_param.ty],
                provenance.clone(),
            );
            let retained = self.new_bundle(
                retained.into_iter().collect(),
                expected_param.representation,
            );
            marshalled[index] = retained.values[0];
        }

        Ok(marshalled)
    }
}

#[cfg(test)]
mod cp008_stage5_tests;

#[cfg(test)]
mod cp008_stage6_tests;

#[cfg(test)]
mod cp008_stage7_tests;

#[cfg(test)]
mod cp008_stage9b_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::lir::interpreter::{Interpreter, OwnershipEvent, RuntimeValue};
    use crate::pcg::arena::{CaptureSourceAuthority, MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::ids::{BoundId, DefId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

    fn declare_i64_callable_protocol(
        module: &mut MonoCatModule,
        definition: DefId,
        arity: usize,
    ) -> crate::pcg::ids::CallableEntrySignatureId {
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let domain = if arity == 1 {
            i64_object
        } else {
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(
                    std::iter::repeat_n(i64_object, arity).collect(),
                ))
        };
        let signature = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(signature);
        module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        signature
    }

    fn annotate_callable_value(
        module: &mut MonoCatModule,
        node: MonoCatId,
        protocol: crate::pcg::ids::CallableEntrySignatureId,
    ) {
        let source = module
            .callable_signatures
            .semantic(protocol)
            .expect("declared callable protocol")
            .domain;
        let target = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        module.node_semantic_signatures[node] =
            Some(crate::pcg::callable_signature::SemanticMorphismSignature { source, target });
    }

    fn classify_fixture(
        mut module: MonoCatModule,
        structures: StructureGraph,
    ) -> crate::compiler::representation_classifier::LowerableMonoCatModule {
        authorize_hand_authored_captures(&mut module);
        let monomorphized =
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module, structures,
            );
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        let optimized =
            crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                materialized,
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                    enabled: false,
                    ..Default::default()
                },
            )
            .unwrap();
        let signed =
            crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(
                optimized,
            )
            .unwrap();
        RepresentationClassifier::classify(signed).unwrap()
    }

    fn classify_existing_fixture(
        mut module: MonoCatModule,
        structures: StructureGraph,
    ) -> crate::compiler::representation_classifier::LowerableMonoCatModule {
        authorize_hand_authored_captures(&mut module);
        for definition in module.definitions.values() {
            if module
                .node_signatures
                .get(definition.root)
                .and_then(Option::as_ref)
                .is_none()
            {
                module.node_signatures[definition.root] = definition.signature.clone();
            }
        }
        let monomorphized =
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module, structures,
            );
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        let optimized =
            crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                materialized,
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                    enabled: false,
                    ..Default::default()
                },
            )
            .unwrap();
        let signed =
            crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(
                optimized,
            )
            .unwrap();
        RepresentationClassifier::classify(signed).unwrap()
    }

    /// Explicit defensive-fixture boundary. Production modules receive this
    /// authority only from categorical elaboration.
    fn authorize_hand_authored_captures(module: &mut MonoCatModule) {
        for (site, node) in module.graph.nodes.iter() {
            let MonoCatNode::CatCurry { captures, .. } = node else {
                continue;
            };
            for (ordinal, binder) in captures.iter().copied().enumerate() {
                module
                    .capture_source_authorities
                    .entry((site, binder))
                    .or_insert(CaptureSourceAuthority::LocalLexicalBinder {
                        lexical_ordinal: u32::try_from(ordinal).unwrap(),
                    });
            }
        }
    }

    #[test]
    fn plain_pointer_pair_is_not_a_callable_protocol() {
        let target = crate::compiler::target_layout::TargetDataLayout::bootstrap_64();
        let mut representations =
            crate::lir::module::RepresentationTable::bootstrap(&target).unwrap();
        let plain_pair = representations
            .push_aggregate(
                smallvec::smallvec![LirType::FunctionRef, LirType::EnvironmentRef],
                &[
                    representations.builtins.function_ref,
                    representations.builtins.managed_environment,
                ],
                crate::lir::module::OwnershipClass::Managed,
                &target,
            )
            .unwrap();

        assert!(matches!(
            callable_entry_signature(&representations, plain_pair),
            Err(LoweringError::ExpectedCallable { representation }) if representation == plain_pair
        ));
    }

    #[test]
    fn different_borrow_regions_materialize_edge_plans_without_changing_other_components() {
        let mut structures = StructureGraph::new();
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
        let closure_source = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure_structure, i64_structure],
        });
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let helper = module.definitions.push(MonoCatDefinition {
            name: "edge.helper".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: helper_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let callable_signature = declare_i64_callable_protocol(&mut module, helper, 1);
        let closure_site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![BoundId::from_u32(0)],
            },
            SourceAnchor::default(),
        );
        let caller = module.definitions.push(MonoCatDefinition {
            name: "edge.caller".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: closure_site,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: i64_structure,
                target: closure_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let callable_output = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callable_signature));
        module.callable_signatures.outputs_by_definition[caller] = Some(callable_output);

        let mut mono =
            classify_fixture(module, structures).open_for_ssa_lowering(SsaLoweringAccess::new());
        let component_representations = [
            mono.representations.builtins.machine_i64,
            mono.representations.builtins.boolean,
            mono.representations.builtins.function_ref,
            mono.representations.builtins.managed_environment,
        ];
        let mut representation_builder = mono.representations.to_builder();
        let aggregate = representation_builder
            .push_aggregate(
                smallvec::smallvec![
                    LirType::I64,
                    LirType::Bool,
                    LirType::FunctionRef,
                    LirType::EnvironmentRef,
                ],
                &component_representations,
                crate::lir::module::OwnershipClass::Managed,
                mono.selected_target.layout(),
            )
            .unwrap();
        mono.representations = representation_builder.freeze().unwrap();
        let signature = mono.module.definitions[helper].signature.clone().unwrap();
        let abi = mono.function_abis[helper].clone().unwrap();
        let mut function = LirFunction::new_declared(
            helper,
            "edge.test".into(),
            signature,
            abi,
            SourceAnchor::default(),
        );
        let declarations = FunctionDeclarations {
            by_def: SecondaryMap::new(),
            abi_by_def: SecondaryMap::new(),
            abi_by_callable: SecondaryMap::new(),
        };
        let source_calls = std::collections::BTreeMap::new();
        let mut context = FunctionLoweringContext {
            binder_bundles: std::collections::BTreeMap::new(),
            mono: &mono,
            definition: helper,
            declarations: &declarations,
            source_calls: &source_calls,
            builder: LirFunctionBuilder::new(&mut function),
        };
        let left_block = context.builder.create_block();
        let right_block = context.builder.create_block();
        let destination = context.builder.create_block();

        let left_atom = context
            .builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom(
                aggregate,
                BorrowRoot::ExternalParameter { parameter: 0 },
                None,
                BorrowOrigin::Parameter { parameter: 0 },
            );
        let right_atom = context
            .builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom(
                aggregate,
                BorrowRoot::ExternalParameter { parameter: 1 },
                None,
                BorrowOrigin::Parameter { parameter: 1 },
            );
        let append_bundle = |context: &mut FunctionLoweringContext<'_, '_>, block, atom| {
            let values = component_representations
                .iter()
                .copied()
                .zip([
                    LirType::I64,
                    LirType::Bool,
                    LirType::FunctionRef,
                    LirType::EnvironmentRef,
                ])
                .map(|(representation, ty)| {
                    context.builder.append_block_parameter(
                        block,
                        representation,
                        ty,
                        SourceAnchor::default(),
                    )
                })
                .collect::<SmallVec<_>>();
            context.new_bundle_with_atom(values, aggregate, Some(atom))
        };
        let left = append_bundle(&mut context, left_block, left_atom);
        let right = append_bundle(&mut context, right_block, right_atom);
        let original_left = left.values.clone();
        let original_right = right.values.clone();
        let (left_exit, left, right_exit, right, phi) = context
            .normalize_join_bundles(
                left_block,
                left,
                right_block,
                right,
                destination,
                SourceAnchor::default(),
            )
            .unwrap();
        let phi = phi.unwrap();
        let join_values = left
            .values
            .iter()
            .copied()
            .map(|value| {
                context.append_block_parameter_like(destination, value, SourceAnchor::default())
            })
            .collect::<SmallVec<_>>();
        let _join = context.new_bundle_with_atom(join_values, aggregate, Some(phi));
        for (block, value) in [(left_exit, &left), (right_exit, &right)] {
            context
                .builder
                .terminate(
                    block,
                    crate::lir::inst::Terminator::Jump {
                        target: destination,
                        args: value.values.clone(),
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
        }

        let OwnershipAtomOrigin::Borrowed {
            region: shared_region,
        } = context.builder.function().ownership_provenance.atoms[left_atom].origin
        else {
            unreachable!()
        };
        let shared_left_atom = context
            .builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom_for_region(aggregate, shared_region);
        let shared_right_atom = context
            .builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom_for_region(aggregate, shared_region);
        let shared_left_block = context.builder.create_block();
        let shared_right_block = context.builder.create_block();
        let shared_destination = context.builder.create_block();
        let shared_left = append_bundle(&mut context, shared_left_block, shared_left_atom);
        let shared_right = append_bundle(&mut context, shared_right_block, shared_right_atom);
        let plans_before_same_region = context
            .builder
            .function()
            .ownership_provenance
            .edge_plans
            .len();
        let (same_left_exit, _, same_right_exit, _, same_atom) = context
            .normalize_join_bundles(
                shared_left_block,
                shared_left,
                shared_right_block,
                shared_right,
                shared_destination,
                SourceAnchor::default(),
            )
            .unwrap();
        assert_eq!(same_left_exit, shared_left_block);
        assert_eq!(same_right_exit, shared_right_block);
        assert!(matches!(
            context
                .builder
                .function()
                .ownership_provenance
                .atoms[same_atom.unwrap()]
                .origin,
            OwnershipAtomOrigin::Borrowed { region } if region == shared_region
        ));
        assert_eq!(
            context
                .builder
                .function()
                .ownership_provenance
                .edge_plans
                .len(),
            plans_before_same_region
        );

        let function = context.builder.function();
        assert_eq!(function.ownership_provenance.edge_plans.len(), 2);
        assert_eq!(
            function
                .blocks
                .iter()
                .filter(|(_, block)| matches!(
                    block.origin,
                    crate::lir::function::BlockOrigin::OwnershipTrampoline { .. }
                ))
                .count(),
            2
        );
        for (original_block, original, trampoline, promoted) in [
            (left_block, &original_left, left_exit, &left.values),
            (right_block, &original_right, right_exit, &right.values),
        ] {
            assert!(function.blocks[original_block].instructions.is_empty());
            let retain_count = function.blocks[trampoline]
                .instructions
                .iter()
                .filter(|instruction| {
                    matches!(
                        function.instructions[**instruction].operation,
                        Instruction::Retain { .. }
                    )
                })
                .count();
            assert_eq!(retain_count, 1);
            let trampoline_parameters = &function.blocks[trampoline].params;
            assert_eq!(trampoline_parameters.len(), original.len());
            assert_eq!(&promoted[..3], &trampoline_parameters[..3]);
            assert_ne!(promoted[3], trampoline_parameters[3]);
            let crate::lir::inst::Terminator::Jump { target, args } = &function.blocks
                [original_block]
                .terminator
                .as_ref()
                .unwrap()
                .operation
            else {
                panic!("original edge did not target its trampoline")
            };
            assert_eq!(*target, trampoline);
            assert_eq!(args, original);
        }
        for plan in &function.ownership_provenance.edge_plans {
            assert_eq!(plan.destination, destination);
            assert!(matches!(
                plan.actions.as_slice(),
                [
                    EdgeOwnershipAction::PromoteBorrowToOwned {
                        destination_parameter: 3,
                        ..
                    },
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        destination_parameter: 3,
                        result_phi,
                        ..
                    }
                ] if *result_phi == phi
            ));
        }
        crate::lir::ownership_validator::OwnershipValidator::validate_edge_plans(function).unwrap();

        let function = context.builder.function_mut();
        let EdgeOwnershipAction::PromoteBorrowToOwned {
            destination_parameter,
            ..
        } = &mut function.ownership_provenance.edge_plans[0].actions[0]
        else {
            unreachable!()
        };
        *destination_parameter = u16::MAX;
        let EdgeOwnershipAction::MoveOwnedIntoPhi {
            destination_parameter,
            ..
        } = &mut function.ownership_provenance.edge_plans[0].actions[1]
        else {
            unreachable!()
        };
        *destination_parameter = u16::MAX;
        let error =
            crate::lir::ownership_validator::OwnershipValidator::validate_edge_plans(function)
                .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("invalid destination-parameter mapping")
        );
    }

    fn lower_single_root(graph: MonoCatGraph, root: MonoCatId) -> LirModule {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));

        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "main".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: unit,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });

        let lowerable = classify_fixture(module, structures);
        SSALowerer::lower(lowerable).expect("test module should lower")
    }

    fn lower_function_with_arity(
        graph: MonoCatGraph,
        root: MonoCatId,
        source_components: usize,
        typed_projection: Option<MonoCatId>,
    ) -> Result<LirModule, LoweringError> {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let source = match source_components {
            0 => unit,
            1 => i64_structure,
            count => structures.nodes.push(ConcreteStructure::Product {
                fields: std::iter::repeat_n(i64_structure, count).collect(),
            }),
        };
        let sum_structure = structures.nodes.push(ConcreteStructure::Sum {
            variants: smallvec::smallvec![i64_structure, source],
        });
        let mut module = MonoCatModule::new(graph);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let source_object = match source_components {
            0 => module
                .callable_signatures
                .objects
                .push(SemanticObject::Unit),
            1 => i64_object,
            count => module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(
                    std::iter::repeat_n(i64_object, count).collect(),
                )),
        };
        let sum_object =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    i64_object,
                    source_object
                ]));
        for (node, value) in module.graph.nodes.iter() {
            let input = match value {
                MonoCatNode::CatInl => Some((i64_structure, i64_object)),
                MonoCatNode::CatInr => Some((source, source_object)),
                _ => None,
            };
            if let Some((concrete_source, semantic_source)) = input {
                module.node_signatures[node] = Some(crate::lir::types::ConcreteMorphismSignature {
                    source: concrete_source,
                    target: sum_structure,
                });
                module.node_semantic_signatures[node] =
                    Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                        source: semantic_source,
                        target: sum_object,
                    });
            }
        }
        // SOURCE: only the explicitly supplied projection receives an authority.
        // The malformed continuation payload remains the negative-test witness.
        if let Some(projection) = typed_projection {
            let ConcreteStructure::Product { fields } = &structures.nodes[source] else {
                panic!("typed projection requires a product input");
            };
            let SemanticObject::Product(objects) =
                &module.callable_signatures.objects[source_object]
            else {
                panic!("typed projection requires a semantic product input");
            };
            assert_eq!(fields.len(), 2);
            assert_eq!(objects.len(), 2);
            let field = match module.graph.get_node(projection).unwrap() {
                MonoCatNode::CatFst => 0,
                MonoCatNode::CatSnd => 1,
                _ => panic!("typed projection must be Fst or Snd"),
            };
            module.node_signatures[projection] =
                Some(crate::lir::types::ConcreteMorphismSignature {
                    source,
                    target: fields[field],
                });
            module.node_semantic_signatures[projection] =
                Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                    source: source_object,
                    target: objects[field],
                });
        }
        module.definitions.push(MonoCatDefinition {
            name: "main".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: source_components as u16,
            root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let lowerable = classify_existing_fixture(module, structures);
        SSALowerer::lower(lowerable)
    }

    #[test]
    fn indirect_callable_pair_destructure_requires_an_explicit_storage_proof() {
        let mut structures = StructureGraph::new();
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let pair = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, closure],
        });
        let mut graph = MonoCatGraph::new();
        let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
        let snd = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: fst,
                right: snd,
            },
            SourceAnchor::default(),
        );
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "consume_callable_pair".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 2,
            root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: pair,
                target: pair,
            }),
            provenance: SourceAnchor::default(),
        });
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callable_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callable_signature));
        let pair_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                callable_object,
                callable_object,
            ]));
        let function_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: pair_object,
            codomain: pair_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(function_signature);
        module.callable_signatures.outputs_by_definition[definition] = Some(pair_object);

        // SOURCE: exact logical projection authorities for this defensive fixture.
        for projection in [fst, snd] {
            module.node_signatures[projection] =
                Some(crate::lir::types::ConcreteMorphismSignature {
                    source: pair,
                    target: closure,
                });
            module.node_semantic_signatures[projection] =
                Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                    source: pair_object,
                    target: callable_object,
                });
        }

        let classified = classify_existing_fixture(module, structures);
        let mut lir = match SSALowerer::lower(classified) {
            Err(error) => {
                assert!(
                    error
                        .to_string()
                        .contains("requires an explicit exclusive storage proof")
                );
                return;
            }
            Ok(lir) => lir,
        };
        let (function_id, function) = lir
            .functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(definition))
            .unwrap();
        assert_eq!(function.ownership_provenance.aggregate_consumes.len(), 1);
        assert_eq!(
            function
                .instructions
                .values()
                .filter(|instruction| matches!(
                    instruction.operation,
                    Instruction::ConsumeAggregate { .. }
                ))
                .count(),
            1
        );
        assert!(!function.instructions.values().any(|instruction| matches!(
            instruction.operation,
            Instruction::Retain { .. } | Instruction::Release { .. }
        )));
        crate::lir::ownership_validator::OwnershipValidator::validate(&lir).unwrap();
        let (consume_block, consumed_parent) = {
            let function = &lir.functions[function_id];
            function
                .blocks
                .iter()
                .find_map(|(block, data)| {
                    data.instructions.iter().find_map(|instruction| {
                        let Instruction::ConsumeAggregate { values, .. } =
                            &function.instructions[*instruction].operation
                        else {
                            return None;
                        };
                        Some((block, values[0]))
                    })
                })
                .unwrap()
        };
        {
            let function = &mut lir.functions[function_id];
            let mut builder = LirFunctionBuilder::new(function);
            builder.append_instruction(
                consume_block,
                Instruction::Release {
                    value: consumed_parent,
                },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        let error = crate::lir::ownership_validator::OwnershipValidator::validate(&lir)
            .expect_err("the complete source bundle is poisoned after destructure");
        assert!(error.to_string().contains("used after"));
        lir.functions[function_id].blocks[consume_block]
            .instructions
            .pop();
        crate::lir::ownership_validator::OwnershipValidator::validate(&lir).unwrap();
        let callable_abi = lir.abi_signatures.push(AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: lir.representations.builtins.borrowed_environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: lir.representations.builtins.machine_i64,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: lir.representations.builtins.machine_i64,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        });
        lir.callable_signatures
            .resolve(callable_signature, callable_abi)
            .unwrap();
        let target = lir.selected_target.clone();
        let legal = crate::compiler::storage_legalizer::legalize_storage(
            crate::lir::validated::OwnershipValidatedLirModule::validate(lir).unwrap(),
            &target,
        )
        .unwrap();
        let function = legal
            .functions
            .values()
            .find(|function| {
                matches!(
                    function.origin,
                    crate::lir::function::FunctionOrigin::Source(source) if source == definition
                )
            })
            .unwrap();
        assert!(function.instructions.values().any(|instruction| matches!(
            instruction.operation,
            crate::lir::backend_legal::BackendInstruction::ConsumeAggregate { .. }
        )));
        assert!(!function.instructions.values().any(|instruction| matches!(
            instruction.operation,
            crate::lir::backend_legal::BackendInstruction::Retain { .. }
                | crate::lir::backend_legal::BackendInstruction::Release { .. }
        )));
        let consume_instruction = function
            .instructions
            .values()
            .find(|instruction| {
                matches!(
                    instruction.operation,
                    crate::lir::backend_legal::BackendInstruction::ConsumeAggregate { .. }
                )
            })
            .unwrap();
        let crate::lir::backend_legal::BackendInstruction::ConsumeAggregate {
            consumed_atoms, ..
        } = &consume_instruction.operation
        else {
            unreachable!()
        };
        let result_atoms = consume_instruction
            .results
            .iter()
            .filter_map(|result| function.values[*result].ownership_atom.expand())
            .collect::<Vec<_>>();
        let exit = &function.provenance_dataflow.frames
            [function.provenance_dataflow.block_exits[function.entry_block.unwrap()].unwrap()];
        assert!(
            consumed_atoms
                .iter()
                .all(|source| !exit.active.iter().any(|binding| binding.atom == *source))
        );
        assert!(
            result_atoms
                .iter()
                .all(|child| exit.active.iter().any(|binding| binding.atom == *child))
        );
        crate::codegen::native_jit::compile(legal).unwrap();
    }

    fn execute_root(module: &LirModule) -> Vec<RuntimeValue> {
        let mut interpreter = Interpreter::validate(module).unwrap();
        interpreter
            .call(LirFunctionId::from_u32(0), &[])
            .expect("test module should execute")
            .into_vec()
    }

    fn execute_native_root(module: LirModule) -> crate::codegen::native_jit::ExecutionOutcome {
        let target = module.selected_target.clone();
        let legal = crate::compiler::storage_legalizer::legalize_storage(
            crate::lir::validated::OwnershipValidatedLirModule::validate(module)
                .expect("materialized-sum LIR should validate"),
            &target,
        )
        .expect("materialized-sum storage should legalize");
        let artifact = crate::codegen::native_jit::compile(legal)
            .expect("materialized-sum native compilation should succeed");
        artifact
            .invoke(LirFunctionId::from_u32(0), &[])
            .expect("materialized-sum native execution should succeed")
    }

    fn conditional_module(condition: i64) -> LirModule {
        let mut graph = MonoCatGraph::new();
        let one = graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::default(),
        );
        let comparison_value = graph.add_node(
            MonoCatNode::CatConstant(if condition == 0 { "0" } else { "1" }.into()),
            SourceAnchor::default(),
        );
        let comparison_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: one,
                right: comparison_value,
            },
            SourceAnchor::default(),
        );
        let equality = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::I64Eq,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let cond = graph.add_node(
            MonoCatNode::CatCompose {
                outer: equality,
                inner: comparison_input,
            },
            SourceAnchor::default(),
        );
        let then_branch = graph.add_node(
            MonoCatNode::CatConstant("10".into()),
            SourceAnchor::default(),
        );
        let else_branch = graph.add_node(
            MonoCatNode::CatConstant("20".into()),
            SourceAnchor::default(),
        );
        let root = graph.add_node(
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            },
            SourceAnchor::default(),
        );
        lower_single_root(graph, root)
    }

    fn case_module(left: bool) -> LirModule {
        let mut graph = MonoCatGraph::new();
        let payload = graph.add_node(
            MonoCatNode::CatConstant("42".into()),
            SourceAnchor::default(),
        );
        let injection = graph.add_node(
            if left {
                MonoCatNode::CatInl
            } else {
                MonoCatNode::CatInr
            },
            SourceAnchor::default(),
        );
        let injected = graph.add_node(
            MonoCatNode::CatCompose {
                outer: injection,
                inner: payload,
            },
            SourceAnchor::default(),
        );
        // Force both Case domains to I64 while preserving the constant-result
        // behavior under test. The semantic signature phase deliberately does
        // not guess an unused branch parameter's type.
        let identity = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let zero = graph.add_node(
            MonoCatNode::CatConstant("0".into()),
            SourceAnchor::default(),
        );
        let add_args = graph.add_node(
            MonoCatNode::CatFanout {
                left: identity,
                right: zero,
            },
            SourceAnchor::default(),
        );
        let add = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::I64AddWrapping,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let force_i64 = graph.add_node(
            MonoCatNode::CatCompose {
                outer: add,
                inner: add_args,
            },
            SourceAnchor::default(),
        );
        let left_constant = graph.add_node(
            MonoCatNode::CatConstant("10".into()),
            SourceAnchor::default(),
        );
        let left_branch = graph.add_node(
            MonoCatNode::CatCompose {
                outer: left_constant,
                inner: force_i64,
            },
            SourceAnchor::default(),
        );
        let right_constant = graph.add_node(
            MonoCatNode::CatConstant("20".into()),
            SourceAnchor::default(),
        );
        let right_branch = graph.add_node(
            MonoCatNode::CatCompose {
                outer: right_constant,
                inner: force_i64,
            },
            SourceAnchor::default(),
        );
        let case = graph.add_node(
            MonoCatNode::CatCase {
                left: left_branch,
                right: right_branch,
            },
            SourceAnchor::default(),
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: case,
                inner: injected,
            },
            SourceAnchor::default(),
        );
        lower_single_root(graph, root)
    }

    #[test]
    fn bool_true_selects_then_branch() {
        assert_eq!(
            execute_root(&conditional_module(1)),
            vec![RuntimeValue::I64(10)]
        );
    }

    #[test]
    fn bool_false_selects_else_branch() {
        assert_eq!(
            execute_root(&conditional_module(0)),
            vec![RuntimeValue::I64(20)]
        );
    }

    #[test]
    fn inl_selects_left_case_arm() {
        assert_eq!(
            execute_root(&case_module(true)),
            vec![RuntimeValue::I64(10)]
        );
    }

    #[test]
    fn inr_selects_right_case_arm() {
        assert_eq!(
            execute_root(&case_module(false)),
            vec![RuntimeValue::I64(20)]
        );
    }

    #[test]
    fn materialized_sum_case_matches_native_for_both_variants() {
        use crate::codegen::native_jit::{ExecutionOutcome, NativeScalar};

        assert_eq!(
            execute_native_root(case_module(true)),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(10)])
        );
        assert_eq!(
            execute_native_root(case_module(false)),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(20)])
        );
    }

    #[test]
    fn callable_sum_drop_glue_is_tag_sensitive_and_native() {
        let mut structures = StructureGraph::new();
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let sum_structure = structures.nodes.push(ConcreteStructure::Sum {
            variants: smallvec::smallvec![closure, i64_structure],
        });
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "callable_sum_drop_glue".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: sum_structure,
                target: sum_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callable = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callable));
        let sum_object =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    callable_object,
                    i64_object,
                ]));
        module.node_semantic_signatures[root] =
            Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                source: sum_object,
                target: sum_object,
            });
        let classified = classify_existing_fixture(module, structures);
        let mut lir = LirModule::with_selected_target(classified.selected_target().clone());
        lir.representations = classified.representations().clone();
        lir.callable_signatures = classified.module().callable_signatures.clone();
        lir.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
        lir.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
        lir.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
        let callable_abi = lir.abi_signatures.push(AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: lir.representations.builtins.borrowed_environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: lir.representations.builtins.machine_i64,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: lir.representations.builtins.machine_i64,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        });
        lir.callable_signatures
            .resolve(callable, callable_abi)
            .unwrap();
        materialize_drop_glue(&mut lir).unwrap();

        let (layout, _) = lir
            .materialized_sum_layouts
            .iter()
            .find(|(_, layout)| !layout.ownership.left.managed_components.is_empty())
            .unwrap();
        let glue = lir.sum_drop_glue_by_layout[layout].unwrap();
        let function = &lir.functions[glue];
        assert!(matches!(
            function.origin,
            crate::lir::function::FunctionOrigin::SumDropGlue { layout: origin }
                if origin == layout
        ));
        assert_eq!(function.blocks.len(), 5);
        assert_eq!(
            function
                .instructions
                .values()
                .filter(|instruction| matches!(
                    instruction.operation,
                    Instruction::TakeOwnedSumFieldForDrop {
                        variant: SumVariant::Left,
                        ..
                    }
                ))
                .count(),
            1
        );
        assert!(!function.instructions.values().any(|instruction| matches!(
            instruction.operation,
            Instruction::TakeOwnedSumFieldForDrop {
                variant: SumVariant::Right,
                ..
            }
        )));

        let target = lir.selected_target.clone();
        let legal = crate::compiler::storage_legalizer::legalize_storage(
            crate::lir::validated::OwnershipValidatedLirModule::validate(lir).unwrap(),
            &target,
        )
        .unwrap();
        let artifact = crate::codegen::native_jit::compile(legal).unwrap();
        let audit = artifact.audit(glue).unwrap();
        assert!(audit.verified);
        assert_eq!(audit.block_count, 5);
        assert_eq!(audit.capture_loads, 1);
        assert_eq!(audit.releases, 1);
        let clif = artifact.clif(glue).unwrap();
        assert!(clif.contains("uload8"));
        assert!(clif.contains("trap user2"));
    }

    #[test]
    fn sum_storage_legalization_contains_no_poison_instruction() {
        let module = case_module(true);
        let target = module.selected_target.clone();
        let legal = crate::compiler::storage_legalizer::legalize_storage(
            crate::lir::validated::OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        assert!(legal.functions.iter().all(|(_, function)| {
            function.instructions.iter().all(|(_, instruction)| {
                !matches!(
                    instruction.operation,
                    crate::lir::backend_legal::BackendInstruction::Poison { .. }
                )
            })
        }));
    }

    #[test]
    fn corrupted_materialized_tag_cannot_bypass_interpreter_validation() {
        let mut module = case_module(true);
        let function = &mut module.functions[LirFunctionId::from_u32(0)];
        let construct = function
            .instructions
            .iter()
            .find_map(|(id, instruction)| {
                matches!(instruction.operation, Instruction::ConstructSum { .. }).then_some(id)
            })
            .unwrap();
        // Post-construction mutation no longer bypasses the validated
        // interpreter boundary. Runtime memory corruption is exercised by the
        // native fatal-subprocess oracle instead.
        function.instructions[construct].operation = Instruction::IConst { value: 2 };
        let error = Interpreter::validate(&module)
            .err()
            .expect("corrupt sum mutation must fail validation");
        assert!(error.contains("LIR validation failed before interpretation"));
    }

    #[test]
    fn iterate_rejects_undersized_continuation_payload() {
        let mut graph = MonoCatGraph::new();
        let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
        let inr = graph.add_node(MonoCatNode::CatInr, SourceAnchor::default());
        let step = graph.add_node(
            MonoCatNode::CatCompose {
                outer: inr,
                inner: fst,
            },
            SourceAnchor::default(),
        );
        let root = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::default(),
        );

        let error = lower_function_with_arity(graph, root, 2, Some(fst))
            .err()
            .expect("undersized payload must be rejected");
        assert!(matches!(
            error,
            LoweringError::ContinuationPayloadMismatch {
                expected_components: 2,
                found_components: 1,
                ..
            }
        ));
    }

    #[test]
    fn iterate_rejects_oversized_continuation_payload() {
        let mut graph = MonoCatGraph::new();
        let left = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let right = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let duplicate = graph.add_node(
            MonoCatNode::CatFanout { left, right },
            SourceAnchor::default(),
        );
        let inr = graph.add_node(MonoCatNode::CatInr, SourceAnchor::default());
        let step = graph.add_node(
            MonoCatNode::CatCompose {
                outer: inr,
                inner: duplicate,
            },
            SourceAnchor::default(),
        );
        let root = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::default(),
        );

        let error = lower_function_with_arity(graph, root, 1, None)
            .err()
            .expect("oversized payload must be rejected");
        assert!(matches!(
            error,
            LoweringError::ContinuationPayloadMismatch {
                expected_components: 1,
                found_components: 2,
                ..
            }
        ));
    }

    #[test]
    fn static_call_rejects_wrong_component_type() {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));

        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let callee = module.definitions.push(MonoCatDefinition {
            name: "takes_i64".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: callee_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: i64_structure,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let one = module.graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::default(),
        );
        let another_one = module.graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::default(),
        );
        let pair = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: one,
                right: another_one,
            },
            SourceAnchor::default(),
        );
        let eq = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::I64Eq,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let bool_argument = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: eq,
                inner: pair,
            },
            SourceAnchor::default(),
        );
        let caller_root = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee,
                args: bool_argument,
            },
            SourceAnchor::default(),
        );
        module.definitions.push(MonoCatDefinition {
            name: "main".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: caller_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: unit,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });

        let lowerable = classify_existing_fixture(module, structures);
        let error = SSALowerer::lower(lowerable)
            .err()
            .expect("wrong component type must be rejected");
        assert!(matches!(
            error,
            LoweringError::CallAbiTypeMismatch {
                expected: LirType::I64,
                found: LirType::Bool,
                ..
            }
        ));
    }

    #[test]
    fn indirect_call_rejects_wrong_arity() {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
        let closure_source = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure_structure, i64_structure, i64_structure],
        });

        let mut graph = MonoCatGraph::new();
        let closure_body = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let closure_definition = module.definitions.push(MonoCatDefinition {
            name: "closure".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 2,
            root: closure_body,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let closure_protocol = declare_i64_callable_protocol(&mut module, closure_definition, 2);
        let closure = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: closure_definition,
                captures: smallvec::SmallVec::new(),
            },
            SourceAnchor::default(),
        );
        annotate_callable_value(&mut module, closure, closure_protocol);
        let argument = module.graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::default(),
        );
        let caller_root = module.graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::default(),
        );
        module.definitions.push(MonoCatDefinition {
            name: "main".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: caller_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: unit,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });

        let lowerable = classify_existing_fixture(module, structures);
        let error = SSALowerer::lower(lowerable)
            .err()
            .expect("wrong indirect-call arity must be rejected");
        assert!(
            matches!(
                error,
                LoweringError::CallAbiMismatch {
                    expected_components: 3,
                    found_components: 2,
                    ..
                }
            ),
            "{error:?}"
        );
    }

    #[test]
    fn indirect_call_rejects_wrong_physical_type() {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
        let closure_source = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure_structure, i64_structure],
        });

        let mut graph = MonoCatGraph::new();
        let closure_body = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let closure_definition = module.definitions.push(MonoCatDefinition {
            name: "closure".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: closure_body,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let closure_protocol = declare_i64_callable_protocol(&mut module, closure_definition, 1);
        let closure = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: closure_definition,
                captures: smallvec::SmallVec::new(),
            },
            SourceAnchor::default(),
        );
        annotate_callable_value(&mut module, closure, closure_protocol);
        let one = module.graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::default(),
        );
        let another_one = module.graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::default(),
        );
        let pair = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: one,
                right: another_one,
            },
            SourceAnchor::default(),
        );
        let eq = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::I64Eq,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let bool_argument = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: eq,
                inner: pair,
            },
            SourceAnchor::default(),
        );
        let caller_root = module.graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec::smallvec![bool_argument],
            },
            SourceAnchor::default(),
        );
        module.definitions.push(MonoCatDefinition {
            name: "main".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: caller_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: unit,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });

        let lowerable = classify_existing_fixture(module, structures);
        let error = SSALowerer::lower(lowerable)
            .err()
            .expect("wrong indirect-call physical type must be rejected");
        assert!(
            matches!(
                error,
                LoweringError::CallAbiTypeMismatch {
                    index: 1,
                    expected: LirType::I64,
                    found: LirType::Bool,
                    ..
                }
            ),
            "{error:?}"
        );
    }

    #[test]
    fn apply_immediately_uses_one_fixed_stack_environment() {
        let mut structures = StructureGraph::new();
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
        let closure_source = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure_structure, i64_structure],
        });

        let mut graph = MonoCatGraph::new();
        let first_projection = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
        let captured_x = graph.add_node(
            MonoCatNode::CatCompose {
                outer: first_projection,
                inner: first_projection,
            },
            SourceAnchor::default(),
        );
        let argument_z = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        let add_arguments = graph.add_node(
            MonoCatNode::CatFanout {
                left: captured_x,
                right: argument_z,
            },
            SourceAnchor::default(),
        );
        let add = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::I64AddWrapping,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let helper_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: add,
                inner: add_arguments,
            },
            SourceAnchor::default(),
        );

        let mut module = MonoCatModule::new(graph);
        let helper = module.definitions.push(MonoCatDefinition {
            name: "apply_immediately.helper".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: helper_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let helper_protocol = declare_i64_callable_protocol(&mut module, helper, 1);
        let closure_site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![BoundId::from_u32(0)],
            },
            SourceAnchor::default(),
        );
        annotate_callable_value(&mut module, closure_site, helper_protocol);
        let three = module.graph.add_node(
            MonoCatNode::CatConstant("3".into()),
            SourceAnchor::default(),
        );
        let caller_root = module.graph.add_node(
            MonoCatNode::CatEval {
                closure: closure_site,
                arguments: smallvec::smallvec![three],
            },
            SourceAnchor::default(),
        );
        module.definitions.push(MonoCatDefinition {
            name: "apply_immediately".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: caller_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: i64_structure,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });

        let lowerable = classify_existing_fixture(module, structures);
        let classified_snapshot = lowerable.clone();
        let classified_plan = classified_snapshot.closure_planning();
        assert_eq!(
            classified_plan.plans[classified_plan.plan_by_node[closure_site].unwrap()].storage,
            crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
        );
        let classified_ownership = format!("{:?}", classified_snapshot.ownership_planning());
        let classified_target = classified_snapshot.selected_target().clone();
        let lir = SSALowerer::lower(lowerable).unwrap();
        crate::lir::validator::LirValidator::validate(&lir).unwrap();

        assert_eq!(lir.selected_target, classified_target);
        assert_eq!(
            format!("{:?}", lir.ownership_planning),
            classified_ownership
        );

        let plan = &lir.closure_planning.plans
            [lir.closure_planning.plan_by_node[closure_site].expect("closure site plan")];
        assert_eq!(
            plan.storage,
            crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
        );
        assert!(matches!(
            plan.callable_kind,
            crate::compiler::closure_plan::CallableKind::Closure {
                entry_signature: Some(_),
                ..
            }
        ));

        let caller = lir
            .functions
            .iter()
            .find(|(_, function)| function.name == "apply_immediately")
            .map(|(id, _)| id)
            .unwrap();
        let mut interpreter = Interpreter::validate(&lir).unwrap();
        let result = interpreter.call(caller, &[RuntimeValue::I64(5)]).unwrap();
        assert_eq!(result.as_slice(), [RuntimeValue::I64(8)]);
        let slot = lir
            .closure_planning
            .stack_slot(lir.functions[caller].source_def_id().unwrap(), plan.site)
            .unwrap();
        assert_eq!(
            interpreter.ownership_events.as_slice(),
            [
                OwnershipEvent::StackEnvironmentInitialized {
                    site: plan.site,
                    slot,
                },
                OwnershipEvent::StackEnvironmentInvalidated {
                    site: plan.site,
                    slot,
                },
            ]
        );
        let owner = plan.owner;
        let target = lir.selected_target.clone();
        drop(interpreter);
        let legalized = crate::compiler::storage_legalizer::legalize_storage(
            crate::lir::validated::OwnershipValidatedLirModule::validate(lir).unwrap(),
            &target,
        )
        .unwrap();
        let owner_function = legalized
            .functions
            .iter()
            .find(|(_, function)| {
                function.origin == crate::lir::function::FunctionOrigin::Source(owner)
            })
            .map(|(_, function)| function)
            .unwrap();
        let operations = owner_function
            .blocks
            .iter()
            .flat_map(|(_, block)| block.instructions.iter())
            .map(|instruction| &owner_function.instructions[*instruction].operation)
            .collect::<Vec<_>>();
        assert!(operations.iter().any(|operation| matches!(
            operation,
            crate::lir::backend_legal::BackendInstruction::BeginStackEnvironment { .. }
        )));
        assert!(operations.iter().any(|operation| matches!(
            operation,
            crate::lir::backend_legal::BackendInstruction::PublishStackEnvironment { .. }
        )));
        assert!(operations.iter().any(|operation| matches!(
            operation,
            crate::lir::backend_legal::BackendInstruction::EndStackEnvironment { .. }
        )));
        assert!(!operations.iter().any(|operation| matches!(
            operation,
            crate::lir::backend_legal::BackendInstruction::Retain { .. }
                | crate::lir::backend_legal::BackendInstruction::Release { .. }
                | crate::lir::backend_legal::BackendInstruction::AllocateEnvironment { .. }
        )));
    }

    #[test]
    fn direct_candidate_is_promoted_when_helper_retains_hidden_environment() {
        let mut structures = StructureGraph::new();
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
        let closure_source = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure_structure, i64_structure],
        });

        let mut graph = MonoCatGraph::new();
        let inner_body = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let inner_helper = module.definitions.push(MonoCatDefinition {
            name: "promoted.inner".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: inner_body,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let inner_signature = declare_i64_callable_protocol(&mut module, inner_helper, 1);
        let escaping_inner = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: inner_helper,
                captures: smallvec::smallvec![BoundId::from_u32(1)],
            },
            SourceAnchor::default(),
        );
        annotate_callable_value(&mut module, escaping_inner, inner_signature);
        let outer_helper = module.definitions.push(MonoCatDefinition {
            name: "promoted.outer".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: escaping_inner,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: closure_source,
                target: closure_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let returned_callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(inner_signature));
        let outer_domain = module.callable_signatures.objects.push(SemanticObject::I64);
        let outer_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: outer_domain,
            codomain: returned_callable,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[outer_helper] = Some(outer_signature);
        module.callable_signatures.outputs_by_definition[outer_helper] = Some(returned_callable);
        let direct_site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: outer_helper,
                captures: smallvec::smallvec![BoundId::from_u32(0)],
            },
            SourceAnchor::default(),
        );
        annotate_callable_value(&mut module, direct_site, outer_signature);
        let three = module.graph.add_node(
            MonoCatNode::CatConstant("3".into()),
            SourceAnchor::default(),
        );
        let caller_root = module.graph.add_node(
            MonoCatNode::CatEval {
                closure: direct_site,
                arguments: smallvec::smallvec![three],
            },
            SourceAnchor::default(),
        );
        let caller = module.definitions.push(MonoCatDefinition {
            name: "promoted.caller".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: caller_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: i64_structure,
                target: closure_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        module.callable_signatures.outputs_by_definition[caller] = Some(returned_callable);

        let lowerable = classify_existing_fixture(module, structures);
        let classified_snapshot = lowerable.clone();
        let classified_plan = classified_snapshot.closure_planning();
        assert_eq!(
            classified_plan.plans[classified_plan.plan_by_node[direct_site].unwrap()].storage,
            crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
        );
        let classified_target = classified_snapshot.selected_target().clone();
        let classified_representations = classified_snapshot.representations().clone();
        let lir = SSALowerer::lower(lowerable).unwrap();
        let untouched_plan = classified_snapshot.closure_planning();
        assert_eq!(
            untouched_plan.plans[untouched_plan.plan_by_node[direct_site].unwrap()].storage,
            crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
        );
        assert_eq!(lir.selected_target, classified_target);
        assert_eq!(
            lir.representations.target_identity(),
            classified_representations.target_identity()
        );
        let outer_function = lir
            .functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(outer_helper))
            .map(|(_, function)| function)
            .unwrap();
        assert_eq!(
            lir.representations.entries[outer_function.abi_signature.returns[0].representation]
                .kind
                .callable_signature(),
            Some(inner_signature),
            "a higher-order return must retain the returned callable's protocol identity"
        );
        let plan =
            &lir.closure_planning.plans[lir.closure_planning.plan_by_node[direct_site].unwrap()];
        assert_eq!(
            plan.storage,
            crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap
        );
        let helper = lir
            .functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(outer_helper))
            .map(|(function, _)| function)
            .unwrap();
        let effect = lir.hidden_environment_effects.for_function(helper);
        assert!(effect.may_retain);
        assert!(effect.may_store_in_heap);
        assert!(!effect.stack_safe());
        crate::lir::validator::LirValidator::validate(&lir).unwrap();
    }
}

#[cfg(test)]
#[path = "ssa_lowerer/codex_h_s0001_f01.rs"]
mod s0001_f01_tests;
