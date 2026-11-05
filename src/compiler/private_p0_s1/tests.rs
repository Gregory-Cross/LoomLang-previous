use super::semantic::{PrivateOperationAccess, PrivateSolvedProgram, SemanticType};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::{SelectedTarget, TargetTriple};
use crate::pcg::private_p0_s1::{PrivateP0MonoNode, PrivateP0S1Operation as P};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const LENGTH: &str = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}";
const PAIR: &str =
    "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{{b,{11,13}},1},p0_drop{b}},0}}}";
const TAKE: &str = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_take{{11,b},1}},37},1}}}";

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "loom_private_s1_r9_{}_{}_{}.loom",
            std::process::id(),
            stamp,
            n
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}
impl Drop for SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn context(namespace: &str) -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1".into(), namespace.into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap()
}
fn solve(source: &str) -> PrivateSolvedProgram {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_solved_with_source_identity(file.path(), context("r9"))
        .unwrap()
}

#[test]
fn private_mono_real_curry_and_complete_transport_replay() {
    let file = SourceFile::new(LENGTH);
    let program = Linker::new()
        .link_p0_s1_monomorphic_with_source_identity(file.path(), context("r9"))
        .unwrap();
    program.validate().unwrap();
    let module = program.module();
    assert!(module.definitions.len() >= 3);
    assert!(!module.generated_let_bindings.is_empty());
    assert!(!module.source_entries.is_empty());
    assert!(
        module
            .graph
            .nodes
            .values()
            .filter(|node| matches!(node, PrivateP0MonoNode::Curry { .. }))
            .count()
            >= 2
    );
    for operation in [P::NewZero, P::Length, P::Drop, P::BorrowField0] {
        assert!(module.graph.nodes.values().any(|node| matches!(node, PrivateP0MonoNode::P0 { operation: actual, arity: 1 } if *actual == operation)));
    }
    let mut changed = module.clone();
    changed.generated_let_bindings.clear();
    assert!(program.validate_module(&changed).is_err());
    let mut changed = module.clone();
    changed.source_entries.clear();
    assert!(program.validate_module(&changed).is_err());
    let (id, _) = module
        .graph
        .nodes
        .iter()
        .find(|(_, node)| matches!(node, PrivateP0MonoNode::P0 { .. }))
        .unwrap();
    let mut changed = module.clone();
    changed.graph.private_bound_origins[id] = None;
    assert!(program.validate_module(&changed).is_err());
    let mut changed = module.clone();
    changed.graph.nodes[id] = PrivateP0MonoNode::Unit;
    assert!(program.validate_module(&changed).is_err());
    let mut changed = module.clone();
    let first = changed.definitions.keys().next().unwrap();
    changed.definitions[first].user_parameter_count += 1;
    assert!(program.validate_module(&changed).is_err());
}

#[test]
fn private_solver_real_source_signatures_and_complete_witnesses() {
    let solved = solve(LENGTH);
    solved.validate().unwrap();
    for (id, node) in solved.module().graph.nodes.iter() {
        assert!(solved.node_signature(id).is_some());
        let PrivateP0MonoNode::P0 { operation, .. } = node else {
            continue;
        };
        let witness = solved.witness(id).unwrap();
        assert_eq!(witness.operation, *operation);
        assert!(!witness.source_declaration.is_empty());
        solved.validate_witness(id, witness).unwrap();
        match operation {
            P::NewZero => {
                assert_eq!(witness.signature.input, SemanticType::I64);
                assert_eq!(witness.signature.output, SemanticType::P0I64Sequence);
                assert_eq!(witness.access, PrivateOperationAccess::AllocateOwner);
            }
            P::Length => {
                assert_eq!(witness.signature.input, SemanticType::P0I64Sequence);
                assert_eq!(witness.signature.output, SemanticType::I64);
                assert_eq!(witness.access, PrivateOperationAccess::ReadLoan);
            }
            P::Drop => {
                assert_eq!(witness.signature.output, SemanticType::Unit);
                assert_eq!(witness.access, PrivateOperationAccess::DischargeOwner);
            }
            P::BorrowField0 => assert_eq!(
                witness.signature.input,
                SemanticType::Product(vec![SemanticType::I64, SemanticType::Unit])
            ),
            _ => panic!("unexpected operation in length fixture"),
        }
        let mut changed = witness.clone();
        changed.signature.output = SemanticType::Bool;
        assert!(solved.validate_witness(id, &changed).is_err());
        let mut changed = witness.clone();
        changed.source_occurrence += 1;
        assert!(solved.validate_witness(id, &changed).is_err());
        let mut changed = witness.clone();
        changed.canonical[0] ^= 1;
        assert!(solved.validate_witness(id, &changed).is_err());
        let mut changed = witness.clone();
        changed.source_declaration[0] ^= 1;
        assert!(solved.validate_witness(id, &changed).is_err());
    }
}

#[test]
fn private_solver_whole_field_and_take_remain_logical() {
    let pair = solve(PAIR);
    assert!(pair.module().graph.nodes.iter().any(|(id, node)| {
        matches!(
            node,
            PrivateP0MonoNode::P0 {
                operation: P::BorrowField1,
                ..
            }
        ) && pair.node_signature(id).unwrap().output
            == SemanticType::Product(vec![SemanticType::I64, SemanticType::I64])
    }));
    let take = solve(TAKE);
    assert!(take.module().graph.nodes.iter().any(|(id, node)| {
        matches!(
            node,
            PrivateP0MonoNode::P0 {
                operation: P::TakeField1,
                ..
            }
        ) && take.witness(id).unwrap().access == PrivateOperationAccess::TransferWholeField
            && take.node_signature(id).unwrap().output == SemanticType::P0I64Sequence
    }));
    let take_left =
        solve("fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_take{{b,11},0}},37},1}}}");
    assert!(take_left.module().graph.nodes.iter().any(|(id, node)| {
        matches!(
            node,
            PrivateP0MonoNode::P0 {
                operation: P::TakeField0,
                ..
            }
        ) && take_left.witness(id).unwrap().access == PrivateOperationAccess::TransferWholeField
            && take_left.node_signature(id).unwrap().output == SemanticType::P0I64Sequence
    }));
    let length = solve(LENGTH);
    for operation in P::ALL {
        assert!([&length, &pair, &take, &take_left].into_iter().any(|program| program.module().graph.nodes.values().any(|node| matches!(node, PrivateP0MonoNode::P0 { operation: actual, .. } if *actual == operation))), "missing real source operation {operation:?}");
    }
    for (source, operation, expected) in [
        (
            "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},11},0}}",
            P::BorrowField0,
            vec![SemanticType::Unit, SemanticType::I64],
        ),
        (
            "fn{main,{n},p0_field{{11,p0_drop{p0_zero{n}}},1}}",
            P::BorrowField1,
            vec![SemanticType::I64, SemanticType::Unit],
        ),
    ] {
        let program = solve(source);
        let (id, _) = program.module().graph.nodes.iter().find(|(_, node)| matches!(node, PrivateP0MonoNode::P0 { operation: actual, .. } if *actual == operation)).unwrap();
        assert_eq!(
            program.node_signature(id).unwrap().input,
            SemanticType::Product(expected)
        );
        assert_eq!(
            program.node_signature(id).unwrap().output,
            SemanticType::Unit
        );
    }
    let empty_left = SemanticType::Product(vec![SemanticType::Unit, SemanticType::I64]);
    let empty_right = SemanticType::Product(vec![SemanticType::I64, SemanticType::Unit]);
    assert_ne!(
        empty_left.canonical_bytes().unwrap(),
        empty_right.canonical_bytes().unwrap()
    );
    assert_ne!(
        empty_left.canonical_bytes().unwrap(),
        SemanticType::I64.canonical_bytes().unwrap()
    );
    assert!(SemanticType::Variable(0).canonical_bytes().is_err());
}

#[test]
fn private_source_declaration_binding_is_not_a_physical_path() {
    let a = SourceFile::new(LENGTH);
    let b = SourceFile::new(LENGTH);
    let first = Linker::new()
        .link_p0_s1_solved_with_source_identity(a.path(), context("same"))
        .unwrap();
    let second = Linker::new()
        .link_p0_s1_solved_with_source_identity(b.path(), context("same"))
        .unwrap();
    let other = Linker::new()
        .link_p0_s1_solved_with_source_identity(b.path(), context("different"))
        .unwrap();
    let bytes = |program: &PrivateSolvedProgram| {
        program
            .module()
            .graph
            .nodes
            .iter()
            .filter_map(|(id, _)| program.witness(id).map(|witness| witness.canonical.clone()))
            .collect::<Vec<_>>()
    };
    let first_bytes = bytes(&first);
    assert!(!first_bytes.is_empty());
    assert_eq!(first_bytes, bytes(&second));
    assert_ne!(first_bytes, bytes(&other));
}

#[test]
fn private_runtime_binding_requires_exact_v2_target() {
    let file = SourceFile::new(LENGTH);
    let baseline = SelectedTarget::bootstrap_host();
    let refusal = Linker::new()
        .link_p0_s1_materialized_for_target(file.path(), context("r9"), baseline.clone())
        .err()
        .unwrap();
    assert!(refusal.to_string().contains("runtime v2"));
    let target = baseline.clone().with_private_p0_s1_runtime().unwrap();
    let wrong_profile = SelectedTarget::new_with_execution_contract(
        target.triple().clone(),
        target.layout().clone(),
        target.default_calling_convention(),
        target.runtime_abi_identity().clone(),
        crate::compiler::primitive_semantics::PrimitiveSemanticsIdentity::SyntheticCheckedI64V1,
    )
    .unwrap();
    let error =
        super::runtime_binding::PrivateRuntimeBoundProgram::bind(solve(LENGTH), wrong_profile)
            .err()
            .unwrap();
    assert!(
        error
            .to_string()
            .contains("core primitive semantics profile")
    );
    let program = Linker::new()
        .link_p0_s1_materialized_for_target(file.path(), context("r9"), target.clone())
        .unwrap();
    program.validate_target(&target).unwrap();
    assert_eq!(
        program.runtime_bytes(),
        target.runtime_abi_identity().canonical_encoding()
    );
    assert!(program.validate_target(&baseline).is_err());
    let different = SelectedTarget::new_with_execution_contract(
        TargetTriple("private-different-target".into()),
        target.layout().clone(),
        target.default_calling_convention(),
        target.runtime_abi_identity().clone(),
        target.primitive_semantics_identity(),
    )
    .unwrap();
    assert_eq!(target.layout(), different.layout());
    assert!(program.validate_target(&different).is_err());
    let materialized = program.materialized();
    let solved = materialized.solved();
    for (id, node) in solved.module().graph.nodes.iter() {
        if matches!(
            node,
            PrivateP0MonoNode::P0 {
                operation: P::NewZero,
                ..
            }
        ) {
            let physical = materialized.node_signature(id).unwrap();
            assert!(
                materialized
                    .structures()
                    .is_p0_i64_sequence_materialization(physical.target)
            );
            assert_eq!(
                materialized.structures().nodes[physical.target],
                crate::structure_graph::ConcreteStructure::Carrier
            );
            assert_eq!(
                materialized.structures().realization(physical.target),
                Some(crate::structure_graph::MachineScalar::Pointer)
            );
        }
    }
    assert!(
        Linker::new()
            .link_unclassified(file.path())
            .err()
            .unwrap()
            .downcast_ref::<crate::compiler::errors::PrivateP0ProductionGateError>()
            .is_some()
    );
}

#[test]
fn private_solver_rejects_non_owner_take_and_missing_source_authority() {
    let file = SourceFile::new("fn{main,{},p0_take{{11,13},0}}");
    let error = Linker::new()
        .link_p0_s1_solved_with_source_identity(file.path(), context("r9"))
        .err()
        .unwrap();
    assert!(error.to_string().contains("no supported owner"));
    let file = SourceFile::new(LENGTH);
    let cat = Linker::new().link_p0_s1_categorical(file.path()).unwrap();
    let mono =
        super::monomorphic_graph::PrivateMonomorphizedProgram::from_categorical(cat).unwrap();
    let error = PrivateSolvedProgram::derive(mono).err().unwrap();
    assert!(
        error
            .to_string()
            .contains("logical source declaration authority")
    );
}

#[test]
fn private_definition_contracts_keep_source_and_generated_roles() {
    use super::source_contract::PrivateDefinitionRole as R;
    let program = solve(LENGTH);
    let mut declarations = 0;
    let mut stages = 0;
    let mut lets = 0;
    for (id, _) in program.module().definitions.iter() {
        let contract = program.definition_contract(id).unwrap();
        assert_eq!(
            Some(&contract.concrete_semantics),
            program.definition_signature(id)
        );
        assert!(!contract.source_declaration.is_empty());
        assert!(!contract.canonical.is_empty());
        match contract.role {
            R::Declaration => {
                declarations += 1;
                assert_eq!(
                    contract.source_parameters.as_deref(),
                    Some([SemanticType::I64].as_slice())
                );
                assert_eq!(contract.source_result, Some(SemanticType::I64));
            }
            R::SourceStage { ordinal: 0 } => stages += 1,
            R::GeneratedLet {
                occurrence: 0,
                parameter_ordinal: 0,
            } => lets += 1,
            _ => panic!("unexpected generated role in unary let fixture"),
        }
    }
    assert_eq!((declarations, stages, lets), (1, 1, 1));
    let zero = solve("fn{main,{},p0_drop{p0_zero{0}}}");
    assert!(zero.module().definitions.iter().any(|(id, _)| {
        zero.definition_contract(id)
            .unwrap()
            .source_parameters
            .as_deref()
            == Some([].as_slice())
    }));
    let unit = solve("fn{main,{n},f{p0_drop{p0_zero{n}}}}\nfn{f,{u},u}");
    assert!(unit.module().definitions.iter().any(|(id, _)| {
        unit.definition_contract(id)
            .unwrap()
            .source_parameters
            .as_deref()
            == Some([SemanticType::Unit].as_slice())
    }));
}

#[test]
fn private_materialization_refuses_nominal_and_field_tampering() {
    let file = SourceFile::new(PAIR);
    let target = SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap();
    let program = Linker::new()
        .link_p0_s1_materialized_for_target(file.path(), context("r9"), target)
        .unwrap();
    let materialized = program.materialized();
    materialized.validate().unwrap();
    let nominal = materialized
        .structures()
        .nodes
        .keys()
        .find(|id| {
            materialized
                .structures()
                .is_p0_i64_sequence_materialization(*id)
        })
        .unwrap();
    let mut changed = materialized.structures().clone();
    changed.nodes[nominal] = crate::structure_graph::ConcreteStructure::Scalar(
        crate::structure_graph::ScalarStructure::I64,
    );
    assert!(materialized.validate_structures(&changed).is_err());
    let mut changed = materialized.structures().clone();
    changed
        .nodes
        .push(crate::structure_graph::ConcreteStructure::Carrier);
    assert!(materialized.validate_structures(&changed).is_err());
    let mut changed = materialized.structures().clone();
    let product = changed.nodes.iter().find_map(|(id, shape)| matches!(shape, crate::structure_graph::ConcreteStructure::Product { fields } if fields.len() == 2).then_some(id)).unwrap();
    if let crate::structure_graph::ConcreteStructure::Product { fields } =
        &mut changed.nodes[product]
    {
        fields.pop();
    }
    assert!(materialized.validate_structures(&changed).is_err());
}

#[test]
fn private_frontier_preserves_source_names_only_as_diagnostics() {
    let file = SourceFile::new(
        "fn{main,{n},first{n}}\nfn{first,{n},second{n}}\nfn{second,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}",
    );
    let program = Linker::new()
        .link_p0_s1_solved_with_source_identity(file.path(), context("r9"))
        .unwrap();
    assert!(
        program
            .module()
            .static_definition_targets
            .iter()
            .any(|(_, target)| target.is_some())
    );
    program.validate().unwrap();
    for (_, target) in program.module().static_definition_targets.iter() {
        if let Some(target) = target {
            assert!(program.definition_contract(*target).is_some());
        }
    }
    let mut changed = program.module().clone();
    let (reference, _) = changed
        .static_definition_targets
        .iter()
        .find(|(_, target)| target.is_some())
        .unwrap();
    changed.static_definition_targets[reference] = Some(
        crate::pcg::private_p0_s1::PrivateP0MonoDefId::from_u32(999999),
    );
    assert!(program.source().validate_module(&changed).is_err());
}

