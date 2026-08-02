use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::callable_signature::{
    CallableEntrySignature, CallableSignatureTable, OwnershipConvention, SemanticMorphismSignature,
    SemanticObject,
};
use crate::pcg::ids::{DefId, MonoCatId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use anyhow::{Result, anyhow, bail};
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::{HashMap, HashSet};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ExistingSemanticSignatureError {
    #[error("definition {0:?} lacks a concrete signature")]
    MissingDefinitionSignature(DefId),
    #[error("semantic fixture references missing structure {0:?}")]
    MissingStructure(StructureId),
    #[error("definition {definition:?} references missing root {root:?}")]
    MissingDefinitionRoot { definition: DefId, root: MonoCatId },
    #[error("node {node:?} references missing child {child:?}")]
    MissingNodeChild { node: MonoCatId, child: MonoCatId },
    #[error("semantic fixture references missing graph node {0:?}")]
    MissingGraphNode(MonoCatId),
    #[error("node {node:?} references missing helper definition {definition:?}")]
    MissingHelperDefinition { node: MonoCatId, definition: DefId },
    #[error("sum node {0:?} lacks the semantic or concrete signature required by lowering")]
    MissingSumNodeSignature(MonoCatId),
    #[error("definition {definition:?} references unknown callable signature {signature:?}")]
    MissingCallableSignature {
        definition: DefId,
        signature: crate::pcg::ids::CallableEntrySignatureId,
    },
    #[error("definition {definition:?} references unknown semantic output {object:?}")]
    MissingDefinitionOutput {
        definition: DefId,
        object: crate::pcg::ids::SemanticObjectId,
    },
    #[error("callable signature {signature:?} references an unknown semantic object")]
    MissingCallableObject {
        signature: crate::pcg::ids::CallableEntrySignatureId,
    },
    #[error("callable signature {signature:?} references an unknown effect identity")]
    MissingCallableEffect {
        signature: crate::pcg::ids::CallableEntrySignatureId,
    },
    #[error("semantic object {object:?} references unknown child {child:?}")]
    MissingSemanticObjectChild {
        object: crate::pcg::ids::SemanticObjectId,
        child: crate::pcg::ids::SemanticObjectId,
    },
    #[error("node {node:?} references an unknown semantic object")]
    MissingNodeSemanticObject { node: MonoCatId },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum SemanticType {
    Variable(usize),
    Unit,
    I64,
    Bool,
    /// Captured semantic values stored behind one physical EnvironmentRef.
    Environment(Box<SemanticType>),
    /// A callable protocol, independent of implementation and capture layout.
    Callable {
        domain: Box<SemanticType>,
        codomain: Box<SemanticType>,
    },
    Product(Vec<SemanticType>),
    Sum(Vec<SemanticType>),
}

#[derive(Clone, Debug)]
struct DefinitionTypes {
    input: SemanticType,
    output: SemanticType,
}

#[derive(Default)]
struct TypeSolver {
    bindings: Vec<Option<SemanticType>>,
}

impl TypeSolver {
    fn fresh(&mut self) -> SemanticType {
        let variable = self.bindings.len();
        self.bindings.push(None);
        SemanticType::Variable(variable)
    }

    fn resolve(&mut self, ty: SemanticType) -> SemanticType {
        match ty {
            SemanticType::Variable(variable) => match self.bindings[variable].clone() {
                Some(binding) => {
                    let resolved = self.resolve(binding);
                    self.bindings[variable] = Some(resolved.clone());
                    resolved
                }
                None => SemanticType::Variable(variable),
            },
            SemanticType::Product(fields) => SemanticType::Product(
                fields
                    .into_iter()
                    .map(|field| self.resolve(field))
                    .collect(),
            ),
            SemanticType::Sum(variants) => SemanticType::Sum(
                variants
                    .into_iter()
                    .map(|variant| self.resolve(variant))
                    .collect(),
            ),
            SemanticType::Environment(captures) => {
                SemanticType::Environment(Box::new(self.resolve(*captures)))
            }
            SemanticType::Callable { domain, codomain } => SemanticType::Callable {
                domain: Box::new(self.resolve(*domain)),
                codomain: Box::new(self.resolve(*codomain)),
            },
            concrete => concrete,
        }
    }

    fn unify(&mut self, left: SemanticType, right: SemanticType) -> Result<()> {
        let left = self.resolve(left);
        let right = self.resolve(right);
        match (left, right) {
            (SemanticType::Variable(variable), ty) | (ty, SemanticType::Variable(variable)) => {
                self.bind(variable, ty)
            }
            (SemanticType::Unit, SemanticType::Unit)
            | (SemanticType::I64, SemanticType::I64)
            | (SemanticType::Bool, SemanticType::Bool) => Ok(()),
            (SemanticType::Environment(left), SemanticType::Environment(right)) => {
                self.unify(*left, *right)
            }
            (
                SemanticType::Callable {
                    domain: left_domain,
                    codomain: left_codomain,
                },
                SemanticType::Callable {
                    domain: right_domain,
                    codomain: right_codomain,
                },
            ) => {
                self.unify(*left_domain, *right_domain)?;
                self.unify(*left_codomain, *right_codomain)
            }
            (SemanticType::Product(left), SemanticType::Product(right))
            | (SemanticType::Sum(left), SemanticType::Sum(right)) => {
                if left.len() != right.len() {
                    bail!(
                        "semantic shape mismatch: {} components versus {}",
                        left.len(),
                        right.len()
                    );
                }
                for (left, right) in left.into_iter().zip(right) {
                    self.unify(left, right)?;
                }
                Ok(())
            }
            (left, right) => bail!("incompatible semantic types: {left:?} and {right:?}"),
        }
    }

    fn bind(&mut self, variable: usize, ty: SemanticType) -> Result<()> {
        if ty == SemanticType::Variable(variable) {
            return Ok(());
        }
        if self.occurs(variable, ty.clone()) {
            bail!("recursive semantic type involving variable {variable}");
        }
        self.bindings[variable] = Some(ty);
        Ok(())
    }

    fn occurs(&mut self, variable: usize, ty: SemanticType) -> bool {
        match self.resolve(ty) {
            SemanticType::Variable(other) => variable == other,
            SemanticType::Product(fields) | SemanticType::Sum(fields) => {
                fields.into_iter().any(|field| self.occurs(variable, field))
            }
            SemanticType::Environment(captures) => self.occurs(variable, *captures),
            SemanticType::Callable { domain, codomain } => {
                self.occurs(variable, *domain) || self.occurs(variable, *codomain)
            }
            SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => false,
        }
    }

    fn concrete(&mut self, ty: SemanticType, context: &str) -> Result<SemanticType> {
        let resolved = self.resolve(ty);
        if contains_variable(&resolved) {
            bail!("cannot derive an exact semantic type for {context}: {resolved:?}");
        }
        Ok(resolved)
    }
}

fn contains_variable(ty: &SemanticType) -> bool {
    match ty {
        SemanticType::Variable(_) => true,
        SemanticType::Product(fields) | SemanticType::Sum(fields) => {
            fields.iter().any(contains_variable)
        }
        SemanticType::Environment(captures) => contains_variable(captures),
        SemanticType::Callable { domain, codomain } => {
            contains_variable(domain) || contains_variable(codomain)
        }
        SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => false,
    }
}

/// Derive concrete semantic signatures from categorical constraints.
///
/// The bootstrap language has no surface type annotations, so this pass only
/// accepts definitions whose types are established by their actual semantics.
/// It never defaults an unconstrained value to an integer or infers application
/// count from a flattened ABI layout.
pub fn derive(program: EvidenceErasedMonoCatProgram) -> Result<SemanticallyTypedMonoCatProgram> {
    let mut artifact = program.into_artifact();
    let (module, structures) = artifact.parts_mut();
    let (signatures, node_types) = {
        let mut derivation = Derivation::new(module, structures)?;
        derivation.derive_all()?
    };

    let (callable_signatures, node_semantic_signatures) =
        build_callable_signatures(module, &signatures, &node_types)?;
    module.callable_signatures = callable_signatures;
    module.node_semantic_signatures = node_semantic_signatures;
    if !module.callable_signatures.entries.is_empty()
        && !structures
            .nodes
            .values()
            .any(|structure| matches!(structure, ConcreteStructure::Closure))
    {
        structures.nodes.push(ConcreteStructure::Closure);
    }
    for (definition, input, output) in signatures {
        let source = materialize_structure(structures, input);
        let target = materialize_structure(structures, output);
        module.definitions[definition].signature =
            Some(ConcreteMorphismSignature { source, target });
    }
    for (node, types) in node_types {
        let source = materialize_structure(structures, types.input);
        let target = materialize_structure(structures, types.output);
        module.node_signatures[node] = Some(ConcreteMorphismSignature { source, target });
    }
    Ok(SemanticallyTypedMonoCatProgram::from_artifact(artifact))
}

/// Validates a deliberately hand-authored semantic fixture without deriving or
/// fabricating any missing signature information.
///
/// Production source compilation uses [`derive`]. This boundary exists for
/// representation and lowering fixtures whose purpose is to exercise a later
/// malformed physical contract. It checks the exact tables consumed by those
/// downstream passes and remains a consuming typestate transition.
pub fn validate_existing(
    program: EvidenceErasedMonoCatProgram,
) -> Result<SemanticallyTypedMonoCatProgram, ExistingSemanticSignatureError> {
    use crate::pcg::callable_signature::CallableSignatureState;

    let artifact = program.into_artifact();
    let module = artifact.module();
    let structures = artifact.structures();

    for (definition, data) in module.definitions.iter() {
        let signature = data.signature.as_ref().ok_or(
            ExistingSemanticSignatureError::MissingDefinitionSignature(definition),
        )?;
        for structure in [signature.source, signature.target] {
            if structures.nodes.get(structure).is_none() {
                return Err(ExistingSemanticSignatureError::MissingStructure(structure));
            }
        }
        if module.graph.nodes.get(data.root).is_none() {
            return Err(ExistingSemanticSignatureError::MissingDefinitionRoot {
                definition,
                root: data.root,
            });
        }
    }

    for (definition, signature) in module.callable_signatures.by_definition.iter() {
        if let Some(signature) = signature {
            if module.definitions.get(definition).is_none()
                || module.callable_signatures.entries.get(*signature).is_none()
            {
                return Err(ExistingSemanticSignatureError::MissingCallableSignature {
                    definition,
                    signature: *signature,
                });
            }
        }
    }
    for (definition, object) in module.callable_signatures.outputs_by_definition.iter() {
        if let Some(object) = object {
            if module.definitions.get(definition).is_none()
                || module.callable_signatures.objects.get(*object).is_none()
            {
                return Err(ExistingSemanticSignatureError::MissingDefinitionOutput {
                    definition,
                    object: *object,
                });
            }
        }
    }
    for (signature, state) in module.callable_signatures.entries.iter() {
        let semantic = match state {
            CallableSignatureState::Reserved { .. } => {
                return Err(ExistingSemanticSignatureError::MissingCallableObject { signature });
            }
            CallableSignatureState::Declared { semantic }
            | CallableSignatureState::Resolved { semantic, .. } => semantic,
        };
        if module
            .callable_signatures
            .objects
            .get(semantic.domain)
            .is_none()
            || module
                .callable_signatures
                .objects
                .get(semantic.codomain)
                .is_none()
        {
            return Err(ExistingSemanticSignatureError::MissingCallableObject { signature });
        }
        if module
            .callable_signatures
            .effects
            .get(semantic.effects)
            .is_none()
        {
            return Err(ExistingSemanticSignatureError::MissingCallableEffect { signature });
        }
    }
    for (object, value) in module.callable_signatures.objects.iter() {
        let children: &[crate::pcg::ids::SemanticObjectId] = match value {
            SemanticObject::Product(children) | SemanticObject::Sum(children) => children,
            SemanticObject::Unit
            | SemanticObject::I64
            | SemanticObject::Bool
            | SemanticObject::Callable(_) => &[],
        };
        for child in children {
            if module.callable_signatures.objects.get(*child).is_none() {
                return Err(ExistingSemanticSignatureError::MissingSemanticObjectChild {
                    object,
                    child: *child,
                });
            }
        }
        if let SemanticObject::Callable(signature) = value {
            if module.callable_signatures.entries.get(*signature).is_none() {
                return Err(ExistingSemanticSignatureError::MissingCallableObject {
                    signature: *signature,
                });
            }
        }
    }

    let mut reachable = HashSet::new();
    let mut pending = module
        .definitions
        .values()
        .map(|definition| definition.root)
        .collect::<Vec<_>>();
    while let Some(node) = pending.pop() {
        if !reachable.insert(node) {
            continue;
        }
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or(ExistingSemanticSignatureError::MissingGraphNode(node))?;
        value.visit_children(|child| pending.push(child));
        let helper = match value {
            MonoCatNode::CatCurry { func, .. }
            | MonoCatNode::CatUncurry { func }
            | MonoCatNode::CatFix { func }
            | MonoCatNode::CatTailRec { func } => Some(*func),
            MonoCatNode::CatApplyStatic { callee, .. } => Some(*callee),
            _ => None,
        };
        if let Some(definition) = helper {
            if module.definitions.get(definition).is_none() {
                return Err(ExistingSemanticSignatureError::MissingHelperDefinition {
                    node,
                    definition,
                });
            }
        }
    }

    for node in reachable {
        if let Some(Some(signature)) = module.node_signatures.get(node) {
            for structure in [signature.source, signature.target] {
                if structures.nodes.get(structure).is_none() {
                    return Err(ExistingSemanticSignatureError::MissingStructure(structure));
                }
            }
        }
        if let Some(Some(signature)) = module.node_semantic_signatures.get(node) {
            if module
                .callable_signatures
                .objects
                .get(signature.source)
                .is_none()
                || module
                    .callable_signatures
                    .objects
                    .get(signature.target)
                    .is_none()
            {
                return Err(ExistingSemanticSignatureError::MissingNodeSemanticObject { node });
            }
        }
    }

    Ok(SemanticallyTypedMonoCatProgram::from_artifact(artifact))
}

struct Derivation<'a> {
    module: &'a MonoCatModule,
    solver: TypeSolver,
    definitions: SecondaryMap<DefId, Option<DefinitionTypes>>,
    nodes: SecondaryMap<MonoCatId, Option<DefinitionTypes>>,
    visiting_definitions: HashSet<DefId>,
}

impl<'a> Derivation<'a> {
    fn new(module: &'a MonoCatModule, structures: &StructureGraph) -> Result<Self> {
        let mut derivation = Self {
            module,
            solver: TypeSolver::default(),
            definitions: SecondaryMap::new(),
            nodes: SecondaryMap::new(),
            visiting_definitions: HashSet::new(),
        };

        for (definition, data) in module.definitions.iter() {
            let input = match data.kind {
                DefinitionKind::GlobalInitializer => SemanticType::Unit,
                DefinitionKind::Function => {
                    let parameters = (0..data.user_parameter_count)
                        .map(|_| derivation.solver.fresh())
                        .collect::<Vec<_>>();
                    parameter_tuple(parameters)
                }
                DefinitionKind::Closure => {
                    let mut parameters =
                        Vec::with_capacity(usize::from(data.user_parameter_count) + 1);
                    parameters.push(SemanticType::Environment(Box::new(
                        derivation.solver.fresh(),
                    )));
                    parameters
                        .extend((0..data.user_parameter_count).map(|_| derivation.solver.fresh()));
                    parameter_tuple(parameters)
                }
            };
            let output = derivation.solver.fresh();
            derivation.definitions[definition] = Some(DefinitionTypes { input, output });
        }

        // Hand-authored bootstrap fixtures may supply concrete scalar/product
        // signatures to ground otherwise-polymorphic categorical terms. These
        // are only shape constraints: ConcreteStructure::Closure is an erased
        // physical carrier and must never manufacture callable identity.
        for (definition, data) in module.definitions.iter() {
            let Some(signature) = data.signature.as_ref() else {
                continue;
            };
            let types = derivation.definition_types(definition)?;
            derivation.constrain_from_structure(types.input, signature.source, structures)?;
            derivation.constrain_from_structure(types.output, signature.target, structures)?;
        }

        Ok(derivation)
    }

    fn constrain_from_structure(
        &mut self,
        semantic: SemanticType,
        structure: StructureId,
        structures: &StructureGraph,
    ) -> Result<()> {
        let Some(concrete) = structures.nodes.get(structure) else {
            // Earlier front-end phases may still carry provisional structure
            // IDs from a graph that has not been materialized yet. Such IDs
            // are not semantic annotations and therefore provide no hint.
            return Ok(());
        };
        match concrete {
            ConcreteStructure::Unit => self.solver.unify(semantic, SemanticType::Unit),
            ConcreteStructure::Scalar(ScalarStructure::I64 | ScalarStructure::MachineI64) => {
                self.solver.unify(semantic, SemanticType::I64)
            }
            ConcreteStructure::Scalar(ScalarStructure::Bool) => {
                self.solver.unify(semantic, SemanticType::Bool)
            }
            ConcreteStructure::Product { fields } => {
                let semantic_fields = flatten_product(self.solver.resolve(semantic));
                if semantic_fields.len() != fields.len() {
                    bail!(
                        "signature shape mismatch: semantic value has {} fields but concrete structure has {}",
                        semantic_fields.len(),
                        fields.len()
                    );
                }
                for (semantic, structure) in semantic_fields.into_iter().zip(fields) {
                    self.constrain_from_structure(semantic, *structure, structures)?;
                }
                Ok(())
            }
            ConcreteStructure::Sum { variants } => {
                let semantic = self.solver.resolve(semantic);
                let SemanticType::Sum(semantic_variants) = semantic else {
                    bail!("signature shape mismatch: expected semantic sum, got {semantic:?}");
                };
                if semantic_variants.len() != variants.len() {
                    bail!(
                        "signature shape mismatch: semantic sum has {} variants but concrete structure has {}",
                        semantic_variants.len(),
                        variants.len()
                    );
                }
                for (semantic, structure) in semantic_variants.into_iter().zip(variants) {
                    self.constrain_from_structure(semantic, *structure, structures)?;
                }
                Ok(())
            }
            ConcreteStructure::Closure => Ok(()),
            ConcreteStructure::Scalar(other) => {
                bail!("unsupported scalar signature hint {other:?}")
            }
        }
    }

    fn derive_all(
        &mut self,
    ) -> Result<(
        Vec<(DefId, SemanticType, SemanticType)>,
        Vec<(MonoCatId, DefinitionTypes)>,
    )> {
        let definitions = self.module.definitions.keys().collect::<Vec<_>>();
        for definition in &definitions {
            self.infer_definition(*definition)?;
        }

        let definitions = definitions
            .into_iter()
            .map(|definition| {
                let types = self.definition_types(definition)?;
                let name = &self.module.definitions[definition].name;
                let input = self
                    .solver
                    .concrete(types.input, &format!("input of '{name}'"))?;
                let output = self
                    .solver
                    .concrete(types.output, &format!("output of '{name}'"))?;
                Ok((definition, input, output))
            })
            .collect::<Result<Vec<_>>>()?;
        let nodes = self
            .nodes
            .iter()
            .filter_map(|(node, types)| types.clone().map(|types| (node, types)))
            .map(|(node, types)| {
                Ok((
                    node,
                    DefinitionTypes {
                        input: self
                            .solver
                            .concrete(types.input, &format!("input of node {node:?}"))?,
                        output: self
                            .solver
                            .concrete(types.output, &format!("output of node {node:?}"))?,
                    },
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((definitions, nodes))
    }

    fn definition_types(&self, definition: DefId) -> Result<DefinitionTypes> {
        self.definitions
            .get(definition)
            .and_then(Clone::clone)
            .ok_or_else(|| anyhow!("missing semantic variables for definition {definition:?}"))
    }

    fn infer_definition(&mut self, definition: DefId) -> Result<SemanticType> {
        let types = self.definition_types(definition)?;
        if !self.visiting_definitions.insert(definition) {
            return Ok(types.output);
        }

        let root = self.module.definitions[definition].root;
        let result = self.infer_node(root, types.input, &mut HashSet::new());
        self.visiting_definitions.remove(&definition);
        let result = result.with_context(|| {
            format!(
                "while deriving definition '{}'",
                self.module.definitions[definition].name
            )
        })?;
        self.solver.unify(types.output.clone(), result)?;
        Ok(types.output)
    }

    fn infer_node(
        &mut self,
        node_id: MonoCatId,
        input: SemanticType,
        stack: &mut HashSet<MonoCatId>,
    ) -> Result<SemanticType> {
        if !stack.insert(node_id) {
            bail!("cyclic categorical graph at {node_id:?}");
        }
        let node_input = input.clone();
        let node = self
            .module
            .graph
            .get_node(node_id)
            .cloned()
            .ok_or_else(|| anyhow!("missing categorical node {node_id:?}"))?;

        let result = match node {
            MonoCatNode::CatIdentity => input,
            MonoCatNode::CatCurrentClosure => {
                let exposed = self.expose_environment(input);
                let environment = self.solver.fresh();
                let argument = self.solver.fresh();
                self.solver.unify(
                    exposed,
                    SemanticType::Product(vec![environment, argument.clone()]),
                )?;
                SemanticType::Callable {
                    domain: Box::new(argument),
                    codomain: Box::new(self.solver.fresh()),
                }
            }
            MonoCatNode::CatCompose { outer, inner } => {
                let intermediate = self.infer_node(inner, input, stack)?;
                self.infer_node(outer, intermediate, stack)?
            }
            MonoCatNode::CatFanout { left, right } => SemanticType::Product(vec![
                self.infer_node(left, input.clone(), stack)?,
                self.infer_node(right, input, stack)?,
            ]),
            MonoCatNode::CatFst => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver
                    .unify(input, SemanticType::Product(vec![left.clone(), right]))?;
                left
            }
            MonoCatNode::CatSnd => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver
                    .unify(input, SemanticType::Product(vec![left, right.clone()]))?;
                right
            }
            MonoCatNode::CatUnit => SemanticType::Unit,
            MonoCatNode::CatInl => SemanticType::Sum(vec![input, self.solver.fresh()]),
            MonoCatNode::CatInr => SemanticType::Sum(vec![self.solver.fresh(), input]),
            MonoCatNode::CatCase { left, right } => {
                let left_input = self.solver.fresh();
                let right_input = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Sum(vec![left_input.clone(), right_input.clone()]),
                )?;
                let left_result = self.infer_node(left, left_input, stack)?;
                let right_result = self.infer_node(right, right_input, stack)?;
                self.solver.unify(left_result.clone(), right_result)?;
                left_result
            }
            MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                let condition = self.infer_node(cond, input.clone(), stack)?;
                self.solver.unify(condition, SemanticType::Bool)?;
                let then_result = self.infer_node(then_branch, input.clone(), stack)?;
                let else_result = self.infer_node(else_branch, input, stack)?;
                self.solver.unify(then_result.clone(), else_result)?;
                then_result
            }
            MonoCatNode::CatPrimitive { primitive, arity } => {
                self.infer_primitive(primitive, arity, input)?
            }
            MonoCatNode::CatEvidenceOperation { .. } => anyhow::bail!(
                "static evidence operation reached semantic signature inference before erasure"
            ),
            MonoCatNode::CatConstant(value) => {
                if value.parse::<i64>().is_ok() {
                    SemanticType::I64
                } else if let Some(definition) = self
                    .module
                    .definitions
                    .iter()
                    .find(|(_, definition)| definition.name == value)
                    .map(|(definition, _)| definition)
                {
                    if self.module.definitions[definition].kind == DefinitionKind::GlobalInitializer
                    {
                        self.infer_definition(definition)?
                    } else {
                        self.callable_type(definition)?
                    }
                } else {
                    bail!("unsupported non-numeric constant '{value}'")
                }
            }
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => {
                let capture_type = self.closure_capture_type(func)?;
                self.solver.unify(capture_type, input.clone())?;
                self.infer_definition(func)?;
                self.callable_type(func)?
            }
            MonoCatNode::CatUncurry { .. } => {
                bail!("uncurry lacks a concrete semantic rule in the bootstrap language")
            }
            MonoCatNode::CatEval { closure, arguments } => {
                self.infer_evaluation(closure, &arguments, input, stack)?
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                let argument = self.infer_node(args, input, stack)?;
                let callee_types = self.definition_types(callee)?;
                self.solver.unify(callee_types.input, argument)?;
                self.infer_definition(callee)?
            }
            MonoCatNode::CatTailRec { func } => self.infer_definition(func)?,
            MonoCatNode::CatIterate {
                step,
                capture_components,
            } => {
                let result = self.solver.fresh();
                let step_result = self.infer_node(step, input.clone(), stack)?;
                let flattened_input = flatten_product(input);
                let capture_count = usize::from(capture_components);
                if flattened_input.len() <= capture_count {
                    bail!(
                        "iterate input has {} components but reserves {} captures",
                        flattened_input.len(),
                        capture_count
                    );
                }
                let state = parameter_tuple(flattened_input[capture_count..].to_vec());
                self.solver
                    .unify(step_result, SemanticType::Sum(vec![result.clone(), state]))?;
                result
            }
            MonoCatNode::CatCaptureAccess { .. } => self.solver.fresh(),
            MonoCatNode::Drop { value, .. } => {
                self.infer_node(value, input, stack)?;
                SemanticType::Unit
            }
            MonoCatNode::RcInc { value, .. } => self.infer_node(value, input, stack)?,
            MonoCatNode::Metadata { target, .. } => self.infer_node(target, input, stack)?,
        };

        stack.remove(&node_id);
        if let Some(existing) = self.nodes[node_id].clone() {
            self.solver.unify(existing.input, node_input.clone())?;
            self.solver.unify(existing.output, result.clone())?;
        } else {
            self.nodes[node_id] = Some(DefinitionTypes {
                input: node_input,
                output: result.clone(),
            });
        }
        Ok(result)
    }

    fn expose_environment(&mut self, input: SemanticType) -> SemanticType {
        match self.solver.resolve(input) {
            SemanticType::Environment(captures) => *captures,
            other => other,
        }
    }

    fn closure_capture_type(&self, definition: DefId) -> Result<SemanticType> {
        let input = self.definition_types(definition)?.input;
        match flatten_product(input).into_iter().next() {
            Some(SemanticType::Environment(captures)) => Ok(*captures),
            other => bail!(
                "closure definition {:?} has no hidden environment in {:?}",
                definition,
                other
            ),
        }
    }

    fn callable_type(&self, definition: DefId) -> Result<SemanticType> {
        let data = &self.module.definitions[definition];
        let types = self.definition_types(definition)?;
        let domain = if data.kind == DefinitionKind::Closure {
            let mut components = flatten_product(types.input);
            match components.first() {
                Some(SemanticType::Environment(_)) => {
                    components.remove(0);
                    parameter_tuple(components)
                }
                other => bail!(
                    "closure definition {definition:?} has no hidden environment in {other:?}"
                ),
            }
        } else {
            types.input
        };
        Ok(SemanticType::Callable {
            domain: Box::new(domain),
            codomain: Box::new(types.output),
        })
    }

    fn infer_primitive(
        &mut self,
        primitive: crate::pcg::primitive::PrimitiveId,
        arity: usize,
        input: SemanticType,
    ) -> Result<SemanticType> {
        use crate::pcg::primitive::PrimitiveId;
        let (parameter, result) = match primitive {
            PrimitiveId::I64Add
            | PrimitiveId::I64Sub
            | PrimitiveId::I64Mul
            | PrimitiveId::I64Div
            | PrimitiveId::I64Mod
            | PrimitiveId::I64Neg => (SemanticType::I64, SemanticType::I64),
            PrimitiveId::I64Eq
            | PrimitiveId::I64Ne
            | PrimitiveId::I64Lt
            | PrimitiveId::I64Le
            | PrimitiveId::I64Gt
            | PrimitiveId::I64Ge => (SemanticType::I64, SemanticType::Bool),
            PrimitiveId::BoolAnd | PrimitiveId::BoolOr | PrimitiveId::BoolNot => {
                (SemanticType::Bool, SemanticType::Bool)
            }
            PrimitiveId::OptionMap | PrimitiveId::VectorMap => {
                bail!("collection map is a traversal-evidence identity, not a scalar primitive")
            }
        };
        let expected = right_associated_tuple(vec![parameter; arity]);
        self.solver.unify(input, expected)?;
        Ok(result)
    }

    fn infer_evaluation(
        &mut self,
        closure: MonoCatId,
        arguments: &[MonoCatId],
        input: SemanticType,
        stack: &mut HashSet<MonoCatId>,
    ) -> Result<SemanticType> {
        let closure_type = self.infer_node(closure, input.clone(), stack)?;
        let argument_types = arguments
            .iter()
            .map(|argument| self.infer_node(*argument, input.clone(), stack))
            .collect::<Result<Vec<_>>>()?;

        if let Some(callable) = resolve_callable_definition(self.module, closure)
            && self.module.definitions[callable].kind == DefinitionKind::Function
        {
            self.solver
                .unify(closure_type, self.callable_type(callable)?)?;
            self.constrain_call(callable, argument_types)?;
            return self.infer_definition(callable);
        }

        let mut current = closure_type;
        for argument in argument_types {
            let result = self.solver.fresh();
            self.solver.unify(
                current,
                SemanticType::Callable {
                    domain: Box::new(argument),
                    codomain: Box::new(result.clone()),
                },
            )?;
            current = result;
        }
        Ok(current)
    }

    fn constrain_call(&mut self, callable: DefId, arguments: Vec<SemanticType>) -> Result<()> {
        let data = &self.module.definitions[callable];
        let expected_count = usize::from(data.user_parameter_count);
        if expected_count != arguments.len() {
            bail!(
                "semantic application of '{}' has {} arguments, expected {}",
                data.name,
                arguments.len(),
                expected_count
            );
        }

        let expected = self.definition_types(callable)?.input;
        let actual_input = match data.kind {
            DefinitionKind::GlobalInitializer => SemanticType::Unit,
            DefinitionKind::Function => parameter_tuple(arguments),
            DefinitionKind::Closure => {
                let environment = flatten_product(expected.clone())
                    .into_iter()
                    .next()
                    .ok_or_else(|| anyhow!("closure '{}' has an empty input", data.name))?;
                parameter_tuple(std::iter::once(environment).chain(arguments).collect())
            }
        };
        self.solver.unify(expected, actual_input)
    }
}

trait ResultContext<T> {
    fn with_context(self, context: impl FnOnce() -> String) -> Result<T>;
}

impl<T> ResultContext<T> for Result<T> {
    fn with_context(self, context: impl FnOnce() -> String) -> Result<T> {
        self.map_err(|error| error.context(context()))
    }
}

fn parameter_tuple(mut parameters: Vec<SemanticType>) -> SemanticType {
    match parameters.len() {
        0 => SemanticType::Unit,
        1 => parameters.pop().unwrap(),
        _ => {
            let last = parameters.pop().unwrap();
            SemanticType::Product(vec![parameter_tuple(parameters), last])
        }
    }
}

fn right_associated_tuple(mut parameters: Vec<SemanticType>) -> SemanticType {
    match parameters.len() {
        0 => SemanticType::Unit,
        1 => parameters.pop().unwrap(),
        _ => {
            let first = parameters.remove(0);
            SemanticType::Product(vec![first, right_associated_tuple(parameters)])
        }
    }
}

fn flatten_product(semantic: SemanticType) -> Vec<SemanticType> {
    match semantic {
        SemanticType::Product(fields) => fields.into_iter().flat_map(flatten_product).collect(),
        other => vec![other],
    }
}

fn callable_return_target(module: &MonoCatModule, definition: DefId) -> Option<DefId> {
    match module
        .graph
        .get_node(module.definitions.get(definition)?.root)?
    {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        _ => None,
    }
}

fn resolve_callable_definition(module: &MonoCatModule, morphism: MonoCatId) -> Option<DefId> {
    match module.graph.get_node(morphism)? {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        MonoCatNode::CatConstant(name) => module
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == *name)
            .and_then(|(definition, data)| match data.kind {
                DefinitionKind::GlobalInitializer => callable_return_target(module, definition),
                DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
            }),
        MonoCatNode::CatCompose { outer, .. } => resolve_callable_definition(module, *outer),
        MonoCatNode::CatEval { closure, arguments } => {
            let mut callable = resolve_callable_definition(module, *closure);
            for _ in arguments {
                callable =
                    callable.and_then(|definition| callable_return_target(module, definition));
            }
            callable
        }
        _ => None,
    }
}

