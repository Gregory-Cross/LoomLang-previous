//! PROPOSED: old-API producer-shaped controls; no B14 analysis reference.
use super::*;
pub(super) struct Built {
    pub(super) g: Group,
    pub(super) id: LirFunctionId,
    pub(super) entry: BlockId,
    pub(super) destination: BlockId,
    pub(super) source: Vec<ValueId>,
    pub(super) output: Vec<ValueId>,
}
pub(super) fn direct() -> Built {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, destination, output) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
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
    Built {
        g,
        id,
        entry,
        destination,
        source,
        output,
    }
}
pub(super) fn bridge() -> (Built, BlockId) {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, source, _, output) =
        super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    let entry = g.module.functions[id].entry_block.unwrap();
    // SOURCE: producer ordering: project the ordinary RcHeap owner before the
    // source call, then observe its result tag; the physical bridge is Retain-only.
    let fun = &mut g.module.functions[id];
    let at = fun.blocks[entry]
        .instructions
        .iter()
        .position(|i| {
            matches!(
                fun.instructions[*i].operation,
                Instruction::BorrowProjection { .. }
            )
        })
        .unwrap();
    let projection = fun.blocks[entry].instructions.remove(at);
    let call = fun.blocks[entry]
        .instructions
        .iter()
        .position(|i| {
            matches!(
                fun.instructions[*i].operation,
                Instruction::CallStatic { .. }
            )
        })
        .unwrap();
    fun.blocks[entry].instructions.insert(call, projection);
    (
        Built {
            g,
            id,
            entry,
            destination,
            source,
            output,
        },
        via,
    )
}
pub(super) fn constant(f: &mut Built, block: BlockId) -> ValueId {
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let v = b.append_instruction(
        block,
        Instruction::IConst { value: 7 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    v
}
pub(super) fn add(f: &mut Built, block: BlockId, lhs: ValueId, rhs: ValueId) -> ValueId {
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let v = b.append_instruction(
        block,
        Instruction::IAddWrapping { lhs, rhs },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    v
}

pub(super) fn compare(f: &mut Built, block: BlockId, lhs: ValueId, rhs: ValueId) -> ValueId {
    assert_eq!(
        f.g.module.functions[f.id].values[lhs].lir_type,
        LirType::I64
    );
    assert_eq!(
        f.g.module.functions[f.id].values[lhs].representation,
        f.g.module.representations.builtins.machine_i64
    );
    assert_eq!(
        f.g.module.functions[f.id].values[lhs].lir_type,
        f.g.module.functions[f.id].values[rhs].lir_type
    );
    assert_eq!(
        f.g.module.functions[f.id].values[lhs].representation,
        f.g.module.functions[f.id].values[rhs].representation
    );
    let rep = f.g.module.representations.builtins.boolean;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let result = b.append_instruction(
        block,
        Instruction::ICmp {
            cond: crate::lir::inst::IntCondition::Eq,
            lhs,
            rhs,
        },
        &[rep],
        &[LirType::Bool],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    result
}
pub(super) fn prefix(f: &mut Built) -> ValueId {
    let e = f.entry;
    let x = constant(f, e);
    let y = constant(f, e);
    let z = add(f, e, x, y);
    f.g.module.functions[f.id].blocks[e]
        .instructions
        .rotate_right(3);
    z
}
pub(super) fn scalar_call(f: &mut Built, value: ValueId) -> ValueId {
    use crate::lir::types::{
        AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
    };
    let rep = f.g.module.functions[f.id].values[value].representation;
    let ty = f.g.module.functions[f.id].values[value].lir_type.clone();
    // SOURCE: legacy literal; future Q2 profile migration must include this producer.
    let abi = AbiSignature {
        params: smallvec::smallvec![AbiParameter {
            ty: ty.clone(),
            representation: rep,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Trivial
        }],
        returns: smallvec::smallvec![AbiResult {
            ty: ty.clone(),
            representation: rep,
            ownership: ResultOwnership::Trivial
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let mut target =
        LirFunction::new_runtime_shim("tag.scalar.identity".into(), abi, SourceAnchor::default());
    let mut b = LirFunctionBuilder::new(&mut target);
    let e = b.create_block();
    b.set_entry_block(e).unwrap();
    let p = b.append_block_parameter(e, rep, ty.clone(), SourceAnchor::default());
    b.terminate(
        e,
        Terminator::Return {
            values: smallvec::smallvec![p],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let target = f.g.module.functions.push(target);
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let v = b.append_instruction(
        f.entry,
        Instruction::CallStatic {
            function: target,
            args: smallvec::smallvec![value],
        },
        &[rep],
        &[ty],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    v
}
#[test]
fn p3b2b14_parent_scalar_comparison_preserves_complete_direct_tuple() {
    let mut f = direct();
    let e = f.entry;
    let t = constant(&mut f, e);
    compare(&mut f, e, t, t);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let Terminator::Jump { args, .. } = &f.g.module.functions[f.id].blocks[e]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    assert_eq!(args.as_slice(), f.source.as_slice());
}
#[test]
fn p3b2b14_parent_real_promotion_bridge_with_comparison_stays_accepted() {
    let (mut f, via) = bridge();
    let e = f.entry;
    let t = constant(&mut f, e);
    compare(&mut f, e, t, t);
    OwnershipValidator::validate(&f.g.module).unwrap();
    assert!(
        !f.g.module.functions[f.id].blocks[via]
            .instructions
            .is_empty()
    );
    assert!(
        f.g.module.functions[f.id].blocks[via]
            .instructions
            .iter()
            .all(|i| matches!(
                f.g.module.functions[f.id].instructions[*i].operation,
                Instruction::Retain { .. }
            ))
    );
    assert!(
        f.g.module.functions[f.id]
            .ownership_provenance
            .edge_plans
            .iter()
            .any(|p| p.edge.source == e && p.edge.successor_ordinal == 0 && !p.actions.is_empty())
    );
}