fn transport(source: &str) -> super::transport::PrivateTransportProgram {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_transport_for_target(
            file.path(),
            context("r10"),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap()
}

#[test]
fn private_transport_generated_let_retains_curry_and_call() {
    use super::transport::{PrivateCallOrigin, PrivateOperation};
    let program = transport(LENGTH);
    let raw = program.transport();
    let source = program.source().materialized().solved().module();
    assert_eq!(raw.functions.len(), source.definitions.len());
    assert_eq!(raw.source_roots.len(), 1);
    let initializer = &raw.callables[&raw.source_roots[0]];
    assert_eq!(
        initializer.kind,
        super::monomorphic_graph::PrivateDefinitionKind::GlobalInitializer
    );
    assert!(initializer.parameters.is_empty());
    assert!(initializer.parameter_bindings.is_empty());
    assert_eq!(initializer.signature.input, SemanticType::Unit);
    assert_eq!(
        source.definitions[raw.source_roots[0]].user_parameter_count, 1,
        "original source arity is retained separately from initializer arity"
    );
    assert_eq!(
        raw.closures.len(),
        source
            .graph
            .nodes
            .values()
            .filter(|node| matches!(node, PrivateP0MonoNode::Curry { .. }))
            .count()
    );
    assert_eq!(raw.closures.len(), 2);
    let generated = source.generated_let_bindings.first().unwrap();
    let calls: Vec<_> = raw
        .functions
        .values()
        .flat_map(|f| &f.instructions)
        .filter(|instruction| instruction.node == generated.invocation)
        .collect();
    assert_eq!(calls.len(), 1);
    assert!(matches!(
        calls[0].operation,
        PrivateOperation::Call {
            origin: PrivateCallOrigin::GeneratedLet {
                occurrence: 0,
                parameter_ordinal: 0,
                ..
            },
            stage_argument_count: 1,
            ..
        }
    ));
    let function = raw
        .functions
        .values()
        .find(|f| {
            f.instructions
                .iter()
                .any(|instruction| instruction.node == generated.invocation)
        })
        .unwrap();
    let curry = function
        .instructions
        .iter()
        .position(|instruction| {
            instruction.node == generated.construction
                && matches!(instruction.operation, PrivateOperation::MakeClosure { .. })
        })
        .unwrap();
    let allocation = function
        .instructions
        .iter()
        .position(|instruction| {
            matches!(
                instruction.operation,
                PrivateOperation::Store {
                    operation: P::NewZero,
                    ..
                }
            )
        })
        .unwrap();
    let call = function
        .instructions
        .iter()
        .position(|instruction| instruction.node == generated.invocation)
        .unwrap();
    assert!(
        curry < allocation && allocation < call,
        "Curry acquisition and strict argument evaluation must precede the actual let call"
    );
    program.validate_target(program.target()).unwrap();
}

#[test]
fn private_transport_whole_fields_unit_and_nominal_geometry() {
    use super::transport::PrivateComponent as C;
    let program = transport(PAIR);
    let raw = program.transport();
    let outer = raw
        .representations
        .iter()
        .find(|rep| {
            rep.semantic
                == SemanticType::Product(vec![
                    SemanticType::P0I64Sequence,
                    SemanticType::Product(vec![SemanticType::I64, SemanticType::I64]),
                ])
        })
        .unwrap();
    assert_eq!(outer.components, vec![C::SequenceOwner, C::I64, C::I64]);
    assert_eq!(outer.ranges, vec![0..1, 1..3]);
    assert_eq!(
        raw.representations[outer.fields[1] as usize].components,
        vec![C::I64, C::I64]
    );
    for (source, ranges) in [
        (
            "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},11},0}}",
            vec![0..0, 0..1],
        ),
        (
            "fn{main,{n},p0_field{{11,p0_drop{p0_zero{n}}},1}}",
            vec![0..1, 1..1],
        ),
        (
            "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{0}}},0}}",
            vec![0..0, 0..0],
        ),
    ] {
        let program = transport(source);
        let solved = program.source().materialized().solved();
        let (node, _) = solved
            .module()
            .graph
            .nodes
            .iter()
            .find(|(_, node)| {
                matches!(
                    node,
                    PrivateP0MonoNode::P0 {
                        operation: P::BorrowField0 | P::BorrowField1,
                        ..
                    }
                )
            })
            .unwrap();
        let shape = &solved.node_signature(node).unwrap().input;
        let rep = program
            .transport()
            .representations
            .iter()
            .find(|rep| &rep.semantic == shape)
            .unwrap();
        assert_eq!(rep.ranges, ranges);
    }
    let take = transport(TAKE);
    assert!(
        take.transport()
            .functions
            .values()
            .flat_map(|f| &f.instructions)
            .any(|i| matches!(
                i.operation,
                super::transport::PrivateOperation::Store {
                    operation: P::TakeField1,
                    ..
                }
            ))
    );
}

#[test]
fn private_transport_source_stages_keep_full_application_boundaries() {
    use super::transport::{PrivateCallOrigin, PrivateOperation};
    let program = transport(
        "fn{main,{n},f{n,11}}\nfn{f,{a,b},let{s,p0_zero{a},p0_field{{add{p0_length{s},b},p0_drop{s}},0}}}",
    );
    let calls: Vec<_> = program
        .transport()
        .functions
        .values()
        .flat_map(|f| &f.instructions)
        .filter_map(|i| match &i.operation {
            PrivateOperation::Call {
                origin:
                    PrivateCallOrigin::SourceStage {
                        whole_arguments: 2,
                        ordinal,
                        ..
                    },
                stage_argument_count: 1,
                protocols,
                ..
            } => {
                assert_eq!(protocols.len(), 1);
                Some(*ordinal)
            }
            _ => None,
        })
        .collect();
    assert_eq!(calls, vec![0, 1]);
    assert_eq!(program.transport().source_roots.len(), 2);
    for root in &program.transport().source_roots {
        let initializer = &program.transport().callables[root];
        assert_eq!(
            initializer.kind,
            super::monomorphic_graph::PrivateDefinitionKind::GlobalInitializer
        );
        assert!(initializer.parameters.is_empty());
    }
    assert!(
        program
            .transport()
            .functions
            .values()
            .flat_map(|f| &f.instructions)
            .any(|i| matches!(i.operation, PrivateOperation::ApplyStatic { .. }))
    );
    let zero = transport("fn{main,{n},p0_field{{z{},p0_drop{p0_zero{n}}},0}}\nfn{z,{},11}");
    assert!(
        zero.transport()
            .functions
            .values()
            .flat_map(|f| &f.instructions)
            .any(|i| {
                matches!(&i.operation, PrivateOperation::Call {
            origin: PrivateCallOrigin::Direct { logical_arguments: 0 },
            stage_argument_count: 0, static_target: Some(_), protocols,
        } if protocols.len() == 1 && protocols[0].input == SemanticType::Unit
            && protocols[0].output == SemanticType::I64)
            })
    );
    let unit = transport("fn{main,{n},f{p0_drop{p0_zero{n}}}}\nfn{f,{u},u}");
    assert!(
        unit.transport()
            .functions
            .values()
            .flat_map(|f| &f.instructions)
            .any(|i| {
                matches!(&i.operation, PrivateOperation::Call {
            origin: PrivateCallOrigin::SourceStage { whole_arguments: 1, .. },
            stage_argument_count: 1, protocols, ..
        } if protocols.len() == 1 && protocols[0].input == SemanticType::Unit
            && protocols[0].output == SemanticType::Unit)
            })
    );
    let (contract, parameter) = unit
        .transport()
        .callables
        .values()
        .find_map(|contract| {
            contract
                .parameters
                .iter()
                .position(|parameter| {
                    parameter.source_ordinal == Some(0) && parameter.semantic == SemanticType::Unit
                })
                .map(|parameter| (contract, parameter))
        })
        .unwrap();
    assert_eq!(contract.parameter_bindings[parameter].path, vec![1]);
    assert_eq!(contract.parameter_bindings[parameter].components, 1..1);
    let whole = transport("fn{main,{n},f{{n,p0_drop{p0_zero{n}}}}}\nfn{f,{x},p0_field{x,0}}");
    let shape = SemanticType::Product(vec![SemanticType::I64, SemanticType::Unit]);
    let (contract, parameter) = whole
        .transport()
        .callables
        .values()
        .find_map(|contract| {
            contract
                .parameters
                .iter()
                .position(|parameter| {
                    parameter.source_ordinal == Some(0) && parameter.semantic == shape
                })
                .map(|parameter| (contract, parameter))
        })
        .unwrap();
    assert_eq!(
        contract.parameter_bindings[parameter].path,
        vec![1],
        "one whole product argument must not become two parameters"
    );
    assert_eq!(contract.parameter_bindings[parameter].components, 1..2);
    let mut changed = whole.transport().clone();
    changed
        .callables
        .get_mut(&contract.definition)
        .unwrap()
        .parameter_bindings[parameter]
        .path
        .push(0);
    assert!(whole.validate_transport(&changed).is_err());
}

#[test]
fn private_transport_source_replay_rejects_callable_capture_and_ssa_changes() {
    use super::transport::PrivateOperation;
    let program = transport(LENGTH);
    let raw = program.transport();
    let mut changed = raw.clone();
    changed.closures.clear();
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    changed.callables.values_mut().next().unwrap().canonical[0] ^= 1;
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    let closure = changed
        .closures
        .iter_mut()
        .find(|c| !c.captures.is_empty())
        .unwrap();
    closure.captures[0].authority = crate::pcg::arena::CaptureSourceAuthority::LocalLexicalBinder {
        lexical_ordinal: u32::MAX,
    };
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    let instruction = changed
        .functions
        .values_mut()
        .flat_map(|f| &mut f.instructions)
        .find(|i| matches!(i.operation, PrivateOperation::Store { .. }))
        .unwrap();
    instruction.inputs.clear();
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    changed.source_roots.clear();
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    let rep = changed
        .representations
        .iter_mut()
        .find(|r| r.semantic == SemanticType::P0I64Sequence)
        .unwrap();
    rep.semantic = SemanticType::I64;
    assert!(program.validate_transport(&changed).is_err());
}

#[test]
fn private_transport_branches_retain_blocks_and_join_values() {
    use super::transport::{PrivateTerminator as T, PrivateValueOrigin as V};
    let program = transport("fn{main,{n},if{eq{n,0},p0_drop{p0_zero{0}},p0_drop{p0_zero{n}}}}");
    let function = program
        .transport()
        .functions
        .values()
        .find(|f| f.blocks.len() > 1)
        .unwrap();
    assert_eq!(function.blocks.len(), 4);
    assert!(matches!(
        function.blocks[0].terminator,
        Some(T::Branch { .. })
    ));
    assert_eq!(
        function
            .values
            .iter()
            .filter(|v| matches!(v.origin, V::Join(_)))
            .count(),
        1
    );
    let mut changed = program.transport().clone();
    let function = changed.functions.get_mut(&function.definition).unwrap();
    function.blocks[0].terminator = Some(T::Jump {
        target: u32::MAX,
        value: function.entry,
    });
    assert!(
        program.validate_transport(&changed).is_err(),
        "malformed target refuses before indexing"
    );
}

#[test]
fn private_transport_requires_exact_v2_target_and_storage_geometry() {
    let program = transport(LENGTH);
    assert!(
        program
            .validate_target(&SelectedTarget::bootstrap_host())
            .is_err()
    );
    let target = program.target();
    let other = SelectedTarget::new(
        TargetTriple("private-different-target".into()),
        target.layout().clone(),
        target.default_calling_convention(),
    )
    .unwrap()
    .with_private_p0_s1_runtime()
    .unwrap();
    assert!(program.validate_target(&other).is_err());
    let raw = program.transport();
    assert_eq!(raw.representations.len(), raw.storage_layouts.len());
    assert_eq!(
        raw.native_target_bytes.as_ref(),
        target.native_identity().canonical_encoding()
    );
    for (rep, layout) in raw.representations.iter().zip(&raw.storage_layouts) {
        assert_eq!(rep.components.len(), layout.component_offsets.len());
        assert_eq!(layout.size % layout.alignment, 0);
        if rep.semantic == SemanticType::P0I64Sequence {
            assert_eq!(layout.size, target.layout().pointer_size);
            assert_eq!(layout.alignment, target.layout().pointer_alignment);
        }
    }
    let mut changed = raw.clone();
    changed
        .storage_layouts
        .iter_mut()
        .find(|l| l.size > 0)
        .unwrap()
        .size += 1;
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    changed.native_target_bytes[0] ^= 1;
    assert!(program.validate_transport(&changed).is_err());
}

#[test]
fn private_transport_capture_owner_stops_at_c1_consumer() {
    let file = SourceFile::new(
        "fn{main,{n},let{b,p0_zero{n},let{x,11,p0_field{{p0_length{b},p0_drop{b}},0}}}}",
    );
    let solved = Linker::new()
        .link_p0_s1_solved_with_source_identity(file.path(), context("r10"))
        .unwrap();
    assert!(
        solved
            .module()
            .graph
            .nodes
            .iter()
            .any(|(id, node)| matches!(node, PrivateP0MonoNode::Curry { .. })
                && solved.node_signature(id).unwrap().input.contains_owner())
    );
    let result = Linker::new().link_p0_s1_transport_for_target(
        file.path(),
        context("r10"),
        SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime()
            .unwrap(),
    );
    let error = result
        .err()
        .expect("S1 must not silently erase an owning capture");
    assert!(
        error.to_string().contains("separate C1 transport"),
        "{error:#}"
    );
}

#[test]
fn private_transport_keeps_sequence_result_until_host_boundary_work() {
    let program = transport("fn{main,{n},p0_zero{n}}");
    assert!(
        program
            .transport()
            .callables
            .values()
            .any(|c| c.signature.output == SemanticType::P0I64Sequence && c.result_contains_owner)
    );
    // The later native owning-result refusal remains an unmodified owning test;
    // transport must not claim that test passed by rejecting its frontend input.
    program.validate_target(program.target()).unwrap();
}

#[test]
fn private_transport_nested_fields_retain_padding() {
    let program = transport("fn{main,{n},{{n,eq{n,0}},eq{n,1}}}");
    let raw = program.transport();
    let shape = SemanticType::Product(vec![
        SemanticType::Product(vec![SemanticType::I64, SemanticType::Bool]),
        SemanticType::Bool,
    ]);
    let ordinal = raw
        .representations
        .iter()
        .position(|rep| rep.semantic == shape)
        .unwrap();
    let rep = &raw.representations[ordinal];
    let layout = &raw.storage_layouts[ordinal];
    let first = &raw.storage_layouts[rep.fields[0] as usize];
    let second = &raw.storage_layouts[rep.fields[1] as usize];
    let expected = crate::compiler::target_layout::align_up(first.size, second.alignment).unwrap();
    assert_eq!(layout.field_offsets, vec![0, expected]);
    assert_eq!(layout.component_offsets[2], expected);
    assert!(
        expected > first.component_offsets[1],
        "whole first field, including tail padding, must precede second field"
    );
    let mut changed = raw.clone();
    changed.storage_layouts[ordinal].field_offsets[1] = first.component_offsets[1];
    assert!(program.validate_transport(&changed).is_err());
}

#[test]
fn private_transport_take_keeps_selected_owner_and_scalar_remainder() {
    use super::transport::PrivateOperation;
    let program = transport(TAKE);
    let raw = program.transport();
    let contract = raw
        .functions
        .values()
        .flat_map(|f| &f.instructions)
        .find_map(|i| match &i.operation {
            PrivateOperation::Store {
                operation: P::TakeField1,
                contract,
            } => Some(contract),
            _ => None,
        })
        .unwrap();
    assert_eq!(contract.access, PrivateOperationAccess::TransferWholeField);
    let selected = contract.selected.as_ref().unwrap();
    assert_eq!(selected.ordinal, 1);
    assert_eq!(selected.components, 1..2);
    assert_eq!(
        raw.representations[selected.representation as usize].semantic,
        SemanticType::P0I64Sequence
    );
    assert_eq!(contract.remainder.len(), 1);
    assert_eq!(contract.remainder[0].ordinal, 0);
    assert_eq!(contract.remainder[0].components, 0..1);
    assert_eq!(
        raw.representations[contract.remainder[0].representation as usize].semantic,
        SemanticType::I64
    );
    let mut changed = raw.clone();
    let contract = changed
        .functions
        .values_mut()
        .flat_map(|f| &mut f.instructions)
        .find_map(|i| match &mut i.operation {
            PrivateOperation::Store {
                operation: P::TakeField1,
                contract,
            } => Some(contract),
            _ => None,
        })
        .unwrap();
    contract.remainder.clear();
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = raw.clone();
    let contract = changed
        .functions
        .values_mut()
        .flat_map(|f| &mut f.instructions)
        .find_map(|i| match &mut i.operation {
            PrivateOperation::Store {
                operation: P::TakeField1,
                contract,
            } => Some(contract),
            _ => None,
        })
        .unwrap();
    contract.access = PrivateOperationAccess::ReadLoan;
    assert!(program.validate_transport(&changed).is_err());
}

fn sequence_analysis(
    source: &str,
) -> anyhow::Result<super::sequence_ownership::PrivateSequenceOwnershipProgram> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_sequence_ownership_for_target(
        file.path(),
        context("r11"),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime()?,
        super::sequence_ownership::PrivateSequenceAnalysisLimits {
            path_states: 16_384,
            steps: 65_536,
        },
    )
}

