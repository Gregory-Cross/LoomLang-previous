//! Private constraint solver. Semantic facts stay outside production EA/UL.
//! Whole-program ownership and private LIR lowering are separate transitions.
use super::monomorphic_graph::{
    PrivateDefinitionKind as DefinitionKind, PrivateMonoModule as MonoCatModule,
    PrivateMonomorphizedProgram,
};
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::ids::StructureId;
use crate::pcg::private_p0_s1::{
    PrivateP0MonoDefId as DefId, PrivateP0MonoId as MonoCatId, PrivateP0MonoNode as MonoCatNode,
    PrivateP0S1Operation,
};
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use anyhow::{Result, anyhow, bail, ensure};
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SemanticType {
    Variable(usize),
    Unit,
    I64,
    Bool,
    P0I64Sequence,
    /// Captured semantic values stored behind one physical EnvironmentRef.
    Environment(Box<SemanticType>),
    /// A callable protocol, independent of implementation and capture layout.
    Callable {
        domain: Box<SemanticType>,
        codomain: Box<SemanticType>,
    },
    Product(Vec<SemanticType>),
    Sum(Vec<SemanticType>),
    /// A host-owned read-only task; it never supplies source ownership.
    P0I64TaskLoan,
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
            | (SemanticType::Bool, SemanticType::Bool)
            | (SemanticType::P0I64Sequence, SemanticType::P0I64Sequence)
            | (SemanticType::P0I64TaskLoan, SemanticType::P0I64TaskLoan) => Ok(()),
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
            SemanticType::Unit
            | SemanticType::I64
            | SemanticType::Bool
            | SemanticType::P0I64Sequence => false,
            SemanticType::P0I64TaskLoan => false,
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
        SemanticType::Unit
        | SemanticType::I64
        | SemanticType::Bool
        | SemanticType::P0I64Sequence => false,
        SemanticType::P0I64TaskLoan => false,
    }
}

struct Derivation<'a> {
    module: &'a MonoCatModule,
    solver: TypeSolver,
    definitions: SecondaryMap<DefId, Option<DefinitionTypes>>,
    nodes: SecondaryMap<MonoCatId, Option<DefinitionTypes>>,
    visiting_definitions: HashSet<DefId>,
}

