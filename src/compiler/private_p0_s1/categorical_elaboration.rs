//! Genuine private Cat producer over the exact retained BoundGraph.
//! Derived from the pinned core source algorithm with distinct graph/node IDs.
//! It creates no production CatGraph and mints no production phase capability.
use super::categorical_graph::PrivateP0CategoricalGraph as CatGraph;
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::arena::{BoundGraph, SourceAnchor};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::ids::BoundId;
use crate::pcg::primitive::PrimitiveId;
use crate::pcg::private_p0_s1::PrivateP0CatId as CatId;
use crate::pcg::private_p0_s1::{
    PrivateP0BindingIdentity, PrivateP0CatNode as CatNode, PrivateP0CorePrimitive,
};
use crate::pcg::source_entry::{
    DeclaredSourceEntryV1, DeclaredSourceStageV1, GeneratedFormCoordinateV1, GeneratedLetBindingV1,
    NestedClosureLayerV1, SourceApplicationV1, SourceEntryRealizationV1, SourceTailTransferV1,
};
use crate::pcg::types::Intrinsic;
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundNodeKind {
    Variable,
    Binder,
    Hir,
    Structure,
    Lambda,
    Let,
    If,
    Apply,
    Literal,
    Constructor,
    Metadata,
    Drop,
    RcInc,
}

