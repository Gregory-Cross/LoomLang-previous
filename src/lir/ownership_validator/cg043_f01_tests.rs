//! SOURCE: CG043-F01 author fixtures, canonical cleanup and retained refusals.
use super::*;
use crate::codegen::native_jit::{
    self, ExecutionOutcome, NativeArgument, NativeClosureOutcome, NativeRootDisposition,
    NativeScalar, NativeTrapCode, NormalizedOwnershipEvent,
};
use crate::compiler::linker::Linker;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::interpreter::{EnvironmentStorage, Interpreter, RuntimeValue};
use crate::lir::status::{BackendStatusIdentity, STATUS_UNREACHABLE, STATUS_USER_BASE};
use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, StructureId};
use smallvec::smallvec;

#[derive(Clone, Copy)]
enum Exit {
    Trap,
    Unreachable,
    Return,
}

struct Witness {
    function: LirFunctionId,
    entry: BlockId,
    terminal: BlockId,
    owner: OwnershipAtomId,
    value: ValueId,
}

fn append_owner(
    builder: &mut LirFunctionBuilder<'_>,
    block: BlockId,
    representation: RepresentationId,
    atom: Option<OwnershipAtomId>,
) -> (ValueId, OwnershipAtomId) {
    let value = builder.append_block_parameter(
        block,
        representation,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    builder.set_value_ownership(
        value,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(0),
        },
    );
    builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
    let atom = atom.unwrap_or_else(|| {
        builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(representation, OwnershipAtomSource::Parameter(0))
    });
    let function = builder.function_mut();
    function.values[value].ownership_atom = Some(atom).into();
    function
        .ownership_provenance
        .record_bundle(smallvec![value], representation, Some(atom));
    (value, atom)
}