#[test]
fn private_sequence_ownership_real_source_discharge_and_call_custody() {
    use super::transport::PrivateOperation;
    for source in [LENGTH, PAIR, TAKE] {
        let program = sequence_analysis(source).unwrap();
        program.validate_target(program.source().target()).unwrap();
        let report = program.report();
        let raw = program.source().transport();
        assert_eq!(report.functions.len(), raw.functions.len());
        assert_eq!(report.entries.len(), raw.functions.len());
        assert!(!report.exits.is_empty());
        assert!(report.steps.iter().any(|step| {
            matches!(
                raw.functions[&step.definition].instructions[step.instruction as usize].operation,
                PrivateOperation::Store {
                    operation: P::Drop,
                    ..
                }
            ) && step.consumed.len() == 1
                && step.after.is_empty()
        }));
        let committed = report
            .steps
            .iter()
            .find(|step| !step.calls.is_empty() && !step.consumed.is_empty())
            .unwrap();
        assert_eq!(committed.failure_before_commit.len(), 1);
        assert!(committed.failure_after_commit.is_empty());
        assert!(
            committed
                .calls
                .iter()
                .all(|call| !call.targets.is_empty() && call.targets.len() == call.contracts.len())
        );
    }
}

#[test]
fn private_sequence_ownership_loan_ends_before_explicit_drop() {
    let source =
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{p0_field{{b,11},0}},p0_drop{b}},0}}}";
    let program = sequence_analysis(source).unwrap();
    assert!(
        program
            .report()
            .steps
            .iter()
            .any(|step| !step.active_loans.is_empty())
    );
    let drop = program
        .report()
        .steps
        .iter()
        .find(|step| !step.consumed.is_empty() && step.calls.is_empty())
        .unwrap();
    assert!(
        drop.active_loans.is_empty(),
        "the completed length read must end its loan before drop"
    );
}

#[test]
fn private_sequence_ownership_rejects_duplicate_discharge_and_stale_take() {
    for (body, diagnostic) in [
        ("{b,b}", "duplicate-own"),
        (
            "p0_field{{p0_drop{b},p0_drop{b}},0}",
            "use after discharge or transfer",
        ),
        (
            "p0_field{{p0_drop{b},p0_length{b}},1}",
            "use after discharge or transfer",
        ),
        (
            "p0_field{{p0_drop{p0_take{{b,11},0}},p0_length{b}},1}",
            "use after discharge or transfer",
        ),
    ] {
        let source = format!("fn{{main,{{n}},let{{b,p0_zero{{n}},{body}}}}}");
        let error = sequence_analysis(&source)
            .err()
            .expect("invalid sequence custody must refuse");
        assert!(
            format!("{error:#}").contains(diagnostic),
            "{source}: {error:#}"
        );
    }
}

#[test]
fn private_sequence_ownership_rejects_loan_consumption_escape_and_overlap() {
    for (body, diagnostic) in [
        (
            "p0_drop{p0_field{{b,11},0}}",
            "borrowed field cannot be consumed",
        ),
        ("p0_field{{b,11},0}", "borrowed field cannot be consumed"),
        (
            "p0_field{{p0_field{{b,11},0},p0_drop{b}},0}",
            "overlaps a live loan",
        ),
    ] {
        let source = format!("fn{{main,{{n}},let{{b,p0_zero{{n}},{body}}}}}");
        let error = sequence_analysis(&source)
            .err()
            .expect("invalid loan use must refuse");
        assert!(
            format!("{error:#}").contains(diagnostic),
            "{source}: {error:#}"
        );
    }
}

#[test]
fn private_sequence_ownership_rejects_unselected_owner_and_take_remainder_leaks() {
    for source in [
        "fn{main,{n},p0_field{{p0_zero{n},11},1}}",
        "fn{main,{n},p0_drop{p0_take{{p0_zero{n},p0_zero{n}},0}}}",
    ] {
        let error = sequence_analysis(source)
            .err()
            .expect("every remainder owner needs an explicit disposition");
        assert!(
            format!("{error:#}").contains("undisposed owner"),
            "{error:#}"
        );
    }
}

#[test]
fn private_sequence_ownership_branches_preserve_separate_exit_obligations() {
    let program =
        sequence_analysis("fn{main,{n},if{eq{n,0},p0_drop{p0_zero{0}},p0_drop{p0_zero{n}}}}")
            .unwrap();
    let raw = program.source().transport();
    let function = raw.functions.values().find(|f| f.blocks.len() > 1).unwrap();
    let exits: Vec<_> = program
        .report()
        .exits
        .iter()
        .filter(|exit| exit.definition == function.definition)
        .collect();
    assert_eq!(exits.len(), 2);
    assert_ne!(exits[0].path, exits[1].path);
    assert!(exits.iter().all(|exit| exit.returned.is_empty()));
    let bad = sequence_analysis("fn{main,{n},if{eq{n,0},p0_field{{p0_zero{0},11},1},11}}")
        .err()
        .expect("one leaking branch must refuse the complete report");
    assert!(format!("{bad:#}").contains("undisposed owner"), "{bad:#}");
}

#[test]
fn private_sequence_ownership_preserves_owner_returns_and_whole_unit_fields() {
    let returned = sequence_analysis("fn{main,{n},p0_zero{n}}").unwrap();
    assert!(
        returned
            .report()
            .exits
            .iter()
            .any(|exit| exit.returned.len() == 1)
    );
    let identity = sequence_analysis("fn{main,{n},p0_drop{f{p0_zero{n}}}}\nfn{f,{x},x}").unwrap();
    assert!(
        identity
            .report()
            .exits
            .iter()
            .any(|exit| exit.returned.values().any(|ticket| matches!(
                ticket.root.origin,
                super::sequence_ownership::PrivateSequenceOrigin::Parameter(_)
            )))
    );
    for source in [
        "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},11},0}}",
        "fn{main,{n},p0_field{{11,p0_drop{p0_zero{n}}},1}}",
        "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{0}}},0}}",
    ] {
        sequence_analysis(source).unwrap();
    }
}

