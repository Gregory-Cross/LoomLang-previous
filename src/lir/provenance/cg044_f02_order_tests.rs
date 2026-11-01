use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{
    BlockOrigin, EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership,
};
use crate::lir::ids::{LirFunctionId, MaterializedSumLayoutId};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::{LirOwnershipContractError, OwnershipValidator};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiSignature, ConcreteMorphismSignature, LirType,
    ParameterOwnership,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, StructureId};

struct Fixture {
    module: LirModule,
    function: LirFunctionId,
    cleanup: BlockId,
    plan: CleanupPlanId,
    consume: SumConsumeId,
    parent: OwnershipAtomId,
    children: Vec<OwnershipAtomId>,
    before: OwnershipAtomId,
    after: OwnershipAtomId,
}

fn set_owned(
    builder: &mut LirFunctionBuilder<'_>,
    value: ValueId,
    atom: OwnershipAtomId,
    origin: OwnedOrigin,
) {
    builder.set_value_ownership(value, ValueOwnership::Owned { origin });
    builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
    builder.function_mut().values[value].ownership_atom = Some(atom).into();
}

// This is an ownership-layer fixture for the public sum-consume primitive,
// like the existing one-child provenance test. It deliberately needs no
// materialized-sum schema, compiler lowering or machine-code execution.
fn fixture(child_count: usize) -> Fixture {
    assert!((1..=3).contains(&child_count));
    let mut module = LirModule::new();
    let managed = module.representations.builtins.managed_environment;
    let parameter = AbiParameter {
        ty: LirType::EnvironmentRef,
        representation: managed,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Consumed,
    };
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "cg044_f02_order".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec::smallvec![parameter.clone(), parameter.clone(), parameter],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    let cleanup = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let mut parameters = Vec::new();
    let mut atoms = Vec::new();
    for index in 0..3 {
        let value = builder.append_block_parameter(
            entry,
            managed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(managed, OwnershipAtomSource::Parameter(index));
        set_owned(&mut builder, value, atom, OwnedOrigin::Parameter(index));
        parameters.push(value);
        atoms.push(atom);
    }
    let [before, parent, after] = atoms.try_into().unwrap();
    let provenance = &mut builder.function_mut().ownership_provenance;
    let bundle = provenance.record_bundle_with_field_atoms(
        smallvec::smallvec![parameters[1]],
        managed,
        Some(parent),
        smallvec::smallvec![Some(parent).into()],
    );
    let original = provenance.cleanup_plans.intern([
        CleanupAction::ReleaseAtom(after),
        CleanupAction::ReleaseAtom(parent),
        CleanupAction::ReleaseAtom(before),
    ]);
    // Snapshot before declaration: the fresh children must start absent.
    let mut frame = OwnershipFrame::from_provenance(provenance);
    frame.active_cleanup = Some(original).into();
    let consume = provenance
        .declare_sum_consume(
            bundle,
            MaterializedSumLayoutId::from_u32(0),
            SumVariant::Left,
            parent,
            &vec![managed; child_count],
            &module.representations,
        )
        .unwrap();
    let children = provenance.sum_consumes[consume]
        .results
        .iter()
        .map(|result| match result.ownership {
            AggregateResultOwnership::Transferred {
                source_atom,
                result_atom,
            } => {
                assert_eq!(source_atom, parent);
                result_atom
            }
            _ => panic!("managed sum component must transfer"),
        })
        .collect::<Vec<_>>();
    provenance.apply_sum_consume(&mut frame, consume).unwrap();
    assert!(matches!(frame.state(parent).unwrap(),
        OwnershipAtomState::Consumed { site: OwnershipUseSite::SumCase(id) } if id == consume));
    for &atom in &children {
        assert!(matches!(
            frame.state(atom).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
    }
    assert!(matches!(
        frame.state(before).unwrap(),
        OwnershipAtomState::Owned { .. }
    ));
    assert!(matches!(
        frame.state(after).unwrap(),
        OwnershipAtomState::Owned { .. }
    ));
    let plan = frame.active_cleanup.unwrap();
    let outputs = builder.append_instruction(
        entry,
        Instruction::ConsumeSumVariant {
            consume,
            values: std::iter::repeat_n(parameters[1], child_count).collect(),
        },
        &vec![managed; child_count],
        &vec![LirType::EnvironmentRef; child_count],
        SourceAnchor::default(),
    );
    for (field, (&value, &atom)) in outputs.iter().zip(&children).enumerate() {
        set_owned(
            &mut builder,
            value,
            atom,
            OwnedOrigin::SumCase {
                source: parent,
                variant: SumVariant::Left,
                field: field as u16,
            },
        );
    }
    let outgoing = std::iter::once(parameters[0])
        .chain(outputs.iter().copied())
        .chain(std::iter::once(parameters[2]))
        .collect::<Vec<_>>();
    let live_atoms = std::iter::once(before)
        .chain(children.iter().copied())
        .chain(std::iter::once(after))
        .collect::<Vec<_>>();
    let mut cleanup_values = Vec::new();
    for (&source, &atom) in outgoing.iter().zip(&live_atoms) {
        let value = builder.append_block_parameter(
            cleanup,
            managed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        let ValueOwnership::Owned { origin } = builder.function().values[source].ownership else {
            unreachable!()
        };
        set_owned(&mut builder, value, atom, origin);
        cleanup_values.push(value);
    }
    builder.function_mut().blocks[cleanup].origin = BlockOrigin::CleanupPad { plan };
    builder
        .terminate(
            entry,
            Terminator::Jump {
                target: cleanup,
                args: outgoing.into_iter().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
    // The cleanup body follows the stored plan. The validator must independently
    // reject an incorrectly ordered plan at entry, before this body executes.
    let actions = builder
        .function()
        .ownership_provenance
        .cleanup_plans
        .entries[plan]
        .actions
        .clone();
    for action in actions {
        let CleanupAction::ReleaseAtom(atom) = action else {
            unreachable!()
        };
        let index = live_atoms
            .iter()
            .position(|candidate| *candidate == atom)
            .unwrap();
        builder.append_instruction(
            cleanup,
            Instruction::Release {
                value: cleanup_values[index],
            },
            &[],
            &[],
            SourceAnchor::default(),
        );
    }
    builder
        .terminate(
            cleanup,
            Terminator::Return {
                values: smallvec::smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let function = module.functions.push(function);
    Fixture {
        module,
        function,
        cleanup,
        plan,
        consume,
        parent,
        children,
        before,
        after,
    }
}

fn canonical(fixture: &Fixture) -> Vec<CleanupAction> {
    std::iter::once(CleanupAction::ReleaseAtom(fixture.after))
        .chain(
            fixture
                .children
                .iter()
                .rev()
                .copied()
                .map(CleanupAction::ReleaseAtom),
        )
        .chain(std::iter::once(CleanupAction::ReleaseAtom(fixture.before)))
        .collect()
}

fn assert_order_mismatch(fixture: &Fixture, error: &anyhow::Error) {
    let mut forward = canonical(fixture);
    forward[1..1 + fixture.children.len()].reverse();
    assert!(
        matches!(error.downcast_ref::<LirOwnershipContractError>(),
        Some(LirOwnershipContractError::StoredCleanupPlanMismatch {
            block, plan, expected, actual,
        }) if *block == fixture.cleanup && *plan == fixture.plan
            && expected == &canonical(fixture) && actual == &forward),
        "wrong owning refusal: {error:#}"
    );
}

fn assert_admitted(child_count: usize) {
    let fixture = fixture(child_count);
    if let Err(error) = OwnershipValidator::validate(&fixture.module) {
        assert_order_mismatch(&fixture, &error);
        panic!("CG044-F02 sum cleanup order refused: StoredCleanupPlanMismatch: {error:#}");
    }
    assert_eq!(
        fixture.module.functions[fixture.function]
            .ownership_provenance
            .cleanup_plans
            .entries[fixture.plan]
            .actions
            .as_slice(),
        canonical(&fixture)
    );
}

#[test]
fn two_child_sum_plan_is_admitted() {
    assert_admitted(2);
}

#[test]
fn three_child_sum_plan_is_admitted() {
    assert_admitted(3);
}

#[test]
fn one_child_sum_plan_control() {
    assert_admitted(1);
}

#[test]
fn forward_child_order_is_still_refused() {
    let mut fixture = fixture(3);
    let mut forward = canonical(&fixture);
    forward[1..4].reverse();
    let provenance = &mut fixture.module.functions[fixture.function].ownership_provenance;
    fixture.plan = provenance.cleanup_plans.intern(forward);
    fixture.module.functions[fixture.function].blocks[fixture.cleanup].origin =
        BlockOrigin::CleanupPad { plan: fixture.plan };
    let error = OwnershipValidator::validate(&fixture.module).unwrap_err();
    assert_order_mismatch(&fixture, &error);
}

#[test]
fn missing_parent_cleanup_refusal_is_atomic() {
    let mut fixture = fixture(2);
    let provenance = &mut fixture.module.functions[fixture.function].ownership_provenance;
    let mut frame = OwnershipFrame::from_provenance(provenance);
    for atom in &fixture.children {
        frame.states[*atom] = None;
    }
    frame.active_cleanup = Some(provenance.cleanup_plans.intern([
        CleanupAction::ReleaseAtom(fixture.after),
        CleanupAction::ReleaseAtom(fixture.before),
    ]))
    .into();
    let states = frame.states.clone();
    let cleanup = frame.active_cleanup;
    let plans = provenance.cleanup_plans.clone();
    assert!(
        matches!(provenance.apply_sum_consume(&mut frame, fixture.consume),
        Err(ProvenanceError::SumParentMissingCleanup { atom, .. }) if atom == fixture.parent)
    );
    assert_eq!(frame.states, states);
    assert_eq!(frame.active_cleanup, cleanup);
    assert_eq!(provenance.cleanup_plans, plans);
}

#[test]
fn already_live_child_refusal_is_atomic() {
    let mut fixture = fixture(2);
    let provenance = &mut fixture.module.functions[fixture.function].ownership_provenance;
    let mut frame = OwnershipFrame::from_provenance(provenance);
    let states = frame.states.clone();
    let cleanup = frame.active_cleanup;
    let plans = provenance.cleanup_plans.clone();
    assert!(
        matches!(provenance.apply_sum_consume(&mut frame, fixture.consume),
        Err(ProvenanceError::SumChildAlreadyLive { atom, .. }) if atom == fixture.children[0])
    );
    assert_eq!(frame.states, states);
    assert_eq!(frame.active_cleanup, cleanup);
    assert_eq!(provenance.cleanup_plans, plans);
}
