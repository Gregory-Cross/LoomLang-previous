//! PROPOSED: old-API ordinary-source RcHeap acquisitions, no new marker API.
use super::*;
use crate::lir::function::{EnvironmentOrigin, FunctionOrigin, LirCallingConvention, OwnedOrigin};
use crate::lir::ids::{OwnershipAtomId, ValueBundleId};
use crate::lir::provenance::{BorrowRoot, OwnershipAtomSource};
use crate::lir::types::{AbiParameter, AbiParameterRole, BorrowSource, ParameterOwnership};
pub(super) struct Built {
    pub(super) g: Group,
    pub(super) id: LirFunctionId,
    pub(super) entry: BlockId,
    pub(super) destination: BlockId,
    pub(super) source: Vec<ValueId>,
    pub(super) owner: ValueId,
    pub(super) owner_atom: OwnershipAtomId,
    pub(super) bundle: ValueBundleId,
    pub(super) retained: Vec<ValueId>,
}
pub(super) fn direct() -> Built {
    direct_shape(sum(Shape::I64, Shape::I64))
}
pub(super) fn direct_shape(shape: Shape) -> Built {
    let mut g = group(shape);
    let (id, destination, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let entry = g.module.functions[id].entry_block.unwrap();
    let Terminator::Jump { args, .. } = &g.module.functions[id].blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    let source = args.to_vec();
    let env = g.module.representations.builtins.managed_environment;
    let f = &mut g.module.functions[id];
    let ordinal = u16::try_from(f.abi_signature.params.len()).unwrap();
    f.origin = FunctionOrigin::RuntimeShim;
    f.calling_convention = LirCallingConvention::ClosureEntry;
    f.semantic_signature = None;
    f.abi_signature.sum_groups.clear();
    // SOURCE: ordinary consumed owner, outside the tracked group; future Q2producer footprint.
    f.abi_signature.params.push(AbiParameter {
        ty: LirType::EnvironmentRef,
        representation: env,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Consumed,
    });
    let mut b = LirFunctionBuilder::new(f);
    let owner =
        b.append_block_parameter(entry, env, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        owner,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(ordinal),
        },
    );
    b.set_environment_origin(owner, Some(EnvironmentOrigin::RcHeap));
    let owner_atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(env, OwnershipAtomSource::Parameter(ordinal));
    b.function_mut().values[owner].ownership_atom = Some(owner_atom).into();
    let bundle = b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![owner],
        env,
        Some(owner_atom),
    );
    b.finish().unwrap();
    Built {
        g,
        id,
        entry,
        destination,
        source,
        owner,
        owner_atom,
        bundle,
        retained: Vec::new(),
    }
}
pub(super) fn projection(f: &mut Built, owner: ValueId) -> ValueId {
    let env = f.g.module.representations.builtins.managed_environment;
    let root = f.g.module.functions[f.id].values[owner]
        .ownership_atom
        .expand()
        .unwrap();
    let bundle = if owner == f.owner {
        f.bundle
    } else {
        f.g.module.functions[f.id]
            .ownership_provenance
            .record_bundle(smallvec::smallvec![owner], env, Some(root))
    };
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let value = b.append_instruction(
        f.entry,
        Instruction::BorrowProjection { value: owner },
        &[env],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    b.set_value_ownership(
        value,
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(env, BorrowRoot::OwnedAtom(root), None, bundle, 0);
    b.function_mut().values[value].ownership_atom = Some(atom).into();
    b.finish().unwrap();
    value
}
pub(super) fn retain(f: &mut Built, value: ValueId) -> ValueId {
    let env = f.g.module.representations.builtins.managed_environment;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let result = b.append_instruction(
        f.entry,
        Instruction::Retain { value },
        &[env],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(env, OwnershipAtomSource::Retain);
    b.function_mut().values[result].ownership_atom = Some(atom).into();
    b.finish().unwrap();
    f.retained.push(result);
    result
}
pub(super) fn cleanup(f: &mut Built) {
    // SOURCE: the producer preserves an identical atom through an ordinary edge.
    // Every live owner is an explicit argument/parameter; no phi/action/RC copy.
    let env = f.g.module.representations.builtins.managed_environment;
    let owners = std::iter::once(f.owner)
        .chain(f.retained.iter().copied())
        .collect::<Vec<_>>();
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let mut outputs = Vec::new();
    for &value in &owners {
        let ownership = b.function().values[value].ownership;
        let atom = b.function().values[value].ownership_atom;
        let output = b.append_block_parameter(
            f.destination,
            env,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        b.set_value_ownership(output, ownership);
        b.set_environment_origin(output, Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[output].ownership_atom = atom;
        b.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![output],
            env,
            atom.expand(),
        );
        outputs.push(output);
    }
    let Terminator::Jump { target, args } = &mut b.function_mut().blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    assert_eq!(*target, f.destination);
    args.extend(owners.iter().copied());
    for value in outputs.into_iter().rev() {
        b.append_instruction(
            f.destination,
            Instruction::Release { value },
            &[],
            &[],
            SourceAnchor::default(),
        );
    }
    b.finish().unwrap();
    f.source.extend(owners);
}
pub(super) fn after() -> Built {
    let mut f = direct();
    let owner = f.owner;
    let p = projection(&mut f, owner);
    retain(&mut f, p);
    cleanup(&mut f);
    f
}
pub(super) fn before() -> Built {
    let mut f = direct();
    let owner = f.owner;
    let p = projection(&mut f, owner);
    retain(&mut f, p);
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .rotate_right(2);
    cleanup(&mut f);
    f
}
pub(super) fn constant(f: &mut Built) -> ValueId {
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let x = b.append_instruction(
        f.entry,
        Instruction::IConst { value: 7 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    x
}
pub(super) fn add(f: &mut Built, x: ValueId) -> ValueId {
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let y = b.append_instruction(
        f.entry,
        Instruction::IAddWrapping { lhs: x, rhs: x },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    y
}
pub(super) fn compare(f: &mut Built, x: ValueId) -> ValueId {
    let rep = f.g.module.representations.builtins.boolean;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let y = b.append_instruction(
        f.entry,
        Instruction::ICmp {
            cond: crate::lir::inst::IntCondition::Eq,
            lhs: x,
            rhs: x,
        },
        &[rep],
        &[LirType::Bool],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    y
}
pub(super) fn partial(f: &mut Built) {
    let owner = f.owner;
    projection(f, owner);
    let x = constant(f);
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        f.entry,
        Instruction::ISubWrapping { lhs: x, rhs: x },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .rotate_right(3);
}
#[test]
fn p3b2b15_parent_source_retain_after_birth_is_accepted() {
    let f = after();
    OwnershipValidator::validate(&f.g.module).unwrap();
    assert_eq!(f.retained.len(), 1);
    assert_eq!(
        f.g.module.functions[f.id].values[f.owner]
            .ownership_atom
            .expand(),
        Some(f.owner_atom)
    );
}
#[test]
fn p3b2b15_parent_source_retain_before_birth_is_accepted() {
    let f = before();
    OwnershipValidator::validate(&f.g.module).unwrap();
    assert_eq!(f.retained.len(), 1);
    assert_eq!(
        f.g.module.functions[f.id].values[f.owner]
            .ownership_atom
            .expand(),
        Some(f.owner_atom)
    );
}