#[test]
fn private_sequence_ownership_failure_snapshot_precedes_root_publication() {
    use super::transport::PrivateOperation;
    let source =
        "fn{main,{n},p0_field{{p0_drop{p0_take{{p0_zero{n},p0_drop{p0_zero{sub{0,1}}}},0}},37},1}}";
    let program = sequence_analysis(source).unwrap();
    let raw = program.source().transport();
    let allocations: Vec<_> = program
        .report()
        .steps
        .iter()
        .filter(|step| {
            matches!(
                raw.functions[&step.definition].instructions[step.instruction as usize].operation,
                PrivateOperation::Store {
                    operation: P::NewZero,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(allocations.len(), 2);
    let late = allocations
        .iter()
        .find(|step| step.before.len() == 1)
        .unwrap();
    assert_eq!(late.failure_before_commit.len(), 1);
    assert_eq!(late.failure_after_commit.len(), 1);
    assert_eq!(
        late.after.len(),
        2,
        "only the successful publication admits the second root"
    );
}

#[test]
fn private_sequence_ownership_exact_capacities_and_one_short_refuse() {
    use super::sequence_ownership::{
        PrivateSequenceAnalysisLimits as Limits, PrivateSequenceOwnershipProgram as Program,
    };
    let program = sequence_analysis(LENGTH).unwrap();
    let exact = Limits {
        path_states: program.report().path_states,
        steps: program.report().steps.len(),
    };
    assert!(exact.path_states > 0 && exact.steps > 0);
    Program::analyze(transport(LENGTH), exact).unwrap();
    for limits in [
        Limits {
            path_states: exact.path_states - 1,
            ..exact
        },
        Limits {
            steps: exact.steps - 1,
            ..exact
        },
    ] {
        let error = Program::analyze(transport(LENGTH), limits)
            .err()
            .expect("one-short capacity must refuse without publishing a report");
        assert!(
            error.to_string().contains("capacity exhausted"),
            "{error:#}"
        );
    }
}

#[test]
fn private_sequence_ownership_replay_binds_custody_call_target_and_runtime() {
    let program = sequence_analysis(LENGTH).unwrap();
    let mut changed = program.report().clone();
    changed
        .steps
        .iter_mut()
        .find(|step| !step.before.is_empty())
        .unwrap()
        .failure_before_commit
        .clear();
    assert!(program.validate_report(&changed).is_err());
    let mut changed = program.report().clone();
    changed
        .steps
        .iter_mut()
        .find(|step| !step.calls.is_empty())
        .unwrap()
        .calls[0]
        .targets
        .clear();
    assert!(program.validate_report(&changed).is_err());
    let mut changed = program.report().clone();
    changed.control_boundaries.clear();
    assert!(program.validate_report(&changed).is_err());
    let mut changed = program.report().clone();
    changed.native_target_bytes[0] ^= 1;
    assert!(program.validate_report(&changed).is_err());
    let mut changed = program.report().clone();
    changed.limits.steps += 1;
    assert!(program.validate_report(&changed).is_err());
    assert!(
        program
            .validate_target(&SelectedTarget::bootstrap_host())
            .is_err()
    );
}

#[test]
fn private_sequence_ownership_cleanup_locations_keep_nested_parameter_geometry() {
    let source = "fn{main,{n},f{{{eq{n,0},11},p0_zero{n}}}}\nfn{f,{x},p0_drop{p0_take{x,1}}}";
    let program = sequence_analysis(source).unwrap();
    let raw = program.source().transport();
    let location = program
        .report()
        .steps
        .iter()
        .flat_map(|step| step.before_locations.values())
        .find(|location| location.field == [1, 1])
        .unwrap();
    assert_eq!(location.component, 3);
    assert_eq!(
        raw.representations[location.representation as usize].semantic,
        SemanticType::P0I64Sequence
    );
    let layout = program.source().target().layout();
    assert!(location.byte_offset >= layout.pointer_size + 16);
    let mut changed = program.report().clone();
    let step = changed
        .steps
        .iter_mut()
        .find(|step| !step.before_locations.is_empty())
        .unwrap();
    step.before_locations.values_mut().next().unwrap().component += 1;
    assert!(program.validate_report(&changed).is_err());
    let mut changed = program.report().clone();
    let call = changed
        .steps
        .iter_mut()
        .flat_map(|step| &mut step.calls)
        .find(|call| call.inputs.values().any(|fields| !fields.is_empty()))
        .unwrap();
    call.inputs.clear();
    assert!(program.validate_report(&changed).is_err());
}

#[test]
fn private_sequence_ownership_join_cleanup_uses_dominating_phi_value() {
    use super::transport::{PrivateOperation, PrivateValueOrigin};
    let program =
        sequence_analysis("fn{main,{n},p0_drop{if{eq{n,0},p0_zero{0},p0_zero{n}}}}").unwrap();
    let raw = program.source().transport();
    let drops: Vec<_> = program
        .report()
        .steps
        .iter()
        .filter(|step| {
            matches!(
                raw.functions[&step.definition].instructions[step.instruction as usize].operation,
                PrivateOperation::Store {
                    operation: P::Drop,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(
        drops.len(),
        2,
        "both incoming ownership alternatives must reach the real drop"
    );
    assert_ne!(drops[0].before.keys().next(), drops[1].before.keys().next());
    for step in drops {
        assert_eq!(step.before_locations.len(), 1);
        let location = step.before_locations.values().next().unwrap();
        assert!(matches!(
            raw.functions[&step.definition].values[location.value.0 as usize].origin,
            PrivateValueOrigin::Join(_)
        ));
        assert!(step.failure_after_commit.is_empty());
        assert!(step.after_locations.is_empty());
    }
}

#[test]
fn private_capture_projection_keeps_actual_curry_stage_and_whole_fields() {
    let program =
        transport("fn{main,{n},f{{n,p0_drop{p0_zero{n}}},11}}\nfn{f,{a,b},add{p0_field{a,0},b}}");
    let shape = SemanticType::Product(vec![SemanticType::I64, SemanticType::Unit]);
    let capture = program
        .transport()
        .closures
        .iter()
        .flat_map(|closure| &closure.captures)
        .find(|capture| capture.semantic == shape)
        .unwrap();
    assert_eq!(capture.source_path.as_ref(), &[1]);
    let representation = &program.transport().representations[capture.representation as usize];
    assert_eq!(representation.semantic, shape);
    assert_eq!(representation.ranges, vec![0..1, 1..1]);
    let stages = transport(
        "fn{main,{n},f{n,11,13}}\nfn{f,{a,b,c},p0_field{{add{add{a,b},c},p0_drop{p0_zero{a}}},0}}",
    );
    assert!(
        stages
            .transport()
            .closures
            .iter()
            .flat_map(|closure| &closure.captures)
            .any(|capture| capture.source_path.as_ref() == [0, 1]
                && capture.semantic == SemanticType::I64)
    );
    for closure in &stages.transport().closures {
        assert!(
            closure
                .canonical
                .starts_with(b"LOOM_PRIVATE_P0_S1_CURRY_TRANSPORT_V2")
        );
        for capture in &closure.captures {
            assert_eq!(
                stages.transport().representations[capture.representation as usize].semantic,
                capture.semantic
            );
        }
    }
}

#[test]
fn private_capture_projection_replay_rejects_changed_or_missing_binding() {
    let file = SourceFile::new(LENGTH);
    let mono = Linker::new()
        .link_p0_s1_monomorphic_with_source_identity(file.path(), context("r11"))
        .unwrap();
    assert!(!mono.module().capture_source_paths.is_empty());
    let mut changed = mono.module().clone();
    changed.capture_source_paths.clear();
    assert!(mono.validate_module(&changed).is_err());
    let mut changed = mono.module().clone();
    changed.capture_source_paths.values_mut().next().unwrap()[0] ^= 1;
    assert!(mono.validate_module(&changed).is_err());
    let program = transport(LENGTH);
    let mut changed = program.transport().clone();
    changed
        .closures
        .iter_mut()
        .flat_map(|closure| &mut closure.captures)
        .find(|capture| !capture.source_path.is_empty())
        .unwrap()
        .source_path[0] ^= 1;
    assert!(program.validate_transport(&changed).is_err());
    let mut changed = program.transport().clone();
    changed
        .closures
        .iter_mut()
        .flat_map(|closure| &mut closure.captures)
        .next()
        .unwrap()
        .semantic = SemanticType::Bool;
    assert!(program.validate_transport(&changed).is_err());
}

fn capture_layouts(source: &str) -> super::capture_layout::PrivateCaptureLayoutProgram {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_capture_layout_for_target(
            file.path(),
            context("r11"),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .unwrap()
}

#[test]
fn private_capture_layouts_bind_every_real_construction_and_helper() {
    for source in [LENGTH, PAIR, TAKE] {
        let program = capture_layouts(source);
        let raw = program.source().source().transport();
        let layouts = program.layouts();
        assert_eq!(layouts.by_construction.len(), raw.closures.len());
        for closure in &raw.closures {
            let schema = &layouts.by_helper[&layouts.by_construction[&closure.node]];
            assert_eq!(schema.helper, closure.helper);
            assert_eq!(schema.helper_contract, closure.helper_contract);
            assert_eq!(schema.fields.len(), closure.captures.len());
            for (field, capture) in schema.fields.iter().zip(&closure.captures) {
                assert_eq!(field.binder, capture.binder);
                assert_eq!(field.authority, capture.authority);
                assert_eq!(field.source_path, capture.source_path);
                assert_eq!(
                    field.semantic_bytes.as_ref(),
                    capture.semantic.canonical_bytes().unwrap()
                );
            }
        }
        assert!(
            layouts
                .by_helper
                .values()
                .any(|schema| schema.payload_size > 0)
        );
        assert!(
            layouts
                .by_helper
                .values()
                .any(|schema| schema.fields.is_empty() && schema.payload_size == 0)
        );
        program
            .validate_target(program.source().source().target())
            .unwrap();
    }
}

#[test]
fn private_capture_layouts_keep_unit_and_refuse_generic_aggregate_capture() {
    let unit =
        capture_layouts("fn{main,{n},f{p0_drop{p0_zero{n}},11}}\nfn{f,{u,n},p0_field{{u,n},1}}");
    let field = unit
        .layouts()
        .by_helper
        .values()
        .flat_map(|schema| &schema.fields)
        .find(|field| field.size == 0)
        .unwrap();
    assert!(field.offset.is_none() && field.components.is_empty());
    let nested = sequence_analysis(
        "fn{main,{n},f{{{n,eq{n,0}},eq{n,1}},11}}\nfn{f,{a,b},p0_field{{a,p0_drop{p0_zero{b}}},0}}",
    )
    .unwrap();
    assert!(
        nested
            .source()
            .transport()
            .closures
            .iter()
            .flat_map(|closure| &closure.captures)
            .any(|capture| matches!(capture.semantic, SemanticType::Product(_)))
    );
    let error = super::capture_layout::PrivateCaptureLayoutProgram::plan(nested)
        .err()
        .expect("generic aggregate capture has a truthful physical first stop");
    assert!(
        error
            .to_string()
            .contains("generic aggregate capture remains outside S1 physical transport"),
        "{error:#}"
    );
}

#[test]
fn private_capture_layouts_refuse_schema_and_same_layout_runtime_substitution() {
    let program = capture_layouts(LENGTH);
    for mutation in 0..5 {
        let mut changed = program.layouts().clone();
        let schema = changed
            .by_helper
            .values_mut()
            .find(|schema| schema.payload_size > 0)
            .unwrap();
        match mutation {
            0 => schema.fields[0].source_path[0] ^= 1,
            1 => schema.fields[0].components[0].offset += 1,
            2 => schema.payload_size += schema.payload_alignment,
            3 => schema.helper_contract[0] ^= 1,
            _ => schema.fields[0].semantic_bytes[0] ^= 1,
        }
        assert!(program.validate_layouts(&changed).is_err());
    }
    let mut changed = program.layouts().clone();
    changed.by_construction.clear();
    assert!(program.validate_layouts(&changed).is_err());
    let mut changed = program.layouts().clone();
    changed.native_target_bytes[0] ^= 1;
    assert!(program.validate_layouts(&changed).is_err());
    assert!(
        program
            .validate_target(&SelectedTarget::bootstrap_host())
            .is_err()
    );
    let target = program.source().source().target();
    let other = SelectedTarget::new(
        TargetTriple("private-capture-other".into()),
        target.layout().clone(),
        target.default_calling_convention(),
    )
    .unwrap()
    .with_private_p0_s1_runtime()
    .unwrap();
    assert!(program.validate_target(&other).is_err());
}

#[test]
fn private_sequence_ownership_take_preserves_later_scalar_remainder_view() {
    let source = "fn{main,{n},f{{p0_zero{n},11}}}\nfn{f,{x},p0_field{{p0_drop{p0_take{x,0}},p0_field{x,1}},1}}";
    let program = sequence_analysis(source).unwrap();
    let raw = program.source().transport();
    assert!(program.report().steps.iter().any(|step| {
        matches!(
            raw.functions[&step.definition].instructions[step.instruction as usize].operation,
            super::transport::PrivateOperation::Store {
                operation: P::BorrowField1,
                ..
            }
        ) && step.before.is_empty()
            && step.after.is_empty()
    }));
    let bad = "fn{main,{n},f{{p0_zero{n},11}}}\nfn{f,{x},p0_field{{p0_drop{p0_take{x,0}},p0_length{p0_field{x,0}}},1}}";
    let error = sequence_analysis(bad)
        .err()
        .expect("a dead selected owner still refuses at its actual consumer");
    assert!(
        format!("{error:#}").contains("use after discharge or transfer"),
        "{error:#}"
    );
}

fn capture_reads(source: &str) -> super::capture_reads::PrivateCaptureReadProgram {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_capture_reads_for_target(
            file.path(),
            context("r12"),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .unwrap()
}

#[test]
fn private_capture_reads_bind_actual_helper_payload_paths() {
    use super::capture_reads::PrivateCaptureRead;
    let source =
        "fn{main,{n},f{n,11,13}}\nfn{f,{a,b,c},p0_field{{add{add{a,b},c},p0_drop{p0_zero{a}}},0}}";
    let program = capture_reads(source);
    let schemas = program.source().layouts();
    let reads = program.reads();
    let mut nested = 0;
    let mut body = 0;
    for binding in reads.projections.values().chain(
        reads
            .constructions
            .values()
            .flat_map(|(_, _, fields)| fields),
    ) {
        if let PrivateCaptureRead::Environment {
            helper,
            entry,
            environment_component,
            source_path,
            capture_ordinal,
            field_component,
            payload_offset,
            ..
        } = &binding.read
        {
            let transport = program.source().source().source().transport();
            assert_eq!(*helper, binding.definition);
            assert_eq!(*entry, transport.functions[helper].entry);
            assert_eq!(*environment_component, 0);
            let field = &schemas.by_helper[helper].fields[*capture_ordinal as usize];
            assert_eq!(field.source_path, *source_path);
            assert_eq!(
                field.components[*field_component as usize].offset,
                *payload_offset
            );
            assert_eq!(
                field.semantic_bytes.as_ref(),
                binding.semantic.canonical_bytes().unwrap()
            );
            if source_path.as_ref() == [0, 1] {
                nested += 1;
            }
            if reads
                .projections
                .contains_key(&(binding.definition, binding.instruction))
            {
                body += 1;
            }
        }
    }
    assert!(
        nested > 0,
        "outer parameter must be read through its actual nested logical capture path"
    );
    assert!(
        body > 0,
        "helper-body reads need the same schema binding as construction captures"
    );
    program
        .validate_target(program.source().source().source().target())
        .unwrap();
}

#[test]
fn private_capture_reads_retain_computed_source_and_unit_elision() {
    use super::capture_reads::PrivateCaptureRead;
    use super::transport::{PrivateOperation, PrivateValueOrigin};
    let program = capture_reads(
        "fn{main,{n},f{add{n,7},11}}\nfn{f,{a,b},p0_field{{add{a,b},p0_drop{p0_zero{a}}},0}}",
    );
    let transport = program.source().source().source().transport();
    assert!(
        program
            .reads()
            .constructions
            .values()
            .flat_map(|(_, _, fields)| fields)
            .any(|binding| {
                let PrivateCaptureRead::Value {
                    value,
                    component,
                    byte_offset,
                } = binding.read
                else {
                    return false;
                };
                let function = &transport.functions[&binding.definition];
                value == function.entry && component > 0 && byte_offset > 0
            }),
        "the receiving helper captures its actual whole argument, after the real call"
    );
    assert!(
        transport.functions.values().any(|function| {
            function.instructions.iter().any(|instruction| {
                matches!(instruction.operation, PrivateOperation::Call { .. })
                    && instruction.inputs.iter().skip(1).any(|value| {
                        let PrivateValueOrigin::Instruction(id) =
                            function.values[value.0 as usize].origin
                        else {
                            return false;
                        };
                        matches!(
                            function.instructions[id as usize].operation,
                            PrivateOperation::Core(_)
                        )
                    })
            })
        }),
        "the computed operand remains before the actual source call; no beta substitution"
    );
    let unit =
        capture_reads("fn{main,{n},f{p0_drop{p0_zero{n}},11}}\nfn{f,{u,n},p0_field{{u,n},1}}");
    assert!(
        unit.reads()
            .constructions
            .values()
            .flat_map(|(_, _, fields)| fields)
            .any(|binding| binding.semantic == SemanticType::Unit
                && binding.read == PrivateCaptureRead::Elided)
    );
}

#[test]
fn private_capture_reads_refuse_payload_path_and_target_substitution() {
    use super::capture_reads::PrivateCaptureRead;
    let program = capture_reads(
        "fn{main,{n},f{n,11}}\nfn{f,{a,b},p0_field{{add{a,b},p0_drop{p0_zero{a}}},0}}",
    );
    let mut changed = program.reads().clone();
    let binding = changed
        .projections
        .values_mut()
        .find(|binding| matches!(binding.read, PrivateCaptureRead::Environment { .. }))
        .expect("actual helper read");
    if let PrivateCaptureRead::Environment { payload_offset, .. } = &mut binding.read {
        *payload_offset += 1;
    }
    assert!(program.validate_reads(&changed).is_err());
    let mut changed = program.reads().clone();
    changed.constructions.clear();
    assert!(program.validate_reads(&changed).is_err());
    assert!(
        program
            .validate_target(&SelectedTarget::bootstrap_host())
            .is_err()
    );
    let target = program.source().source().source().target();
    let other = SelectedTarget::new(
        TargetTriple("r12-capture-other".into()),
        target.layout().clone(),
        target.default_calling_convention(),
    )
    .unwrap()
    .with_private_p0_s1_runtime()
    .unwrap();
    assert!(program.validate_target(&other).is_err());
}

fn lir_abi(source: &str) -> super::lir_abi::PrivateLirAbiProgram {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_lir_abi_for_target(
            file.path(),
            context("r12-abi"),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .unwrap()
}

#[test]
fn private_lir_abi_keeps_nominal_sequence_and_whole_nested_argument() {
    use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership};
    let program =
        lir_abi("fn{main,{n},f{{{eq{n,0},11},p0_zero{n}}}}\nfn{f,{x},p0_drop{p0_take{x,1}}}");
    let table = program.representations();
    let sequence = program.abi().sequence_representation.unwrap();
    assert!(table.entries[sequence].kind.is_p0_i64_sequence());
    assert_ne!(sequence, table.builtins.machine_i64);
    assert_ne!(sequence, table.builtins.managed_environment);
    assert_eq!(
        table.entries[sequence].components.as_slice(),
        [LirType::EnvironmentRef]
    );
    assert!(program.abi().declarations.values().any(|decl| {
        decl.whole_parameters
            .iter()
            .any(|p| p.source_ordinal == Some(0) && p.physical.len() == 3)
    }));
    let mut owners = 0;
    for targets in program.abi().calls.values() {
        for target in targets {
            assert_eq!(target.arguments.len(), target.abi.params.len());
            for (operand, param) in target.arguments.iter().zip(&target.abi.params) {
                if param.representation == sequence {
                    owners += 1;
                    assert_eq!(param.ownership, ParameterOwnership::Consumed);
                    assert_eq!(
                        operand.nominal_component,
                        super::transport::PrivateComponent::SequenceOwner
                    );
                    assert!(operand.byte_offset >= 16);
                }
                if param.role == AbiParameterRole::HiddenEnvironment {
                    assert_eq!(param.ownership, ParameterOwnership::Borrowed);
                    assert_eq!(param.representation, table.builtins.borrowed_environment);
                    assert_eq!(operand.component, 1);
                    assert_eq!(operand.source_ordinal, None);
                }
            }
        }
    }
    assert!(owners > 0);
}

#[test]
fn private_lir_abi_keeps_zero_arguments_unit_and_actual_callee() {
    use super::monomorphic_graph::PrivateDefinitionKind;
    let program = lir_abi("fn{main,{n},f{p0_drop{p0_zero{n}},11}}\nfn{f,{u,n},p0_field{{u,n},1}}");
    assert!(
        program
            .abi()
            .declarations
            .values()
            .any(|decl| decl.kind == PrivateDefinitionKind::GlobalInitializer
                && decl.whole_parameters.is_empty()
                && decl.abi.params.is_empty())
    );
    let unit = SemanticType::Unit.canonical_bytes().unwrap();
    assert!(
        program
            .abi()
            .declarations
            .values()
            .any(|decl| decl
                .whole_parameters
                .iter()
                .any(|p| p.source_ordinal == Some(0)
                    && p.semantic_bytes.as_ref() == unit
                    && p.physical.is_empty()))
    );
    assert!(
        program
            .abi()
            .calls
            .values()
            .flatten()
            .any(|call| call.source_call.is_some()
                && call
                    .callee
                    .as_ref()
                    .is_some_and(|operand| operand.nominal_component
                        == super::transport::PrivateComponent::Function))
    );
    program
        .validate_target(program.source().source().source().source().target())
        .unwrap();
}

#[test]
fn private_lir_abi_replay_refuses_equal_shape_owner_and_runtime_substitution() {
    let program = lir_abi(LENGTH);
    let sequence = program.abi().sequence_representation.unwrap();
    let mut changed = program.abi().clone();
    let owner = changed
        .declarations
        .values_mut()
        .flat_map(|decl| &mut decl.abi.params)
        .find(|p| p.representation == sequence)
        .unwrap();
    owner.representation = program.representations().builtins.managed_environment;
    assert!(program.validate_abi(&changed).is_err());
    let mut changed = program.abi().clone();
    changed
        .calls
        .values_mut()
        .flatten()
        .find(|call| call.callee.is_some())
        .unwrap()
        .callee = None;
    assert!(program.validate_abi(&changed).is_err());
    assert!(
        program
            .validate_target(&SelectedTarget::bootstrap_host())
            .is_err()
    );
    let target = program.source().source().source().source().target();
    let other = SelectedTarget::new(
        TargetTriple("r12-abi-other".into()),
        target.layout().clone(),
        target.default_calling_convention(),
    )
    .unwrap()
    .with_private_p0_s1_runtime()
    .unwrap();
    assert!(program.validate_target(&other).is_err());
}

#[test]
fn private_witness_declaring_root_survives_callers_and_reordering() {
    fn witnesses(source: &str) -> Vec<(String, Box<[u8]>, u32, Box<[u8]>)> {
        let solved = solve(source);
        solved.validate().unwrap();
        let bound = solved.source().categorical().source();
        let mut result = Vec::new();
        for (id, _) in solved.module().graph.nodes.iter() {
            let Some(witness) = solved.witness(id) else {
                continue;
            };
            let origin = solved.module().graph.private_bound_origins[id].unwrap();
            let use_ = bound
                .uses()
                .iter()
                .find(|u| u.bound_origin == origin)
                .unwrap();
            let graph = bound.bound();
            let authority = &graph.source_root_authorities[&use_.source_root];
            assert_eq!(
                witness.source_declaration.as_ref(),
                authority.source().declaration_identity().canonical_bytes()
            );
            let crate::pcg::arena::SourceAnchor::Exact(anchor) = &use_.source_anchor else {
                panic!("real source anchor absent")
            };
            let crate::pcg::arena::SourceAnchor::Exact(root_anchor) =
                &graph.provenance[use_.source_root]
            else {
                panic!("declaring source anchor absent")
            };
            assert_eq!(anchor.file, root_anchor.file);
            assert!(
                anchor.start.offset >= root_anchor.start.offset
                    && anchor.end.offset <= root_anchor.end.offset
            );
            result.push((
                format!("{:?}", witness.operation),
                witness.source_declaration.clone(),
                witness.source_occurrence,
                witness.canonical.clone(),
            ));
        }
        result.sort();
        result
    }
    let callee = "fn{zcallee,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}";
    let base = witnesses(&format!("fn{{main,{{n}},zcallee{{n}}}}\n{callee}"));
    assert_eq!(base.len(), 4);
    let reordered = witnesses(&format!("{callee}\nfn{{main,{{n}},zcallee{{n}}}}"));
    assert_eq!(base, reordered);
    let more_callers = witnesses(&format!(
        "fn{{acaller,{{n}},zcallee{{n}}}}\nfn{{main,{{n}},acaller{{n}}}}\n{callee}"
    ));
    assert_eq!(base, more_callers);
}

#[test]
fn private_retained_uses_sort_file_coordinates_and_refuse_shared_source_nodes() {
    use crate::pcg::arena::{BoundGraph, SourceAnchor};
    use crate::pcg::bound_node::BoundNode;
    use crate::pcg::private_p0_s1::{
        PrivateP0BindingIdentity, PrivateP0CarrierError, retained_private_uses,
    };
    use crate::pcg::types::{Intrinsic, Span};
    let mut graph = BoundGraph::new_with_capacity(4);
    let mut z = Span::new(1, 2);
    z.file = Some("z.loom".into());
    let mut a = Span::new(1, 2);
    a.file = Some("a.loom".into());
    let z_id = graph.add_node(
        BoundNode::HIR(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            P::NewZero,
        ))),
        SourceAnchor::Exact(z),
    );
    let a_id = graph.add_node(
        BoundNode::HIR(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            P::Drop,
        ))),
        SourceAnchor::Exact(a),
    );
    let root = graph.add_node(
        BoundNode::Apply {
            func: z_id,
            args: a_id,
        },
        SourceAnchor::default(),
    );
    graph.mark_as_root(root);
    assert!(
        matches!(retained_private_uses(&graph), Err(PrivateP0CarrierError::MixedSourceFiles(id)) if id == root)
    );
    let SourceAnchor::Exact(span) = &mut graph.provenance[a_id] else {
        panic!();
    };
    span.file = Some("z.loom".into());
    let uses = retained_private_uses(&graph).unwrap();
    assert_eq!(
        uses.iter().map(|u| u.bound_origin).collect::<Vec<_>>(),
        vec![z_id, a_id]
    );
    let other = graph.add_node(
        BoundNode::Apply {
            func: a_id,
            args: z_id,
        },
        SourceAnchor::default(),
    );
    graph.mark_as_root(other);
    assert!(matches!(
        retained_private_uses(&graph),
        Err(PrivateP0CarrierError::AmbiguousSourceRoot(_))
    ));
}

#[test]
fn private_cfg_direct_check_refuses_missing_terminator_values_without_panicking() {
    use super::transport::{PrivateTerminator as T, PrivateValueId, validate_cfg_for_test};
    let program = transport("fn{main,{n},if{eq{n,0},p0_zero{0},p0_zero{1}}}");
    validate_cfg_for_test(program.transport()).unwrap();
    let missing = PrivateValueId(u32::MAX);
    for (kind, reason) in [
        (0, "private return value missing"),
        (1, "private branch condition missing"),
        (2, "private jump value missing"),
    ] {
        let mut raw = program.transport().clone();
        let function = raw
            .functions
            .values_mut()
            .find(|f| f.blocks.len() > 1)
            .unwrap();
        let join = function
            .blocks
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, b)| b.parameter.is_some())
            .map(|(i, _)| i as u32)
            .unwrap();
        let return_block = function
            .blocks
            .iter()
            .position(|b| matches!(b.terminator, Some(T::Return(_))))
            .unwrap();
        function.blocks[return_block].terminator = Some(match kind {
            0 => T::Return(missing),
            1 => T::Branch {
                condition: missing,
                then_block: 0,
                else_block: 0,
            },
            _ => T::Jump {
                target: join,
                value: missing,
            },
        });
        // Direct structural validator, not the owning carrier's equality gate.
        let checked = std::panic::catch_unwind(|| validate_cfg_for_test(&raw));
        let error = checked.expect("raw terminator must not panic").unwrap_err();
        assert_eq!(error.to_string(), reason);
    }
}

#[test]
fn private_cfg_direct_check_binds_entry_and_join_origins() {
    use super::transport::{PrivateValueOrigin, validate_cfg_for_test};
    let program = transport("fn{main,{n},if{eq{n,0},p0_zero{0},p0_zero{1}}}");
    let mut raw = program.transport().clone();
    let function = raw.functions.values_mut().next().unwrap();
    function.values[function.entry.0 as usize].origin = PrivateValueOrigin::Join(0);
    assert_eq!(
        validate_cfg_for_test(&raw).unwrap_err().to_string(),
        "private entry origin or semantic type changed"
    );
    let mut raw = program.transport().clone();
    let function = raw
        .functions
        .values_mut()
        .find(|f| f.blocks.len() > 1)
        .unwrap();
    let join = function
        .blocks
        .iter()
        .skip(1)
        .find_map(|b| b.parameter)
        .unwrap();
    function.values[join.0 as usize].origin = PrivateValueOrigin::Parameter;
    assert_eq!(
        validate_cfg_for_test(&raw).unwrap_err().to_string(),
        "private block parameter origin changed"
    );
}
fn executable_lir(source: &str) -> crate::lir::module::LirModule {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            context("r13"),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .unwrap()
}

fn executable_fund_setup(
    interpreter: &crate::lir::interpreter::Interpreter<'_>,
    entry: crate::lir::ids::LirFunctionId,
    mut profile: crate::lir::types::P0S1Profile,
) -> crate::lir::types::P0S1Profile {
    let Ok(store) = crate::lir::types::P0S1Profile::setup_request(profile.root_records) else {
        // Preserve invalid-root admission as the control's intended refusal.
        return profile;
    };
    let complete = interpreter
        .p0_s1_setup_request(entry, profile.root_records)
        .unwrap();
    profile.setup_request_bytes = profile
        .setup_request_bytes
        .checked_add(complete - store)
        .unwrap();
    profile
}

fn executable_entry<'a>(
    module: &'a crate::lir::module::LirModule,
    limits: crate::lir::interpreter::InterpreterLimits,
) -> (
    crate::lir::interpreter::Interpreter<'a>,
    crate::lir::ids::LirFunctionId,
    crate::lir::interpreter::RuntimeValue,
) {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let mut interpreter = Interpreter::validate_with_limits(module, limits).unwrap();
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            executable_fund_setup(
                &interpreter,
                initializer,
                crate::lir::types::P0S1Profile::single(0).unwrap(),
            ),
        )
        .unwrap();
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        panic!("source root did not initialize a complete callable");
    };
    (interpreter, *entry, environment.clone())
}

fn executable_run(source: &str, n: i64, expected: &[i64], roots: u32) {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir(source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let profile = P0S1Profile {
        root_records: roots,
        setup_request_bytes: P0S1Profile::setup_request(roots).unwrap(),
        payload_request_bytes: 128 * u64::from(roots),
        initialization_words: 16 * u64::from(roots),
        terminal_records: roots,
    };
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(n)],
            executable_fund_setup(&interpreter, entry, profile),
        )
        .unwrap();
    assert_eq!(
        values
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect::<Vec<_>>(),
        expected
    );
    let receipt = interpreter.p0_s1_receipt().unwrap();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (roots, roots, 0)
    );
    // Whole-field and other source cases retain every shared closure receipt.
    executable_closed(receipt, roots);
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn private_executable_length_drop_uses_existing_interpreter() {
    for n in [0, 1, 4, 5] {
        executable_run(LENGTH, n, &[n], 1);
    }
}