fn build_callable_signatures(
    module: &MonoCatModule,
    signatures: &[(DefId, SemanticType, SemanticType)],
    node_types: &[(MonoCatId, DefinitionTypes)],
) -> Result<(
    CallableSignatureTable,
    SecondaryMap<MonoCatId, Option<SemanticMorphismSignature>>,
)> {
    let mut table = CallableSignatureTable::new();
    let mut callable_interner = HashMap::new();

    for (definition, _, output) in signatures {
        table.outputs_by_definition[*definition] = Some(materialize_semantic_object(
            &mut table,
            output.clone(),
            &mut callable_interner,
        )?);
    }

    for (definition, input, output) in signatures {
        let kind = module.definitions[*definition].kind;
        if !matches!(kind, DefinitionKind::Function | DefinitionKind::Closure) {
            continue;
        }
        let domain_type = if kind == DefinitionKind::Closure {
            let mut components = flatten_product(input.clone());
            let hidden = components
                .first()
                .ok_or_else(|| anyhow!("closure {definition:?} has no hidden environment"))?;
            if !matches!(hidden, SemanticType::Environment(_)) {
                bail!("closure {definition:?} has a non-environment hidden parameter");
            }
            components.remove(0);
            parameter_tuple(components)
        } else {
            input.clone()
        };
        let callable = SemanticType::Callable {
            domain: Box::new(domain_type),
            codomain: Box::new(output.clone()),
        };
        let object = materialize_semantic_object(&mut table, callable, &mut callable_interner)?;
        let SemanticObject::Callable(signature) = table.objects[object] else {
            unreachable!("callable semantic type produced a non-callable object")
        };
        table.by_definition[*definition] = Some(signature);
    }
    let mut node_signatures = SecondaryMap::new();
    for (node, types) in node_types {
        if contains_environment(&types.input) || contains_environment(&types.output) {
            continue;
        }
        let source =
            materialize_semantic_object(&mut table, types.input.clone(), &mut callable_interner)?;
        let target =
            materialize_semantic_object(&mut table, types.output.clone(), &mut callable_interner)?;
        node_signatures[*node] = Some(SemanticMorphismSignature { source, target });
    }
    Ok((table, node_signatures))
}