impl BoundNodeKind {
    pub fn of(node: &BoundNode) -> Self {
        match node {
            BoundNode::Variable(_) => Self::Variable,
            BoundNode::Binder(_) => Self::Binder,
            BoundNode::HIR(_) => Self::Hir,
            BoundNode::Structure { .. } => Self::Structure,
            BoundNode::Lambda { .. } => Self::Lambda,
            BoundNode::Let { .. } => Self::Let,
            BoundNode::If { .. } => Self::If,
            BoundNode::Apply { .. } => Self::Apply,
            BoundNode::Literal(_) => Self::Literal,
            BoundNode::Constructor { .. } => Self::Constructor,
            BoundNode::Metadata { .. } => Self::Metadata,
            BoundNode::Drop { .. } => Self::Drop,
            BoundNode::RcInc { .. } => Self::RcInc,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum ElaborationError {
    #[error("private generic selector has no resolved operation identity: {identity:?}")]
    UnspecializedPrivateSelector { identity: PrivateP0BindingIdentity },
    #[error("bound node {node:?} is missing")]
    MissingBoundNode { node: BoundId },

    #[error("bound node {node:?} has no source provenance")]
    MissingBoundProvenance { node: BoundId },

    #[error("bound variable {use_node:?} cannot resolve binder {binder:?} at {provenance:?}")]
    UnresolvedBinder {
        use_node: BoundId,
        binder: BoundId,
        provenance: SourceAnchor,
    },

    #[error("let node {let_node:?} has invalid binder {binder:?} at {provenance:?}")]
    InvalidLetBinder {
        let_node: BoundId,
        binder: BoundId,
        provenance: SourceAnchor,
    },

    #[error("lambda {lambda:?} has invalid parameter binder {parameter:?} at {provenance:?}")]
    InvalidLambdaParameter {
        lambda: BoundId,
        parameter: BoundId,
        provenance: SourceAnchor,
    },

    #[error("unexpected {kind:?} bound node {node:?} at {provenance:?}")]
    UnexpectedBoundNode {
        node: BoundId,
        kind: BoundNodeKind,
        provenance: SourceAnchor,
    },

    #[error("recursive use {use_node:?} has invalid target {target:?} at {provenance:?}")]
    InvalidRecursiveReference {
        use_node: BoundId,
        target: BoundId,
        provenance: SourceAnchor,
    },

    #[error(
        "bound variable {use_node:?} has an empty or malformed projection for {binder:?} at {provenance:?}"
    )]
    InvalidProjectionPath {
        use_node: BoundId,
        binder: BoundId,
        provenance: SourceAnchor,
    },

    #[error("generated categorical node {node:?} is missing while elaborating {source_node:?}")]
    MissingGeneratedCatNode { source_node: BoundId, node: CatId },

    #[error("node {node:?} has {count} parameters, exceeding the categorical limit")]
    ParameterCountOverflow { node: BoundId, count: usize },

    #[error("static reference {use_node:?} targets non-declaration {target:?}")]
    InvalidStaticDefinitionTarget { use_node: BoundId, target: BoundId },

    #[error("captured binder {binder:?} is absent from its lexical environment at {provenance:?}")]
    MissingCaptureLexicalOrdinal {
        binder: BoundId,
        provenance: SourceAnchor,
    },
    #[error(
        "private capture binder {binder:?} has no exact construction projection at {provenance:?}"
    )]
    InvalidCaptureConstructionPath {
        binder: BoundId,
        provenance: SourceAnchor,
    },

    #[error("bound declaration root {node:?} is missing I2A source authority")]
    MissingBoundSourceAuthority { node: BoundId },

    #[error("selected source root {node:?} has an outer lexical environment")]
    SelectedRootHasLexicalEnvironment { node: BoundId },

    #[error("selected source root {owner:?} contains unsupported hand-built Apply {node:?}")]
    UnsupportedSelectedApply { owner: BoundId, node: BoundId },

    #[error("selected source application {node:?} has no source-authorized declaration owner")]
    MissingSelectedSourceOwner { node: BoundId },

    #[error(
        "generated form {node:?} in source root {source_owner:?} has no matching binding coordinate"
    )]
    InvalidGeneratedFormCoordinate {
        source_owner: BoundId,
        node: BoundId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionStep {
    Fst,
    Snd,
}

#[derive(Debug, Clone)]
pub struct ProjectionPath {
    pub steps: SmallVec<[ProjectionStep; 4]>,
}

#[derive(Debug, Clone)]
pub struct BinderEnvironment {
    pub order: Vec<BoundId>,
    pub projections: SecondaryMap<BoundId, Option<ProjectionPath>>,
    pub capture_sources: SecondaryMap<BoundId, Option<CaptureSourceAuthority>>,
}

impl BinderEnvironment {
    pub fn new() -> Self {
        Self {
            order: Vec::new(),
            projections: SecondaryMap::new(),
            capture_sources: SecondaryMap::new(),
        }
    }

    pub fn insert(
        &mut self,
        id: BoundId,
        path: ProjectionPath,
        capture_source: CaptureSourceAuthority,
    ) {
        if self.projections.get(id).and_then(Option::as_ref).is_none() {
            self.order.push(id);
        }
        self.projections[id] = Some(path);
        self.capture_sources[id] = Some(capture_source);
    }

    pub fn get(&self, id: &BoundId) -> Option<&ProjectionPath> {
        self.projections[*id].as_ref()
    }

    // Removed values_mut, caller will iterate directly.
}

pub(crate) fn elaborate(graph: &BoundGraph) -> Result<CatGraph, ElaborationError> {
    let capacity = graph.node_count() * 2;
    let mut out = CatGraph::new_with_capacity(capacity);
    out.source_identity_context = graph.source_identity_context.clone();

    let mut ctx = ElabCtx {
        src: graph,
        out: &mut out,
        pending_static_targets: Vec::new(),
        selected_roots: graph
            .roots
            .iter()
            .copied()
            .filter(|root| {
                graph.source_root_authorities.contains_key(root)
                    && matches!(
                        graph.get_node(*root),
                        Some(BoundNode::Lambda {
                            name: Some(_),
                            params,
                            ..
                        }) if !params.is_empty()
                    )
            })
            .collect(),
        active_source_root: None,
        let_uses: BTreeMap::new(),
        selected_callable_values: BTreeMap::new(),
        selected_let_binders: BTreeMap::new(),
    };

    let env = BinderEnvironment::new();
    let old_roots = graph.roots.clone();
    let mut categorical_roots = BTreeMap::new();
    for &root_id in &old_roots {
        ctx.active_source_root = graph
            .source_root_authorities
            .contains_key(&root_id)
            .then_some(root_id);
        let new_root = ctx.abstract_node(root_id, &env)?;
        categorical_roots.insert(root_id, new_root);
        ctx.out.mark_as_root(new_root);
        if let Some(authority) = graph.source_root_authorities.get(&root_id) {
            ctx.out.source_root_binders.insert(new_root, root_id);
            ctx.out
                .source_root_authorities
                .insert(new_root, authority.clone());
            ctx.out.source_authority_required_roots.insert(new_root);
        } else if graph.source_authority_required_roots.contains(&root_id) {
            return Err(ElaborationError::MissingBoundSourceAuthority { node: root_id });
        }
        let root_metadata = if let BoundNode::Lambda {
            name: Some(n),
            params,
            ..
        } = ctx.bound_node(root_id)?
        {
            Some((n.clone(), params.len()))
        } else {
            None
        };
        if let Some((name, parameter_count)) = root_metadata {
            ctx.out.names[new_root] = name;
            ctx.out.parameter_counts[new_root] = u16::try_from(parameter_count).map_err(|_| {
                ElaborationError::ParameterCountOverflow {
                    node: root_id,
                    count: parameter_count,
                }
            })?;
        }
    }

    for (reference, use_node, target) in ctx.pending_static_targets {
        let target_root = categorical_roots
            .get(&target)
            .copied()
            .ok_or(ElaborationError::InvalidStaticDefinitionTarget { use_node, target })?;
        ctx.out.static_definition_roots[reference] = Some(target_root);
        if ctx.selected_roots.contains(&target) {
            ctx.out
                .source_entry_references
                .insert(reference, target_root);
        }
    }

    Ok(out)
}

struct ElabCtx<'a> {
    src: &'a BoundGraph,
    out: &'a mut CatGraph,
    pending_static_targets: Vec<(CatId, BoundId, BoundId)>,
    selected_roots: BTreeSet<BoundId>,
    active_source_root: Option<BoundId>,
    let_uses: BTreeMap<BoundId, Vec<CatId>>,
    // Only exact declaration references and their proper application prefixes.
    // This is producer bookkeeping, not downstream checked origin authority.
    selected_callable_values: BTreeMap<CatId, usize>,
    selected_let_binders: BTreeMap<BoundId, usize>,
}

impl<'a> ElabCtx<'a> {
    fn source_application(
        &mut self,
        source: BoundId,
        reference: CatId,
        actuals: Vec<CatId>,
        anchor: SourceAnchor,
    ) -> Result<CatId, ElaborationError> {
        let source_owner = self
            .active_source_root
            .ok_or(ElaborationError::MissingSelectedSourceOwner { node: source })?;
        let mut result = reference;
        let mut stage_calls = Vec::new();
        let mut remaining = self.selected_callable_values.get(&reference).copied();
        {
            for actual in &actuals {
                result = self.add_cat(
                    CatNode::Eval {
                        closure: result,
                        arguments: smallvec::smallvec![*actual],
                    },
                    anchor.clone(),
                );
                // This generated stage consumes exactly one whole operand. The
                // original source boundary is preserved separately below.
                self.out.application_argument_counts[result] = Some(1);
                stage_calls.push(result);
                remaining = remaining.and_then(|count| count.checked_sub(1));
                if let Some(count) = remaining.filter(|count| *count > 0) {
                    self.selected_callable_values.insert(result, count);
                }
            }
        }
        self.out.source_applications.push(SourceApplicationV1 {
            source_owner,
            source,
            reference,
            actuals: actuals.into_boxed_slice(),
            stage_calls: stage_calls.into_boxed_slice(),
        });
        Ok(result)
    }