#[test]
fn private_executable_whole_right_pair_retains_left_owner() {
    executable_run(PAIR, 5, &[11, 13], 1);
}

#[test]
fn private_executable_take_right_transfers_once() {
    executable_run(TAKE, 5, &[37], 1);
}

#[test]
fn private_executable_take_left_transfers_once() {
    executable_run(
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_take{{b,11},0}},37},1}}}",
        5,
        &[37],
        1,
    );
}

#[test]
fn private_executable_unit_left_and_right_preserve_effects() {
    for source in [
        "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},37},1}}",
        "fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}",
    ] {
        executable_run(source, 5, &[37], 1);
    }
}

#[test]
fn private_executable_empty_whole_fields_preserve_two_allocations() {
    for field in [0, 1] {
        let source =
            "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{sub{n,1}}}},FIELD}}"
                .replace("FIELD", &field.to_string());
        executable_run(&source, 5, &[], 2);
    }
}

#[test]
fn private_executable_selected_loan_ends_before_original_drop() {
    executable_run(
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{p0_field{{b,37},0}},p0_drop{b}},0}}}",
        5,
        &[5],
        1,
    );
}

#[test]
fn private_executable_scalar_captures_reach_real_body_loads() {
    executable_run(
        "fn{main,{n},f{n,11,13}}\nfn{f,{a,b,c},p0_field{{sub{mul{a,3},sub{mul{b,2},c}},p0_drop{p0_zero{a}}},0}}",
        5,
        &[6],
        1,
    );
}

#[test]
fn private_executable_refusal_cleans_prior_owner_and_rc_closures() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let source = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{0,1}}},p0_field{{p0_drop{b},37},1}},1}}}";
    let module = executable_lir(source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let error = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        )
        .unwrap_err();
    assert!(error.contains("P0-S1 status"), "{error}");
    let receipt = interpreter.p0_s1_receipt().unwrap();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (1, 1, 0)
    );
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn private_executable_exact_and_one_short_profiles_close() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir(LENGTH);
    let exact = P0S1Profile::single(5).unwrap();
    for (profile, succeeds) in [
        (exact, true),
        (
            P0S1Profile {
                payload_request_bytes: exact.payload_request_bytes - 1,
                ..exact
            },
            false,
        ),
        (
            P0S1Profile {
                initialization_words: exact.initialization_words - 1,
                ..exact
            },
            false,
        ),
    ] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        assert_eq!(
            interpreter
                .execute_with_p0_s1_profile(
                    entry,
                    &[environment.clone(), RuntimeValue::I64(5)],
                    executable_fund_setup(&interpreter, entry, profile)
                )
                .is_ok(),
            succeeds
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(receipt.published_roots, receipt.released_roots);
        assert_eq!(receipt.live_roots, 0);
        interpreter.release_root(&environment).unwrap();
        interpreter.finish().unwrap();
    }
}

#[test]
fn private_executable_root_quota_does_not_recycle() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let source = "fn{main,{n},add{clean{n},clean{sub{n,1}}}}\nfn{clean,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}";
    let module = executable_lir(source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    assert!(
        interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap())
            )
            .is_err()
    );
    let receipt = interpreter.p0_s1_receipt().unwrap();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (1, 1, 0)
    );
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn private_executable_step_refusals_use_exact_pre_execution_cleanup() {
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir(LENGTH);
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let mut saw_live_cut = false;
    let mut saw_success = false;
    for fuel in 1..=256 {
        let mut interpreter = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_call_depth: 1024,
                max_steps: fuel,
            },
        )
        .unwrap();
        let initialized = match interpreter.initialize_p0_s1_root(
            initializer,
            executable_fund_setup(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
        ) {
            Ok(values) => values,
            Err(_) => {
                interpreter.finish().unwrap();
                continue;
            }
        };
        let [
            RuntimeValue::Function(entry),
            environment @ RuntimeValue::Environment(_),
        ] = initialized.as_slice()
        else {
            panic!();
        };
        let result = interpreter.execute_with_p0_s1_profile(
            *entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, *entry, P0S1Profile::single(5).unwrap()),
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(receipt.published_roots, receipt.released_roots);
        assert_eq!(receipt.live_roots, 0);
        saw_live_cut |= result.is_err() && receipt.published_roots != 0;
        saw_success |= result.is_ok();
        interpreter.release_root(environment).unwrap();
        interpreter.finish().unwrap();
        if saw_success {
            break;
        }
    }
    assert!(saw_live_cut && saw_success);
}

#[test]
fn private_executable_depth_refusal_precedes_consuming_call_commit() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module =
        executable_lir("fn{main,{n},let{b,p0_zero{n},d{b}}}\nfn{d,{b},e{b}}\nfn{e,{b},p0_drop{b}}");
    let mut saw_live_precommit_refusal = false;
    let mut saw_success = false;
    for depth in 1..=8 {
        let (mut interpreter, entry, environment) = executable_entry(
            &module,
            InterpreterLimits {
                max_call_depth: depth,
                ..InterpreterLimits::default()
            },
        );
        let result = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(receipt.published_roots, receipt.released_roots);
        assert_eq!(receipt.live_roots, 0);
        executable_closed(receipt, receipt.published_roots);
        if receipt.published_roots == 1 {
            // This n5 source has one successful nonempty backing at its live
            // precommit edge, independently of the numerical depth chosen.
            assert_eq!(
                (receipt.backing_allocations, receipt.backing_deallocations),
                (1, 1)
            );
        }
        if let Err(error) = &result {
            assert!(error.contains("InterpreterRecursionLimit"), "{error}");
            saw_live_precommit_refusal |= receipt.published_roots == 1;
        } else {
            saw_success = true;
        }
        interpreter.release_root(&environment).unwrap();
        interpreter.finish().unwrap();
    }
    assert!(saw_live_precommit_refusal && saw_success);

    // Same source/input/depth as the retained native depth predicate; keep
    // this within the existing control rather than adding another selection.
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) = executable_entry(
        &module,
        InterpreterLimits {
            max_call_depth: 1,
            ..InterpreterLimits::default()
        },
    );
    let profile = executable_fund_setup(&interpreter, entry, P0S1Profile::single(4).unwrap());
    let error = interpreter
        .execute_with_p0_s1_profile(entry, &[environment.clone(), RuntimeValue::I64(4)], profile)
        .unwrap_err();
    assert!(error.contains("InterpreterRecursionLimit"), "{error}");
    let receipt = interpreter.p0_s1_receipt().unwrap();
    executable_closed(receipt, 1);
    assert_eq!(
        (receipt.backing_allocations, receipt.backing_deallocations),
        (1, 1)
    );
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_source_replay_refuses_body_and_origin_tampering() {
    use crate::lir::inst::Instruction;
    use crate::lir::validator::LirValidator;
    for mutation in 0..5 {
        let mut module = executable_lir(LENGTH);
        match mutation {
            0 => module.private_p0_s1 = None,
            1 => {
                module.functions.values_mut().next().unwrap().origin =
                    crate::lir::function::FunctionOrigin::RuntimeShim
            }
            2 => {
                let instruction = module
                    .functions
                    .values_mut()
                    .flat_map(|f| f.instructions.values_mut())
                    .find(|i| matches!(i.operation, Instruction::P0S1 { .. }))
                    .unwrap();
                instruction.operation = Instruction::IConst { value: 773 };
            }
            3 => {
                let value = module
                    .functions
                    .values_mut()
                    .flat_map(|f| f.values.values_mut())
                    .find(|v| {
                        matches!(
                            v.ownership,
                            crate::lir::function::ValueOwnership::Owned { .. }
                        )
                    })
                    .unwrap();
                value.ownership_atom = None.into();
            }
            _ => module.selected_target = SelectedTarget::bootstrap_host(),
        }
        assert!(LirValidator::validate(&module).is_err());
    }
}

#[test]
fn private_executable_source_replay_refuses_callable_and_capture_tampering() {
    use crate::lir::validator::LirValidator;
    for mutation in 0..4 {
        let mut module = executable_lir(LENGTH);
        match mutation {
            0 => module
                .abi_signatures
                .values_mut()
                .next()
                .unwrap()
                .returns
                .clear(),
            1 => {
                module
                    .closure_planning
                    .layouts
                    .values_mut()
                    .next()
                    .unwrap()
                    .payload_alignment = 2
            }
            2 => module.entry_point = None,
            _ => {
                module.closure_planning.drop_plan_by_layout
                    [crate::lir::ids::ClosureLayoutId::from_u32(0)] =
                    Some(crate::lir::ids::DropPlanId::from_u32(0));
            }
        }
        assert!(LirValidator::validate(&module).is_err());
    }
}

#[test]
fn private_executable_native_storage_boundary_remains_closed() {
    let module = executable_lir(LENGTH);
    let target = module.selected_target.clone();
    let validated = crate::lir::validated::OwnershipValidatedLirModule::validate(module).unwrap();
    let error = crate::compiler::storage_legalizer::legalize_storage(validated, &target)
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("no S1b backend storage authority")
    );
}