fn contains_environment(semantic: &SemanticType) -> bool {
    match semantic {
        SemanticType::Environment(_) => true,
        SemanticType::Callable { domain, codomain } => {
            contains_environment(domain) || contains_environment(codomain)
        }
        SemanticType::Product(fields) | SemanticType::Sum(fields) => {
            fields.iter().any(contains_environment)
        }
        SemanticType::Variable(_) | SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => {
            false
        }
    }
}

fn materialize_semantic_object(
    table: &mut CallableSignatureTable,
    semantic: SemanticType,
    callable_interner: &mut HashMap<SemanticType, crate::pcg::ids::CallableEntrySignatureId>,
) -> Result<crate::pcg::ids::SemanticObjectId> {
    let object = match semantic {
        SemanticType::Variable(variable) => {
            bail!("unresolved semantic variable {variable} entered callable identity")
        }
        SemanticType::Unit => SemanticObject::Unit,
        SemanticType::I64 => SemanticObject::I64,
        SemanticType::Bool => SemanticObject::Bool,
        SemanticType::Environment(_) => {
            bail!("hidden environment entered a source-visible callable object")
        }
        SemanticType::Callable { domain, codomain } => {
            let callable = SemanticType::Callable {
                domain: domain.clone(),
                codomain: codomain.clone(),
            };
            if let Some(signature) = callable_interner.get(&callable).copied() {
                return Ok(table.objects.push(SemanticObject::Callable(signature)));
            }
            // Reserve the identity before descending into higher-order domain
            // and codomain objects. Recursive protocols can therefore refer to
            // this stable ID once recursive semantic types are admitted.
            let signature = table.reserve_anonymous();
            callable_interner.insert(callable, signature);
            let domain = materialize_semantic_object(table, *domain, callable_interner)?;
            let codomain = materialize_semantic_object(table, *codomain, callable_interner)?;
            let parameter_ownership = if semantic_contains_callable(table, domain) {
                OwnershipConvention::Consumed
            } else {
                OwnershipConvention::Trivial
            };
            let result_ownership = if semantic_contains_callable(table, codomain) {
                OwnershipConvention::Produced
            } else {
                OwnershipConvention::Trivial
            };
            let effects = table.pure_effects;
            table.declare_reserved(
                signature,
                CallableEntrySignature {
                    domain,
                    codomain,
                    parameter_ownership,
                    result_ownership,
                    effects,
                },
            )?;
            SemanticObject::Callable(signature)
        }
        SemanticType::Product(fields) => SemanticObject::Product(
            fields
                .into_iter()
                .map(|field| materialize_semantic_object(table, field, callable_interner))
                .collect::<Result<SmallVec<_>>>()?,
        ),
        SemanticType::Sum(variants) => SemanticObject::Sum(
            variants
                .into_iter()
                .map(|variant| materialize_semantic_object(table, variant, callable_interner))
                .collect::<Result<SmallVec<_>>>()?,
        ),
    };
    Ok(table.objects.push(object))
}