    fn record_source_entry(
        &mut self,
        source_binder: BoundId,
        parameters: &[BoundId],
        root: CatId,
        realization: SourceEntryRealizationV1,
    ) -> Result<(), ElaborationError> {
        let mut stages = Vec::new();
        let mut construction = root;
        for ordinal in 0..parameters.len() {
            let CatNode::Curry { func, .. } = self.out.get_node(construction).ok_or(
                ElaborationError::MissingGeneratedCatNode {
                    source_node: source_binder,
                    node: construction,
                },
            )?
            else {
                return Err(ElaborationError::MissingGeneratedCatNode {
                    source_node: source_binder,
                    node: construction,
                });
            };
            let helper = *func;
            stages.push(DeclaredSourceStageV1 {
                construction,
                helper,
                applied_parameters: parameters[..ordinal].into(),
            });
            construction = helper;
        }
        self.out.source_entries.insert(
            root,
            DeclaredSourceEntryV1 {
                source_binder,
                parameter_binders: parameters.into(),
                root,
                realization,
                stages: stages.into_boxed_slice(),
            },
        );
        Ok(())
    }

    fn record_nested_closure_layers(
        &mut self,
        source: BoundId,
        parameter_count: usize,
        root: CatId,
        realization: SourceEntryRealizationV1,
    ) -> Result<(), ElaborationError> {
        let Some(source_owner) = self.active_source_root else {
            return Ok(());
        };
        // Every declaration root, including zero-arity initializers, is outside
        // the nested-lambda census. No later display-name lookup is involved.
        if source == source_owner {
            return Ok(());
        }
        let Some(GeneratedFormCoordinateV1::Lambda { ordinal }) =
            self.src.generated_form_coordinates.get(&source)
        else {
            return Err(ElaborationError::InvalidGeneratedFormCoordinate {
                source_owner,
                node: source,
            });
        };
        let lambda_ordinal = *ordinal;
        let layer_count = match realization {
            SourceEntryRealizationV1::CurriedStages => parameter_count,
            SourceEntryRealizationV1::SaturatedUnaryIterate => 1,
        };
        let mut construction = root;
        for ordinal in 0..layer_count {
            let Some(CatNode::Curry { func, .. }) = self.out.get_node(construction) else {
                return Err(ElaborationError::MissingGeneratedCatNode {
                    source_node: source,
                    node: construction,
                });
            };
            let helper = *func;
            self.out.nested_closure_layers.push(NestedClosureLayerV1 {
                source_owner,
                source,
                lambda_ordinal,
                layer_ordinal: u16::try_from(ordinal).map_err(|_| {
                    ElaborationError::ParameterCountOverflow {
                        node: source,
                        count: ordinal,
                    }
                })?,
                realization,
                construction,
                helper,
            });
            construction = helper;
        }
        Ok(())
    }

    fn add_cat(&mut self, node: CatNode, anchor: SourceAnchor) -> CatId {
        self.out.add_node(node, anchor)
    }