#[test]
fn private_executable_cfg_and_c1_refuse_before_publication() {
    for (index, source) in [
        "fn{main,{n},if{eq{n,0},p0_drop{p0_zero{n}},p0_drop{p0_zero{sub{n,1}}}}}",
        "fn{main,{n},let{b,p0_zero{n},let{x,p0_length{b},p0_field{{x,p0_drop{b}},0}}}}",
    ]
    .into_iter()
    .enumerate()
    {
        let file = SourceFile::new(source);
        let error = Linker::new()
            .link_p0_s1_executable_lir_for_target(
                file.path(),
                context("r13-refusal"),
                SelectedTarget::bootstrap_host()
                    .with_private_p0_s1_runtime()
                    .unwrap(),
                super::sequence_ownership::PrivateSequenceAnalysisLimits {
                    path_states: 16_384,
                    steps: 65_536,
                },
            )
            .err()
            .expect("store-in-arms and C1 remain refused");
        if index == 0 {
            assert_eq!(
                error.to_string(),
                "private executable CFG ownership joins/stack frame plans remain unfinished"
            );
        }
    }
}

#[test]
fn private_executable_whole_left_pair_retains_right_owner() {
    executable_run(
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{{{11,13},b},0},p0_drop{b}},0}}}",
        5,
        &[11, 13],
        1,
    );
}

#[test]
fn private_executable_owner_result_has_no_scalar_profile_export() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir("fn{main,{n},p0_zero{n}}");
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let error = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        )
        .unwrap_err();
    assert!(error.contains("scalar results"), "{error}");
    assert!(interpreter.p0_s1_receipt().is_none());
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn private_executable_missing_profile_closes_rc_acquisitions() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let error = interpreter
        .execute(entry, &[environment.clone(), RuntimeValue::I64(5)])
        .unwrap_err();
    assert!(error.contains("profile was not selected"), "{error}");
    assert!(interpreter.p0_s1_receipt().is_none());
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn private_executable_overlapping_owner_refuses_source_admission() {
    let file = SourceFile::new("fn{main,{n},let{b,p0_zero{n},p0_drop{p0_take{{b,b},0}}}}");
    let result = Linker::new().link_p0_s1_executable_lir_for_target(
        file.path(),
        context("r13-overlap"),
        SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime()
            .unwrap(),
        super::sequence_ownership::PrivateSequenceAnalysisLimits {
            path_states: 16_384,
            steps: 65_536,
        },
    );
    assert!(result.is_err());
}

fn executable_closed(receipt: crate::lir::types::P0S1Receipt, roots: u32) {
    assert_eq!(receipt.published_roots, roots);
    assert_eq!(receipt.released_roots, roots);
    assert_eq!(receipt.live_roots, 0);
    assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
    assert_eq!(
        receipt.metadata_request_bytes,
        receipt.metadata_released_bytes
    );
    assert!(receipt.metadata_request_bytes > 0);
}

fn executable_finish(
    interpreter: &mut crate::lir::interpreter::Interpreter<'_>,
    environment: &crate::lir::interpreter::RuntimeValue,
) {
    interpreter.release_root(environment).unwrap();
    let summary = interpreter.finish().unwrap();
    assert_eq!(summary.live_heap_objects, 0);
    assert_eq!(summary.live_root_tokens, 0);
    assert_eq!(summary.total_allocations, summary.total_destructions);
    for environment in interpreter.heap.environments.values() {
        if environment.storage == crate::lir::interpreter::EnvironmentStorage::RcHeap {
            assert!(!environment.alive);
            assert_eq!(environment.captures.capacity(), 0);
        }
    }
}

const EXECUTABLE_TWO_ROOTS: &str =
    "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{sub{n,1}}}},0}}";

fn executable_two_root_profile() -> crate::lir::types::P0S1Profile {
    use crate::lir::types::P0S1Profile;
    P0S1Profile {
        root_records: 2,
        setup_request_bytes: P0S1Profile::setup_request(2).unwrap(),
        payload_request_bytes: 72,
        initialization_words: 9,
        terminal_records: 2,
    }
}

#[test]
fn private_executable_two_roots_initialize_seventy_two_real_bytes() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    let module = executable_lir(EXECUTABLE_TWO_ROOTS);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let result = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
        )
        .unwrap();
    assert!(result.is_empty());
    let receipt = interpreter.p0_s1_receipt().unwrap();
    executable_closed(receipt, 2);
    assert_eq!(
        (receipt.backing_allocations, receipt.initialized_bytes),
        (2, 72)
    );
    assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 9);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_each_profile_operand_reaches_its_own_refusal() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Failure as F, P0S1Profile};
    let module = executable_lir(EXECUTABLE_TWO_ROOTS);
    // SETUP_ORACLE.md: cfg(test), GNU 1.96.1 x86_64, initialized root.
    // 288 sequence metadata/inline + 56 environments + 64 events +
    // 32 static-map slots + 0 new captures + 8 root-token bytes = 448.
    let exact = P0S1Profile {
        root_records: 2,
        setup_request_bytes: 448,
        payload_request_bytes: 72,
        initialization_words: 9,
        terminal_records: 2,
    };
    let cases = [
        (
            P0S1Profile {
                setup_request_bytes: exact.setup_request_bytes - 1,
                ..exact
            },
            F::SetupBudget,
            None,
        ),
        (
            P0S1Profile {
                terminal_records: 1,
                ..exact
            },
            F::TerminalBudget,
            None,
        ),
        (
            P0S1Profile {
                payload_request_bytes: 71,
                ..exact
            },
            F::PayloadBudget,
            Some(1),
        ),
        (
            P0S1Profile {
                initialization_words: 8,
                ..exact
            },
            F::InitializationBudget,
            Some(1),
        ),
        // Other reserves remain funded for two roots. Only the record quota is one.
        (
            P0S1Profile {
                root_records: 1,
                ..exact
            },
            F::RootBudget,
            Some(1),
        ),
    ];
    for (profile, failure, roots) in cases {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let source = module.private_p0_s1.as_ref().unwrap();
        let bound = source.interpreter_bound(entry).unwrap();
        assert_eq!((bound.environments, bound.capture_values), (0, 0));
        assert_eq!(source.environment_plan_slots().unwrap(), 1);
        let state = interpreter.p0_s1_entry_state_for_test();
        assert_eq!((state.3, state.4, state.5), (1, 1, 1));
        assert_eq!(interpreter.ownership_summary().live_heap_objects, 1);
        assert_eq!(interpreter.p0_s1_setup_request(entry, 2).unwrap(), 448);
        assert_eq!(interpreter.p0_s1_setup_request(entry, 1).unwrap(), 416);
        let before = interpreter.ownership_summary();
        let error = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                profile,
            )
            .unwrap_err();
        assert!(error.ends_with(&failure.to_string()), "{error}");
        if failure == F::SetupBudget {
            assert_eq!(error, F::SetupBudget.to_string());
            assert_eq!(interpreter.p0_s1_entry_state_for_test(), state);
        }
        if let Some(roots) = roots {
            let receipt = interpreter.p0_s1_receipt().unwrap();
            executable_closed(receipt, roots);
            assert_eq!(
                (receipt.backing_allocations, receipt.initialized_bytes),
                (1, 40)
            );
            assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 5);
        } else {
            assert!(interpreter.p0_s1_receipt().is_none());
            assert_eq!(interpreter.ownership_summary(), before);
        }
        executable_finish(&mut interpreter, &environment);
    }
    // The exactly funded positive is mandatory: a prior admission failure cannot
    // make the one-short negatives appear to exercise their owning operands.
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    assert_eq!(interpreter.p0_s1_setup_request(entry, 2).unwrap(), 448);
    assert!(
        interpreter
            .execute_with_p0_s1_profile(entry, &[environment.clone(), RuntimeValue::I64(5)], exact,)
            .unwrap()
            .is_empty()
    );
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 2);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_null_backing_fault_publishes_no_owner() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure, P0S1Profile};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let error = interpreter
        .execute_with_p0_s1_allocation_fault_for_test(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
            P0S1AllocationFault::NullBacking { constructor: 0 },
        )
        .unwrap_err();
    assert_eq!(
        error,
        format!(
            "P0-S1 status {}: {}",
            P0S1Failure::Allocation.status(),
            P0S1Failure::Allocation
        )
    );
    let receipt = interpreter.p0_s1_receipt().unwrap();
    executable_closed(receipt, 0);
    assert_eq!(
        (receipt.backing_allocations, receipt.initialized_bytes),
        (0, 0)
    );
    assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 0);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_prepublication_allocation_fault_releases_backing_once() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure, P0S1Profile};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let error = interpreter
        .execute_with_p0_s1_allocation_fault_for_test(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
            P0S1AllocationFault::AfterAllocation { constructor: 0 },
        )
        .unwrap_err();
    assert_eq!(
        error,
        format!(
            "P0-S1 status {}: {}",
            P0S1Failure::Allocation.status(),
            P0S1Failure::Allocation
        )
    );
    let receipt = interpreter.p0_s1_receipt().unwrap();
    executable_closed(receipt, 0);
    assert_eq!(
        (
            receipt.backing_allocations,
            receipt.backing_deallocations,
            receipt.initialized_bytes
        ),
        (1, 1, 40)
    );
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_second_allocation_fault_closes_prior_live_owner() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure};
    let source = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{n,1}}},p0_field{{p0_drop{b},37},1}},1}}}";
    let module = executable_lir(source);
    for (fault, allocations, initialized) in [
        (P0S1AllocationFault::NullBacking { constructor: 1 }, 1, 40),
        (
            P0S1AllocationFault::AfterAllocation { constructor: 1 },
            2,
            72,
        ),
    ] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let error = interpreter
            .execute_with_p0_s1_allocation_fault_for_test(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
                fault,
            )
            .unwrap_err();
        assert_eq!(
            error,
            format!(
                "P0-S1 status {}: {}",
                P0S1Failure::Allocation.status(),
                P0S1Failure::Allocation
            )
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 1);
        assert_eq!(
            (receipt.backing_allocations, receipt.initialized_bytes),
            (allocations, initialized)
        );
        executable_finish(&mut interpreter, &environment);
    }
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(37)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 2);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_allocation_fault_refusal_cannot_arm_next_invocation() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure, P0S1Profile};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let exact = P0S1Profile::single(5).unwrap();
    let error = interpreter
        .execute_with_p0_s1_allocation_fault_for_test(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(
                &interpreter,
                entry,
                P0S1Profile {
                    terminal_records: 0,
                    ..exact
                },
            ),
            P0S1AllocationFault::AfterAllocation { constructor: 0 },
        )
        .unwrap_err();
    assert_eq!(error, P0S1Failure::TerminalBudget.to_string());
    assert!(interpreter.p0_s1_receipt().is_none());
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, exact),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_wrong_helper_context_refuses_before_store_setup() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let source = format!("{LENGTH}\n{}", LENGTH.replacen("main", "other", 1));
    let module = executable_lir(&source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let second = module.private_p0_s1.as_ref().unwrap().roots()[1];
    let initialized = interpreter
        .initialize_p0_s1_root(
            second,
            executable_fund_setup(&interpreter, second, P0S1Profile::single(0).unwrap()),
        )
        .unwrap();
    let [
        RuntimeValue::Function(other),
        other_environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        panic!();
    };
    assert_ne!(entry, *other);
    let before = interpreter.ownership_summary();
    let error = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[other_environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        )
        .unwrap_err();
    assert_eq!(
        error,
        "P0-S1 helper context is not the exact borrowed callable prefix"
    );
    assert!(interpreter.p0_s1_receipt().is_none());
    assert_eq!(interpreter.ownership_summary(), before);
    interpreter.release_root(other_environment).unwrap();
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_complete_whole_range_tamper_refuses_before_interpreter() {
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::Interpreter;
    for mutation in 0..3 {
        let mut module = executable_lir(PAIR);
        let (function, instruction) = module
            .functions
            .iter()
            .find_map(|(id, function)| {
                function
                    .instructions
                    .iter()
                    .find_map(|(instruction, data)| {
                        matches!(data.operation, Instruction::P0Project { .. })
                            .then_some((id, instruction))
                    })
            })
            .unwrap();
        let Instruction::P0Project {
            schema,
            source,
            field,
            ..
        } = module.functions[function].instructions[instruction]
            .operation
            .clone()
        else {
            panic!();
        };
        match mutation {
            0 => {
                let mut table = module.representations.to_builder();
                let aggregate = table.entries[schema].aggregate.as_mut().unwrap();
                aggregate.logical_field_ranges.as_mut().unwrap()[field as usize].end += 1;
                // Physical range refusal may precede Interpreter admission.
                match table.freeze() {
                    Ok(representations) => module.representations = representations,
                    Err(error) => {
                        assert!(matches!(error,
                            crate::compiler::target_layout::LayoutError::InvalidAggregateLayout(ref message)
                            if message.ends_with("logical field range differs from its complete components")));
                        continue;
                    }
                }
            }
            1 => {
                module.functions[function].ownership_provenance.bundles[source]
                    .field_atoms
                    .clear();
            }
            _ => {
                let Instruction::P0Project { field, .. } =
                    &mut module.functions[function].instructions[instruction].operation
                else {
                    panic!();
                };
                *field ^= 1;
            }
        }
        let error = Interpreter::validate(&module)
            .err()
            .expect("tampered whole source must not execute");
        assert!(error.contains("private executable"), "{error}");
    }
}

#[test]
fn private_executable_private_runtime_identity_is_consumed_at_interpreter_admission() {
    use crate::lir::interpreter::Interpreter;
    let mut module = executable_lir(LENGTH);
    assert!(
        module
            .selected_target
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION,)
    );
    module.selected_target = SelectedTarget::bootstrap_host();
    let error = Interpreter::validate(&module)
        .err()
        .expect("baseline runtime cannot admit private source");
    // Full retained-source replay refuses before the later logical ABI guard.
    assert_eq!(
        error,
        "LIR validation failed before interpretation: private runtime consumer target differs from complete retained v2/native identity"
    );
}

#[test]
fn private_executable_instruction_cuts_close_actual_backing_and_rc_contexts() {
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    let module = executable_lir(EXECUTABLE_TWO_ROOTS);
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let mut saw_live_cut = false;
    let mut saw_success = false;
    for steps in 1..=256 {
        let mut interpreter = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_steps: steps,
                ..InterpreterLimits::default()
            },
        )
        .unwrap();
        let initialized = match interpreter.initialize_p0_s1_root(
            initializer,
            executable_fund_setup(
                &interpreter,
                initializer,
                crate::lir::types::P0S1Profile::single(0).unwrap(),
            ),
        ) {
            Ok(values) => values,
            Err(error) => {
                assert!(error.starts_with("InterpreterStepLimit:"), "{error}");
                let summary = interpreter.finish().unwrap();
                assert_eq!(summary.total_allocations, summary.total_destructions);
                continue;
            }
        };
        let [
            RuntimeValue::Function(entry),
            environment @ RuntimeValue::Environment(_),
        ] = initialized.as_slice()
        else {
            panic!();
        };
        let result = interpreter.execute_with_p0_s1_profile(
            *entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, *entry, executable_two_root_profile()),
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, receipt.published_roots);
        if let Err(error) = &result {
            assert!(error.starts_with("InterpreterStepLimit:"), "{error}");
            saw_live_cut |= receipt.published_roots > 0;
        } else {
            assert!(result.unwrap().is_empty());
            assert_eq!(
                (receipt.published_roots, receipt.initialized_bytes),
                (2, 72)
            );
            saw_success = true;
        }
        executable_finish(&mut interpreter, environment);
        if saw_success {
            break;
        }
    }
    assert!(saw_live_cut && saw_success);
    assert_eq!(
        InterpreterLimits::default(),
        InterpreterLimits {
            max_call_depth: 1024,
            max_steps: 1_000_000
        }
    );
}

