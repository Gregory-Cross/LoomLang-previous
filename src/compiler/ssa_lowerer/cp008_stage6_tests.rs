//! CP008-F01 stage 6: `lower_morphism` on an explicit frame stack.
//!
//! The parent's recursive form is kept at the end of this file as the equality
//! reference: its text is the 8aed369 + stage 5 function, with only its name
//! and its own recursive calls renamed. A thread-local switch, read only in
//! test builds, makes `lower_morphism` delegate to it, so one process lowers
//! the same input through both forms.
use super::*;
use crate::lir::printer::LirPrinter;
use std::cell::Cell;

thread_local! {
    static PARENT_FORM: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn parent_form_selected() -> bool {
    PARENT_FORM.with(Cell::get)
}

pub(super) fn with_parent_form<T>(work: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            PARENT_FORM.with(|flag| flag.set(false));
        }
    }
    PARENT_FORM.with(|flag| flag.set(true));
    let _reset = Reset;
    work()
}

pub(super) fn on_stack<T: Send + 'static>(
    bytes: usize,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

/// Every `.loom` file under tests/ and tools/tests/, in sorted order.
pub(super) fn corpus() -> Vec<std::path::PathBuf> {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut pending = vec![root.join("tests"), root.join("tools").join("tests")];
    let mut files = Vec::new();
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "loom")
            {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// The pipeline up to SSA lowering, as `lower_to_lir_for_backend_regression`
/// (pipeline.rs:745-767) with the e-graph disabled. None when an earlier
/// phase refuses: such a file reaches neither lowering form.
pub(super) fn classified(path: &std::path::Path) -> Option<LowerableMonoCatModule> {
    let monomorphized = crate::compiler::linker::Linker::new()
        .link_unclassified(path.to_str()?)
        .ok()?;
    let erased =
        crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
            .ok()?;
    let typed = crate::compiler::semantic_signature::derive(erased).ok()?;
    let materialized =
        crate::compiler::callable_materialization::CallableMaterialization::run(typed).ok()?;
    let optimized = crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
        materialized,
        crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .ok()?;
    let signed =
        crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(optimized)
            .ok()?;
    crate::compiler::representation_classifier::RepresentationClassifier::classify(signed).ok()
}

pub(super) fn render(result: Result<LirModule, LoweringError>) -> String {
    match result {
        Ok(module) => format!("Ok\n{}", LirPrinter::print(&module)),
        Err(error) => format!("Err {error:?}"),
    }
}

#[test]
fn cp008_s6_lowering_matches_the_recursive_form_on_the_fixture_corpus() {
    on_stack(256 << 20, || {
        let files = corpus();
        let (mut lowered, mut refused, mut earlier) = (0usize, 0usize, 0usize);
        for path in &files {
            let Some(first) = classified(path) else {
                earlier += 1;
                continue;
            };
            let second = classified(path).expect("a classified fixture classifies again");
            let new = render(SSALowerer::lower(first));
            let parent = with_parent_form(|| render(SSALowerer::lower(second)));
            assert!(!parent_form_selected());
            assert_eq!(new, parent, "{}", path.display());
            if new.starts_with("Ok") {
                lowered += 1;
            } else {
                refused += 1;
            }
        }
        println!(
            "CP008_S6_CORPUS files={} lowered_equal={lowered} lowering_errors_equal={refused} stopped_before_lowering={earlier}",
            files.len()
        );
        assert!(lowered > 0, "the corpus reaches SSA lowering");
    });
}

/// The deep tests' host program. identity.loom itself stops at semantic
/// signature derivation (its `x -> x` is unconstrained; pinned by
/// tests/foundation_source_boundary.rs), so the host is the first of these
/// grounded fixtures that reaches SSA lowering.
pub(super) fn deep_host() -> (String, LowerableMonoCatModule) {
    let fixtures = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    let candidates = [
        fixtures
            .join("foundation_source_boundary")
            .join("concrete_identity.loom"),
        fixtures.join("lir").join("double_plus_one.loom"),
    ];
    for path in &candidates {
        if let Some(module) = classified(path) {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            return (name, module);
        }
    }
    panic!("no deep-test host fixture reaches SSA lowering: {candidates:?}");
}

/// The host's first function, with its root replaced by a compose chain of
/// `depth` identities, nested through `inner` or through `outer`.
fn deep_identity_chain(depth: usize, nest_inner: bool) {
    let (host, module) = deep_host();
    let mut mono = module.open_for_ssa_lowering(SsaLoweringAccess::new());
    let definition = mono
        .module
        .definitions
        .iter()
        .find(|(_, data)| data.kind == DefinitionKind::Function)
        .map(|(id, _)| id)
        .unwrap();
    let mut root = mono
        .module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    for _ in 0..depth {
        let identity = mono
            .module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let (outer, inner) = if nest_inner {
            (identity, root)
        } else {
            (root, identity)
        };
        root = mono.module.graph.add_node(
            MonoCatNode::CatCompose { outer, inner },
            SourceAnchor::default(),
        );
    }
    let signature = mono.module.definitions[definition]
        .signature
        .clone()
        .unwrap();
    let abi = mono.function_abis[definition].clone().unwrap();
    let mut function = LirFunction::new_declared(
        definition,
        "cp008.s6.chain".into(),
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
        definition,
        declarations: &declarations,
        source_calls: &source_calls,
        builder: LirFunctionBuilder::new(&mut function),
    };
    let entry = context.builder.create_block();
    let machine_i64 = mono.representations.builtins.machine_i64;
    let parameter = context.builder.append_block_parameter(
        entry,
        machine_i64,
        LirType::I64,
        SourceAnchor::default(),
    );
    let input = context.new_bundle(smallvec::smallvec![parameter], machine_i64);
    let input_id = input.id;
    let FlowResult::Continues { block, value } =
        context.lower_morphism(root, input, entry).unwrap()
    else {
        panic!("an identity chain continues");
    };
    // Closed form: identities emit nothing and return their input bundle.
    assert_eq!(block, entry);
    assert_eq!(value.id, input_id);
    assert_eq!(value.values.as_slice(), &[parameter]);
    assert!(
        context.builder.function().blocks[entry]
            .instructions
            .is_empty()
    );
    println!(
        "CP008_S6_DEEP depth={depth} nest={} host={host} nodes={} result=input bundle, no instruction",
        if nest_inner { "inner" } else { "outer" },
        mono.module.graph.nodes.len()
    );
}

#[test]
fn cp008_s6_deep_inner_compose_chain_lowers_on_a_512_kib_stack() {
    on_stack(512 * 1024, || deep_identity_chain(200_000, true));
}

#[test]
fn cp008_s6_deep_outer_compose_chain_lowers_on_a_512_kib_stack() {
    on_stack(512 * 1024, || deep_identity_chain(200_000, false));
}

// ---------------------------------------------------------------------------
// The parent's recursive form (8aed369 + stage 5 ssa_lowerer.rs:3505-4963),
// renamed. Equality reference only; never reached unless the switch is set.
// ---------------------------------------------------------------------------

impl FunctionLoweringContext<'_, '_> {
    pub(super) fn lower_morphism_parent_form(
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
                    let mut args_block = block;
                    let mut argument_values = smallvec::SmallVec::new();
                    if current_recursive_call {
                        argument_values.push(*input.values.first().ok_or_else(|| {
                            LoweringError::Internal(
                                "recursive closure call has no current environment".into(),
                            )
                        })?);
                    }
                    for argument in arguments {
                        let FlowResult::Continues {
                            block: next_block,
                            value,
                        } =
                            self.lower_morphism_parent_form(*argument, input.clone(), args_block)?
                        else {
                            return Ok(FlowResult::Terminated);
                        };
                        args_block = next_block;
                        argument_values.extend(value.values);
                    }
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
                    let representation =
                        self.mono.call_result_representation(callable_definition)?;
                    let value = self.new_bundle(results.into_iter().collect(), representation);
                    return Ok(FlowResult::Continues {
                        block: args_block,
                        value,
                    });
                }

                let closure_res =
                    self.lower_morphism_parent_form(*closure, input.clone(), block)?;
                let (mut current_block, closure_val) = match closure_res {
                    FlowResult::Continues { block, value } => (block, value),
                    FlowResult::Terminated => return Ok(FlowResult::Terminated),
                };

                let mut current_env = *closure_val.values.first().ok_or_else(|| {
                    LoweringError::Internal("callable expression produced no value".into())
                })?;
                let mut current_representation = closure_val.representation;
                let mut current_atom = closure_val.ownership_atom.expand();
                let mut final_bundle = closure_val.clone();
                self.builder
                    .set_value_type(current_env, LirType::EnvironmentRef);

                for (argument_index, argument) in arguments.iter().enumerate() {
                    let FlowResult::Continues {
                        block: argument_block,
                        value: argument_value,
                    } = self.lower_morphism_parent_form(*argument, input.clone(), current_block)?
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
                    final_bundle = self.new_bundle(final_values, current_representation);
                    current_atom = final_bundle.ownership_atom.expand();
                    if argument_index + 1 < arguments.len() && final_bundle.values.len() != 1 {
                        return Err(LoweringError::Internal(format!(
                            "intermediate curried application produced {} values instead of one environment",
                            final_bundle.values.len()
                        )));
                    }
                }

                Ok(FlowResult::Continues {
                    block: current_block,
                    value: final_bundle,
                })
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
            MonoCatNode::CatCompose { outer, inner } => {
                match self.lower_morphism_parent_form(*inner, input, block)? {
                    FlowResult::Terminated => Ok(FlowResult::Terminated),
                    FlowResult::Continues {
                        block: mid_block,
                        value: mid_val,
                    } => self.lower_morphism_parent_form(*outer, mid_val, mid_block),
                }
            }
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
                    return Ok(result);
                }
                let left_res = self.lower_morphism_parent_form(*left, input.clone(), block)?;
                let FlowResult::Continues {
                    block: left_exit,
                    value: left_val,
                } = left_res
                else {
                    return Err(LoweringError::Internal(
                        "Unexpected termination in fanout left".to_string(),
                    ));
                };

                let right_res = self.lower_morphism_parent_form(*right, input, left_exit)?;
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
            MonoCatNode::CatApplyStatic { callee, args } => {
                let rep_id = self.mono.call_result_representation(*callee)?;
                let args_res = self.lower_morphism_parent_form(*args, input, block)?;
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

                // Lower left branch
                let left_res = self.lower_morphism_parent_form(*left, left_payload, left_block)?;
                // Lower right branch
                let right_res =
                    self.lower_morphism_parent_form(*right, right_payload, right_block)?;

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
                                LoweringError::Internal(
                                    "Failed to terminate left branch".to_string(),
                                )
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
                                LoweringError::Internal(
                                    "Failed to terminate right branch".to_string(),
                                )
                            })?;
                        let value = self.new_bundle_with_atom(
                            merge_args,
                            left_value.representation,
                            join_atom,
                        );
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
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_res = match self.lower_morphism_parent_form(*cond, input.clone(), block)? {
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

                let then_res =
                    self.lower_morphism_parent_form(*then_branch, input.clone(), then_block)?;
                let else_res = self.lower_morphism_parent_form(*else_branch, input, else_block)?;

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
                            && (then_value.ownership_atom.is_some()
                                || else_value.ownership_atom.is_some())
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

                if matches!(then_res, FlowResult::Terminated)
                    && matches!(else_res, FlowResult::Terminated)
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
                self.lower_sum_to_continuations_with_right_prefix(
                    *step,
                    loop_input,
                    loop_block,
                    after_block,
                    loop_block,
                    &loop_args[..capture_count],
                )?;

                let representation = self.bundle_representation(&after_args);
                let value = self.new_bundle(after_args, representation);
                Ok(FlowResult::Continues {
                    block: after_block,
                    value,
                })
            }
            _ => Err(LoweringError::UnsupportedMorphism(morphism)),
        }
    }
}