impl<'a> Derivation<'a> {
    fn new(module: &'a MonoCatModule) -> Result<Self> {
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

        // Private source derivation accepts no physical signature hints.
        anyhow::ensure!(
            module
                .definitions
                .values()
                .all(|definition| definition.signature.is_none()),
            "private semantic input supplied physical signatures"
        );

        Ok(derivation)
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
            MonoCatNode::Identity => input,
            MonoCatNode::CurrentClosure => {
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
            MonoCatNode::Compose { outer, inner } => {
                let intermediate = self.infer_node(inner, input, stack)?;
                self.infer_node(outer, intermediate, stack)?
            }
            MonoCatNode::Fanout { left, right } => SemanticType::Product(vec![
                self.infer_node(left, input.clone(), stack)?,
                self.infer_node(right, input, stack)?,
            ]),
            MonoCatNode::Fst => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver
                    .unify(input, SemanticType::Product(vec![left.clone(), right]))?;
                left
            }
            MonoCatNode::Snd => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver
                    .unify(input, SemanticType::Product(vec![left, right.clone()]))?;
                right
            }
            MonoCatNode::Unit => SemanticType::Unit,
            MonoCatNode::Inl => SemanticType::Sum(vec![input, self.solver.fresh()]),
            MonoCatNode::Inr => SemanticType::Sum(vec![self.solver.fresh(), input]),
            MonoCatNode::Case { left, right } => {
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
            MonoCatNode::Select {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::If {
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
            MonoCatNode::Primitive { primitive, arity } => {
                self.infer_primitive(primitive.primitive(), arity, input)?
            }
            MonoCatNode::P0 { operation, arity } => self.infer_private(operation, arity, input)?,
            MonoCatNode::EvidenceOperation { .. } => anyhow::bail!(
                "static evidence operation reached semantic signature inference before erasure"
            ),
            MonoCatNode::Constant(value) => {
                if let Some((definition, kind)) = checked_static_definition(self.module, node_id)? {
                    if kind == DefinitionKind::GlobalInitializer {
                        self.infer_definition(definition)?
                    } else {
                        self.callable_type(definition)?
                    }
                } else if value.parse::<i64>().is_ok() {
                    SemanticType::I64
                } else {
                    bail!("unsupported non-numeric constant '{value}'")
                }
            }
            MonoCatNode::Curry { func, .. } | MonoCatNode::Fix { func } => {
                let capture_type = self.closure_capture_type(func)?;
                self.solver.unify(capture_type, input.clone())?;
                self.infer_definition(func)?;
                self.callable_type(func)?
            }
            MonoCatNode::Uncurry { .. } => {
                bail!("uncurry lacks a concrete semantic rule in the bootstrap language")
            }
            MonoCatNode::Eval { closure, arguments } => {
                self.infer_evaluation(closure, &arguments, input, stack)?
            }
            MonoCatNode::ApplyStatic { callee, args } => {
                let argument = self.infer_node(args, input, stack)?;
                let callee_types = self.definition_types(callee)?;
                self.solver.unify(callee_types.input, argument)?;
                self.infer_definition(callee)?
            }
            MonoCatNode::TailRec { func } => self.infer_definition(func)?,
            MonoCatNode::Iterate {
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
            MonoCatNode::CaptureAccess { .. } => self.solver.fresh(),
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
        let (captures, _) = closure_body_parameters(
            input,
            usize::from(self.module.definitions[definition].user_parameter_count),
        )?;
        Ok(*captures)
    }

    fn callable_type(&self, definition: DefId) -> Result<SemanticType> {
        let data = &self.module.definitions[definition];
        let types = self.definition_types(definition)?;
        let domain = if data.kind == DefinitionKind::Closure {
            let (_, parameters) =
                closure_body_parameters(types.input, usize::from(data.user_parameter_count))?;
            parameter_tuple(parameters)
        } else {
            types.input
        };
        Ok(SemanticType::Callable {
            domain: Box::new(domain),
            codomain: Box::new(types.output),
        })
    }

    fn infer_private(
        &mut self,
        operation: PrivateP0S1Operation,
        arity: usize,
        input: SemanticType,
    ) -> Result<SemanticType> {
        use PrivateP0S1Operation as P;
        anyhow::ensure!(
            arity == 1,
            "private P0 operation requires one logical operand"
        );
        let (expected, result) = match operation {
            P::NewZero => (SemanticType::I64, SemanticType::P0I64Sequence),
            P::Length => (SemanticType::P0I64Sequence, SemanticType::I64),
            P::Drop => (SemanticType::P0I64Sequence, SemanticType::Unit),
            // S2a: the source argument list is the retained right-associated
            // product, `{sequence, index}` and `{owner, {index, value}}`.
            P::Read | P::ReadTask => (
                SemanticType::Product(vec![
                    if operation == P::ReadTask { SemanticType::P0I64TaskLoan }
                    else { SemanticType::P0I64Sequence },
                    SemanticType::I64,
                ]),
                SemanticType::I64,
            ),
            P::Write => (
                SemanticType::Product(vec![
                    SemanticType::P0I64Sequence,
                    SemanticType::Product(vec![SemanticType::I64, SemanticType::I64]),
                ]),
                SemanticType::P0I64Sequence,
            ),
            P::Import => (SemanticType::I64, SemanticType::P0I64TaskLoan),
            P::BorrowField0 | P::BorrowField1 | P::TakeField0 | P::TakeField1 => {
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                let result = if operation.field() == Some(0) {
                    left.clone()
                } else {
                    right.clone()
                };
                (SemanticType::Product(vec![left, right]), result)
            }
        };
        self.solver.unify(input, expected)?;
        Ok(result)
    }

    fn infer_primitive(
        &mut self,
        primitive: crate::pcg::primitive::PrimitiveId,
        arity: usize,
        input: SemanticType,
    ) -> Result<SemanticType> {
        use crate::pcg::primitive::PrimitiveId;
        anyhow::ensure!(
            arity == primitive.semantic_arity(),
            "private core operation arity differs from closed core declaration"
        );
        let (parameter, result) = match primitive {
            PrimitiveId::I64AddChecked
            | PrimitiveId::I64AddWrapping
            | PrimitiveId::I64AddSaturating
            | PrimitiveId::I64SubChecked
            | PrimitiveId::I64SubWrapping
            | PrimitiveId::I64SubSaturating
            | PrimitiveId::I64MulChecked
            | PrimitiveId::I64MulWrapping
            | PrimitiveId::I64MulSaturating
            | PrimitiveId::I64NegChecked
            | PrimitiveId::I64NegWrapping
            | PrimitiveId::I64NegSaturating
            | PrimitiveId::I64DivChecked
            | PrimitiveId::I64ModChecked
            | PrimitiveId::I64ShiftLeftChecked
            | PrimitiveId::I64ShiftRightChecked => (SemanticType::I64, SemanticType::I64),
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

        if let Some(callable) = resolve_callable_definition(self.module, closure)?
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
                let (captures, _) = closure_body_parameters(expected.clone(), expected_count)?;
                let environment = SemanticType::Environment(captures);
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

/// Invert only the declaration's left-associated parameter-packing spine.
/// A product inside one logical parameter is an opaque semantic value here.
pub(super) fn closure_body_parameters(
    input: SemanticType,
    user_parameter_count: usize,
) -> Result<(Box<SemanticType>, Vec<SemanticType>)> {
    let mut head = input;
    let mut parameters = Vec::new();
    for _ in 0..user_parameter_count {
        let SemanticType::Product(mut fields) = head else {
            bail!("closure input lacks its declared parameter-packing spine");
        };
        if fields.len() != 2 {
            bail!("closure parameter-packing spine must contain binary products");
        }
        parameters.push(fields.pop().unwrap());
        head = fields.pop().unwrap();
    }
    let SemanticType::Environment(captures) = head else {
        bail!("closure input has a non-environment hidden parameter");
    };
    parameters.reverse();
    Ok((captures, parameters))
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
        MonoCatNode::Curry { func, .. } | MonoCatNode::Fix { func } => Some(*func),
        _ => None,
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("node {node:?} references missing static definition {definition:?}")]
struct MissingStaticDefinitionTarget {
    node: MonoCatId,
    definition: DefId,
}

fn checked_static_definition(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Result<Option<(DefId, DefinitionKind)>> {
    let Some(definition) = module
        .static_definition_targets
        .get(node)
        .and_then(|id| *id)
    else {
        return Ok(None);
    };
    let data = module
        .definitions
        .get(definition)
        .ok_or(MissingStaticDefinitionTarget { node, definition })?;
    Ok(Some((definition, data.kind)))
}

fn resolve_callable_definition(
    module: &MonoCatModule,
    morphism: MonoCatId,
) -> Result<Option<DefId>> {
    let Some(node) = module.graph.get_node(morphism) else {
        return Ok(None);
    };
    Ok(match node {
        MonoCatNode::Curry { func, .. } | MonoCatNode::Fix { func } => Some(*func),
        MonoCatNode::Constant(_) => {
            checked_static_definition(module, morphism)?.and_then(|(definition, kind)| match kind {
                DefinitionKind::GlobalInitializer => callable_return_target(module, definition),
                DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
            })
        }
        MonoCatNode::Compose { outer, .. } => resolve_callable_definition(module, *outer)?,
        MonoCatNode::Eval { closure, arguments } => {
            let mut callable = resolve_callable_definition(module, *closure)?;
            for _ in arguments {
                callable =
                    callable.and_then(|definition| callable_return_target(module, definition));
            }
            callable
        }
        _ => None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateMorphismSignature {
    pub(crate) input: SemanticType,
    pub(crate) output: SemanticType,
}

impl SemanticType {
    pub(crate) fn contains_owner(&self) -> bool {
        match self {
            Self::P0I64Sequence | Self::Callable { .. } => true,
            Self::Environment(captures) => captures.contains_owner(),
            Self::Product(fields) | Self::Sum(fields) => fields.iter().any(Self::contains_owner),
            Self::Variable(_) | Self::Unit | Self::I64 | Self::Bool
            | Self::P0I64TaskLoan => false,
        }
    }

    /// Task loans cannot cross the selected source ABI or enter captures.
    pub(crate) fn contains_task_loan(&self) -> bool {
        match self {
            Self::P0I64TaskLoan => true,
            Self::Environment(payload) => payload.contains_task_loan(),
            Self::Product(fields) | Self::Sum(fields) => fields.iter().any(Self::contains_task_loan),
            Self::Callable { domain, codomain } => domain.contains_task_loan() || codomain.contains_task_loan(),
            _ => false,
        }
    }

    /// Complete recursive semantic bytes; no arena index, display name, host
    /// pointer, flattened component count or target layout supplies identity.
    pub(crate) fn canonical_bytes(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.encode(&mut bytes)?;
        Ok(bytes)
    }
    fn encode(&self, bytes: &mut Vec<u8>) -> Result<()> {
        match self {
            Self::Variable(_) => bail!("unresolved variable cannot have private semantic identity"),
            Self::Unit => bytes.push(0),
            Self::I64 => bytes.push(1),
            Self::Bool => bytes.push(2),
            Self::P0I64Sequence => bytes.push(3),
            Self::P0I64TaskLoan => bytes.push(8),
            Self::Environment(captures) => {
                bytes.push(4);
                captures.encode(bytes)?;
            }
            Self::Callable { domain, codomain } => {
                bytes.push(5);
                domain.encode(bytes)?;
                codomain.encode(bytes)?;
            }
            Self::Product(fields) | Self::Sum(fields) => {
                bytes.push(if matches!(self, Self::Product(_)) {
                    6
                } else {
                    7
                });
                let count = u32::try_from(fields.len())
                    .map_err(|_| anyhow!("private semantic field count overflow"))?;
                bytes.extend_from_slice(&count.to_le_bytes());
                for field in fields {
                    field.encode(bytes)?;
                }
            }
        }
        Ok(())
    }
}

impl PrivateMorphismSignature {
    pub(crate) fn canonical_bytes(&self) -> Result<Vec<u8>> {
        let mut bytes = b"LOOM_PRIVATE_P0_S1_MORPHISM_V1".to_vec();
        self.input.encode(&mut bytes)?;
        self.output.encode(&mut bytes)?;
        Ok(bytes)
    }
}

/// A local operation requirement. This is deliberately not a whole-program
/// unique-linearity proof or an ownership-validated executable capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateOperationAccess {
    AllocateOwner,
    ReadLoan,
    DischargeOwner,
    BorrowWholeField,
    TransferWholeField,
    /// S2a A04: consume the exclusive owner and publish its one successor.
    UpdateOwner,
    /// S2a A07: publish a scoped loan of an entrance-prepared host task.
    ImportLoan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateOperationWitness {
    pub(crate) operation: PrivateP0S1Operation,
    pub(crate) signature: PrivateMorphismSignature,
    pub(crate) access: PrivateOperationAccess,
    pub(crate) source_declaration: Box<[u8]>,
    pub(crate) source_occurrence: u32,
    pub(crate) canonical: Box<[u8]>,
}

/// Owns the exact real producer and the complete solved trees. It cannot be
/// assembled from caller-provided node types or a physical pointer marker.
pub(crate) struct PrivateSolvedProgram {
    source: PrivateMonomorphizedProgram,
    definition_signatures: SecondaryMap<DefId, Option<PrivateMorphismSignature>>,
    node_signatures: SecondaryMap<MonoCatId, Option<PrivateMorphismSignature>>,
    operation_witnesses: SecondaryMap<MonoCatId, Option<PrivateOperationWitness>>,
    definition_contracts:
        SecondaryMap<DefId, Option<super::source_contract::PrivateDefinitionContract>>,
}

impl PrivateSolvedProgram {
    pub(crate) fn derive(source: PrivateMonomorphizedProgram) -> Result<Self> {
        source.validate()?;
        source.module().source_identity_context.as_ref()
            .ok_or_else(|| anyhow!("private semantic program requires explicit logical source declaration authority"))?
            .validate()?;
        let (definitions, nodes) = Derivation::new(source.module())?.derive_all()?;
        let mut definition_signatures = SecondaryMap::new();
        let mut node_signatures = SecondaryMap::new();
        for (id, input, output) in definitions {
            definition_signatures[id] = Some(PrivateMorphismSignature { input, output });
        }
        for (id, types) in nodes {
            node_signatures[id] = Some(PrivateMorphismSignature {
                input: types.input,
                output: types.output,
            });
        }
        let mut result = Self {
            source,
            definition_signatures,
            node_signatures,
            operation_witnesses: SecondaryMap::new(),
            definition_contracts: SecondaryMap::new(),
        };
        let private_nodes: Vec<_> = result
            .module()
            .graph
            .nodes
            .iter()
            .filter_map(|(id, node)| {
                if let MonoCatNode::P0 { operation, .. } = node {
                    Some((id, *operation))
                } else {
                    None
                }
            })
            .collect();
        for (id, _) in result.module().graph.nodes.iter() {
            ensure!(
                result
                    .node_signatures
                    .get(id)
                    .and_then(Option::as_ref)
                    .is_some(),
                "private Mono node lacks solved signature"
            );
        }
        for (id, operation) in private_nodes {
            result.operation_witnesses[id] = Some(result.reconstruct_witness(id, operation)?);
        }
        result.definition_contracts = super::source_contract::reconstruct(&result)?;
        result.validate()?;
        Ok(result)
    }
    pub(crate) fn module(&self) -> &MonoCatModule {
        self.source.module()
    }
    pub(crate) fn source(&self) -> &PrivateMonomorphizedProgram {
        &self.source
    }
    pub(crate) fn node_signature(&self, id: MonoCatId) -> Option<&PrivateMorphismSignature> {
        self.node_signatures.get(id).and_then(Option::as_ref)
    }
    pub(crate) fn definition_signature(&self, id: DefId) -> Option<&PrivateMorphismSignature> {
        self.definition_signatures.get(id).and_then(Option::as_ref)
    }
    pub(crate) fn witness(&self, id: MonoCatId) -> Option<&PrivateOperationWitness> {
        self.operation_witnesses.get(id).and_then(Option::as_ref)
    }
    pub(crate) fn definition_contract(
        &self,
        id: DefId,
    ) -> Option<&super::source_contract::PrivateDefinitionContract> {
        self.definition_contracts.get(id).and_then(Option::as_ref)
    }

    pub(crate) fn validate_witness(
        &self,
        id: MonoCatId,
        witness: &PrivateOperationWitness,
    ) -> Result<()> {
        let Some(MonoCatNode::P0 { operation, .. }) = self.module().graph.nodes.get(id) else {
            bail!("private witness on non-operation");
        };
        ensure!(
            *witness == self.reconstruct_witness(id, *operation)?,
            "private operation witness changed from complete source/signature reconstruction"
        );
        Ok(())
    }
    pub(crate) fn validate(&self) -> Result<()> {
        self.source.validate()?;
        self.module().source_identity_context.as_ref()
            .ok_or_else(|| anyhow!("private semantic program requires explicit logical source declaration authority"))?
            .validate()?;
        // Re-solve from the retained graph instead of trusting supplied tables.
        let (definitions, nodes) = Derivation::new(self.module())?.derive_all()?;
        ensure!(
            definitions.len() == self.module().definitions.len()
                && nodes.len() == self.module().graph.nodes.len(),
            "private solver replay omitted definitions or nodes"
        );
        let mut expected_definitions = SecondaryMap::new();
        let mut expected_nodes = SecondaryMap::new();
        for (id, input, output) in definitions {
            expected_definitions[id] = Some(PrivateMorphismSignature { input, output });
        }
        for (id, types) in nodes {
            expected_nodes[id] = Some(PrivateMorphismSignature {
                input: types.input,
                output: types.output,
            });
        }
        ensure!(
            expected_definitions
                .iter()
                .eq(self.definition_signatures.iter()),
            "private definition signature table changed from complete constraints"
        );
        ensure!(
            expected_nodes.iter().eq(self.node_signatures.iter()),
            "private node signature table changed from complete constraints"
        );
        let contracts = super::source_contract::reconstruct(self)?;
        ensure!(
            contracts.iter().eq(self.definition_contracts.iter()),
            "private source definition contracts changed from complete reconstruction"
        );
        for (id, witness) in self.operation_witnesses.iter() {
            ensure!(
                witness.is_none()
                    || matches!(
                        self.module().graph.nodes.get(id),
                        Some(MonoCatNode::P0 { .. })
                    ),
                "private operation witness attached to missing or non-operation node"
            );
        }
        for (id, definition) in self.module().definitions.iter() {
            let signature = self
                .definition_signature(id)
                .ok_or_else(|| anyhow!("missing private definition signature"))?;
            ensure!(
                self.node_signature(definition.root) == Some(signature),
                "private definition/root signature mismatch"
            );
            signature.canonical_bytes()?;
        }
        for (id, node) in self.module().graph.nodes.iter() {
            self.node_signature(id)
                .ok_or_else(|| anyhow!("missing private node signature"))?
                .canonical_bytes()?;
            if let MonoCatNode::P0 { .. } = node {
                self.validate_witness(
                    id,
                    self.witness(id)
                        .ok_or_else(|| anyhow!("missing private operation witness"))?,
                )?;
            } else {
                ensure!(
                    self.witness(id).is_none(),
                    "private operation witness attached to core node"
                );
            }
        }
        Ok(())
    }

    fn reconstruct_witness(
        &self,
        id: MonoCatId,
        operation: PrivateP0S1Operation,
    ) -> Result<PrivateOperationWitness> {
        use PrivateP0S1Operation as P;
        let signature = self
            .node_signature(id)
            .ok_or_else(|| anyhow!("missing private operation signature"))?
            .clone();
        let access = match operation {
            P::NewZero => {
                ensure!(
                    signature.input == SemanticType::I64
                        && signature.output == SemanticType::P0I64Sequence,
                    "private constructor signature mismatch"
                );
                PrivateOperationAccess::AllocateOwner
            }
            P::Length => {
                ensure!(
                    signature.input == SemanticType::P0I64Sequence
                        && signature.output == SemanticType::I64,
                    "private length signature mismatch"
                );
                PrivateOperationAccess::ReadLoan
            }
            P::Drop => {
                ensure!(
                    signature.input == SemanticType::P0I64Sequence
                        && signature.output == SemanticType::Unit,
                    "private drop signature mismatch"
                );
                PrivateOperationAccess::DischargeOwner
            }
            P::Read | P::ReadTask => {
                ensure!(
                    signature.input
                        == SemanticType::Product(vec![
                            if operation == P::ReadTask { SemanticType::P0I64TaskLoan }
                            else { SemanticType::P0I64Sequence },
                            SemanticType::I64
                        ])
                        && signature.output == SemanticType::I64,
                    "private indexed read signature mismatch"
                );
                PrivateOperationAccess::ReadLoan
            }
            P::Write => {
                ensure!(
                    signature.input
                        == SemanticType::Product(vec![
                            SemanticType::P0I64Sequence,
                            SemanticType::Product(vec![SemanticType::I64, SemanticType::I64]),
                        ])
                        && signature.output == SemanticType::P0I64Sequence,
                    "private exclusive write signature mismatch"
                );
                PrivateOperationAccess::UpdateOwner
            }
            P::Import => {
                ensure!(
                    signature.input == SemanticType::I64
                        && signature.output == SemanticType::P0I64TaskLoan,
                    "private immutable import signature mismatch"
                );
                PrivateOperationAccess::ImportLoan
            }
            P::BorrowField0 | P::BorrowField1 | P::TakeField0 | P::TakeField1 => {
                let SemanticType::Product(fields) = &signature.input else {
                    bail!("private selector operand is not a logical product");
                };
                ensure!(
                    fields.len() == 2,
                    "private selector requires a binary logical product"
                );
                let field = usize::from(
                    operation
                        .field()
                        .ok_or_else(|| anyhow!("selector lacks literal field"))?,
                );
                ensure!(
                    fields[field] == signature.output,
                    "private selector output differs from complete selected field"
                );
                if operation.takes_owner() {
                    ensure!(
                        fields[field].contains_owner(),
                        "private TAKE selected field has no supported owner"
                    );
                    PrivateOperationAccess::TransferWholeField
                } else {
                    PrivateOperationAccess::BorrowWholeField
                }
            }
        };
        let source = self.source.categorical().source();
        let bound = self.module().graph.private_bound_origins[id]
            .ok_or_else(|| anyhow!("private operation lacks Bound origin"))?;
        let use_ = source
            .uses()
            .iter()
            .find(|use_| use_.bound_origin == bound)
            .ok_or_else(|| anyhow!("private operation is not a retained Bound use"))?;
        let authority = source.bound().source_root_authorities.get(&use_.source_root).ok_or_else(|| anyhow!("private semantic operation requires explicit logical source declaration authority"))?;
        let declaration = authority.source().declaration_identity().canonical_bytes();
        let ordinal = source
            .uses()
            .iter()
            .filter(|other| other.source_root == use_.source_root)
            .position(|other| other.bound_origin == bound)
            .ok_or_else(|| anyhow!("private operation has no source occurrence"))?;
        let source_occurrence =
            u32::try_from(ordinal).map_err(|_| anyhow!("private source occurrence overflow"))?;
        let mut canonical = b"LOOM_PRIVATE_P0_S1_SOURCE_OPERATION_V1".to_vec();
        append_bytes(
            &mut canonical,
            authority.source().unit_identity().canonical_bytes(),
        )?;
        append_bytes(&mut canonical, declaration)?;
        append_bytes(&mut canonical, authority.binding_scope().canonical_bytes())?;
        append_bytes(&mut canonical, authority.authority().canonical_bytes())?;
        canonical.extend_from_slice(&source_occurrence.to_le_bytes());
        canonical.push(match operation {
            P::NewZero => 0,
            P::Length => 1,
            P::Drop => 2,
            P::BorrowField0 => 3,
            P::BorrowField1 => 4,
            P::TakeField0 => 5,
            P::TakeField1 => 6,
            P::Read => 7,
            P::Write => 8,
            P::Import => 9,
            P::ReadTask => 10,
        });
        canonical.extend_from_slice(&1u16.to_le_bytes());
        canonical.push(match access {
            PrivateOperationAccess::AllocateOwner => 0,
            PrivateOperationAccess::ReadLoan => 1,
            PrivateOperationAccess::DischargeOwner => 2,
            PrivateOperationAccess::BorrowWholeField => 3,
            PrivateOperationAccess::TransferWholeField => 4,
            PrivateOperationAccess::UpdateOwner => 5,
            PrivateOperationAccess::ImportLoan => 6,
        });
        canonical.extend_from_slice(&operation.field().unwrap_or(u16::MAX).to_le_bytes());
        append_bytes(&mut canonical, &signature.canonical_bytes()?)?;
        Ok(PrivateOperationWitness {
            operation,
            signature,
            access,
            source_declaration: declaration.into(),
            source_occurrence,
            canonical: canonical.into_boxed_slice(),
        })
    }
}

fn append_bytes(destination: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
    let length = u32::try_from(bytes.len())
        .map_err(|_| anyhow!("private canonical byte length overflow"))?;
    destination.extend_from_slice(&length.to_le_bytes());
    destination.extend_from_slice(bytes);
    Ok(())
}

/// Physical shapes are derived only from already solved private semantics.
/// Retaining this source is mandatory; the pointer marker alone grants nothing.
pub(crate) struct PrivateMaterializedProgram {
    solved: PrivateSolvedProgram,
    structures: StructureGraph,
    definitions: SecondaryMap<DefId, Option<ConcreteMorphismSignature>>,
    nodes: SecondaryMap<MonoCatId, Option<ConcreteMorphismSignature>>,
}

impl PrivateMaterializedProgram {
    pub(crate) fn from_solved(solved: PrivateSolvedProgram) -> Result<Self> {
        solved.validate()?;
        let mut structures = StructureGraph::new();
        let mut definitions = SecondaryMap::new();
        let mut nodes = SecondaryMap::new();
        for (id, _) in solved.module().definitions.iter() {
            let signature = solved
                .definition_signature(id)
                .ok_or_else(|| anyhow!("missing private definition signature"))?;
            definitions[id] = Some(materialize_signature(&mut structures, signature)?);
        }
        for (id, _) in solved.module().graph.nodes.iter() {
            let signature = solved
                .node_signature(id)
                .ok_or_else(|| anyhow!("missing private node signature"))?;
            nodes[id] = Some(materialize_signature(&mut structures, signature)?);
        }
        let result = Self {
            solved,
            structures,
            definitions,
            nodes,
        };
        result.validate()?;
        Ok(result)
    }
    pub(crate) fn solved(&self) -> &PrivateSolvedProgram {
        &self.solved
    }
    pub(crate) fn structures(&self) -> &StructureGraph {
        &self.structures
    }
    pub(crate) fn definition_signature(&self, id: DefId) -> Option<&ConcreteMorphismSignature> {
        self.definitions.get(id).and_then(Option::as_ref)
    }
    pub(crate) fn node_signature(&self, id: MonoCatId) -> Option<&ConcreteMorphismSignature> {
        self.nodes.get(id).and_then(Option::as_ref)
    }
    pub(crate) fn validate(&self) -> Result<()> {
        self.validate_structures(&self.structures)
    }
    /// Replays complete semantic trees against supplied physical occurrences.
    /// In particular, a fresh adjacent Pointer cannot replace a nominal store.
    pub(crate) fn validate_structures(&self, structures: &StructureGraph) -> Result<()> {
        self.solved.validate()?;
        ensure!(
            structures.validate_p0_i64_sequence_materializations(),
            "private nominal structure marker changed"
        );
        // The private route materializes meaning only; each node keeps its
        // value space's canonical realization, so any record is foreign.
        ensure!(
            structures.realization_records().next().is_none(),
            "private materialization carries a foreign realization record"
        );
        let mut seen = std::collections::BTreeMap::new();
        for (id, _) in self.solved.module().definitions.iter() {
            let logical = self
                .solved
                .definition_signature(id)
                .ok_or_else(|| anyhow!("missing private definition semantics"))?;
            let physical = self
                .definition_signature(id)
                .ok_or_else(|| anyhow!("missing private definition materialization"))?;
            validate_type(structures, physical.source, &logical.input, &mut seen)?;
            validate_type(structures, physical.target, &logical.output, &mut seen)?;
        }
        for (id, _) in self.solved.module().graph.nodes.iter() {
            let logical = self
                .solved
                .node_signature(id)
                .ok_or_else(|| anyhow!("missing private node semantics"))?;
            let physical = self
                .node_signature(id)
                .ok_or_else(|| anyhow!("missing private node materialization"))?;
            validate_type(structures, physical.source, &logical.input, &mut seen)?;
            validate_type(structures, physical.target, &logical.output, &mut seen)?;
        }
        ensure!(
            seen.len() == structures.nodes.len(),
            "private materialization contains unassociated physical nodes"
        );
        Ok(())
    }
}

fn validate_type(
    structures: &StructureGraph,
    id: StructureId,
    semantic: &SemanticType,
    seen: &mut std::collections::BTreeMap<StructureId, SemanticType>,
) -> Result<()> {
    if let Some(previous) = seen.get(&id) {
        ensure!(
            previous == semantic,
            "private physical occurrence aliases different complete semantic types"
        );
        return Ok(());
    }
    let concrete = structures
        .nodes
        .get(id)
        .ok_or_else(|| anyhow!("private materialization refers to a missing structure"))?;
    ensure!(
        structures
            .carrier_applications
            .get(id)
            .and_then(Option::as_ref)
            .is_none(),
        "private materialization acquired a foreign collection carrier"
    );
    ensure!(
        structures.is_p0_i64_sequence_materialization(id)
            == matches!(semantic, SemanticType::P0I64Sequence | SemanticType::P0I64TaskLoan),
        "private nominal identity differs from its solved semantic occurrence"
    );
    match (semantic, concrete) {
        (SemanticType::Unit, ConcreteStructure::Unit)
        | (SemanticType::I64, ConcreteStructure::Scalar(ScalarStructure::I64))
        | (SemanticType::Bool, ConcreteStructure::Scalar(ScalarStructure::Bool))
        | (SemanticType::P0I64Sequence | SemanticType::P0I64TaskLoan, ConcreteStructure::Carrier)
        | (
            SemanticType::Environment(_) | SemanticType::Callable { .. },
            ConcreteStructure::Closure,
        ) => {}
        (SemanticType::Product(logical), ConcreteStructure::Product { fields: physical })
        | (SemanticType::Sum(logical), ConcreteStructure::Sum { variants: physical }) => {
            ensure!(
                logical.len() == physical.len(),
                "private materialization changed logical field count"
            );
            // Insert after children: cycles in malformed physical structure are
            // refused by finite semantic depth, never accepted as a visited alias.
            for (logical, physical) in logical.iter().zip(physical) {
                validate_type(structures, *physical, logical, seen)?;
            }
        }
        _ => bail!("private physical shape differs from complete solved semantic type"),
    }
    seen.insert(id, semantic.clone());
    Ok(())
}

fn materialize_signature(
    structures: &mut StructureGraph,
    signature: &PrivateMorphismSignature,
) -> Result<ConcreteMorphismSignature> {
    Ok(ConcreteMorphismSignature {
        source: materialize_type(structures, &signature.input)?,
        target: materialize_type(structures, &signature.output)?,
    })
}
fn materialize_type(
    structures: &mut StructureGraph,
    semantic: &SemanticType,
) -> Result<StructureId> {
    let structure = match semantic {
        SemanticType::Variable(_) => {
            bail!("unresolved private semantic variable at materialization")
        }
        SemanticType::Unit => ConcreteStructure::Unit,
        SemanticType::I64 => ConcreteStructure::Scalar(ScalarStructure::I64),
        SemanticType::Bool => ConcreteStructure::Scalar(ScalarStructure::Bool),
        SemanticType::P0I64Sequence | SemanticType::P0I64TaskLoan => ConcreteStructure::Carrier,
        SemanticType::Environment(_) | SemanticType::Callable { .. } => ConcreteStructure::Closure,
        SemanticType::Product(fields) => ConcreteStructure::Product {
            fields: fields
                .iter()
                .map(|field| materialize_type(structures, field))
                .collect::<Result<SmallVec<[StructureId; 4]>>>()?,
        },
        SemanticType::Sum(variants) => ConcreteStructure::Sum {
            variants: variants
                .iter()
                .map(|variant| materialize_type(structures, variant))
                .collect::<Result<SmallVec<[StructureId; 4]>>>()?,
        },
    };
    let id = structures.nodes.push(structure);
    if matches!(semantic, SemanticType::P0I64Sequence | SemanticType::P0I64TaskLoan) {
        structures.retain_p0_i64_sequence_materialization(
            id,
            super::PrivateP0NominalMaterializationAccess(()),
        );
    }
    Ok(id)
}