#[test]
fn private_executable_late_invalid_bounds_has_no_successful_result() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Failure, P0S1Profile};
    let source = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{0,1}}},p0_field{{p0_drop{b},37},1}},1}}}";
    let module = executable_lir(source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let error = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        )
        .unwrap_err();
    assert_eq!(
        error,
        format!(
            "P0-S1 status {}: {}",
            P0S1Failure::InvalidLength.status(),
            P0S1Failure::InvalidLength
        )
    );
    let receipt = interpreter.p0_s1_receipt().unwrap();
    executable_closed(receipt, 1);
    assert_eq!(
        (receipt.backing_allocations, receipt.initialized_bytes),
        (1, 40)
    );
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_sequence_and_callable_context_release_domains_are_distinct() {
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Operation, P0S1Profile};
    let module = executable_lir(LENGTH);
    let mut owning_uses = 0;
    for function in module.functions.values() {
        for instruction in function.instructions.values() {
            if let Instruction::P0S1 { operation, input } = instruction.operation {
                if matches!(operation, P0S1Operation::Length | P0S1Operation::Drop) {
                    let value = &function.values[input];
                    assert!(
                        module.representations.entries[value.representation]
                            .kind
                            .is_p0_i64_sequence()
                    );
                    owning_uses += 1;
                }
            }
        }
    }
    assert!(owning_uses >= 2);
    for n in [0, 5] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let RuntimeValue::Environment(context) = &environment else {
            panic!();
        };
        let context = *context;
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                executable_fund_setup(&interpreter, entry, P0S1Profile::single(n).unwrap()),
            )
            .unwrap();
        assert_eq!(values.as_slice(), &[RuntimeValue::I64(n)]);
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 1);
        assert_eq!(receipt.backing_allocations, u32::from(n != 0));
        assert!(interpreter.heap.environments[context].alive);
        assert_eq!(interpreter.ownership_summary().live_root_tokens, 1);
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_metadata_null_result_never_enters_program() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure, P0S1MetadataAllocationTrace};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let events = interpreter.ownership_events.len();
    let summary = interpreter.ownership_summary();
    let error = interpreter
        .execute_with_p0_s1_allocation_fault_for_test(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
            P0S1AllocationFault::NullMetadata,
        )
        .unwrap_err();
    assert_eq!(error, P0S1Failure::Allocation.to_string());
    assert!(interpreter.p0_s1_receipt().is_none());
    assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 0);
    assert_eq!(interpreter.ownership_events.len(), events);
    assert_eq!(interpreter.ownership_summary(), summary);
    assert!(interpreter.is_live_root(&environment));
    // repr(C): 8-byte pointer, two 8-byte usize lanes and bool/padding = 32.
    // This independently expected GNU x86_64 arena request is two records.
    assert_eq!(
        interpreter.p0_s1_metadata_allocation_trace_for_test(),
        P0S1MetadataAllocationTrace {
            allocator_boundary_calls: 1,
            requested_bytes: 64,
            ..Default::default()
        }
    );
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    assert_eq!(
        interpreter.p0_s1_receipt().unwrap().metadata_request_bytes,
        64
    );
    assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 5);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_metadata_postallocation_failure_releases_before_entry() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure, P0S1MetadataAllocationTrace};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let events = interpreter.ownership_events.len();
    let summary = interpreter.ownership_summary();
    let error = interpreter
        .execute_with_p0_s1_allocation_fault_for_test(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
            P0S1AllocationFault::AfterMetadataAllocation,
        )
        .unwrap_err();
    assert_eq!(error, P0S1Failure::Allocation.to_string());
    assert!(interpreter.p0_s1_receipt().is_none());
    assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 0);
    assert_eq!(interpreter.ownership_events.len(), events);
    assert_eq!(interpreter.ownership_summary(), summary);
    assert!(interpreter.is_live_root(&environment));
    assert_eq!(
        interpreter.p0_s1_metadata_allocation_trace_for_test(),
        P0S1MetadataAllocationTrace {
            allocator_boundary_calls: 1,
            non_null_acquisitions: 1,
            deallocations_before_store: 1,
            requested_bytes: 64,
            acquired_bytes: 64,
            released_bytes_before_store: 64,
            store_returned: false,
        }
    );
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    assert_eq!(
        interpreter.p0_s1_receipt().unwrap().metadata_request_bytes,
        64
    );
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_metadata_fault_respects_preallocation_guards() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{
        P0S1AllocationFault, P0S1Failure as F, P0S1MetadataAllocationTrace, P0S1Profile,
    };
    let module = executable_lir(LENGTH);
    // SETUP_ORACLE.md freezes both the cfg(test) inline layout and source counts.
    // 256 sequence metadata/inline + 112 environments + 128 events +
    // 32 static-map slots + 32 new captures + 8 root-token bytes = 568.
    let exact = P0S1Profile {
        root_records: 1,
        setup_request_bytes: 568,
        payload_request_bytes: 40,
        initialization_words: 5,
        terminal_records: 1,
    };
    use crate::lir::interpreter::{EnvironmentHandle, EnvironmentObject, OwnershipEvent};
    use crate::lir::types::{P0S1Receipt, P0S1Store};
    use std::mem::size_of;
    assert_eq!(
        (
            size_of::<Option<P0S1Store>>(),
            size_of::<P0S1Profile>(),
            size_of::<P0S1Receipt>(),
            size_of::<EnvironmentObject>(),
            size_of::<OwnershipEvent>(),
            size_of::<Option<EnvironmentHandle>>(),
            size_of::<RuntimeValue>(),
            size_of::<EnvironmentHandle>(),
        ),
        (136, 32, 48, 56, 16, 8, 16, 4)
    );
    assert_eq!(P0S1Profile::setup_request(1).unwrap(), 256);
    assert_eq!(P0S1Profile::setup_request(2).unwrap(), 288);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let source = module.private_p0_s1.as_ref().unwrap();
    let bound = source.interpreter_bound(entry).unwrap();
    assert_eq!((bound.environments, bound.capture_values), (1, 2));
    assert_eq!(source.environment_plan_slots().unwrap(), 2);
    let state = interpreter.p0_s1_entry_state_for_test();
    assert_eq!((state.3, state.4, state.5), (1, 1, 1));
    assert_eq!(interpreter.ownership_summary().live_heap_objects, 1);
    assert_eq!(interpreter.p0_s1_setup_request(entry, 1).unwrap(), 568);
    for (profile, failure) in [
        (
            P0S1Profile {
                root_records: 0,
                ..exact
            },
            F::RootBudget,
        ),
        (
            P0S1Profile {
                setup_request_bytes: exact.setup_request_bytes - 1,
                ..exact
            },
            F::SetupBudget,
        ),
        (
            P0S1Profile {
                terminal_records: 0,
                ..exact
            },
            F::TerminalBudget,
        ),
    ] {
        let events = interpreter.ownership_events.len();
        let error = interpreter
            .execute_with_p0_s1_allocation_fault_for_test(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                profile,
                P0S1AllocationFault::AfterMetadataAllocation,
            )
            .unwrap_err();
        assert_eq!(error, failure.to_string());
        assert_eq!(interpreter.p0_s1_entry_state_for_test(), state);
        assert!(interpreter.p0_s1_receipt().is_none());
        assert_eq!(interpreter.ownership_events.len(), events);
        assert!(interpreter.is_live_root(&environment));
        assert_eq!(
            interpreter.p0_s1_metadata_allocation_trace_for_test(),
            P0S1MetadataAllocationTrace::default()
        );
    }
    assert_eq!(interpreter.p0_s1_setup_request(entry, 1).unwrap(), 568);
    let values = interpreter
        .execute_with_p0_s1_profile(entry, &[environment.clone(), RuntimeValue::I64(5)], exact)
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_metadata_fault_preflight_disarms_without_allocation() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1MetadataAllocationTrace, P0S1Profile};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let events = interpreter.ownership_events.len();
    let error = interpreter
        .execute_with_p0_s1_allocation_fault_for_test(
            entry,
            &[environment.clone()],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
            P0S1AllocationFault::AfterMetadataAllocation,
        )
        .unwrap_err();
    assert_eq!(
        error,
        "P0-S1 invocation requires scalar results and exact parameter arity"
    );
    assert!(interpreter.p0_s1_receipt().is_none());
    assert_eq!(interpreter.ownership_events.len(), events);
    assert_eq!(
        interpreter.p0_s1_metadata_allocation_trace_for_test(),
        P0S1MetadataAllocationTrace::default()
    );
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_metadata_fault_is_scoped_to_one_invocation() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure, P0S1Profile};
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let profile = P0S1Profile::single(5).unwrap();
    let args = [environment.clone(), RuntimeValue::I64(5)];
    for invocation in 0..3 {
        if invocation == 1 {
            let events = interpreter.ownership_events.len();
            let error = interpreter
                .execute_with_p0_s1_allocation_fault_for_test(
                    entry,
                    &args,
                    executable_fund_setup(&interpreter, entry, profile),
                    P0S1AllocationFault::AfterMetadataAllocation,
                )
                .unwrap_err();
            assert_eq!(error, P0S1Failure::Allocation.to_string());
            assert!(interpreter.p0_s1_receipt().is_none());
            assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 0);
            assert_eq!(interpreter.ownership_events.len(), events);
            let trace = interpreter.p0_s1_metadata_allocation_trace_for_test();
            assert_eq!(
                (
                    trace.non_null_acquisitions,
                    trace.deallocations_before_store
                ),
                (1, 1)
            );
            assert_eq!(
                (trace.acquired_bytes, trace.released_bytes_before_store),
                (32, 32)
            );
            assert!(!trace.store_returned);
        } else {
            let values = interpreter
                .execute_with_p0_s1_profile(
                    entry,
                    &args,
                    executable_fund_setup(&interpreter, entry, profile),
                )
                .unwrap();
            assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
            executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
            assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 5);
            let trace = interpreter.p0_s1_metadata_allocation_trace_for_test();
            assert_eq!(
                (
                    trace.allocator_boundary_calls,
                    trace.non_null_acquisitions,
                    trace.deallocations_before_store
                ),
                (1, 1, 0)
            );
            assert_eq!((trace.requested_bytes, trace.acquired_bytes), (32, 32));
            assert!(trace.store_returned);
        }
        assert!(interpreter.is_live_root(&environment));
    }
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_invalid_lengths_refuse_before_backing() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Failure, P0S1Profile};
    let module = executable_lir(LENGTH);
    for (n, failure) in [
        (-1, P0S1Failure::InvalidLength),
        (i64::MAX, P0S1Failure::RequestOverflow),
    ] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let error = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
            )
            .unwrap_err();
        assert_eq!(
            error,
            format!("P0-S1 status {}: {}", failure.status(), failure)
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 0);
        assert_eq!(
            (receipt.backing_allocations, receipt.initialized_bytes),
            (0, 0)
        );
        assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 0);
        executable_finish(&mut interpreter, &environment);
    }
    executable_run(LENGTH, 5, &[5], 1);
}

#[test]
fn private_executable_empty_backing_still_consumes_root_quota() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Failure, P0S1Profile};
    let source = "fn{main,{n},p0_field{{p0_drop{p0_zero{sub{n,n}}},p0_drop{p0_zero{sub{n,n}}}},0}}";
    let module = executable_lir(source);
    let exact = P0S1Profile {
        payload_request_bytes: 0,
        initialization_words: 0,
        ..executable_two_root_profile()
    };
    for records in [1, 2] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let result = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(
                &interpreter,
                entry,
                P0S1Profile {
                    root_records: records,
                    ..exact
                },
            ),
        );
        if records == 1 {
            assert_eq!(
                result.unwrap_err(),
                format!(
                    "P0-S1 status {}: {}",
                    P0S1Failure::RootBudget.status(),
                    P0S1Failure::RootBudget
                )
            );
        } else {
            assert!(result.unwrap().is_empty());
        }
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, records);
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (0, 0, 0)
        );
        assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 0);
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_store_request_and_live_peak_are_distinct() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    let overlapping = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{n,1}}},p0_field{{p0_drop{b},37},1}},1}}}";
    for (source, expected, peak_payload, peak_arena_and_backing) in [
        (EXECUTABLE_TWO_ROOTS, &[][..], 40, 104),
        (overlapping, &[RuntimeValue::I64(37)][..], 72, 136),
    ] {
        let module = executable_lir(source);
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
            )
            .unwrap();
        assert_eq!(values.as_slice(), expected);
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 2);
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (2, 2, 72)
        );
        let trace = interpreter.p0_s1_store_allocation_trace_for_test().unwrap();
        assert_eq!(trace.metadata_request_bytes, 64);
        assert_eq!(trace.backing_boundary_calls, 2);
        assert_eq!(
            (trace.backing_requested_bytes, trace.backing_acquired_bytes),
            (72, 72)
        );
        assert_eq!(trace.live_payload_request_bytes, 0);
        assert_eq!(trace.peak_live_payload_request_bytes, peak_payload);
        assert_eq!(
            trace.arena_plus_backing_peak_request_bytes(),
            peak_arena_and_backing
        );
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_store_request_peak_includes_prepublication_acquisition() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1AllocationFault, P0S1Failure};
    let source = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{n,1}}},p0_field{{p0_drop{b},37},1}},1}}}";
    let module = executable_lir(source);
    for (fault, acquired, peak) in [
        (P0S1AllocationFault::NullBacking { constructor: 1 }, 40, 104),
        (
            P0S1AllocationFault::AfterAllocation { constructor: 1 },
            72,
            136,
        ),
    ] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let error = interpreter
            .execute_with_p0_s1_allocation_fault_for_test(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
                fault,
            )
            .unwrap_err();
        assert_eq!(
            error,
            format!(
                "P0-S1 status {}: {}",
                P0S1Failure::Allocation.status(),
                P0S1Failure::Allocation
            )
        );
        executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
        let trace = interpreter.p0_s1_store_allocation_trace_for_test().unwrap();
        assert_eq!(trace.metadata_request_bytes, 64);
        assert_eq!(trace.backing_boundary_calls, 2);
        assert_eq!(trace.backing_requested_bytes, 72);
        assert_eq!(trace.backing_acquired_bytes, acquired);
        assert_eq!(trace.live_payload_request_bytes, 0);
        assert_eq!(trace.arena_plus_backing_peak_request_bytes(), peak);
        executable_finish(&mut interpreter, &environment);
    }
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(37)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 2);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_first_source_root_binds_two_call_report_and_quota() {
    use crate::lir::function::FunctionOrigin;
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Failure, P0S1Profile};
    let source = "fn{main,{n},add{clean{n},clean{sub{n,1}}}}\nfn{clean,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}";
    let module = executable_lir(source);
    let roots = module.private_p0_s1.as_ref().unwrap().roots();
    assert_eq!(roots.len(), 2);
    assert_ne!(roots[0], roots[1]);
    let initializer = roots[0];
    assert!(
        module.functions[initializer]
            .abi_signature
            .params
            .is_empty()
    );
    for records in [1, 2] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        // The retained root ordinal and actual FunctionRef bind main, rather
        // than selecting clean's identical scalar ABI or recovering a name.
        assert!(module.functions[initializer].instructions.values().any(|i| {
            matches!(i.operation, Instruction::FunctionRef { function } if function == entry)
        }));
        assert!(matches!(
            module.functions[entry].origin,
            FunctionOrigin::PrivateP0S1(_)
        ));
        assert!(
            module.functions[entry]
                .instructions
                .values()
                .any(|i| { matches!(i.operation, Instruction::IAddChecked { .. }) })
        );
        assert!(
            module.functions[entry]
                .instructions
                .values()
                .any(|i| { matches!(i.operation, Instruction::ISubChecked { .. }) })
        );
        let result = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(
                &interpreter,
                entry,
                P0S1Profile {
                    root_records: records,
                    setup_request_bytes: P0S1Profile::setup_request(2).unwrap(),
                    payload_request_bytes: 80,
                    initialization_words: 10,
                    terminal_records: 2,
                },
            ),
        );
        if records == 1 {
            assert_eq!(
                result.unwrap_err(),
                format!(
                    "P0-S1 status {}: {}",
                    P0S1Failure::RootBudget.status(),
                    P0S1Failure::RootBudget
                )
            );
        } else {
            assert_eq!(result.unwrap().as_slice(), &[RuntimeValue::I64(9)]);
        }
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, records);
        assert_eq!(receipt.backing_allocations, records);
        assert_eq!(
            receipt.initialized_bytes,
            if records == 1 { 40 } else { 72 }
        );
        assert_eq!(
            interpreter.p0_s1_observed_zero_words_for_test(),
            if records == 1 { 5 } else { 9 }
        );
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_nominal_consumed_sequence_and_primitive_ssa() {
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Operation, P0S1Profile, ParameterOwnership};
    let module = executable_lir(LENGTH);
    assert!(module.functions.values().any(|f| {
        f.abi_signature.params.iter().any(|p| {
            module.representations.entries[p.representation]
                .kind
                .is_p0_i64_sequence()
                && p.ownership == ParameterOwnership::Consumed
        })
    }));
    for expected in [
        P0S1Operation::NewZero,
        P0S1Operation::Length,
        P0S1Operation::Drop,
    ] {
        assert!(module.functions.values().flat_map(|f| f.instructions.values()).any(|i| {
            matches!(i.operation, Instruction::P0S1 { operation, .. } if operation == expected)
        }));
    }
    crate::lir::validator::LirValidator::validate(&module).unwrap();
    for n in [0, 1, 4, 5] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                executable_fund_setup(&interpreter, entry, P0S1Profile::single(n).unwrap()),
            )
            .unwrap();
        assert_eq!(values.as_slice(), &[RuntimeValue::I64(n)]);
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 1);
        assert_eq!(receipt.backing_allocations, u32::from(n != 0));
        assert_eq!(receipt.initialized_bytes, (n as u64) * 8);
        assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), n as u64);
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_take_projection_ssa_and_scalar_report() {
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    for (source, expected_field) in [
        (TAKE, 1),
        (
            "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_take{{b,11},0}},37},1}}}",
            0,
        ),
    ] {
        let module = executable_lir(source);
        assert!(module.functions.values().any(|f| f.instructions.values().any(|i| {
            matches!(i.operation, Instruction::P0Project { field, owner: Some(_), .. } if field == expected_field)
        })));
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
            )
            .unwrap();
        assert_eq!(values.as_slice(), &[RuntimeValue::I64(37)]);
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 1);
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (1, 1, 40)
        );
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_selected_projection_borrow_ssa_and_drop_close() {
    use crate::lir::function::ValueOwnership;
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let source =
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{p0_field{{b,37},0}},p0_drop{b}},0}}}";
    let module = executable_lir(source);
    assert!(
        module
            .functions
            .values()
            .any(|f| f.instructions.values().any(|i| {
                matches!(
                    i.operation,
                    Instruction::P0Project {
                        field: 0,
                        owner: None,
                        ..
                    }
                ) && i
                    .results
                    .iter()
                    .any(|v| matches!(f.values[*v].ownership, ValueOwnership::Borrowed { .. }))
            }))
    );
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(4)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(4).unwrap()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(4)]);
    let receipt = interpreter.p0_s1_receipt().unwrap();
    executable_closed(receipt, 1);
    assert_eq!(
        (
            receipt.backing_allocations,
            receipt.backing_deallocations,
            receipt.initialized_bytes
        ),
        (1, 1, 32)
    );
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_zero_width_binary_schema_keeps_both_field_effects() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    for source in [
        "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{sub{n,1}}}},0}}",
        "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{sub{n,1}}}},1}}",
    ] {
        let module = executable_lir(source);
        assert!(module.representations.entries.values().any(|r| {
            r.aggregate.as_ref().is_some_and(|a| {
                a.fields.len() == 2
                    && a.logical_field_ranges
                        .as_ref()
                        .is_some_and(|ranges| ranges.as_slice() == [0..0, 0..0])
            })
        }));
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
            )
            .unwrap();
        assert!(values.is_empty());
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, 2);
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (2, 2, 72)
        );
        assert_eq!(interpreter.p0_s1_observed_zero_words_for_test(), 9);
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_projection_selector_owner_and_bundle_mutations_refuse() {
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{Interpreter, InterpreterLimits};
    let original = executable_lir(PAIR);
    crate::lir::validator::LirValidator::validate(&original).unwrap();
    for mutation in 0..3 {
        let mut module = executable_lir(PAIR);
        let instruction = module
            .functions
            .values_mut()
            .flat_map(|f| f.instructions.values_mut())
            .find(|i| {
                matches!(
                    i.operation,
                    Instruction::P0Project {
                        field: 1,
                        owner: None,
                        ..
                    }
                ) && i.results.len() == 2
            })
            .unwrap();
        let Instruction::P0Project {
            field,
            owner,
            values,
            ..
        } = &mut instruction.operation
        else {
            unreachable!();
        };
        match mutation {
            0 => *field = 0,
            1 => *owner = Some(values[0]),
            _ => {
                values.remove(0);
            }
        }
        // A genuinely produced valid module is changed at its actual selector,
        // owner or complete bundle, then both real admission consumers refuse.
        let error = crate::lir::validator::LirValidator::validate(&module).unwrap_err();
        assert!(
            format!("{error:#}").contains("private executable instruction changed"),
            "{error:#}"
        );
        let error = Interpreter::validate_with_limits(&module, InterpreterLimits::default())
            .err()
            .expect("mutated selector must refuse at owned source replay");
        assert!(
            error.contains("private executable instruction changed"),
            "{error}"
        );
    }
    executable_run(PAIR, 5, &[11, 13], 1);
}

