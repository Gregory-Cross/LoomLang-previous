use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::arena::{BoundGraph, CatGraph, SourceAnchor};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::cat_node::CatNode;
use crate::pcg::ids::{BoundId, CatId};
use crate::pcg::primitive::PrimitiveId;
use crate::pcg::source_entry::{
    DeclaredSourceEntryV1, DeclaredSourceStageV1, GeneratedFormCoordinateV1, GeneratedLetBindingV1,
    NestedCaptureBindingV1, NestedClosureLayerV1, SourceApplicationV1, SourceEntryRealizationV1,
    SourceTailTransferV1,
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
pub enum ElaborationError {
    #[error(transparent)]
    PrivateP0ProductionGate(#[from] crate::compiler::errors::PrivateP0ProductionGateError),
    #[error("private source binding inspection failed: {message}")]
    PrivateSourceInspection { message: String },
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

pub fn elaborate(graph: &BoundGraph) -> Result<CatGraph, ElaborationError> {
    if let Some(error) = crate::compiler::private_p0_s1::first_production_gate_error(graph)
        .map_err(|error| ElaborationError::PrivateSourceInspection {
            message: error.to_string(),
        })?
    {
        return Err(error.into());
    }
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

// A pending item is one suspended predecessor call. Environments are shared
// only within this invocation; cloning a lexical environment still occurs at
// the same Lambda/Let/capture boundaries. The entry adds one root-env clone.
enum AbstractWork {
    Node {
        node: BoundId,
        environment: std::rc::Rc<BinderEnvironment>,
        tail: Option<BoundId>,
        recursive: Option<BoundId>,
    },
    Product {
        children: SmallVec<[BoundId; 4]>,
        environment: std::rc::Rc<BinderEnvironment>,
        recursive: Option<BoundId>,
        anchor: SourceAnchor,
    },
    ProductFold {
        remaining: SmallVec<[BoundId; 4]>,
        product: Option<CatId>,
        environment: std::rc::Rc<BinderEnvironment>,
        recursive: Option<BoundId>,
        anchor: SourceAnchor,
    },
    Then(
        Box<
            dyn for<'a> FnOnce(
                &mut ElabCtx<'a>,
                &mut Vec<AbstractWork>,
                &mut Vec<CatId>,
            ) -> Result<(), ElaborationError>,
        >,
    ),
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

    /// Records the exact capture-binding Curry created for a nested lambda that
    /// captures an enclosing recursive callable. `helper` is that Curry's
    /// function: the nested lambda's own elaborated result.
    fn record_nested_capture_binding(
        &mut self,
        source: BoundId,
        construction: CatId,
        helper: CatId,
    ) -> Result<(), ElaborationError> {
        let Some(source_owner) = self.active_source_root else {
            return Ok(());
        };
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
        self.out
            .nested_capture_bindings
            .push(NestedCaptureBindingV1 {
                source_owner,
                source,
                lambda_ordinal: *ordinal,
                construction,
                helper,
            });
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

    // Follow expression edges only: a Variable's target is lexical identity,
    // not another expression to enter. Descendant lambdas matter here because
    // binding records a capture on the immediate user, not every enclosing one.
    fn references_binder(&self, root: BoundId, binder: BoundId) -> Result<bool, ElaborationError> {
        let mut pending = vec![root];
        let mut visited = BTreeSet::new();
        while let Some(node) = pending.pop() {
            if !visited.insert(node) {
                continue;
            }
            match self.bound_node(node)? {
                BoundNode::Variable(target) if *target == binder => return Ok(true),
                BoundNode::Structure { head, body, .. } => {
                    pending.push(*head);
                    pending.extend(body.iter().copied());
                }
                BoundNode::Lambda { body, .. } => pending.push(*body),
                BoundNode::Let { value, body, .. } => pending.extend([*value, *body]),
                BoundNode::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    pending.extend([*condition, *then_branch, *else_branch]);
                }
                BoundNode::Apply { func, args } => pending.extend([*func, *args]),
                BoundNode::Constructor { fields, .. } => pending.extend(fields.iter().copied()),
                BoundNode::Metadata { target, .. } => pending.push(*target),
                BoundNode::Drop { value, cascade } | BoundNode::RcInc { value, cascade } => {
                    pending.push(*value);
                    pending.extend(cascade.iter().copied());
                }
                BoundNode::Variable(_)
                | BoundNode::Binder(_)
                | BoundNode::HIR(_)
                | BoundNode::Literal(_) => {}
            }
        }
        Ok(false)
    }

    fn abstract_node_with_tail(
        &mut self,
        node_id: BoundId,
        env: &BinderEnvironment,
        tail_context: Option<BoundId>,
        recursive_context: Option<BoundId>,
    ) -> Result<CatId, ElaborationError> {
        self.run_abstract_work(AbstractWork::Node {
            node: node_id,
            environment: std::rc::Rc::new(env.clone()),
            tail: tail_context,
            recursive: recursive_context,
        })
    }

    fn abstract_right_associated_product(
        &mut self,
        mut children: SmallVec<[BoundId; 4]>,
        environment: std::rc::Rc<BinderEnvironment>,
        recursive: Option<BoundId>,
        anchor: SourceAnchor,
        pending: &mut Vec<AbstractWork>,
    ) {
        let last = children.pop().expect("nonempty product request");
        pending.push(AbstractWork::ProductFold {
            remaining: children,
            product: None,
            environment: environment.clone(),
            recursive,
            anchor,
        });
        pending.push(AbstractWork::Node {
            node: last,
            environment,
            tail: None,
            recursive,
        });
    }

    fn run_abstract_work(&mut self, first: AbstractWork) -> Result<CatId, ElaborationError> {
        let mut pending = vec![first];
        let mut results = Vec::new();
        while let Some(work) = pending.pop() {
            match work {
                AbstractWork::Node {
                    node,
                    environment,
                    tail,
                    recursive,
                } => {
                    self.schedule_abstract_node(
                        node,
                        environment,
                        tail,
                        recursive,
                        &mut pending,
                        &mut results,
                    )?;
                }
                AbstractWork::Then(continuation) => continuation(self, &mut pending, &mut results)?,
                AbstractWork::Product {
                    children,
                    environment,
                    recursive,
                    anchor,
                } => {
                    self.abstract_right_associated_product(
                        children,
                        environment,
                        recursive,
                        anchor,
                        &mut pending,
                    );
                }
                AbstractWork::ProductFold {
                    mut remaining,
                    product,
                    environment,
                    recursive,
                    anchor,
                } => {
                    let child = results.pop().expect("completed product operand");
                    let product = match product {
                        None => child,
                        Some(right) => {
                            self.add_cat(CatNode::Fanout { left: child, right }, anchor.clone())
                        }
                    };
                    if let Some(next) = remaining.pop() {
                        pending.push(AbstractWork::ProductFold {
                            remaining,
                            product: Some(product),
                            environment: environment.clone(),
                            recursive,
                            anchor,
                        });
                        pending.push(AbstractWork::Node {
                            node: next,
                            environment,
                            tail: None,
                            recursive,
                        });
                    } else {
                        results.push(product);
                    }
                }
            }
        }
        debug_assert_eq!(results.len(), 1);
        Ok(results.pop().expect("completed elaboration request"))
    }

    fn schedule_abstract_node(
        &mut self,
        node_id: BoundId,
        environment: std::rc::Rc<BinderEnvironment>,
        tail_context: Option<BoundId>,
        recursive_context: Option<BoundId>,
        pending: &mut Vec<AbstractWork>,
        results: &mut Vec<CatId>,
    ) -> Result<(), ElaborationError> {
        let node = self.bound_node(node_id)?.clone();
        let anchor = self.source_anchor(node_id)?;
        let env = environment.as_ref();
        if let Some(enclosing) = recursive_context
            && enclosing != node_id
            && !self.src.roots.contains(&enclosing)
            && env.get(&enclosing).is_none()
            && matches!(&node, BoundNode::Lambda { .. })
            && self.references_binder(node_id, enclosing)?
        {
            // The enclosing callable is a value at this construction site.
            // Introduce the exact Lambda BoundId as a lexical binder, just as
            // `let {saved, self, nested_lambda}` does for an explicit alias.
            // The nested lambda still establishes its own recursive context.
            let mut capture_env = env.clone();
            self.prefix_environment(&mut capture_env, node_id, &anchor)?;
            capture_env.insert(
                enclosing,
                ProjectionPath {
                    steps: smallvec::smallvec![ProjectionStep::Snd],
                },
                CaptureSourceAuthority::LocalLexicalBinder {
                    lexical_ordinal: u32::try_from(env.order.len()).map_err(|_| {
                        ElaborationError::ParameterCountOverflow {
                            node: enclosing,
                            count: env.order.len(),
                        }
                    })?,
                },
            );
            let value = self.add_cat(CatNode::CurrentClosure, anchor.clone());
            let outer_environment = environment.clone();
            pending.push(AbstractWork::Then(Box::new(
                move |ctx, _pending, results| {
                    let env = outer_environment.as_ref();
                    let body = results.pop().expect("completed capture body");
                    let _retained_node = node;
                    let result = (|| -> Result<CatId, ElaborationError> {
                        let binding =
                            ctx.add_curry(body, &env.order, env, false, anchor.clone())?;
                        ctx.record_nested_capture_binding(node_id, binding, body)?;
                        return Ok(ctx.add_cat(
                            CatNode::Eval {
                                closure: binding,
                                arguments: smallvec::smallvec![value],
                            },
                            anchor,
                        ));
                    })();
                    results.push(result?);
                    Ok(())
                },
            )));
            pending.push(AbstractWork::Node {
                node: node_id,
                environment: std::rc::Rc::new(capture_env),
                tail: tail_context,
                recursive: recursive_context,
            });
            return Ok(());
        }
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
                    pending.push(AbstractWork::Then(Box::new(
                        move |ctx, _pending, results| {
                            let result = results.pop().expect("completed zero-parameter body");
                            let result = (|| -> Result<CatId, ElaborationError> {
                                ctx.record_nested_closure_layers(
                                    node_id,
                                    0,
                                    result,
                                    SourceEntryRealizationV1::CurriedStages,
                                )?;
                                Ok(result)
                            })();
                            results.push(result?);
                            Ok(())
                        },
                    )));
                    pending.push(AbstractWork::Node {
                        node: body,
                        environment: environment,
                        tail: tail_context,
                        recursive: current_recursive,
                    });
                    return Ok(());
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
                let use_iterate = is_tail_recursive
                    && (!selected_root
                        || (params.len() == 1
                            && crate::pcg::phases::tco_detector::has_only_saturated_tail_self_calls(
                                self.src, node_id,
                            )));
                let target_tail_id = if use_iterate { Some(node_id) } else { None };
                let child_environment = std::rc::Rc::new(current_env);
                let retained_environment = child_environment.clone();
                let outer_environment = environment.clone();
                pending.push(AbstractWork::Then(Box::new(
                    move |ctx, _pending, results| {
                        let env = outer_environment.as_ref();
                        let current_env = retained_environment.as_ref();
                        let abs_body = results.pop().expect("completed lambda body");
                        let result =
                            (|| -> Result<CatId, ElaborationError> {
                                if is_recursive && name.is_some() && use_iterate {
                                    // Materialize Curry(Iterate(step)): the hidden closure
                                    // environment remains constant while the complete user
                                    // parameter tuple is loop state.
                                    let iterate = ctx.add_cat(
                                        CatNode::Iterate {
                                            step: abs_body,
                                            capture_components: 1,
                                            state_components: u16::try_from(params.len()).map_err(
                                                |_| ElaborationError::ParameterCountOverflow {
                                                    node: node_id,
                                                    count: params.len(),
                                                },
                                            )?,
                                        },
                                        anchor.clone(),
                                    );
                                    let result =
                                        ctx.add_curry(iterate, &env.order, env, true, anchor)?;
                                    if selected_root {
                                        ctx.record_source_entry(
                                            node_id,
                                            &params,
                                            result,
                                            SourceEntryRealizationV1::SaturatedUnaryIterate,
                                        )?;
                                    }
                                    ctx.record_nested_closure_layers(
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
                                let layer_environment =
                                    |applied_parameters: usize| -> Result<_, ElaborationError> {
                                        let mut layer = current_env.clone();
                                        if applied_parameters > 0 {
                                            for (capture_ordinal, binder) in
                                                env.order.iter().copied().enumerate()
                                            {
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
                                            for (parameter_ordinal, binder) in params
                                                .iter()
                                                .copied()
                                                .take(applied_parameters)
                                                .enumerate()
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
                                                layer.capture_sources[*binder] =
                                                    env.capture_sources[*binder];
                                            }
                                        }
                                        Ok(layer)
                                    };
                                let mut applied_parameters = params.len() - 1;
                                let mut curry_captures = current_env.order.clone();
                                curry_captures.pop();
                                let authority_environment = layer_environment(applied_parameters)?;
                                let mut result = ctx.add_curry(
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
                                        let authority_environment =
                                            layer_environment(applied_parameters)?;
                                        result = ctx.add_curry(
                                            result,
                                            &curry_captures,
                                            &authority_environment,
                                            false,
                                            anchor.clone(),
                                        )?;
                                    }
                                }

                                if selected_root {
                                    ctx.record_source_entry(
                                        node_id,
                                        &params,
                                        result,
                                        SourceEntryRealizationV1::CurriedStages,
                                    )?;
                                }
                                ctx.record_nested_closure_layers(
                                    node_id,
                                    params.len(),
                                    result,
                                    SourceEntryRealizationV1::CurriedStages,
                                )?;

                                if tail_context.is_some() {
                                    // A constructed callable terminates the enclosing Iterate.
                                    let inl = ctx.add_cat(CatNode::Inl, anchor.clone());
                                    Ok(ctx.add_cat(
                                        CatNode::Compose {
                                            outer: inl,
                                            inner: result,
                                        },
                                        anchor,
                                    ))
                                } else {
                                    Ok(result)
                                }
                            })();
                        results.push(result?);
                        Ok(())
                    },
                )));
                pending.push(AbstractWork::Node {
                    node: body,
                    environment: child_environment,
                    tail: target_tail_id,
                    recursive: current_recursive,
                });
            }
            BoundNode::Structure { head, body, .. } => {
                if let Some(target_id) = tail_context {
                    if let BoundNode::Variable(v_id) = self.bound_node(head)? {
                        if *v_id == target_id
                            && crate::pcg::phases::tco_detector::self_call_is_saturated(
                                self.src, target_id, node_id,
                            )
                        {
                            let tail_anchor = anchor.clone();
                            pending.push(AbstractWork::Then(Box::new(
                                move |ctx, _pending, results| {
                                    let anchor = tail_anchor;
                                    let arg_eval = results.pop().expect("completed tail arguments");
                                    let result = (|| -> Result<CatId, ElaborationError> {
                                        let inr = ctx.add_cat(CatNode::Inr, anchor.clone());
                                        let transfer = ctx.add_cat(
                                            CatNode::Compose {
                                                outer: inr,
                                                inner: arg_eval,
                                            },
                                            anchor,
                                        );
                                        if ctx.selected_roots.contains(&target_id) {
                                            ctx.out.source_tail_transfers.push(
                                                SourceTailTransferV1 {
                                                    source_owner: target_id,
                                                    source: node_id,
                                                    target: target_id,
                                                    actuals: Box::new([arg_eval]),
                                                    transfer,
                                                },
                                            );
                                        }
                                        Ok(transfer)
                                    })();
                                    results.push(result?);
                                    Ok(())
                                },
                            )));
                            if body.is_empty() {
                                results.push(self.add_cat(CatNode::Unit, anchor.clone()));
                            } else if body.len() == 1 {
                                pending.push(AbstractWork::Node {
                                    node: body[0],
                                    environment: environment,
                                    tail: None,
                                    recursive: recursive_context,
                                });
                            } else {
                                pending.push(AbstractWork::Product {
                                    children: body,
                                    environment,
                                    recursive: recursive_context,
                                    anchor,
                                });
                            }
                            return Ok(());
                        }
                    }
                }
                let outer_environment = environment.clone();
                let continuation_anchor = anchor.clone();
                pending.push(AbstractWork::Then(Box::new(
                    move |ctx, pending, results| {
                        let environment = outer_environment;
                        let anchor = continuation_anchor;
                        let abs_head = results.pop().expect("completed structure head");
                        let is_primitive = matches!(ctx.bound_node(head)?, BoundNode::HIR(_));
                        if ctx.selected_callable_values.contains_key(&abs_head) {
                            let result_base = results.len();
                            pending.push(AbstractWork::Then(Box::new(
                                move |ctx, _pending, results| {
                                    let actuals = results.split_off(result_base);
                                    let result = (|| -> Result<CatId, ElaborationError> {
                                        let mut result = ctx.source_application(
                                            node_id,
                                            abs_head,
                                            actuals,
                                            anchor.clone(),
                                        )?;
                                        if tail_context.is_some() {
                                            let inl = ctx.add_cat(CatNode::Inl, anchor.clone());
                                            result = ctx.add_cat(
                                                CatNode::Compose {
                                                    outer: inl,
                                                    inner: result,
                                                },
                                                anchor,
                                            );
                                        }
                                        Ok(result)
                                    })();
                                    results.push(result?);
                                    Ok(())
                                },
                            )));
                            for &argument in body.iter().rev() {
                                pending.push(AbstractWork::Node {
                                    node: argument,
                                    environment: environment.clone(),
                                    tail: None,
                                    recursive: recursive_context,
                                });
                            }
                            return Ok(());
                        }
                        let is_product = if body.len() > 1 {
                            ctx.generated_is_empty_constant(node_id, abs_head)?
                        } else {
                            false
                        };
                        let result_base = results.len();
                        let count = body.len();
                        let scheduled_body = body.clone();
                        let scheduled_anchor = anchor.clone();
                        let retained_environment = environment.clone();
                        pending.push(AbstractWork::Then(Box::new(
                            move |ctx, _pending, results| {
                                let _environment = retained_environment;
                                let result = (|| -> Result<CatId, ElaborationError> {
                                    let mut res = if body.is_empty() {
                                        let unit = ctx.add_cat(CatNode::Unit, anchor.clone());
                                        if is_primitive {
                                            ctx.add_cat(
                                                CatNode::Compose {
                                                    outer: abs_head,
                                                    inner: unit,
                                                },
                                                anchor.clone(),
                                            )
                                        } else {
                                            if ctx.generated_is_empty_constant(node_id, abs_head)? {
                                                return Ok(unit);
                                            }
                                            ctx.add_cat(
                                                CatNode::Eval {
                                                    closure: abs_head,
                                                    arguments: SmallVec::new(),
                                                },
                                                anchor.clone(),
                                            )
                                        }
                                    } else if body.len() == 1 {
                                        let only = *body.first().ok_or(
                                            ElaborationError::MissingBoundNode { node: head },
                                        )?;
                                        let _ = only;
                                        let abs_arg =
                                            results.pop().expect("completed sole argument");
                                        if is_primitive {
                                            ctx.add_cat(
                                                CatNode::Compose {
                                                    outer: abs_head,
                                                    inner: abs_arg,
                                                },
                                                anchor.clone(),
                                            )
                                        } else {
                                            if ctx.generated_is_empty_constant(node_id, abs_head)? {
                                                return Ok(abs_arg);
                                            }
                                            ctx.add_cat(
                                                CatNode::Eval {
                                                    closure: abs_head,
                                                    arguments: smallvec::smallvec![abs_arg],
                                                },
                                                anchor.clone(),
                                            )
                                        }
                                    } else {
                                        // Checked before scheduling product/evaluation operands.
                                        let is_product = is_product;
                                        if is_primitive || is_product {
                                            let current_product =
                                                results.pop().expect("completed product");
                                            if is_product {
                                                return Ok(current_product);
                                            }
                                            ctx.add_cat(
                                                CatNode::Compose {
                                                    outer: abs_head,
                                                    inner: current_product,
                                                },
                                                anchor.clone(),
                                            )
                                        } else {
                                            let arguments: SmallVec<[CatId; 4]> =
                                                results.drain(result_base..).collect();
                                            ctx.add_cat(
                                                CatNode::Eval {
                                                    closure: abs_head,
                                                    arguments,
                                                },
                                                anchor.clone(),
                                            )
                                        }
                                    };

                                    if matches!(ctx.out.get_node(res), Some(CatNode::Eval { .. })) {
                                        // The source owns logical arity, including zero versus one
                                        // Unit and one product versus several whole arguments.
                                        ctx.out.application_argument_counts[res] = Some(body.len());
                                    }

                                    if tail_context.is_some() {
                                        let inl = ctx.add_cat(CatNode::Inl, anchor.clone());
                                        res = ctx.add_cat(
                                            CatNode::Compose {
                                                outer: inl,
                                                inner: res,
                                            },
                                            anchor,
                                        );
                                    }
                                    Ok(res)
                                })();
                                results.push(result?);
                                Ok(())
                            },
                        )));
                        if count == 1 {
                            pending.push(AbstractWork::Node {
                                node: scheduled_body[0],
                                environment,
                                tail: None,
                                recursive: recursive_context,
                            });
                        } else if count > 1 {
                            if is_primitive || is_product {
                                pending.push(AbstractWork::Product {
                                    children: scheduled_body,
                                    environment,
                                    recursive: recursive_context,
                                    anchor: scheduled_anchor,
                                });
                            } else {
                                for &argument in scheduled_body.iter().rev() {
                                    pending.push(AbstractWork::Node {
                                        node: argument,
                                        environment: environment.clone(),
                                        tail: None,
                                        recursive: recursive_context,
                                    });
                                }
                            }
                        }
                        Ok(())
                    },
                )));
                pending.push(AbstractWork::Node {
                    node: head,
                    environment: environment,
                    tail: None,
                    recursive: recursive_context,
                });
            }
            BoundNode::If {
                condition,
                then_branch,
                else_branch,
            } => {
                pending.push(AbstractWork::Then(Box::new(
                    move |ctx, _pending, results| {
                        let abs_else = results.pop().expect("completed else");
                        let abs_then = results.pop().expect("completed then");
                        let abs_cond = results.pop().expect("completed condition");
                        let result = (|| -> Result<CatId, ElaborationError> {
                            Ok(ctx.add_cat(
                                CatNode::If {
                                    cond: abs_cond,
                                    then_branch: abs_then,
                                    else_branch: abs_else,
                                },
                                anchor,
                            ))
                        })();
                        results.push(result?);
                        Ok(())
                    },
                )));
                pending.push(AbstractWork::Node {
                    node: else_branch,
                    environment: environment.clone(),
                    tail: tail_context,
                    recursive: recursive_context,
                });
                pending.push(AbstractWork::Node {
                    node: then_branch,
                    environment: environment.clone(),
                    tail: tail_context,
                    recursive: recursive_context,
                });
                pending.push(AbstractWork::Node {
                    node: condition,
                    environment: environment,
                    tail: None,
                    recursive: recursive_context,
                });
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

                let value_environment = environment.clone();
                pending.push(AbstractWork::Then(Box::new(
                    move |ctx, pending, results| {
                        let env = environment.as_ref();
                        let abs_value = results.pop().expect("completed let value");
                        if ctx.active_source_root.is_some() {
                            ctx.let_uses.insert(pattern, Vec::new());
                        }
                        if let Some(remaining) =
                            ctx.selected_callable_values.get(&abs_value).copied()
                        {
                            ctx.selected_let_binders.insert(pattern, remaining);
                        }
                        let mut body_env = env.clone();
                        ctx.prefix_environment(&mut body_env, node_id, &anchor)?;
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
                        let outer_environment = environment.clone();
                        pending.push(AbstractWork::Then(Box::new(
                            move |ctx, _pending, results| {
                                let env = outer_environment.as_ref();
                                let abs_body = results.pop().expect("completed let body");
                                let result = (|| -> Result<CatId, ElaborationError> {
                                    ctx.selected_let_binders.remove(&pattern);
                                    let curried_body = ctx.add_curry(
                                        abs_body,
                                        &env.order,
                                        env,
                                        false,
                                        anchor.clone(),
                                    )?;

                                    let invocation = ctx.add_cat(
                                        CatNode::Eval {
                                            closure: curried_body,
                                            arguments: smallvec::smallvec![abs_value],
                                        },
                                        anchor,
                                    );
                                    if let Some(source_owner) = ctx.active_source_root {
                                        let uses =
                                            ctx.let_uses.remove(&pattern).unwrap_or_default();
                                        let Some(GeneratedFormCoordinateV1::Let { ordinal }) =
                                            ctx.src.generated_form_coordinates.get(&node_id)
                                        else {
                                            return Err(
                                                ElaborationError::InvalidGeneratedFormCoordinate {
                                                    source_owner,
                                                    node: node_id,
                                                },
                                            );
                                        };
                                        ctx.out.generated_let_bindings.push(
                                            GeneratedLetBindingV1 {
                                                source_owner,
                                                source: node_id,
                                                occurrence: *ordinal,
                                                binder: pattern,
                                                value: abs_value,
                                                construction: curried_body,
                                                invocation,
                                                parameter_ordinal: 0,
                                                uses: uses.into_boxed_slice(),
                                            },
                                        );
                                    }
                                    Ok(invocation)
                                })();
                                results.push(result?);
                                Ok(())
                            },
                        )));
                        pending.push(AbstractWork::Node {
                            node: body,
                            environment: std::rc::Rc::new(body_env),
                            tail: tail_context,
                            recursive: recursive_context,
                        });
                        Ok(())
                    },
                )));
                pending.push(AbstractWork::Node {
                    node: value,
                    environment: value_environment,
                    tail: None,
                    recursive: recursive_context,
                });
            }
            BoundNode::Constructor { name, fields } => {
                if fields.is_empty() {
                    let mut res = self.add_cat(CatNode::Constant(name), anchor.clone());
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
                    results.push(res);
                } else {
                    let ctor = self.add_cat(
                        CatNode::Primitive {
                            name: name.clone(),
                            arity: fields.len(),
                        },
                        anchor.clone(),
                    );
                    let completion_anchor = anchor.clone();
                    pending.push(AbstractWork::Then(Box::new(
                        move |ctx, _pending, results| {
                            let anchor = completion_anchor;
                            let current_product =
                                results.pop().expect("completed constructor product");
                            let result = (|| -> Result<CatId, ElaborationError> {
                                let mut res = ctx.add_cat(
                                    CatNode::Compose {
                                        outer: ctor,
                                        inner: current_product,
                                    },
                                    anchor.clone(),
                                );
                                if tail_context.is_some() {
                                    let inl = ctx.add_cat(CatNode::Inl, anchor.clone());
                                    res = ctx.add_cat(
                                        CatNode::Compose {
                                            outer: inl,
                                            inner: res,
                                        },
                                        anchor,
                                    );
                                }
                                Ok(res)
                            })();
                            results.push(result?);
                            Ok(())
                        },
                    )));
                    pending.push(AbstractWork::Product {
                        children: fields,
                        environment,
                        recursive: recursive_context,
                        anchor,
                    });
                }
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
                            pending.push(AbstractWork::Then(Box::new(
                                move |ctx, _pending, results| {
                                    let arg_eval =
                                        results.pop().expect("completed packed tail argument");
                                    let result = (|| -> Result<CatId, ElaborationError> {
                                        let inr = ctx.add_cat(CatNode::Inr, anchor.clone());
                                        return Ok(ctx.add_cat(
                                            CatNode::Compose {
                                                outer: inr,
                                                inner: arg_eval,
                                            },
                                            anchor,
                                        ));
                                    })();
                                    results.push(result?);
                                    Ok(())
                                },
                            )));
                            pending.push(AbstractWork::Node {
                                node: args,
                                environment: environment,
                                tail: None,
                                recursive: recursive_context,
                            });
                            return Ok(());
                        }
                    }
                }

                pending.push(AbstractWork::Then(Box::new(
                    move |ctx, _pending, results| {
                        let a = results.pop().expect("completed packed argument");
                        let f = results.pop().expect("completed packed callee");
                        let result = (|| -> Result<CatId, ElaborationError> {
                            let is_primitive = matches!(ctx.bound_node(func)?, BoundNode::HIR(_));

                            // Preserve the source application boundary independently of
                            // the packed categorical argument value. The callee must not
                            // later be consulted to decide zero-vs-Unit or product
                            // grouping.
                            let logical_argument_count = match ctx.bound_node(args)? {
                                BoundNode::Structure { body, .. } => body.len(),
                                _ => 1,
                            };

                            let mut res = if is_primitive {
                                ctx.add_cat(CatNode::Compose { outer: f, inner: a }, anchor.clone())
                            } else {
                                let application = ctx.add_cat(
                                    CatNode::Eval {
                                        closure: f,
                                        arguments: smallvec::smallvec![a],
                                    },
                                    anchor.clone(),
                                );
                                ctx.out.application_argument_counts[application] =
                                    Some(logical_argument_count);
                                application
                            };

                            if tail_context.is_some() {
                                let inl = ctx.add_cat(CatNode::Inl, anchor.clone());
                                res = ctx.add_cat(
                                    CatNode::Compose {
                                        outer: inl,
                                        inner: res,
                                    },
                                    anchor,
                                );
                            }
                            Ok(res)
                        })();
                        results.push(result?);
                        Ok(())
                    },
                )));
                pending.push(AbstractWork::Node {
                    node: args,
                    environment: environment.clone(),
                    tail: None,
                    recursive: recursive_context,
                });
                pending.push(AbstractWork::Node {
                    node: func,
                    environment: environment,
                    tail: None,
                    recursive: recursive_context,
                });
            }
            leaf => {
                let result = (|| -> Result<CatId, ElaborationError> {
                    match leaf {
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
                                let reference =
                                    self.add_cat(CatNode::Constant(name), anchor.clone());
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
                                let projection =
                                    self.projection(node_id, binder_id, path, &anchor)?;
                                if let Some(uses) = self.let_uses.get_mut(&binder_id) {
                                    uses.push(projection);
                                }
                                if let Some(remaining) =
                                    self.selected_let_binders.get(&binder_id).copied()
                                {
                                    self.selected_callable_values.insert(projection, remaining);
                                }
                                projection
                            } else {
                                match self.src.get_node(binder_id) {
                                    Some(BoundNode::Lambda {
                                        name: Some(name), ..
                                    }) if self.src.roots.contains(&binder_id) => {
                                        self.source_anchor(binder_id)?;
                                        let reference = self.add_cat(
                                            CatNode::Constant(name.clone()),
                                            anchor.clone(),
                                        );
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
                            if let Some(identity) =
                                crate::pcg::private_p0_s1::PrivateP0BindingIdentity::from_intrinsic(
                                    &intrinsic,
                                )
                            {
                                return Err(crate::compiler::private_p0_s1::gate_error(identity, anchor, Some(node_id),
                        crate::compiler::errors::PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat).into());
                            }
                            let mut res = self.add_cat(intrinsic_node(&intrinsic)?, anchor.clone());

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
                        _ => unreachable!("nonleaf scheduled separately"),
                    }
                })();
                results.push(result?);
            }
        }
        Ok(())
    }
}
pub(crate) fn intrinsic_node(
    intrinsic: &Intrinsic,
) -> Result<CatNode, crate::compiler::errors::PrivateP0ProductionGateError> {
    let legacy = |name: &str, arity| CatNode::Primitive {
        name: name.into(),
        arity,
    };
    let primitive = match intrinsic {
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
        Intrinsic::PrivateP0(identity) => return Err(crate::compiler::private_p0_s1::gate_error(
            *identity, SourceAnchor::Synthetic, None,
            crate::compiler::errors::PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat)),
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
        primitive,
        arity: primitive.semantic_arity(),
    })
}

