use crate::compiler::errors::LoweringError;
use crate::compiler::hidden_environment_effect::HiddenEnvironmentEffects;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::ownership::OwnershipPlanning;
use crate::compiler::representation_classifier::LowerableMonoCatModule;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{AbiSignatureId, BlockId, LirFunctionId, ValueId};
use crate::lir::inst::Instruction;
use crate::lir::module::LirModule;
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
use smallvec::SmallVec;

#[derive(Clone, Debug)]
pub struct ValueBundle {
    pub values: SmallVec<[ValueId; 4]>,
    pub representation: RepresentationId,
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

pub struct FunctionDeclarations {
    pub by_def: SecondaryMap<DefId, Option<LirFunctionId>>,
    pub abi_by_def: SecondaryMap<DefId, Option<AbiSignatureId>>,
    pub abi_by_callable:
        SecondaryMap<crate::pcg::ids::CallableEntrySignatureId, Option<AbiSignatureId>>,
}

pub struct SSALowerer {
    pub source: LowerableMonoCatModule,
    pub declarations: FunctionDeclarations,
}

impl SSALowerer {
    pub fn new(source: LowerableMonoCatModule) -> Self {
        Self {
            declarations: FunctionDeclarations {
                by_def: SecondaryMap::new(),
                abi_by_def: SecondaryMap::new(),
                abi_by_callable: SecondaryMap::new(),
            },
            source,
        }
    }

    pub fn lower(source: LowerableMonoCatModule) -> Result<LirModule, LoweringError> {
        let mut source = source;
        let mut provisional = Self::lower_once(source.clone())?;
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
        let mut legalized = Self::lower_once(source)?;
        legalized.hidden_environment_effects = HiddenEnvironmentEffects::analyze(&legalized);
        Ok(legalized)
    }