fn semantic_contains_callable(
    table: &CallableSignatureTable,
    object: crate::pcg::ids::SemanticObjectId,
) -> bool {
    match &table.objects[object] {
        SemanticObject::Callable(_) => true,
        SemanticObject::Product(fields) | SemanticObject::Sum(fields) => fields
            .iter()
            .any(|field| semantic_contains_callable(table, *field)),
        SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => false,
    }
}

fn materialize_structure(structures: &mut StructureGraph, semantic: SemanticType) -> StructureId {
    let structure = match semantic {
        SemanticType::Variable(variable) => {
            unreachable!("unresolved semantic variable {variable} passed validation")
        }
        SemanticType::Unit => ConcreteStructure::Unit,
        SemanticType::I64 => ConcreteStructure::Scalar(ScalarStructure::I64),
        SemanticType::Bool => ConcreteStructure::Scalar(ScalarStructure::Bool),
        SemanticType::Environment(_) | SemanticType::Callable { .. } => ConcreteStructure::Closure,
        SemanticType::Product(fields) => ConcreteStructure::Product {
            fields: fields
                .into_iter()
                .map(|field| materialize_structure(structures, field))
                .collect::<SmallVec<[StructureId; 4]>>(),
        },
        SemanticType::Sum(variants) => ConcreteStructure::Sum {
            variants: variants
                .into_iter()
                .map(|variant| materialize_structure(structures, variant))
                .collect::<SmallVec<[StructureId; 4]>>(),
        },
    };
    if matches!(structure, ConcreteStructure::Closure)
        && let Some(existing) = structures
            .nodes
            .iter()
            .find_map(|(id, node)| matches!(node, ConcreteStructure::Closure).then_some(id))
    {
        existing
    } else {
        structures.nodes.push(structure)
    }
}