#[test]
fn private_executable_missing_profile_preserves_caller_and_allows_next_profile() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir(LENGTH);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let RuntimeValue::Environment(context) = &environment else {
        panic!();
    };
    let context = *context;
    let before = interpreter.ownership_summary();
    let error = interpreter
        .execute(entry, &[environment.clone(), RuntimeValue::I64(4)])
        .unwrap_err();
    assert!(error.contains("profile was not selected"), "{error}");
    assert!(interpreter.p0_s1_receipt().is_none());
    let after = interpreter.ownership_summary();
    assert_eq!(after.live_heap_objects, before.live_heap_objects);
    assert_eq!(after.live_root_tokens, before.live_root_tokens);
    assert_eq!(
        after.total_allocations - before.total_allocations,
        after.total_destructions - before.total_destructions
    );
    assert!(interpreter.heap.environments[context].alive);
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(4)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(4).unwrap()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(4)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_late_length_refusal_and_same_source_success_close() {
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Failure;
    // At n=5 a real 40-byte owner exists before the second length is -1.
    // At n=1 the same source succeeds with lengths1 and3 and reports37.
    let source = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{4,n}}},p0_field{{p0_drop{b},37},1}},1}}}";
    let module = executable_lir(source);
    for (n, succeeds, roots, initialized_bytes) in [(5, false, 1, 40), (1, true, 2, 32)] {
        let (mut interpreter, entry, environment) =
            executable_entry(&module, InterpreterLimits::default());
        let result = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(n)],
            executable_fund_setup(&interpreter, entry, executable_two_root_profile()),
        );
        if succeeds {
            assert_eq!(result.unwrap().as_slice(), &[RuntimeValue::I64(37)]);
        } else {
            assert_eq!(
                result.unwrap_err(),
                format!(
                    "P0-S1 status {}: {}",
                    P0S1Failure::InvalidLength.status(),
                    P0S1Failure::InvalidLength
                )
            );
        }
        let receipt = interpreter.p0_s1_receipt().unwrap();
        executable_closed(receipt, roots);
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (roots, roots, initialized_bytes)
        );
        executable_finish(&mut interpreter, &environment);
    }
}

#[test]
fn private_executable_asymmetric_logical_range_freeze_refuses_three_mutations() {
    let module = executable_lir(PAIR);
    let schema = module
        .representations
        .entries
        .iter()
        .find_map(|(id, r)| {
            r.aggregate
                .as_ref()
                .is_some_and(|a| {
                    a.logical_field_ranges
                        .as_ref()
                        .is_some_and(|ranges| ranges.as_slice() == [0..1, 1..3])
                })
                .then_some(id)
        })
        .expect("genuine private pair must retain complete asymmetric field ranges");
    for mutation in 0..3 {
        let mut table = module.representations.to_builder();
        let ranges = table.entries[schema]
            .aggregate
            .as_mut()
            .unwrap()
            .logical_field_ranges
            .as_mut()
            .unwrap();
        match mutation {
            0 => ranges[1].start = 0,
            1 => ranges[1].end = 2,
            _ => {
                ranges.pop();
            }
        }
        let error = table.freeze().unwrap_err();
        assert!(error.to_string().contains("logical field"), "{error}");
    }
    executable_run(PAIR, 5, &[11, 13], 1);
}

#[test]
fn private_executable_take_then_scalar_remainder_returns_eleven() {
    let source = "fn{main,{n},f{{p0_zero{n},11}}}\nfn{f,{x},p0_field{{p0_drop{p0_take{x,0}},p0_field{x,1}},1}}";
    use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir(source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let profile = executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap());
    let values = interpreter
        .execute_with_p0_s1_profile(entry, &[environment.clone(), RuntimeValue::I64(5)], profile)
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(11)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    executable_finish(&mut interpreter, &environment);
    let bad = "fn{main,{n},f{{p0_zero{n},11}}}\nfn{f,{x},p0_field{{p0_drop{p0_take{x,0}},p0_length{p0_field{x,0}}},1}}";
    let file = SourceFile::new(bad);
    let error = Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            context("r19-dead-selected-owner"),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .err()
        .expect("dead selected owner must still refuse before execution");
    assert!(
        format!("{error:#}").contains("use after discharge or transfer"),
        "{error:#}"
    );
}

#[test]
fn private_executable_unprofiled_private_entry_refuses_before_effects() {
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable_lir(LENGTH);
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let before = interpreter.p0_s1_entry_state_for_test();
    for direct_call in [false, true] {
        let error = if direct_call {
            interpreter.call(initializer, &[])
        } else {
            interpreter.execute(initializer, &[])
        }
        .unwrap_err();
        assert_eq!(
            error,
            "P0-S1 profile was not selected at private module entry"
        );
        assert_eq!(interpreter.p0_s1_entry_state_for_test(), before);
        assert!(interpreter.p0_s1_receipt().is_none());
        assert_eq!(
            interpreter.p0_s1_metadata_allocation_trace_for_test(),
            Default::default()
        );
    }
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let before = interpreter.p0_s1_entry_state_for_test();
    let error = interpreter
        .execute(entry, &[environment.clone(), RuntimeValue::I64(5)])
        .unwrap_err();
    assert_eq!(
        error,
        "P0-S1 profile was not selected at private module entry"
    );
    assert_eq!(interpreter.p0_s1_entry_state_for_test(), before);
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap()),
        )
        .unwrap();
    assert_eq!(values.as_slice(), &[RuntimeValue::I64(5)]);
    executable_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    let previous_receipt = interpreter.p0_s1_receipt();
    let previous_trace = interpreter.p0_s1_metadata_allocation_trace_for_test();
    let previous_state = interpreter.p0_s1_entry_state_for_test();
    let error = interpreter
        .execute_with_p0_s1_profile(entry, &[], P0S1Profile::single(5).unwrap())
        .unwrap_err();
    assert_eq!(
        error,
        "P0-S1 invocation requires scalar results and exact parameter arity"
    );
    assert_eq!(interpreter.p0_s1_receipt(), previous_receipt);
    assert_eq!(
        interpreter.p0_s1_metadata_allocation_trace_for_test(),
        previous_trace
    );
    assert_eq!(interpreter.p0_s1_entry_state_for_test(), previous_state);
    executable_finish(&mut interpreter, &environment);
}

#[test]
fn private_executable_event_reserve_bounds_run_and_refuses_capacity_breach() {
    use crate::lir::interpreter::{EnvironmentStorage, InterpreterLimits, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    // The retained generated-let control counts exactly two Curry plans:
    // the initialized root and one body let, whose context is new here.
    let source = LENGTH;
    let module = executable_lir(source);
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let initial_events = interpreter.ownership_events.len();
    let allocations_before = interpreter.ownership_summary().total_allocations;
    let capacity_before = interpreter.ownership_events.capacity();
    let required_events = interpreter.p0_s1_event_reservation_for_test(entry).unwrap();
    let profile = executable_fund_setup(&interpreter, entry, P0S1Profile::single(5).unwrap());
    let values = interpreter
        .execute_with_p0_s1_profile(entry, &[environment.clone(), RuntimeValue::I64(5)], profile)
        .unwrap();
    assert_eq!(values[0].as_i64().unwrap(), 5);
    let capacity = interpreter.ownership_events.capacity();
    // reserve_exact fixes the requested Vec capacity before execution; no
    // ownership-event push may grow it afterwards.
    assert_eq!(capacity, capacity_before.max(required_events));
    assert!(interpreter.ownership_events.len() <= required_events);
    let summary = interpreter.ownership_summary();
    // Independent source operand: the one generated let makes one RC
    // context, with allocation and Released/DropBegin/Destroyed events.
    assert_eq!(summary.total_allocations - allocations_before, 1);
    assert_eq!(interpreter.ownership_events.len() - initial_events, 4);
    let receipt = interpreter.p0_s1_receipt().unwrap();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (1, 1, 0)
    );
    assert_eq!(
        (receipt.backing_allocations, receipt.backing_deallocations),
        (1, 1)
    );
    assert!(receipt.metadata_request_bytes > 0);
    assert_eq!(
        receipt.metadata_request_bytes,
        receipt.metadata_released_bytes
    );
    let RuntimeValue::Environment(handle) = environment else {
        panic!("source callable context")
    };
    let state = interpreter.p0_s1_entry_state_for_test();
    let object = interpreter.heap.environments[handle].clone();
    assert_eq!(object.storage, EnvironmentStorage::RcHeap);
    let events = std::mem::take(&mut interpreter.ownership_events);
    // Test-local capacity fault reaches the same pre-effect batch guard as RC
    // final release. This diagnostic grants no object or execution authority.
    interpreter.ownership_events = Vec::with_capacity(2);
    let error = interpreter
        .p0_s1_check_event_capacity_for_test(3)
        .unwrap_err();
    assert_eq!(error, "P0-S1 ownership event reserve exhausted");
    // Real caller-root release reaches the same guard after the invocation
    // has ended, and must preserve the token and RC object on refusal.
    let error = interpreter
        .release_root(&RuntimeValue::Environment(handle))
        .unwrap_err();
    assert_eq!(error, "P0-S1 ownership event reserve exhausted");
    let mut expected_state = state;
    expected_state.4 = 0;
    assert_eq!(interpreter.p0_s1_entry_state_for_test(), expected_state);
    assert_eq!(interpreter.heap.environments[handle], object);
    assert_eq!(interpreter.ownership_events.capacity(), 2);
    interpreter.ownership_events = Vec::with_capacity(3);
    interpreter.p0_s1_check_event_capacity_for_test(3).unwrap();
    assert!(interpreter.ownership_events.is_empty());
    interpreter.ownership_events = events;
    let before_release = interpreter.ownership_events.len();
    let release_events = match interpreter.heap.environments[handle].storage {
        EnvironmentStorage::Static => 0,
        EnvironmentStorage::RcHeap => 3,
        EnvironmentStorage::Stack { .. } => {
            panic!("admitted root cannot be a borrowed stack context")
        }
    };
    interpreter
        .release_root(&RuntimeValue::Environment(handle))
        .unwrap();
    assert_eq!(interpreter.ownership_events.capacity(), capacity);
    assert_eq!(
        interpreter.ownership_events.len(),
        before_release + release_events
    );
    assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
}

// M1 experiment receiving adapter; no production entrance or existing test body change.
#[cfg(target_pointer_width = "64")]
mod lean_m1_bridge;

// M2-A test-only bridge, unchanged production route.
#[cfg(target_pointer_width = "64")]
mod lean_m2_bridge;

// M2-B test-only bridge; no production route changes.
#[cfg(target_pointer_width = "64")]
mod lean_m2b_bridge;

// J-1 scalar acyclic joins; independent review pending.
#[cfg(target_pointer_width = "64")]
mod j1_scalar_joins;

#[cfg(target_pointer_width = "64")]
mod lean_m2c_bridge;

#[cfg(target_pointer_width = "64")]
mod lean_m3_bridge;

#[cfg(target_pointer_width = "64")]
mod lean_m4_bridge;

// M5 pair-state bridge (checked-shape admission); test-only receiving adapter, unchanged production route.
#[cfg(target_pointer_width = "64")]
mod lean_pair_bridge;

// M6 comparison/subtraction receiving adapter; independent review pending.
#[cfg(target_pointer_width = "64")]
mod lean_m6_bridge;

// Candidate GQ receiver integration; test-only outside patch.
#[cfg(target_pointer_width = "64")]
mod gq_vertical_slice_receiver;