#[cfg(test)]
#[path = "categorical_elaboration/g094_f01_tests.rs"]
mod g094_f01_tests;

#[cfg(test)]
#[path = "categorical_elaboration_source_entry_tests.rs"]
mod source_entry_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::monomorphization::Monomorphizer;
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::types::{DelimiterPair, EscapeAnalysis};
    use crate::structure_graph::StructureGraph;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn add(graph: &mut BoundGraph, node: BoundNode) -> BoundId {
        graph.add_node(node, SourceAnchor::Synthetic)
    }

    fn root(graph: &mut BoundGraph, node: BoundNode) -> BoundId {
        let id = add(graph, node);
        graph.mark_as_root(id);
        id
    }

    fn cat<'a>(graph: &'a CatGraph, id: CatId) -> &'a CatNode {
        graph.get_node(id).expect("test CatId must resolve")
    }

    fn contains_node(graph: &CatGraph, predicate: impl Fn(&CatNode) -> bool) -> bool {
        graph.nodes.values().any(predicate)
    }

    #[test]
    fn supported_scalar_hir_preserves_exact_typed_identity_through_monomorphization() {
        // Independent expectations: do not derive the expected ID or arity from
        // intrinsic_node, source spellings or PrimitiveId::semantic_arity.
        let cases = [
            (Intrinsic::AddChecked, PrimitiveId::I64AddChecked, 2),
            (Intrinsic::AddWrapping, PrimitiveId::I64AddWrapping, 2),
            (Intrinsic::AddSaturating, PrimitiveId::I64AddSaturating, 2),
            (Intrinsic::SubChecked, PrimitiveId::I64SubChecked, 2),
            (Intrinsic::SubWrapping, PrimitiveId::I64SubWrapping, 2),
            (Intrinsic::SubSaturating, PrimitiveId::I64SubSaturating, 2),
            (Intrinsic::MulChecked, PrimitiveId::I64MulChecked, 2),
            (Intrinsic::MulWrapping, PrimitiveId::I64MulWrapping, 2),
            (Intrinsic::MulSaturating, PrimitiveId::I64MulSaturating, 2),
            (Intrinsic::NegChecked, PrimitiveId::I64NegChecked, 1),
            (Intrinsic::NegWrapping, PrimitiveId::I64NegWrapping, 1),
            (Intrinsic::NegSaturating, PrimitiveId::I64NegSaturating, 1),
            (Intrinsic::DivChecked, PrimitiveId::I64DivChecked, 2),
            (Intrinsic::ModChecked, PrimitiveId::I64ModChecked, 2),
            (
                Intrinsic::ShiftLeftChecked,
                PrimitiveId::I64ShiftLeftChecked,
                2,
            ),
            (
                Intrinsic::ShiftRightChecked,
                PrimitiveId::I64ShiftRightChecked,
                2,
            ),
            (Intrinsic::Eq, PrimitiveId::I64Eq, 2),
            (Intrinsic::Neq, PrimitiveId::I64Ne, 2),
            (Intrinsic::Lt, PrimitiveId::I64Lt, 2),
            (Intrinsic::Lte, PrimitiveId::I64Le, 2),
            (Intrinsic::Gt, PrimitiveId::I64Gt, 2),
            (Intrinsic::Gte, PrimitiveId::I64Ge, 2),
            (Intrinsic::And, PrimitiveId::BoolAnd, 2),
            (Intrinsic::Or, PrimitiveId::BoolOr, 2),
            (Intrinsic::Not, PrimitiveId::BoolNot, 1),
        ];
        assert_eq!(cases.len(), 25);
        let mut observed = std::collections::BTreeSet::new();
        for (intrinsic, expected, arity) in cases {
            let mut graph = BoundGraph::new();
            root(&mut graph, BoundNode::HIR(intrinsic.clone()));
            let elaborated = elaborate(&graph).unwrap();
            assert_eq!(
                cat(&elaborated, elaborated.roots[0]),
                &CatNode::ResolvedPrimitive {
                    primitive: expected,
                    arity
                },
                "{intrinsic:?}"
            );
            let program = Monomorphizer::new()
                .monomorphize(&elaborated, StructureGraph::new())
                .unwrap();
            let module = program.module();
            assert_eq!(
                module.graph.get_node(module.graph.roots[0]),
                Some(&MonoCatNode::CatPrimitive {
                    primitive: expected,
                    arity
                }),
                "{intrinsic:?}"
            );
            let MonoCatNode::CatPrimitive { primitive, .. } =
                module.graph.nodes[module.graph.roots[0]]
            else {
                panic!("supported HIR did not remain a primitive")
            };
            observed.insert(primitive);
        }
        // In particular, checked/wrapping/saturating families cannot collapse.
        assert_eq!(observed.len(), 25);
    }

    #[test]
    fn unsupported_hir_keeps_legacy_names_and_rejects_only_at_monomorphization() {
        for (intrinsic, name, arity) in [
            (Intrinsic::TupleNew, "tuple_new", 0),
            (Intrinsic::TupleGet, "tuple_get", 2),
            (Intrinsic::TupleSet, "tuple_set", 3),
            (Intrinsic::IsVariant, "is_variant", 2),
            (Intrinsic::GetField, "get_field", 2),
            (Intrinsic::Panic, "panic", 1),
            (Intrinsic::Print, "print", 1),
        ] {
            let mut graph = BoundGraph::new();
            root(&mut graph, BoundNode::Literal("42".into()));
            let unsupported = add(&mut graph, BoundNode::HIR(intrinsic));
            let unreachable = elaborate(&graph).unwrap();
            assert!(!contains_node(&unreachable, |node| matches!(
                node,
                CatNode::Primitive { .. }
            )));
            assert!(
                Monomorphizer::new()
                    .monomorphize(&unreachable, StructureGraph::new())
                    .is_ok()
            );

            graph.mark_as_root(unsupported);
            let elaborated = elaborate(&graph).expect("legacy HIR still elaborates");
            assert_eq!(
                cat(&elaborated, *elaborated.roots.last().unwrap()),
                &CatNode::Primitive {
                    name: name.into(),
                    arity
                }
            );
            let error = Monomorphizer::new()
                .monomorphize(&elaborated, StructureGraph::new())
                .err()
                .expect("reachable unsupported HIR must fail at monomorphization");
            assert_eq!(error.to_string(), format!("unknown primitive '{name}'"));
        }
    }

    #[test]
    fn sum_intrinsics_remain_structural_through_monomorphization() {
        for (intrinsic, expected_cat, expected_mono) in [
            (Intrinsic::Inl, CatNode::Inl, MonoCatNode::CatInl),
            (Intrinsic::Inr, CatNode::Inr, MonoCatNode::CatInr),
        ] {
            let mut graph = BoundGraph::new();
            root(&mut graph, BoundNode::HIR(intrinsic));
            let elaborated = elaborate(&graph).unwrap();
            assert_eq!(cat(&elaborated, elaborated.roots[0]), &expected_cat);
            let program = Monomorphizer::new()
                .monomorphize(&elaborated, StructureGraph::new())
                .unwrap();
            let module = program.module();
            assert_eq!(
                module.graph.get_node(module.graph.roots[0]),
                Some(&expected_mono)
            );
        }
    }

    #[test]
    fn constructor_primitives_preserve_legacy_aliases_and_unknown_rejection() {
        for (name, expected) in [
            ("add", Some(PrimitiveId::I64AddChecked)),
            ("add_checked", Some(PrimitiveId::I64AddChecked)),
            ("add_wrapping", Some(PrimitiveId::I64AddWrapping)),
            ("add_saturating", Some(PrimitiveId::I64AddSaturating)),
            ("div", Some(PrimitiveId::I64DivChecked)),
            ("mod", Some(PrimitiveId::I64ModChecked)),
            ("Pair", None),
        ] {
            let mut graph = BoundGraph::new();
            let one = root(&mut graph, BoundNode::Literal("1".into()));
            let two = add(&mut graph, BoundNode::Literal("2".into()));
            let constructor = add(
                &mut graph,
                BoundNode::Constructor {
                    name: name.into(),
                    fields: smallvec::smallvec![one, two],
                },
            );
            let unreachable = elaborate(&graph).unwrap();
            assert!(
                Monomorphizer::new()
                    .monomorphize(&unreachable, StructureGraph::new())
                    .is_ok()
            );

            graph.mark_as_root(constructor);
            let elaborated = elaborate(&graph).expect("legacy constructor still elaborates");
            let CatNode::Compose { outer, .. } =
                cat(&elaborated, *elaborated.roots.last().unwrap())
            else {
                panic!("nonempty constructor must remain a composed legacy primitive")
            };
            assert_eq!(
                cat(&elaborated, *outer),
                &CatNode::Primitive {
                    name: name.into(),
                    arity: 2
                }
            );
            let result = Monomorphizer::new().monomorphize(&elaborated, StructureGraph::new());
            if let Some(primitive) = expected {
                let program = result.unwrap();
                let module = program.module();
                let MonoCatNode::CatCompose { outer, .. } =
                    module.graph.nodes[*module.graph.roots.last().unwrap()]
                else {
                    panic!("constructor composition changed")
                };
                assert_eq!(
                    module.graph.get_node(outer),
                    Some(&MonoCatNode::CatPrimitive {
                        primitive,
                        arity: 2
                    })
                );
            } else {
                let error = result
                    .err()
                    .expect("unknown reachable constructor must fail");
                assert_eq!(error.to_string(), "unknown primitive 'Pair'");
            }
        }
    }

    #[test]
    fn elaboration_preserves_structural_metadata_without_concrete_signatures() {
        let mut graph = BoundGraph::new();
        let parameter = add(&mut graph, BoundNode::Binder("x".into()));
        let parameter_use = add(&mut graph, BoundNode::Variable(parameter));
        let one = add(&mut graph, BoundNode::Literal("1".into()));
        let primitive = add(&mut graph, BoundNode::HIR(Intrinsic::AddChecked));
        let arguments = add(
            &mut graph,
            BoundNode::Constructor {
                name: "Pair".into(),
                fields: smallvec::smallvec![parameter_use, one],
            },
        );
        let body = add(
            &mut graph,
            BoundNode::Apply {
                func: primitive,
                args: arguments,
            },
        );
        let lambda = graph.add_node(
            BoundNode::Lambda {
                name: Some("increment".into()),
                params: smallvec::smallvec![parameter],
                body,
                captures: SmallVec::new(),
                escape_info: EscapeAnalysis::NotAnalyzed,
                is_recursive: false,
                is_tail_recursive: false,
                is_pure: true,
            },
            SourceAnchor::Derived {
                old_id: 17,
                rule: "p1b2-fixture",
            },
        );
        graph.mark_as_root(lambda);

        let elaborated = elaborate(&graph).unwrap();
        let root = elaborated.roots[0];
        assert_eq!(elaborated.names[root], "increment");
        assert_eq!(elaborated.parameter_counts[root], 1);
        assert_eq!(
            elaborated.provenance[root],
            SourceAnchor::Derived {
                old_id: 17,
                rule: "p1b2-fixture",
            }
        );
        assert!(contains_node(&elaborated, |node| matches!(
            node,
            CatNode::ResolvedPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: 2,
            }
        )));

        let mut structural = CatGraph::new();
        let identity = structural.add_node(CatNode::Identity, SourceAnchor::Synthetic);
        assert_eq!(structural.get_node(identity), Some(&CatNode::Identity));
    }

    #[test]
    fn current_bound_node_inventory_has_one_explicit_kind_per_variant() {
        let id = BoundId::from_u32(0);
        let nodes = [
            BoundNode::Variable(id),
            BoundNode::Binder("x".into()),
            BoundNode::HIR(Intrinsic::AddChecked),
            BoundNode::Structure {
                head: id,
                delim: DelimiterPair::Brace,
                body: SmallVec::new(),
                type_params: SmallVec::new(),
            },
            BoundNode::Lambda {
                name: None,
                params: SmallVec::new(),
                body: id,
                captures: SmallVec::new(),
                escape_info: EscapeAnalysis::NotAnalyzed,
                is_recursive: false,
                is_tail_recursive: false,
                is_pure: true,
            },
            BoundNode::Let {
                pattern: id,
                value: id,
                body: id,
            },
            BoundNode::If {
                condition: id,
                then_branch: id,
                else_branch: id,
            },
            BoundNode::Apply { func: id, args: id },
            BoundNode::Literal("1".into()),
            BoundNode::Constructor {
                name: "Some".into(),
                fields: SmallVec::new(),
            },
            BoundNode::Metadata {
                target: id,
                key: "k".into(),
                value: "v".into(),
            },
            BoundNode::Drop {
                value: id,
                cascade: None,
            },
            BoundNode::RcInc {
                value: id,
                cascade: None,
            },
        ];
        let kinds = nodes.iter().map(BoundNodeKind::of).collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                BoundNodeKind::Variable,
                BoundNodeKind::Binder,
                BoundNodeKind::Hir,
                BoundNodeKind::Structure,
                BoundNodeKind::Lambda,
                BoundNodeKind::Let,
                BoundNodeKind::If,
                BoundNodeKind::Apply,
                BoundNodeKind::Literal,
                BoundNodeKind::Constructor,
                BoundNodeKind::Metadata,
                BoundNodeKind::Drop,
                BoundNodeKind::RcInc,
            ]
        );
    }

    #[test]
    fn malformed_nodes_return_typed_errors_without_panicking() {
        let mut missing = BoundGraph::new();
        missing.mark_as_root(BoundId::from_u32(7));
        let outcome = catch_unwind(AssertUnwindSafe(|| elaborate(&missing)));
        assert!(matches!(
            outcome,
            Ok(Err(ElaborationError::MissingBoundNode { node }))
                if node == BoundId::from_u32(7)
        ));

        let mut no_provenance = BoundGraph::new();
        let node = no_provenance.nodes.push(BoundNode::Literal("41".into()));
        no_provenance.mark_as_root(node);
        let outcome = catch_unwind(AssertUnwindSafe(|| elaborate(&no_provenance)));
        assert!(matches!(
            outcome,
            Ok(Err(ElaborationError::MissingBoundProvenance { node: missing }))
                if missing == node
        ));
    }

    #[test]
    fn unresolved_variables_and_direct_binders_fail_closed() {
        let mut graph = BoundGraph::new();
        let binder = add(&mut graph, BoundNode::Binder("x".into()));
        let use_node = root(&mut graph, BoundNode::Variable(binder));
        assert!(matches!(
            elaborate(&graph),
            Err(ElaborationError::UnresolvedBinder {
                use_node: actual_use,
                binder: actual_binder,
                ..
            }) if actual_use == use_node && actual_binder == binder
        ));

        let mut graph = BoundGraph::new();
        let use_node = root(&mut graph, BoundNode::Variable(BoundId::from_u32(99)));
        assert!(matches!(
            elaborate(&graph),
            Err(ElaborationError::UnresolvedBinder {
                use_node: actual_use,
                binder,
                ..
            }) if actual_use == use_node && binder == BoundId::from_u32(99)
        ));

        let mut graph = BoundGraph::new();
        let binder = root(&mut graph, BoundNode::Binder("x".into()));
        assert!(matches!(
            elaborate(&graph),
            Err(ElaborationError::UnexpectedBoundNode {
                node,
                kind: BoundNodeKind::Binder,
                ..
            }) if node == binder
        ));
    }

    #[test]
    fn named_top_level_lambda_remains_a_static_reference() {
        let mut graph = BoundGraph::new();
        let body = add(&mut graph, BoundNode::Literal("41".into()));
        let definition = root(
            &mut graph,
            BoundNode::Lambda {
                name: Some("answer".into()),
                params: SmallVec::new(),
                body,
                captures: SmallVec::new(),
                escape_info: EscapeAnalysis::NotAnalyzed,
                is_recursive: false,
                is_tail_recursive: false,
                is_pure: true,
            },
        );
        root(&mut graph, BoundNode::Variable(definition));

        let elaborated = elaborate(&graph).unwrap();
        let reference = *elaborated.roots.last().unwrap();
        assert_eq!(
            cat(&elaborated, reference),
            &CatNode::Constant("answer".into())
        );
        assert_eq!(
            elaborated.static_definition_roots[reference],
            Some(elaborated.roots[0])
        );
    }

    #[test]
    fn ei77_structure_preserves_source_argument_count() {
        for count in [0usize, 1, 2] {
            let mut graph = BoundGraph::new();
            let value = add(&mut graph, BoundNode::Literal("41".into()));
            let definition = root(
                &mut graph,
                BoundNode::Lambda {
                    name: Some("answer".into()),
                    params: SmallVec::new(),
                    body: value,
                    captures: SmallVec::new(),
                    escape_info: EscapeAnalysis::NotAnalyzed,
                    is_recursive: false,
                    is_tail_recursive: false,
                    is_pure: true,
                },
            );
            let head = add(&mut graph, BoundNode::Variable(definition));
            let arguments = (0..count)
                .map(|_| add(&mut graph, BoundNode::Literal("1".into())))
                .collect();
            root(
                &mut graph,
                BoundNode::Structure {
                    head,
                    delim: DelimiterPair::Brace,
                    body: arguments,
                    type_params: SmallVec::new(),
                },
            );
            let elaborated = elaborate(&graph).unwrap();
            let call = *elaborated.roots.last().unwrap();
            let CatNode::Eval { arguments, .. } = cat(&elaborated, call) else {
                panic!("source call")
            };
            assert_eq!(arguments.len(), count);
            assert_eq!(elaborated.application_argument_counts[call], Some(count));
        }
    }

    #[test]
    fn let_binder_projects_to_the_argument_and_is_not_in_scope_in_its_value() {
        let mut graph = BoundGraph::new();
        let binder = add(&mut graph, BoundNode::Binder("x".into()));
        let value = add(&mut graph, BoundNode::Literal("41".into()));
        let body = add(&mut graph, BoundNode::Variable(binder));
        root(
            &mut graph,
            BoundNode::Let {
                pattern: binder,
                value,
                body,
            },
        );
        let elaborated = elaborate(&graph).unwrap();
        let result = *elaborated.roots.first().unwrap();
        let CatNode::Eval { closure, arguments } = cat(&elaborated, result) else {
            panic!("let must elaborate through one synthetic application")
        };
        let CatNode::Curry { func, captures } = cat(&elaborated, *closure) else {
            panic!("let body must be curried")
        };
        assert!(captures.is_empty());
        assert_eq!(cat(&elaborated, *func), &CatNode::Snd);
        assert_eq!(
            cat(&elaborated, arguments[0]),
            &CatNode::Constant("41".into())
        );

        let mut malformed = BoundGraph::new();
        let binder = add(&mut malformed, BoundNode::Binder("x".into()));
        let value = add(&mut malformed, BoundNode::Variable(binder));
        let body = add(&mut malformed, BoundNode::Literal("0".into()));
        let let_node = root(
            &mut malformed,
            BoundNode::Let {
                pattern: binder,
                value,
                body,
            },
        );
        assert!(matches!(
            elaborate(&malformed),
            Err(ElaborationError::UnresolvedBinder { use_node, .. }) if use_node == value
        ));
        assert_ne!(let_node, value);
    }

    #[test]
    fn let_preserves_outer_projection_and_bound_id_shadowing() {
        let mut graph = BoundGraph::new();
        let outer = add(&mut graph, BoundNode::Binder("x".into()));
        let inner = add(&mut graph, BoundNode::Binder("x".into()));
        let value = add(&mut graph, BoundNode::Literal("41".into()));
        let outer_use = add(&mut graph, BoundNode::Variable(outer));
        let inner_use = add(&mut graph, BoundNode::Variable(inner));
        let pair = add(
            &mut graph,
            BoundNode::Constructor {
                name: "Pair".into(),
                fields: smallvec::smallvec![outer_use, inner_use],
            },
        );
        let let_node = add(
            &mut graph,
            BoundNode::Let {
                pattern: inner,
                value,
                body: pair,
            },
        );
        root(
            &mut graph,
            BoundNode::Lambda {
                name: None,
                params: smallvec::smallvec![outer],
                body: let_node,
                captures: SmallVec::new(),
                escape_info: EscapeAnalysis::NotAnalyzed,
                is_recursive: false,
                is_tail_recursive: false,
                is_pure: true,
            },
        );

        let elaborated = elaborate(&graph).unwrap();
        assert!(contains_node(&elaborated, |node| {
            let CatNode::Compose { outer, inner } = node else {
                return false;
            };
            matches!(cat(&elaborated, *outer), CatNode::Snd)
                && matches!(cat(&elaborated, *inner), CatNode::Fst)
        }));
        assert!(contains_node(&elaborated, |node| matches!(
            node,
            CatNode::Snd
        )));
    }

    #[test]
    fn nested_lets_and_tail_recursion_preserve_lexical_identity() {
        let mut graph = BoundGraph::new();
        let lambda = graph.nodes.push(BoundNode::Literal("placeholder".into()));
        graph.provenance[lambda] = SourceAnchor::Synthetic;
        let parameter = add(&mut graph, BoundNode::Binder("p".into()));
        let first = add(&mut graph, BoundNode::Binder("x".into()));
        let second = add(&mut graph, BoundNode::Binder("y".into()));
        let parameter_use = add(&mut graph, BoundNode::Variable(parameter));
        let first_use = add(&mut graph, BoundNode::Variable(first));
        let second_use = add(&mut graph, BoundNode::Variable(second));
        let recursive = add(&mut graph, BoundNode::Variable(lambda));
        let pair = add(
            &mut graph,
            BoundNode::Constructor {
                name: "Pair".into(),
                fields: smallvec::smallvec![first_use, second_use],
            },
        );
        let call = add(
            &mut graph,
            BoundNode::Apply {
                func: recursive,
                args: pair,
            },
        );
        let inner = add(
            &mut graph,
            BoundNode::Let {
                pattern: second,
                value: first_use,
                body: call,
            },
        );
        let outer = add(
            &mut graph,
            BoundNode::Let {
                pattern: first,
                value: parameter_use,
                body: inner,
            },
        );
        graph.nodes[lambda] = BoundNode::Lambda {
            name: Some("loop".into()),
            params: smallvec::smallvec![parameter],
            body: outer,
            captures: SmallVec::new(),
            escape_info: EscapeAnalysis::NotAnalyzed,
            is_recursive: true,
            is_tail_recursive: true,
            is_pure: true,
        };
        graph.mark_as_root(lambda);

        let elaborated = elaborate(&graph).unwrap();
        assert!(contains_node(&elaborated, |node| matches!(
            node,
            CatNode::Iterate { .. }
        )));
    }

    #[test]
    fn invalid_let_and_phase_inappropriate_nodes_are_structured_rejections() {
        let mut graph = BoundGraph::new();
        let pattern = add(&mut graph, BoundNode::Literal("not-a-binder".into()));
        let value = add(&mut graph, BoundNode::Literal("1".into()));
        let body = add(&mut graph, BoundNode::Literal("2".into()));
        let let_node = root(
            &mut graph,
            BoundNode::Let {
                pattern,
                value,
                body,
            },
        );
        assert!(matches!(
            elaborate(&graph),
            Err(ElaborationError::InvalidLetBinder {
                let_node: actual,
                binder,
                ..
            }) if actual == let_node && binder == pattern
        ));

        for (node, expected) in [
            (
                BoundNode::Metadata {
                    target: BoundId::from_u32(0),
                    key: "k".into(),
                    value: "v".into(),
                },
                BoundNodeKind::Metadata,
            ),
            (
                BoundNode::Drop {
                    value: BoundId::from_u32(0),
                    cascade: None,
                },
                BoundNodeKind::Drop,
            ),
            (
                BoundNode::RcInc {
                    value: BoundId::from_u32(0),
                    cascade: None,
                },
                BoundNodeKind::RcInc,
            ),
        ] {
            let mut graph = BoundGraph::new();
            let root = root(&mut graph, node);
            assert!(matches!(
                elaborate(&graph),
                Err(ElaborationError::UnexpectedBoundNode { node, kind, .. })
                    if node == root && kind == expected
            ));
        }
    }
}

#[cfg(test)]
mod returned_callable_tests;

#[cfg(test)]
mod cp008_stage2_tests;