#[cfg(test)]
mod existing_fixture_tests {
    use super::{ExistingSemanticSignatureError, validate_existing};
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
    };
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::{ConcreteStructure, StructureGraph};
    fn fixture(signature: Option<ConcreteMorphismSignature>) -> (MonoCatModule, StructureGraph) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "fixture".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature,
            provenance: SourceAnchor::Synthetic,
        });
        let mut structures = StructureGraph::new();
        structures.nodes.push(ConcreteStructure::Unit);
        (module, structures)
    }

    fn erased(module: MonoCatModule, structures: StructureGraph) -> EvidenceErasedMonoCatProgram {
        EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
            module, structures,
        ))
        .unwrap()
    }

    #[test]
    fn existing_fixture_rejects_missing_definition_signature() {
        let (module, structures) = fixture(None);
        assert!(matches!(
            validate_existing(erased(module, structures)),
            Err(ExistingSemanticSignatureError::MissingDefinitionSignature(
                _
            ))
        ));
    }

    #[test]
    fn existing_fixture_rejects_unknown_callable_mapping() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut module, structures) = fixture(Some(signature));
        let definition = module.definitions.keys().next().unwrap();
        let unknown = CallableEntrySignatureId::from_u32(9);
        module.callable_signatures.by_definition[definition] = Some(unknown);
        assert!(matches!(
            validate_existing(erased(module, structures)),
            Err(ExistingSemanticSignatureError::MissingCallableSignature {
                signature,
                ..
            }) if signature == unknown
        ));
    }
}