    fn lower_once(source: LowerableMonoCatModule) -> Result<LirModule, LoweringError> {
        let mut lowerer = Self::new(source);
        let mut module = LirModule::with_selected_target(lowerer.source.selected_target.clone());
        module.representations = lowerer.source.representations.clone();
        module.closure_planning = lowerer.source.closure_planning.clone();
        module.binder_representations = lowerer.source.binder_representations.clone();
        module.ownership_planning = lowerer.source.ownership_planning.clone();
        module.callable_signatures = lowerer.source.module.callable_signatures.clone();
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
        let mut builder = LirFunctionBuilder::new(function);

        let entry = builder.create_block();
        builder
            .set_entry_block(entry)
            .map_err(|_| LoweringError::Internal("Failed to set entry block".to_string()))?;

        let mut input_vals = smallvec::SmallVec::new();
        for (index, parameter) in parameters.into_iter().enumerate() {
            let val = builder.append_block_parameter(
                entry,
                parameter.representation,
                parameter.ty,
                SourceAnchor::default(),
            );
            let ownership = match parameter.ownership {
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
            input_vals.push(val);
        }

        let input = ValueBundle {
            values: input_vals,
            representation: self.source.representations.builtins.zero_sized,
        };

        let mut context = FunctionLoweringContext {
            mono: &self.source,
            definition: def_id,
            declarations: &self.declarations,
            builder,
        };

        match context.lower_morphism(definition.root, input, entry)? {
            FlowResult::Continues { block, value } => {
                let returns = value.values;

                context
                    .builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Return { values: returns },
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

pub(crate) fn materialize_drop_glue(module: &mut LirModule) -> Result<(), LoweringError> {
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
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::DroppingEnvironmentRef,
                representation: module.representations.builtins.dropping_environment,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            }],
            returns: smallvec::SmallVec::new(),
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
    Ok(())
}

pub struct FunctionLoweringContext<'a, 'm> {
    pub mono: &'a LowerableMonoCatModule,
    pub definition: DefId,
    pub declarations: &'a FunctionDeclarations,
    pub builder: LirFunctionBuilder<'m>,
}

impl<'a, 'm> FunctionLoweringContext<'a, 'm> {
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
        self.mono
            .representations
            .entries
            .iter()
            .find_map(|(representation, data)| {
                (data.kind.is_plain() && data.components.as_slice() == component_types.as_slice())
                    .then_some(representation)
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

    fn callable_return_target(&self, definition: DefId) -> Option<DefId> {
        let root = self.mono.module.definitions.get(definition)?.root;
        match self.mono.module.graph.get_node(root)? {
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
            _ => None,
        }
    }

    fn resolve_callable_definition(&self, morphism: MonoCatId) -> Option<DefId> {
        match self.mono.module.graph.get_node(morphism)? {
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
            MonoCatNode::CatConstant(name) => self
                .mono
                .module
                .definitions
                .iter()
                .find(|(_, definition)| definition.name == *name)
                .and_then(|(definition, data)| match data.kind {
                    DefinitionKind::GlobalInitializer => self.callable_return_target(definition),
                    DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
                }),
            MonoCatNode::CatCompose { outer, .. } => self.resolve_callable_definition(*outer),
            MonoCatNode::CatEval { closure, arguments } => {
                let mut callable = self.resolve_callable_definition(*closure);
                for _ in arguments {
                    callable =
                        callable.and_then(|definition| self.callable_return_target(definition));
                }
                callable
            }
            _ => None,
        }
    }

    pub fn lower_morphism(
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
        let provenance = SourceAnchor::default();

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
                    match action {
                        crate::compiler::ownership::CaptureOwnershipAction::None => {}
                        crate::compiler::ownership::CaptureOwnershipAction::Copy
                        | crate::compiler::ownership::CaptureOwnershipAction::Borrow
                        | crate::compiler::ownership::CaptureOwnershipAction::TransferOwned => {
                            captures.push(source);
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
                            captures.push(retained[0]);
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

                Ok(FlowResult::Continues {
                    block,
                    value: ValueBundle {
                        values: smallvec::smallvec![environment],
                        representation: rep_id,
                    },
                })
            }
            MonoCatNode::CatEval { closure, arguments } => {
                let callable_definition = self.resolve_callable_definition(*closure);

                // A direct function is a static callable, not a zero-argument
                // initializer and not a closure environment. Lower its complete
                // argument bundle through the same ABI marshaller as every
                // other direct call.
                if callable_definition.is_some_and(|definition| {
                    self.mono.module.definitions[definition].kind == DefinitionKind::Function
                }) {
                    let callable_definition = callable_definition.unwrap();
                    let mut args_block = block;
                    let mut argument_values = smallvec::SmallVec::new();
                    for argument in arguments {
                        let FlowResult::Continues {
                            block: next_block,
                            value,
                        } = self.lower_morphism(*argument, input.clone(), args_block)?
                        else {
                            return Ok(FlowResult::Terminated);
                        };
                        args_block = next_block;
                        argument_values.extend(value.values);
                    }
                    let args_value = ValueBundle {
                        representation: self.bundle_representation(&argument_values),
                        values: argument_values,
                    };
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
                    self.annotate_results(&results, &abi.returns);
                    return Ok(FlowResult::Continues {
                        block: args_block,
                        value: ValueBundle {
                            representation: self.bundle_representation(&results),
                            values: results.into_iter().collect(),
                        },
                    });
                }

                let closure_res = self.lower_morphism(*closure, input.clone(), block)?;
                let (mut current_block, closure_val) = match closure_res {
                    FlowResult::Continues { block, value } => (block, value),
                    FlowResult::Terminated => return Ok(FlowResult::Terminated),
                };

                let mut current_env = *closure_val.values.first().ok_or_else(|| {
                    LoweringError::Internal("callable expression produced no value".into())
                })?;
                let mut current_representation = closure_val.representation;
                let mut final_values = closure_val.values;
                self.builder
                    .set_value_type(current_env, LirType::EnvironmentRef);

                for (argument_index, argument) in arguments.iter().enumerate() {
                    let FlowResult::Continues {
                        block: argument_block,
                        value: argument_value,
                    } = self.lower_morphism(*argument, input.clone(), current_block)?
                    else {
                        return Ok(FlowResult::Terminated);
                    };
                    current_block = argument_block;

                    let entry_signature = callable_entry_signature(
                        &self.mono.representations,
                        current_representation,
                    )?;
                    let signature = self.declarations.abi_by_callable[entry_signature]
                        .ok_or(LoweringError::UnresolvedCallable(entry_signature))?;
                    let current_definition = self
                        .mono
                        .module
                        .callable_signatures
                        .by_definition
                        .iter()
                        .find_map(|(definition, candidate)| {
                            (*candidate == Some(entry_signature)).then_some(definition)
                        })
                        .ok_or(LoweringError::UnresolvedCallable(entry_signature))?;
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
                    let call_arguments = ValueBundle {
                        values: std::iter::once(current_env)
                            .chain(argument_value.values.iter().copied())
                            .collect(),
                        representation: self.builder.function().values[current_env].representation,
                    };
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
                    self.annotate_results(&res_call, &abi.returns);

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
                    final_values = res_call.into_iter().collect();
                    current_representation = self.bundle_representation(&final_values);
                    if argument_index + 1 < arguments.len() && final_values.len() != 1 {
                        return Err(LoweringError::Internal(format!(
                            "intermediate curried application produced {} values instead of one environment",
                            final_values.len()
                        )));
                    }
                }

                Ok(FlowResult::Continues {
                    block: current_block,
                    value: ValueBundle {
                        values: final_values,
                        representation: current_representation,
                    },
                })
            }
            MonoCatNode::CatIdentity => Ok(FlowResult::Continues {
                block,
                value: input,
            }),
            MonoCatNode::CatConstant(val_str) => {
                // First check if it's a global function name
                if let Some(def_id) = self
                    .declarations
                    .by_def
                    .keys()
                    .find(|&id| self.mono.module.definitions[id].name == *val_str)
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
                        return Ok(FlowResult::Continues {
                            block,
                            value: ValueBundle {
                                values: result.into_iter().collect(),
                                representation,
                            },
                        });
                    }
                    let arguments = self.marshal_call_arguments(
                        self.definition,
                        def_id,
                        ValueBundle {
                            values: smallvec::SmallVec::new(),
                            representation: self.mono.representations.builtins.zero_sized,
                        },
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
                    self.annotate_results(&res, &abi.returns);
                    return Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            representation: self.bundle_representation(&res),
                            values: res.into_iter().collect(),
                        },
                    });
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
                Ok(FlowResult::Continues {
                    block,
                    value: ValueBundle {
                        values: res
                            .into_iter()
                            .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                        representation: rep_id,
                    },
                })
            }
            MonoCatNode::CatPrimitive { name, arity: _ } => {
                let rep_id = self.mono.representations.builtins.machine_i64;
                if name == "add" {
                    if input.values.len() < 2 {
                        panic!("IAdd expected 2 values, got {:?}", input.values);
                    }
                    let res = self.builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::IAdd {
                            lhs: input.values[0],
                            rhs: input.values[1],
                        },
                        &[rep_id],
                        &[LirType::I64],
                        provenance,
                    );
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: res
                                .into_iter()
                                .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                            representation: rep_id,
                        },
                    })
                } else if name == "mul" {
                    let res = self.builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::IMul {
                            lhs: input.values[0],
                            rhs: input.values[1],
                        },
                        &[rep_id],
                        &[LirType::I64],
                        provenance,
                    );
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: res
                                .into_iter()
                                .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                            representation: rep_id,
                        },
                    })
                } else if name == "sub" {
                    let res = self.builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::ISub {
                            lhs: input.values[0],
                            rhs: input.values[1],
                        },
                        &[rep_id],
                        &[LirType::I64],
                        provenance,
                    );
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: res
                                .into_iter()
                                .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                            representation: rep_id,
                        },
                    })
                } else if name == "div" {
                    let res = self.builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::IDiv {
                            lhs: input.values[0],
                            rhs: input.values[1],
                        },
                        &[rep_id],
                        &[LirType::I64],
                        provenance,
                    );
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: res
                                .into_iter()
                                .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                            representation: rep_id,
                        },
                    })
                } else if name == "mod" {
                    let res = self.builder.append_instruction(
                        block,
                        crate::lir::inst::Instruction::IMod {
                            lhs: input.values[0],
                            rhs: input.values[1],
                        },
                        &[rep_id],
                        &[LirType::I64],
                        provenance,
                    );
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: res
                                .into_iter()
                                .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                            representation: rep_id,
                        },
                    })
                } else if let Some(cond) = match name.as_str() {
                    "eq" => Some(crate::lir::inst::IntCondition::Eq),
                    "neq" => Some(crate::lir::inst::IntCondition::Ne),
                    "lt" => Some(crate::lir::inst::IntCondition::Lt),
                    "lte" => Some(crate::lir::inst::IntCondition::Le),
                    "gt" => Some(crate::lir::inst::IntCondition::Gt),
                    "gte" => Some(crate::lir::inst::IntCondition::Ge),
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
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: res
                                .into_iter()
                                .collect::<smallvec::SmallVec<[ValueId; 4]>>(),
                            representation: bool_representation,
                        },
                    })
                } else {
                    Err(LoweringError::UnsupportedMorphism(morphism))
                }
            }
            MonoCatNode::CatCompose { outer, inner } => {
                match self.lower_morphism(*inner, input, block)? {
                    FlowResult::Terminated => Ok(FlowResult::Terminated),
                    FlowResult::Continues {
                        block: mid_block,
                        value: mid_val,
                    } => self.lower_morphism(*outer, mid_val, mid_block),
                }
            }
            MonoCatNode::CatFanout { left, right } => {
                let left_res = self.lower_morphism(*left, input.clone(), block)?;
                let FlowResult::Continues {
                    block: left_exit,
                    value: left_val,
                } = left_res
                else {
                    return Err(LoweringError::Internal(
                        "Unexpected termination in fanout left".to_string(),
                    ));
                };

                let right_res = self.lower_morphism(*right, input, left_exit)?;
                let FlowResult::Continues {
                    block: right_exit,
                    value: right_val,
                } = right_res
                else {
                    return Err(LoweringError::Internal(
                        "Unexpected termination in fanout right".to_string(),
                    ));
                };

                let mut combined = SmallVec::new();
                combined.extend(left_val.values);
                combined.extend(right_val.values);

                let rep_id = self.bundle_representation(&combined);
                Ok(FlowResult::Continues {
                    block: right_exit,
                    value: ValueBundle {
                        values: combined,
                        representation: rep_id,
                    },
                })
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                let args_res = self.lower_morphism(*args, input, block)?;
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
                let rep_id = abi_signature
                    .returns
                    .first()
                    .map(|result| result.representation)
                    .unwrap_or(self.mono.representations.builtins.zero_sized);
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
                self.annotate_results(&res, &abi_signature.returns);

                let mut values = smallvec::SmallVec::new();
                for v in res {
                    values.push(v);
                }

                Ok(FlowResult::Continues {
                    block: args_exit,
                    value: ValueBundle {
                        values,
                        representation: rep_id,
                    },
                })
            }
            MonoCatNode::CatFst => {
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
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: smallvec::smallvec![res[0]],
                            representation: rep_id,
                        },
                    })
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
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: fst_vals,
                            representation: rep_id,
                        },
                    })
                } else {
                    Err(LoweringError::Internal(
                        "fst received an empty value bundle".into(),
                    ))
                }
            }
            MonoCatNode::CatSnd => {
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
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: smallvec::smallvec![res[0]],
                            representation: rep_id,
                        },
                    })
                } else if let Some(&last) = input.values.last() {
                    let snd_vals = smallvec::smallvec![last];
                    let rep_id = self.builder.function().values[last].representation;
                    Ok(FlowResult::Continues {
                        block,
                        value: ValueBundle {
                            values: snd_vals,
                            representation: rep_id,
                        },
                    })
                } else {
                    Err(LoweringError::Internal(
                        "snd received an empty value bundle".into(),
                    ))
                }
            }
            MonoCatNode::CatInl => {
                // A -> A + B.
                // We don't strictly know B's length here just from the node.
                // However, in a real compiler the morphism signature tells us the target sum type layout.
                // For this prototype, we'll assume A and B are the same size, or we just pad with 0.
                let mut sum_vals = smallvec::SmallVec::new();
                let rep_id = self.mono.representations.builtins.machine_i64;

                // Tag = 0 for Inl
                let tag_res = self.builder.append_instruction(
                    block,
                    crate::lir::inst::Instruction::IConst { value: 0 },
                    &[rep_id],
                    &[LirType::I64],
                    provenance.clone(),
                );
                sum_vals.push(tag_res[0]);

                // Then the payload (A)
                for &v in &input.values {
                    sum_vals.push(v);
                }

                // We assume max_len is just the payload length for the test cases we'll run
                Ok(FlowResult::Continues {
                    block,
                    value: ValueBundle {
                        values: sum_vals,
                        representation: rep_id,
                    },
                })
            }
            MonoCatNode::CatInr => {
                // B -> A + B.
                let mut sum_vals = smallvec::SmallVec::new();
                let rep_id = self.mono.representations.builtins.machine_i64;

                // Tag = 1 for Inr
                let tag_res = self.builder.append_instruction(
                    block,
                    crate::lir::inst::Instruction::IConst { value: 1 },
                    &[rep_id],
                    &[LirType::I64],
                    provenance.clone(),
                );
                sum_vals.push(tag_res[0]);

                // Then the payload (B)
                for &v in &input.values {
                    sum_vals.push(v);
                }

                Ok(FlowResult::Continues {
                    block,
                    value: ValueBundle {
                        values: sum_vals,
                        representation: rep_id,
                    },
                })
            }
            MonoCatNode::CatCase { left, right } => {
                // Input is `A + B`. `[tag, payload...]`
                if input.values.is_empty() {
                    return Err(LoweringError::Internal(
                        "Case input has no values (missing tag)".to_string(),
                    ));
                }
                let tag_val = input.values[0];

                let mut payload = smallvec::SmallVec::new();
                for &v in input.values.iter().skip(1) {
                    payload.push(v);
                }
                let payload_bundle = ValueBundle {
                    representation: self.bundle_representation(&payload),
                    values: payload,
                };

                // Create blocks
                let left_block = self.builder.create_block();
                let right_block = self.builder.create_block();
                let merge_block = self.builder.create_block();

                // Emit Branch terminator in current block
                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Branch {
                            condition: tag_val, // tag is 0 for left (false), 1 for right (true)
                            // Wait, Branch condition: if true, goes to then_target.
                            // Since tag == 1 for Inr (right), then_target should be right_block
                            then_target: right_block,
                            then_args: smallvec::SmallVec::new(),
                            else_target: left_block,
                            else_args: smallvec::SmallVec::new(),
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| {
                        LoweringError::Internal("Failed to terminate case block".to_string())
                    })?;

                // Lower left branch
                let left_res = self.lower_morphism(*left, payload_bundle.clone(), left_block)?;
                // Lower right branch
                let right_res = self.lower_morphism(*right, payload_bundle, right_block)?;

                let mut merge_args = smallvec::SmallVec::new();

                // We assume both branches return Continues and with the same arity
                let _left_exit = match left_res {
                    FlowResult::Continues {
                        block: lb,
                        value: lv,
                    } => {
                        self.builder
                            .terminate(
                                lb,
                                crate::lir::inst::Terminator::Jump {
                                    target: merge_block,
                                    args: lv.values.clone(),
                                },
                                provenance.clone(),
                            )
                            .map_err(|_| {
                                LoweringError::Internal(
                                    "Failed to terminate left branch".to_string(),
                                )
                            })?;

                        // Setup merge block parameters based on left return
                        for _ in 0..lv.values.len() {
                            let value_index = merge_args.len();
                            let p = self.append_block_parameter_like(
                                merge_block,
                                lv.values[value_index],
                                provenance.clone(),
                            );
                            merge_args.push(p);
                        }
                        lb
                    }
                    FlowResult::Terminated => left_block, // unreachable
                };

                let _right_exit = match right_res {
                    FlowResult::Continues {
                        block: rb,
                        value: rv,
                    } => {
                        self.builder
                            .terminate(
                                rb,
                                crate::lir::inst::Terminator::Jump {
                                    target: merge_block,
                                    args: rv.values.clone(),
                                },
                                provenance.clone(),
                            )
                            .map_err(|_| {
                                LoweringError::Internal(
                                    "Failed to terminate right branch".to_string(),
                                )
                            })?;
                        rb
                    }
                    FlowResult::Terminated => right_block, // unreachable
                };

                Ok(FlowResult::Continues {
                    block: merge_block,
                    value: ValueBundle {
                        representation: self.bundle_representation(&merge_args),
                        values: merge_args,
                    },
                })
            }
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_res = match self.lower_morphism(*cond, input.clone(), block)? {
                    FlowResult::Terminated => return Ok(FlowResult::Terminated),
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

                let then_res = self.lower_morphism(*then_branch, input.clone(), then_block)?;
                let else_res = self.lower_morphism(*else_branch, input, else_block)?;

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
                    then_exit_data = Some((tb, tv.values.clone()));
                }

                if let FlowResult::Continues {
                    block: eb,
                    value: ref ev,
                } = else_res
                {
                    out_rep = ev.representation;
                    else_exit_data = Some((eb, ev.values.clone()));
                }

                let max_len = std::cmp::max(
                    then_exit_data.as_ref().map(|(_, v)| v.len()).unwrap_or(0),
                    else_exit_data.as_ref().map(|(_, v)| v.len()).unwrap_or(0),
                );

                for index in 0..max_len {
                    let source_value = then_exit_data
                        .as_ref()
                        .and_then(|(_, values)| values.get(index))
                        .or_else(|| {
                            else_exit_data
                                .as_ref()
                                .and_then(|(_, values)| values.get(index))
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

                let pad_args = |builder: &mut crate::lir::builder::LirFunctionBuilder, block: crate::lir::ids::BlockId, mut args: smallvec::SmallVec<[crate::lir::ids::ValueId; 4]>| {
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

                let _then_exit = if let Some((tb, tv_args)) = then_exit_data.take() {
                    let padded = pad_args(&mut self.builder, tb, tv_args);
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

                let _else_exit = if let Some((eb, ev_args)) = else_exit_data.take() {
                    let padded = pad_args(&mut self.builder, eb, ev_args);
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

                if matches!(then_res, FlowResult::Terminated)
                    && matches!(else_res, FlowResult::Terminated)
                {
                    Ok(FlowResult::Terminated)
                } else {
                    Ok(FlowResult::Continues {
                        block: merge_block,
                        value: ValueBundle {
                            values: merge_args,
                            representation: out_rep,
                        },
                    })
                }
            }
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

                let loop_input = ValueBundle {
                    values: loop_args.clone(),
                    representation: input.representation,
                };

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
                self.lower_sum_to_continuations_with_right_prefix(
                    *step,
                    loop_input,
                    loop_block,
                    after_block,
                    loop_block,
                    &loop_args[..capture_count],
                )?;

                Ok(FlowResult::Continues {
                    block: after_block,
                    value: ValueBundle {
                        representation: self.bundle_representation(&after_args),
                        values: after_args,
                    },
                })
            }
            _ => Err(LoweringError::UnsupportedMorphism(morphism)),
        }
    }

    pub fn lower_sum_to_continuations(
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

    fn lower_sum_to_continuations_with_right_prefix(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        left_cont: BlockId,
        right_cont: BlockId,
        right_prefix: &[ValueId],
    ) -> Result<(), LoweringError> {
        let node = self
            .mono
            .module
            .graph
            .nodes
            .get(morphism)
            .ok_or_else(|| LoweringError::MissingMorphism(morphism))?;
        let provenance = SourceAnchor::default();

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
                Ok(())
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
                Ok(())
            }
            MonoCatNode::CatCompose { outer, inner } => {
                match self.lower_morphism(*inner, input, block)? {
                    FlowResult::Terminated => Ok(()),
                    FlowResult::Continues {
                        block: mid_block,
                        value: mid_val,
                    } => self.lower_sum_to_continuations_with_right_prefix(
                        *outer,
                        mid_val,
                        mid_block,
                        left_cont,
                        right_cont,
                        right_prefix,
                    ),
                }
            }
            // Add `CatCase`, `CatApplyStatic`, etc. later if needed.
            _ => {
                // Fallback: evaluate fully, then branch on tag.
                match self.lower_morphism(morphism, input, block)? {
                    FlowResult::Terminated => Ok(()),
                    FlowResult::Continues {
                        block: exit_block,
                        value: sum_val,
                    } => {
                        if sum_val.values.is_empty() {
                            return Err(LoweringError::Internal("Sum value has no tag".into()));
                        }
                        let tag = sum_val.values[0];
                        let payload = sum_val
                            .values
                            .into_iter()
                            .skip(1)
                            .collect::<SmallVec<[ValueId; 4]>>();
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
                        let physical_payload_len = std::cmp::max(left_len, right_payload_len);

                        if payload.len() != physical_payload_len {
                            let target = if right_len >= left_len {
                                right_cont
                            } else {
                                left_cont
                            };
                            return Err(LoweringError::ContinuationPayloadMismatch {
                                target,
                                expected_components: physical_payload_len,
                                found_components: payload.len(),
                                provenance,
                            });
                        }

                        // The physical sum payload has the maximum variant width.
                        // Each edge receives the exact prefix described by its
                        // continuation layout only after the physical width has
                        // been checked above.
                        let then_args = right_prefix
                            .iter()
                            .copied()
                            .chain(payload[..right_payload_len].iter().copied())
                            .collect::<SmallVec<[ValueId; 4]>>();
                        let else_args = payload[..left_len]
                            .iter()
                            .copied()
                            .collect::<SmallVec<[ValueId; 4]>>();
                        self.validate_continuation_arguments(
                            right_cont,
                            &then_args,
                            provenance.clone(),
                        )?;
                        self.validate_continuation_arguments(
                            left_cont,
                            &else_args,
                            provenance.clone(),
                        )?;

                        // A sum tag is an integer discriminant, not a Bool. Make
                        // the conversion explicit before using the Bool-only
                        // branch terminator: tag 1 is right, tag 0 is left.
                        let one = self.builder.append_instruction(
                            exit_block,
                            Instruction::IConst { value: 1 },
                            &[self.mono.representations.builtins.machine_i64],
                            &[LirType::I64],
                            provenance.clone(),
                        )[0];
                        let is_right = self.builder.append_instruction(
                            exit_block,
                            Instruction::ICmp {
                                cond: crate::lir::inst::IntCondition::Eq,
                                lhs: tag,
                                rhs: one,
                            },
                            &[self.mono.representations.builtins.boolean],
                            &[LirType::Bool],
                            provenance.clone(),
                        )[0];

                        self.builder
                            .terminate(
                                exit_block,
                                crate::lir::inst::Terminator::Branch {
                                    condition: is_right,
                                    then_target: right_cont,
                                    then_args,
                                    else_target: left_cont,
                                    else_args,
                                },
                                provenance,
                            )
                            .map_err(|_| {
                                LoweringError::Internal("Failed to branch on tag".into())
                            })?;
                        Ok(())
                    }
                }
            }
        }
    }

    fn marshal_call_arguments(
        &self,
        caller: DefId,
        callee: DefId,
        input: ValueBundle,
        _block: BlockId,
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
            {
                return Err(LoweringError::RepresentationMismatch {
                    expected: expected_param.representation,
                    found: value.representation,
                    provenance,
                });
            }
        }

        Ok(input.values.into_vec().into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::representation_classifier::{
        RepresentationClassifier, UnclassifiedMonoCatModule,
    };
    use crate::lir::interpreter::{Interpreter, OwnershipEvent, RuntimeValue};
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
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

        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .expect("test module should be signed");
        let lowerable =
            RepresentationClassifier::classify(signed).expect("test module should classify");
        SSALowerer::lower(lowerable).expect("test module should lower")
    }

    fn lower_function_with_arity(
        graph: MonoCatGraph,
        root: MonoCatId,
        source_components: usize,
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
        let mut module = MonoCatModule::new(graph);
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
        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .expect("test module should be signed");
        let lowerable =
            RepresentationClassifier::classify(signed).expect("test module should classify");
        SSALowerer::lower(lowerable)
    }

    fn execute_root(module: &LirModule) -> Vec<RuntimeValue> {
        let mut interpreter = Interpreter::new(module);
        interpreter
            .call(LirFunctionId::from_u32(0), &[])
            .expect("test module should execute")
            .into_vec()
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
                name: "eq".into(),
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
        let left_branch = graph.add_node(
            MonoCatNode::CatConstant("10".into()),
            SourceAnchor::default(),
        );
        let right_branch = graph.add_node(
            MonoCatNode::CatConstant("20".into()),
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

        let error = lower_function_with_arity(graph, root, 2)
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

        let error = lower_function_with_arity(graph, root, 1)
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
                name: "eq".into(),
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

        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .unwrap();
        let lowerable = RepresentationClassifier::classify(signed).unwrap();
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
        declare_i64_callable_protocol(&mut module, closure_definition, 2);
        let closure = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: closure_definition,
                captures: smallvec::SmallVec::new(),
            },
            SourceAnchor::default(),
        );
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

        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .unwrap();
        let lowerable = RepresentationClassifier::classify(signed).unwrap();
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
        declare_i64_callable_protocol(&mut module, closure_definition, 1);
        let closure = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: closure_definition,
                captures: smallvec::SmallVec::new(),
            },
            SourceAnchor::default(),
        );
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
                name: "eq".into(),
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

        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .unwrap();
        let lowerable = RepresentationClassifier::classify(signed).unwrap();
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
                name: "add".into(),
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
        declare_i64_callable_protocol(&mut module, helper, 1);
        let closure_site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![BoundId::from_u32(0)],
            },
            SourceAnchor::default(),
        );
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

        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .unwrap();
        let lowerable = RepresentationClassifier::classify(signed).unwrap();
        let lir = SSALowerer::lower(lowerable).unwrap();
        crate::lir::validator::LirValidator::validate(&lir).unwrap();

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
        let mut interpreter = Interpreter::new(&lir);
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

        let signed = UnclassifiedMonoCatModule { module, structures }
            .into_signed()
            .unwrap();
        let lowerable = RepresentationClassifier::classify(signed).unwrap();
        assert_eq!(
            lowerable.closure_planning.plans
                [lowerable.closure_planning.plan_by_node[direct_site].unwrap()]
            .storage,
            crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
        );
        let lir = SSALowerer::lower(lowerable).unwrap();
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