fn append_consumer(
    module: &mut LirModule,
    representation: RepresentationId,
    exit: Exit,
    split: bool,
    releases: usize,
) -> Witness {
    let scalar = module.representations.builtins.machine_i64;
    let definition = module
        .functions
        .values()
        .filter_map(|function| function.source_def_id())
        .map(|definition| definition.as_u32())
        .max()
        .map_or(0, |last| last.checked_add(1).unwrap());
    let mut function = LirFunction::new_declared(
        DefId::from_u32(definition),
        "cg043_owned_terminal".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed,
            }],
            returns: smallvec![AbiResult {
                ty: LirType::I64,
                representation: scalar,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let (input, owner) = append_owner(&mut builder, entry, representation, None);
    let (terminal, value) = if split {
        let terminal = builder.create_block();
        let (forwarded, same_owner) =
            append_owner(&mut builder, terminal, representation, Some(owner));
        assert_eq!(same_owner, owner);
        builder
            .terminate(
                entry,
                Terminator::Jump {
                    target: terminal,
                    args: smallvec![input],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        (terminal, forwarded)
    } else {
        (entry, input)
    };
    for _ in 0..releases {
        builder.append_instruction(
            terminal,
            Instruction::Release { value },
            &[],
            &[],
            SourceAnchor::default(),
        );
    }
    let operation = match exit {
        Exit::Trap => Terminator::Trap { code: 1 },
        Exit::Unreachable => Terminator::Unreachable,
        Exit::Return => {
            let result = builder.append_instruction(
                terminal,
                Instruction::IConst { value: 0 },
                &[scalar],
                &[LirType::I64],
                SourceAnchor::default(),
            )[0];
            Terminator::Return {
                values: smallvec![result],
            }
        }
    };
    builder
        .terminate(terminal, operation, SourceAnchor::default())
        .unwrap();
    builder.finish().unwrap();
    let function = module.functions.push(function);
    Witness {
        function,
        entry,
        terminal,
        owner,
        value,
    }
}

fn fixture(exit: Exit, split: bool, releases: usize) -> (LirModule, Witness) {
    let mut module = LirModule::new();
    let managed = module.representations.builtins.managed_environment;
    let witness = append_consumer(&mut module, managed, exit, split, releases);
    (module, witness)
}

fn expected_terminal(exit: Exit) -> ExceptionalTerminalKind {
    match exit {
        Exit::Trap => ExceptionalTerminalKind::Trap { code: 1 },
        Exit::Unreachable => ExceptionalTerminalKind::Unreachable,
        Exit::Return => panic!("normal return is not an exceptional-terminal witness"),
    }
}

fn expected_status(exit: Exit) -> (BackendStatusIdentity, i32, NativeTrapCode) {
    match exit {
        Exit::Trap => (
            BackendStatusIdentity::UserTrap(1),
            STATUS_USER_BASE.checked_add(1).unwrap(),
            NativeTrapCode::User(1),
        ),
        Exit::Unreachable => (
            BackendStatusIdentity::Unreachable,
            STATUS_UNREACHABLE,
            NativeTrapCode::Unreachable,
        ),
        Exit::Return => panic!("normal return has no trap status"),
    }
}

fn assert_report(module: &LirModule, witness: &Witness, exit: Exit) {
    let report = OwnershipValidator::validate_with_report(module)
        .unwrap_or_else(|error| panic!("CG043-F01 owning report rejected: {error:#}"));
    let function = report.function(witness.function).unwrap();
    assert_eq!(function.function_id(), witness.function);
    assert!(function.failure_sites().is_empty());
    assert_eq!(function.exceptional_terminals().len(), 1);
    let terminal = &function.exceptional_terminals()[0];
    assert_eq!(
        terminal.site(),
        FailureSite::Terminator {
            block: witness.terminal
        }
    );
    assert_eq!(terminal.terminal(), expected_terminal(exit));
    assert_eq!(
        terminal.policy(),
        ExceptionalTerminalPolicy::RecoverableStatus
    );
    assert_eq!(terminal.cleanup_plan(), None);
    assert_eq!(
        terminal.actions(),
        &[CleanupAction::ReleaseAtom(witness.owner)]
    );
    assert_eq!(
        function.normal_terminals().len(),
        usize::from(witness.entry != witness.terminal)
    );
}

// SOURCE: A valid existing scalar-capture fixture supplies a host callable.
// The appended function is a new typed-LIR witness, with its own consumed owner.
fn assert_native_release_then_status(exit: Exit, split: bool) {
    let mut module = Linker::new()
        .link("tests/fixtures/lir/heap_make_adder.loom")
        .unwrap();
    assert!(module.private_p0_s1.is_none());
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .expect("exact fixture initializer origin");
    let factory = {
        let mut interpreter = Interpreter::validate(&module).unwrap();
        let initialized = interpreter.call(initializer, &[]).unwrap();
        let RuntimeValue::Environment(environment) = initialized[0] else {
            panic!("fixture initializer must return its callable");
        };
        let RuntimeValue::Function(factory) =
            interpreter.heap.environments[environment].captures[0]
        else {
            panic!("fixture callable must retain a typed function identity");
        };
        assert_eq!(
            interpreter.heap.environments[environment].storage,
            EnvironmentStorage::Static
        );
        assert!(!interpreter.is_live_root(&initialized[0]));
        assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
        factory
    };
    let representation = module.functions[factory].abi_signature.returns[0].representation;
    assert!(
        module.representations.entries[representation]
            .kind
            .callable_signature()
            .is_some()
    );
    let witness = append_consumer(&mut module, representation, exit, split, 0);
    assert_report(&module, &witness, exit);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let report = legal.cleanup_validation_report().functions[witness.function]
        .as_ref()
        .unwrap();
    assert_eq!(report.exceptional_terminals.len(), 1);
    let terminal = &report.exceptional_terminals[0];
    let (identity, encoded, trap) = expected_status(exit);
    assert_eq!(identity.encode().unwrap(), encoded);
    assert_eq!(terminal.status, Some(identity));
    assert!(!terminal.process_fatal);
    assert!(terminal.cleanup.is_some());
    assert_ne!(STATUS_UNREACHABLE, STATUS_USER_BASE + 1);
    let artifact = native_jit::compile(legal).unwrap();
    artifact.validate_retained_authority().unwrap();
    // CP001-F01: the factory helper uses its hidden environment, so it has no
    // flat host export; reach it through the Source initializer's callable.
    assert!(matches!(
        artifact.create_closure(factory, &[NativeScalar::I64(7)]),
        Err(native_jit::NativeJitError::InvalidInvocation(ref message))
            if message.contains("no host export wrapper")
    ));
    let make_adder = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(callable) => callable,
        NativeClosureOutcome::Trapped(code) => panic!("fixture initializer trapped: {code:?}"),
    };
    assert_eq!(
        make_adder.disposition(),
        NativeRootDisposition::ImmortalStatic
    );
    let root = match make_adder.invoke_closure(&[NativeScalar::I64(7)]).unwrap() {
        NativeClosureOutcome::Returned(root) => root,
        NativeClosureOutcome::Trapped(code) => panic!("fixture factory trapped: {code:?}"),
    };
    assert_eq!(root.disposition(), NativeRootDisposition::OwnedRcHeap);
    let before = artifact.runtime_state();
    assert_eq!((before.live_roots, before.live_objects), (1, 1));
    let outcome = artifact
        .invoke_with_arguments(witness.function, &[NativeArgument::ConsumedClosure(&root)])
        .unwrap();
    assert_eq!(outcome, ExecutionOutcome::Trapped(trap));
    let after = artifact.runtime_state();
    assert_eq!((after.live_roots, after.live_objects), (0, 0));
    let events = &after.events[before.events.len()..];
    assert_eq!(events.len(), 3);
    let [
        NormalizedOwnershipEvent::Release { object },
        NormalizedOwnershipEvent::DropBegin { object: dropped },
        NormalizedOwnershipEvent::Free { object: freed },
    ] = events
    else {
        panic!("one consumed owner must release/drop/free before returned status: {events:?}");
    };
    assert_eq!(object, dropped);
    assert_eq!(object, freed);
    drop(root);
    assert_eq!(
        artifact.runtime_state(),
        after,
        "consumed host root must not release twice"
    );
}

#[test]
fn cg043_f01_a_one_block_trap_releases_owner() {
    let (module, witness) = fixture(Exit::Trap, false, 0);
    assert_report(&module, &witness, Exit::Trap);
    drop(OwnershipValidatedLirModule::validate(module).unwrap());
    assert_native_release_then_status(Exit::Trap, false);
}

#[test]
fn cg043_f01_b_one_block_unreachable_releases_owner() {
    let (module, witness) = fixture(Exit::Unreachable, false, 0);
    assert_report(&module, &witness, Exit::Unreachable);
    drop(OwnershipValidatedLirModule::validate(module).unwrap());
    assert_native_release_then_status(Exit::Unreachable, false);
}

#[test]
fn cg043_f01_c_two_block_control_releases_owner() {
    for exit in [Exit::Trap, Exit::Unreachable] {
        let (module, witness) = fixture(exit, true, 0);
        assert_report(&module, &witness, exit);
        drop(OwnershipValidatedLirModule::validate(module).unwrap());
        assert_native_release_then_status(exit, true);
    }
}

#[test]
fn cg043_f01_n1_return_without_release_stays_refused() {
    let (module, witness) = fixture(Exit::Return, false, 0);
    let error = OwnershipValidator::validate(&module).unwrap_err();
    assert_eq!(
        error.root_cause().to_string(),
        format!(
            "owned token {} has no ownership sink",
            witness.value.as_u32()
        )
    );
}

#[test]
fn cg043_f01_n2_double_release_stays_refused() {
    for exit in [Exit::Trap, Exit::Unreachable] {
        let (module, witness) = fixture(exit, false, 2);
        let error = OwnershipValidator::validate(&module).unwrap_err();
        assert_eq!(
            error.root_cause().to_string(),
            format!(
                "value {} is used after its ownership token was consumed",
                witness.value.as_u32()
            )
        );
    }
}

#[test]
fn cg043_f01_return_with_explicit_release_control() {
    let (module, witness) = fixture(Exit::Return, false, 1);
    let report = OwnershipValidator::validate_with_report(&module).unwrap();
    let function = report.function(witness.function).unwrap();
    assert!(function.exceptional_terminals().is_empty());
    assert_eq!(function.normal_terminals().len(), 1);
    drop(OwnershipValidatedLirModule::validate(module).unwrap());
}

#[test]
fn cg043_f01_empty_owner_exceptional_control() {
    for exit in [Exit::Trap, Exit::Unreachable] {
        let (mut module, witness) = fixture(exit, false, 0);
        let function = &mut module.functions[witness.function];
        function.abi_signature.params.clear();
        function.blocks[witness.entry].params.clear();
        function.values.clear();
        function.ownership_provenance = Default::default();
        let report = OwnershipValidator::validate_with_report(&module).unwrap();
        let function = report.function(witness.function).unwrap();
        assert_eq!(function.exceptional_terminals().len(), 1);
        assert!(function.exceptional_terminals()[0].actions().is_empty());
        let target = module.selected_target.clone();
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        let artifact = native_jit::compile(legal).unwrap();
        let (_, _, expected) = expected_status(exit);
        assert_eq!(
            artifact.invoke(witness.function, &[]).unwrap(),
            ExecutionOutcome::Trapped(expected)
        );
        assert!(artifact.runtime_state().events.is_empty());
    }
}

#[test]
fn cg043_f01_missing_terminator_keeps_prepass_refusal() {
    let (mut module, witness) = fixture(Exit::Trap, false, 0);
    module.functions[witness.function].blocks[witness.entry].terminator = None;
    let error = OwnershipValidator::validate(&module).unwrap_err();
    assert_eq!(
        error.root_cause().to_string(),
        format!(
            "owned token {} has no ownership sink",
            witness.value.as_u32()
        )
    );
}