    fn add_curry(
        &mut self,
        func: CatId,
        captures: &[BoundId],
        lexical_environment: &BinderEnvironment,
        recursive: bool,
        anchor: SourceAnchor,
    ) -> Result<CatId, ElaborationError> {
        let capture_provenance = anchor.clone();
        let site = self.add_cat(
            CatNode::Curry {
                func,
                captures: captures.iter().copied().collect(),
            },
            anchor,
        );
        for capture in captures {
            let authority = lexical_environment
                .capture_sources
                .get(*capture)
                .and_then(|authority| *authority)
                .ok_or(ElaborationError::MissingCaptureLexicalOrdinal {
                    binder: *capture,
                    provenance: capture_provenance.clone(),
                })?;
            self.out
                .capture_source_authorities
                .insert((site, *capture), authority);
            let path = lexical_environment.get(capture).ok_or_else(|| {
                ElaborationError::InvalidCaptureConstructionPath {
                    binder: *capture,
                    provenance: capture_provenance.clone(),
                }
            })?;
            self.out.capture_source_paths.insert(
                (site, *capture),
                path.steps
                    .iter()
                    .map(|step| match step {
                        ProjectionStep::Fst => 0u16,
                        ProjectionStep::Snd => 1u16,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            );
        }
        self.out.recursive_callable_sites[site] = recursive;
        Ok(site)
    }

    fn bound_node(&self, node: BoundId) -> Result<&BoundNode, ElaborationError> {
        self.src
            .get_node(node)
            .ok_or(ElaborationError::MissingBoundNode { node })
    }

    fn source_anchor(&self, node: BoundId) -> Result<SourceAnchor, ElaborationError> {
        self.src
            .provenance
            .get(node)
            .cloned()
            .ok_or(ElaborationError::MissingBoundProvenance { node })
    }

    fn abstract_node(
        &mut self,
        node_id: BoundId,
        env: &BinderEnvironment,
    ) -> Result<CatId, ElaborationError> {
        self.abstract_node_with_tail(node_id, env, None, None)
    }

    fn prefix_environment(
        &self,
        env: &mut BinderEnvironment,
        containing_node: BoundId,
        provenance: &SourceAnchor,
    ) -> Result<(), ElaborationError> {
        for binder in env.order.clone() {
            let Some(Some(path)) = env.projections.get_mut(binder) else {
                return Err(ElaborationError::InvalidProjectionPath {
                    use_node: containing_node,
                    binder,
                    provenance: provenance.clone(),
                });
            };
            path.steps.insert(0, ProjectionStep::Fst);
        }
        Ok(())
    }

    fn projection(
        &mut self,
        use_node: BoundId,
        binder: BoundId,
        path: &ProjectionPath,
        provenance: &SourceAnchor,
    ) -> Result<CatId, ElaborationError> {
        let Some((&first, rest)) = path.steps.split_first() else {
            return Err(ElaborationError::InvalidProjectionPath {
                use_node,
                binder,
                provenance: provenance.clone(),
            });
        };

        let mut current = match first {
            ProjectionStep::Fst => self.add_cat(CatNode::Fst, provenance.clone()),
            ProjectionStep::Snd => self.add_cat(CatNode::Snd, provenance.clone()),
        };
        for step in rest {
            let outer = match step {
                ProjectionStep::Fst => self.add_cat(CatNode::Fst, provenance.clone()),
                ProjectionStep::Snd => self.add_cat(CatNode::Snd, provenance.clone()),
            };
            current = self.add_cat(
                CatNode::Compose {
                    outer,
                    inner: current,
                },
                provenance.clone(),
            );
        }
        Ok(current)
    }

    fn generated_is_empty_constant(
        &self,
        source: BoundId,
        node: CatId,
    ) -> Result<bool, ElaborationError> {
        let generated =
            self.out
                .get_node(node)
                .ok_or(ElaborationError::MissingGeneratedCatNode {
                    source_node: source,
                    node,
                })?;
        Ok(matches!(generated, CatNode::Constant(name) if name.is_empty()))
    }

    /// L1: a generated grouping or product in tail position still leaves the
    /// loop through `inl`. These forms return before the shared tail wrapper.
    fn tail_exit(
        &mut self,
        value: CatId,
        tail_context: Option<BoundId>,
        anchor: &SourceAnchor,
    ) -> CatId {
        if tail_context.is_none() {
            return value;
        }
        let inl = self.add_cat(CatNode::Inl, anchor.clone());
        self.add_cat(
            CatNode::Compose {
                outer: inl,
                inner: value,
            },
            anchor.clone(),
        )
    }

    fn abstract_right_associated_product(
        &mut self,
        children: &[BoundId],
        env: &BinderEnvironment,
        recursive_context: Option<BoundId>,
        provenance: &SourceAnchor,
    ) -> Result<Option<CatId>, ElaborationError> {
        let mut reversed = children.iter().rev();
        let Some(&last) = reversed.next() else {
            return Ok(None);
        };
        let mut product = self.abstract_node_with_tail(last, env, None, recursive_context)?;
        for &child in reversed {
            let left = self.abstract_node_with_tail(child, env, None, recursive_context)?;
            product = self.add_cat(
                CatNode::Fanout {
                    left,
                    right: product,
                },
                provenance.clone(),
            );
        }
        Ok(Some(product))
    }

    fn abstract_node_with_tail(
        &mut self,
        node_id: BoundId,
        env: &BinderEnvironment,
        tail_context: Option<BoundId>,
        recursive_context: Option<BoundId>,
    ) -> Result<CatId, ElaborationError> {
        let node = self.bound_node(node_id)?.clone();
        let anchor = self.source_anchor(node_id)?;

        match node {
            BoundNode::Lambda {
                name,
                params,
                body,
                is_recursive,
                is_tail_recursive,
                ..
            } => {
                if is_recursive && name.is_none() {
                    return Err(ElaborationError::InvalidRecursiveReference {
                        use_node: node_id,
                        target: node_id,
                        provenance: anchor,
                    });
                }
                let selected_root = self.selected_roots.contains(&node_id);
                if selected_root && !env.order.is_empty() {
                    return Err(ElaborationError::SelectedRootHasLexicalEnvironment {
                        node: node_id,
                    });
                }
                let current_recursive = (is_recursive && name.is_some()).then_some(node_id);
                if params.is_empty() {
                    let result =
                        self.abstract_node_with_tail(body, env, tail_context, current_recursive)?;
                    self.record_nested_closure_layers(
                        node_id,
                        0,
                        result,
                        SourceEntryRealizationV1::CurriedStages,
                    )?;
                    return Ok(result);
                }

                let mut current_env = env.clone();

                for (parameter_ordinal, &param) in params.iter().enumerate() {
                    if !matches!(self.bound_node(param)?, BoundNode::Binder(_)) {
                        return Err(ElaborationError::InvalidLambdaParameter {
                            lambda: node_id,
                            parameter: param,
                            provenance: anchor,
                        });
                    }
                    self.source_anchor(param)?;
                    self.prefix_environment(&mut current_env, node_id, &anchor)?;

                    current_env.insert(
                        param,
                        ProjectionPath {
                            steps: smallvec::smallvec![ProjectionStep::Snd],
                        },
                        CaptureSourceAuthority::LocalLexicalBinder {
                            lexical_ordinal: u32::try_from(env.order.len() + parameter_ordinal)
                                .map_err(|_| ElaborationError::ParameterCountOverflow {
                                    node: param,
                                    count: env.order.len() + parameter_ordinal,
                                })?,
                        },
                    );
                }

                // Multi-parameter selected entries keep their public unary
                // Curry spine. Iterate is optional, not a public tuple ABI.
                // L1 (E05-1): the private route admits only the contract's
                // selected unary root. This narrows the base formula, which
                // also admitted a nested tail-recursive lambda; before L1 the
                // private route ran no TCO, so nothing here was Iterate. A
                // nested lambda now takes the recursive Curry below.
                let use_iterate = is_tail_recursive
                    && selected_root
                    && params.len() == 1
                    && crate::pcg::phases::tco_detector::has_only_saturated_tail_self_calls(
                        self.src, node_id,
                    );
                let target_tail_id = if use_iterate { Some(node_id) } else { None };
                let abs_body = self.abstract_node_with_tail(
                    body,
                    &current_env,
                    target_tail_id,
                    current_recursive,
                )?;
                if is_recursive && name.is_some() && use_iterate {
                    // Materialize Curry(Iterate(step)): the hidden closure
                    // environment remains constant while the complete user
                    // parameter tuple is loop state.
                    let iterate = self.add_cat(
                        CatNode::Iterate {
                            step: abs_body,
                            capture_components: 1,
                            state_components: u16::try_from(params.len()).map_err(|_| {
                                ElaborationError::ParameterCountOverflow {
                                    node: node_id,
                                    count: params.len(),
                                }
                            })?,
                        },
                        anchor.clone(),
                    );
                    let result = self.add_curry(iterate, &env.order, env, true, anchor)?;
                    if selected_root {
                        self.record_source_entry(
                            node_id,
                            &params,
                            result,
                            SourceEntryRealizationV1::SaturatedUnaryIterate,
                        )?;
                    }
                    self.record_nested_closure_layers(
                        node_id,
                        params.len(),
                        result,
                        SourceEntryRealizationV1::SaturatedUnaryIterate,
                    )?;
                    return Ok(result);
                }

                // Currying proceeds from the final parameter outward. The
                // inner helper captures the outer lexical context plus every
                // already-applied parameter; each wrapping curry removes one
                // more parameter. This preserves deterministic lexical order.
                let layer_environment = |applied_parameters: usize| -> Result<_, ElaborationError> {
                    let mut layer = current_env.clone();
                    // current_env describes the final body after all parameters.
                    // This Curry is constructed earlier: strip precisely the
                    // not-yet-applied parameter prefixes from retained binders.
                    // Their actual whole-value paths are already source-derived.
                    let pending_parameters = params.len() - applied_parameters;
                    for binder in env
                        .order
                        .iter()
                        .chain(params.iter().take(applied_parameters))
                    {
                        let projection = layer
                            .projections
                            .get_mut(*binder)
                            .and_then(Option::as_mut)
                            .ok_or_else(|| ElaborationError::InvalidCaptureConstructionPath {
                                binder: *binder,
                                provenance: anchor.clone(),
                            })?;
                        if projection.steps.len() < pending_parameters
                            || projection.steps[..pending_parameters]
                                .iter()
                                .any(|step| *step != ProjectionStep::Fst)
                        {
                            return Err(ElaborationError::InvalidCaptureConstructionPath {
                                binder: *binder,
                                provenance: anchor.clone(),
                            });
                        }
                        drop(projection.steps.drain(..pending_parameters));
                    }
                    if applied_parameters > 0 {
                        for (capture_ordinal, binder) in env.order.iter().copied().enumerate() {
                            layer.capture_sources[binder] =
                                Some(CaptureSourceAuthority::CurrentEnvironmentSlot {
                                    capture_ordinal: u32::try_from(capture_ordinal).map_err(
                                        |_| ElaborationError::ParameterCountOverflow {
                                            node: binder,
                                            count: capture_ordinal,
                                        },
                                    )?,
                                });
                        }
                        for (parameter_ordinal, binder) in
                            params.iter().copied().take(applied_parameters).enumerate()
                        {
                            layer.capture_sources[binder] =
                                Some(CaptureSourceAuthority::LocalLexicalBinder {
                                    lexical_ordinal: u32::try_from(
                                        env.order.len() + parameter_ordinal,
                                    )
                                    .map_err(|_| ElaborationError::ParameterCountOverflow {
                                        node: binder,
                                        count: env.order.len() + parameter_ordinal,
                                    })?,
                                });
                        }
                    } else {
                        for binder in &env.order {
                            layer.capture_sources[*binder] = env.capture_sources[*binder];
                        }
                    }
                    Ok(layer)
                };
                let mut applied_parameters = params.len() - 1;
                let mut curry_captures = current_env.order.clone();
                curry_captures.pop();
                let authority_environment = layer_environment(applied_parameters)?;
                let mut result = self.add_curry(
                    abs_body,
                    &curry_captures,
                    &authority_environment,
                    is_recursive && name.is_some() && !selected_root,
                    anchor.clone(),
                )?;

                if params.len() > 1 {
                    for _ in 1..params.len() {
                        applied_parameters -= 1;
                        curry_captures.pop();
                        let authority_environment = layer_environment(applied_parameters)?;
                        result = self.add_curry(
                            result,
                            &curry_captures,
                            &authority_environment,
                            false,
                            anchor.clone(),
                        )?;
                    }
                }

                if selected_root {
                    self.record_source_entry(
                        node_id,
                        &params,
                        result,
                        SourceEntryRealizationV1::CurriedStages,
                    )?;
                }
                self.record_nested_closure_layers(
                    node_id,
                    params.len(),
                    result,
                    SourceEntryRealizationV1::CurriedStages,
                )?;

                if tail_context.is_some() {
                    let inr = self.add_cat(CatNode::Inr, anchor.clone());
                    Ok(self.add_cat(
                        CatNode::Compose {
                            outer: inr,
                            inner: result,
                        },
                        anchor,
                    ))
                } else {
                    Ok(result)
                }
            }

            BoundNode::Variable(binder_id) => {
                let mut res = if self.selected_roots.contains(&binder_id) {
                    let BoundNode::Lambda {
                        name: Some(name),
                        params,
                        ..
                    } = self.bound_node(binder_id)?
                    else {
                        return Err(ElaborationError::InvalidStaticDefinitionTarget {
                            use_node: node_id,
                            target: binder_id,
                        });
                    };
                    let name = name.clone();
                    let parameter_count = params.len();
                    let reference = self.add_cat(CatNode::Constant(name), anchor.clone());
                    self.selected_callable_values
                        .insert(reference, parameter_count);
                    self.pending_static_targets
                        .push((reference, node_id, binder_id));
                    reference
                } else if recursive_context == Some(binder_id) {
                    if !matches!(
                        self.bound_node(binder_id)?,
                        BoundNode::Lambda {
                            name: Some(_),
                            is_recursive: true,
                            ..
                        }
                    ) {
                        return Err(ElaborationError::InvalidRecursiveReference {
                            use_node: node_id,
                            target: binder_id,
                            provenance: anchor,
                        });
                    }
                    self.add_cat(CatNode::CurrentClosure, anchor.clone())
                } else if let Some(path) = env.get(&binder_id) {
                    let projection = self.projection(node_id, binder_id, path, &anchor)?;
                    if let Some(uses) = self.let_uses.get_mut(&binder_id) {
                        uses.push(projection);
                    }
                    if let Some(remaining) = self.selected_let_binders.get(&binder_id).copied() {
                        self.selected_callable_values.insert(projection, remaining);
                    }
                    projection
                } else {
                    match self.src.get_node(binder_id) {
                        Some(BoundNode::Lambda {
                            name: Some(name), ..
                        }) if self.src.roots.contains(&binder_id) => {
                            self.source_anchor(binder_id)?;
                            let reference =
                                self.add_cat(CatNode::Constant(name.clone()), anchor.clone());
                            self.pending_static_targets
                                .push((reference, node_id, binder_id));
                            reference
                        }
                        Some(_) | None => {
                            return Err(ElaborationError::UnresolvedBinder {
                                use_node: node_id,
                                binder: binder_id,
                                provenance: anchor,
                            });
                        }
                    }
                };

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Binder(_) => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::Binder,
                provenance: anchor,
            }),

            BoundNode::HIR(intrinsic) => {
                let mut res = self.add_cat(intrinsic_node(&intrinsic)?, anchor.clone());
                if matches!(
                    &intrinsic,
                    Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(_))
                ) {
                    self.out.private_bound_origins[res] = Some(node_id);
                }

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Structure { head, body, .. } => {
                if let Some(target_id) = tail_context {
                    if let BoundNode::Variable(v_id) = self.bound_node(head)? {
                        if *v_id == target_id
                            && crate::pcg::phases::tco_detector::self_call_is_saturated(
                                self.src, target_id, node_id,
                            )
                        {
                            let arg_eval = if body.is_empty() {
                                self.add_cat(CatNode::Unit, anchor.clone())
                            } else if body.len() == 1 {
                                let only = *body
                                    .first()
                                    .ok_or(ElaborationError::MissingBoundNode { node: head })?;
                                self.abstract_node_with_tail(only, env, None, recursive_context)?
                            } else {
                                self.abstract_right_associated_product(
                                    &body,
                                    env,
                                    recursive_context,
                                    &anchor,
                                )?
                                .ok_or(ElaborationError::MissingBoundNode { node: head })?
                            };
                            let inr = self.add_cat(CatNode::Inr, anchor.clone());
                            let transfer = self.add_cat(
                                CatNode::Compose {
                                    outer: inr,
                                    inner: arg_eval,
                                },
                                anchor,
                            );
                            if self.selected_roots.contains(&target_id) {
                                self.out.source_tail_transfers.push(SourceTailTransferV1 {
                                    source_owner: target_id,
                                    source: node_id,
                                    target: target_id,
                                    actuals: Box::new([arg_eval]),
                                    transfer,
                                });
                            }
                            return Ok(transfer);
                        }
                    }
                }

                let abs_head = self.abstract_node_with_tail(head, env, None, recursive_context)?;
                let is_primitive = matches!(self.bound_node(head)?, BoundNode::HIR(_));

                if self.selected_callable_values.contains_key(&abs_head) {
                    let actuals = body
                        .iter()
                        .map(|argument| {
                            self.abstract_node_with_tail(*argument, env, None, recursive_context)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let mut result =
                        self.source_application(node_id, abs_head, actuals, anchor.clone())?;
                    if tail_context.is_some() {
                        let inl = self.add_cat(CatNode::Inl, anchor.clone());
                        result = self.add_cat(
                            CatNode::Compose {
                                outer: inl,
                                inner: result,
                            },
                            anchor,
                        );
                    }
                    return Ok(result);
                }

                let mut res = if body.is_empty() {
                    let unit = self.add_cat(CatNode::Unit, anchor.clone());
                    if is_primitive {
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: unit,
                            },
                            anchor.clone(),
                        )
                    } else {
                        if self.generated_is_empty_constant(node_id, abs_head)? {
                            return Ok(self.tail_exit(unit, tail_context, &anchor));
                        }
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments: SmallVec::new(),
                            },
                            anchor.clone(),
                        )
                    }
                } else if body.len() == 1 {
                    let only = *body
                        .first()
                        .ok_or(ElaborationError::MissingBoundNode { node: head })?;
                    let abs_arg =
                        self.abstract_node_with_tail(only, env, None, recursive_context)?;
                    if is_primitive {
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: abs_arg,
                            },
                            anchor.clone(),
                        )
                    } else {
                        if self.generated_is_empty_constant(node_id, abs_head)? {
                            return Ok(self.tail_exit(abs_arg, tail_context, &anchor));
                        }
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments: smallvec::smallvec![abs_arg],
                            },
                            anchor.clone(),
                        )
                    }
                } else {
                    let is_product = self.generated_is_empty_constant(node_id, abs_head)?;
                    if is_primitive || is_product {
                        let current_product = self
                            .abstract_right_associated_product(
                                &body,
                                env,
                                recursive_context,
                                &anchor,
                            )?
                            .ok_or(ElaborationError::MissingBoundNode { node: head })?;
                        if is_product {
                            return Ok(self.tail_exit(current_product, tail_context, &anchor));
                        }
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: current_product,
                            },
                            anchor.clone(),
                        )
                    } else {
                        let arguments = body
                            .iter()
                            .map(|argument| {
                                self.abstract_node_with_tail(
                                    *argument,
                                    env,
                                    None,
                                    recursive_context,
                                )
                            })
                            .collect::<Result<SmallVec<[CatId; 4]>, ElaborationError>>()?;
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments,
                            },
                            anchor.clone(),
                        )
                    }
                };

                if matches!(self.out.get_node(res), Some(CatNode::Eval { .. })) {
                    // The source owns logical arity, including zero versus one
                    // Unit and one product versus several whole arguments.
                    self.out.application_argument_counts[res] = Some(body.len());
                }

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                let abs_cond =
                    self.abstract_node_with_tail(condition, env, None, recursive_context)?;
                let abs_then = self.abstract_node_with_tail(
                    then_branch,
                    env,
                    tail_context,
                    recursive_context,
                )?;
                let abs_else = self.abstract_node_with_tail(
                    else_branch,
                    env,
                    tail_context,
                    recursive_context,
                )?;

                Ok(self.add_cat(
                    CatNode::If {
                        cond: abs_cond,
                        then_branch: abs_then,
                        else_branch: abs_else,
                    },
                    anchor,
                ))
            }

            BoundNode::Let {
                pattern,
                value,
                body,
            } => {
                if !matches!(self.bound_node(pattern)?, BoundNode::Binder(_)) {
                    return Err(ElaborationError::InvalidLetBinder {
                        let_node: node_id,
                        binder: pattern,
                        provenance: anchor,
                    });
                }
                self.source_anchor(pattern)?;

                let abs_value =
                    self.abstract_node_with_tail(value, env, None, recursive_context)?;
                if self.active_source_root.is_some() {
                    self.let_uses.insert(pattern, Vec::new());
                }
                if let Some(remaining) = self.selected_callable_values.get(&abs_value).copied() {
                    self.selected_let_binders.insert(pattern, remaining);
                }
                let mut body_env = env.clone();
                self.prefix_environment(&mut body_env, node_id, &anchor)?;
                body_env.insert(
                    pattern,
                    ProjectionPath {
                        steps: smallvec::smallvec![ProjectionStep::Snd],
                    },
                    CaptureSourceAuthority::LocalLexicalBinder {
                        lexical_ordinal: u32::try_from(env.order.len()).map_err(|_| {
                            ElaborationError::ParameterCountOverflow {
                                node: pattern,
                                count: env.order.len(),
                            }
                        })?,
                    },
                );
                let abs_body =
                    self.abstract_node_with_tail(body, &body_env, tail_context, recursive_context)?;
                self.selected_let_binders.remove(&pattern);
                let curried_body =
                    self.add_curry(abs_body, &env.order, env, false, anchor.clone())?;

                let invocation = self.add_cat(
                    CatNode::Eval {
                        closure: curried_body,
                        arguments: smallvec::smallvec![abs_value],
                    },
                    anchor,
                );
                if let Some(source_owner) = self.active_source_root {
                    let uses = self.let_uses.remove(&pattern).unwrap_or_default();
                    let Some(GeneratedFormCoordinateV1::Let { ordinal }) =
                        self.src.generated_form_coordinates.get(&node_id)
                    else {
                        return Err(ElaborationError::InvalidGeneratedFormCoordinate {
                            source_owner,
                            node: node_id,
                        });
                    };
                    self.out.generated_let_bindings.push(GeneratedLetBindingV1 {
                        source_owner,
                        source: node_id,
                        occurrence: *ordinal,
                        binder: pattern,
                        value: abs_value,
                        construction: curried_body,
                        invocation,
                        parameter_ordinal: 0,
                        uses: uses.into_boxed_slice(),
                    });
                }
                Ok(invocation)
            }

            BoundNode::Literal(value) => {
                let mut res = self.add_cat(CatNode::Constant(value), anchor.clone());
                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Constructor { name, fields } => {
                let mut res = if fields.is_empty() {
                    self.add_cat(CatNode::Constant(name), anchor.clone())
                } else {
                    let ctor = self.add_cat(
                        CatNode::Primitive {
                            name: name.clone(),
                            arity: fields.len(),
                        },
                        anchor.clone(),
                    );

                    let current_product = self
                        .abstract_right_associated_product(
                            &fields,
                            env,
                            recursive_context,
                            &anchor,
                        )?
                        .ok_or(ElaborationError::MissingBoundNode { node: node_id })?;

                    self.add_cat(
                        CatNode::Compose {
                            outer: ctor,
                            inner: current_product,
                        },
                        anchor.clone(),
                    )
                };
                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Apply { func, args } => {
                // BindingResolver's selected textual path produces Structure.
                // Do not silently apply its saturation rule to a packed fixture.
                if let Some(owner) = self.active_source_root {
                    return Err(ElaborationError::UnsupportedSelectedApply {
                        owner,
                        node: node_id,
                    });
                }
                if let Some(target_id) = tail_context {
                    if let BoundNode::Variable(v_id) = self.bound_node(func)? {
                        if *v_id == target_id {
                            let arg_eval =
                                self.abstract_node_with_tail(args, env, None, recursive_context)?;
                            let inr = self.add_cat(CatNode::Inr, anchor.clone());
                            return Ok(self.add_cat(
                                CatNode::Compose {
                                    outer: inr,
                                    inner: arg_eval,
                                },
                                anchor,
                            ));
                        }
                    }
                }

                let f = self.abstract_node_with_tail(func, env, None, recursive_context)?;
                let a = self.abstract_node_with_tail(args, env, None, recursive_context)?;
                let is_primitive = matches!(self.bound_node(func)?, BoundNode::HIR(_));

                // Preserve the source application boundary independently of
                // the packed categorical argument value. The callee must not
                // later be consulted to decide zero-vs-Unit or product
                // grouping.
                let logical_argument_count = match self.bound_node(args)? {
                    BoundNode::Structure { body, .. } => body.len(),
                    _ => 1,
                };

                let mut res = if is_primitive {
                    self.add_cat(CatNode::Compose { outer: f, inner: a }, anchor.clone())
                } else {
                    let application = self.add_cat(
                        CatNode::Eval {
                            closure: f,
                            arguments: smallvec::smallvec![a],
                        },
                        anchor.clone(),
                    );
                    self.out.application_argument_counts[application] =
                        Some(logical_argument_count);
                    application
                };

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Metadata { .. } => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::Metadata,
                provenance: anchor,
            }),
            BoundNode::Drop { .. } => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::Drop,
                provenance: anchor,
            }),
            BoundNode::RcInc { .. } => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::RcInc,
                provenance: anchor,
            }),
        }
    }
}
fn intrinsic_node(intrinsic: &Intrinsic) -> Result<CatNode, ElaborationError> {
    let legacy = |name: &str, arity| CatNode::Primitive {
        name: name.into(),
        arity,
    };
    let primitive = match intrinsic {
        Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(operation)) => {
            return Ok(CatNode::P0 {
                operation: *operation,
                arity: 1,
            });
        }
        Intrinsic::PrivateP0(identity) => {
            return Err(ElaborationError::UnspecializedPrivateSelector {
                identity: *identity,
            });
        }
        Intrinsic::AddChecked => PrimitiveId::I64AddChecked,
        Intrinsic::AddWrapping => PrimitiveId::I64AddWrapping,
        Intrinsic::AddSaturating => PrimitiveId::I64AddSaturating,
        Intrinsic::SubChecked => PrimitiveId::I64SubChecked,
        Intrinsic::SubWrapping => PrimitiveId::I64SubWrapping,
        Intrinsic::SubSaturating => PrimitiveId::I64SubSaturating,
        Intrinsic::MulChecked => PrimitiveId::I64MulChecked,
        Intrinsic::MulWrapping => PrimitiveId::I64MulWrapping,
        Intrinsic::MulSaturating => PrimitiveId::I64MulSaturating,
        Intrinsic::NegChecked => PrimitiveId::I64NegChecked,
        Intrinsic::NegWrapping => PrimitiveId::I64NegWrapping,
        Intrinsic::NegSaturating => PrimitiveId::I64NegSaturating,
        Intrinsic::DivChecked => PrimitiveId::I64DivChecked,
        Intrinsic::ModChecked => PrimitiveId::I64ModChecked,
        Intrinsic::ShiftLeftChecked => PrimitiveId::I64ShiftLeftChecked,
        Intrinsic::ShiftRightChecked => PrimitiveId::I64ShiftRightChecked,
        Intrinsic::Eq => PrimitiveId::I64Eq,
        Intrinsic::Neq => PrimitiveId::I64Ne,
        Intrinsic::Lt => PrimitiveId::I64Lt,
        Intrinsic::Lte => PrimitiveId::I64Le,
        Intrinsic::Gt => PrimitiveId::I64Gt,
        Intrinsic::Gte => PrimitiveId::I64Ge,
        Intrinsic::And => PrimitiveId::BoolAnd,
        Intrinsic::Or => PrimitiveId::BoolOr,
        Intrinsic::Not => PrimitiveId::BoolNot,
        // These retain their legacy names and fail only if monomorphization
        // reaches them. Elaboration does not introduce new rejection behavior.
        Intrinsic::TupleNew => return Ok(legacy("tuple_new", 0)),
        Intrinsic::TupleGet => return Ok(legacy("tuple_get", 2)),
        Intrinsic::TupleSet => return Ok(legacy("tuple_set", 3)),
        Intrinsic::IsVariant => return Ok(legacy("is_variant", 2)),
        Intrinsic::GetField => return Ok(legacy("get_field", 2)),
        Intrinsic::Panic => return Ok(legacy("panic", 1)),
        Intrinsic::Print => return Ok(legacy("print", 1)),
        Intrinsic::Inl => return Ok(CatNode::Inl),
        Intrinsic::Inr => return Ok(CatNode::Inr),
    };
    Ok(CatNode::ResolvedPrimitive {
        primitive: PrivateP0CorePrimitive::from_production(primitive)
            .expect("the genuine production27 enum is the complete core label domain"),
        arity: primitive.semantic_arity(),
    })
}
