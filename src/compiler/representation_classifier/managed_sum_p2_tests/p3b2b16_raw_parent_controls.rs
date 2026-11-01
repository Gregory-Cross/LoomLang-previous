//! PROPOSED: old-API producer-shaped promotions; no B16 API reference.
use super::*;
pub(super) fn single() -> (super::p3b2b14_raw_parent_controls::Built, BlockId) {
    super::p3b2b14_raw_parent_controls::bridge()
}
pub(super) fn parallel() -> super::p3b2b14_raw_parent_controls::Built {
    let mut f = super::p3b2b14_raw_parent_controls::direct();
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let args: smallvec::SmallVec<[ValueId; 4]> = f.source.iter().copied().collect();
    f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.source[0],
        arms: vec![
            SwitchArm {
                value: u64::from(d.layout.tag.left),
                target: f.destination,
                args: args.clone(),
            },
            SwitchArm {
                value: u64::from(d.layout.tag.right),
                target: f.destination,
                args: args.clone(),
            },
        ],
        default_target: f.destination,
        default_args: args,
    };
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    // SOURCE: match producer order: projection before the actual group birth.
    let fun = &mut f.g.module.functions[f.id];
    let at = fun.blocks[f.entry]
        .instructions
        .iter()
        .position(|i| {
            matches!(
                fun.instructions[*i].operation,
                Instruction::BorrowProjection { .. }
            )
        })
        .unwrap();
    let projection = fun.blocks[f.entry].instructions.remove(at);
    let call = fun.blocks[f.entry]
        .instructions
        .iter()
        .position(|i| {
            matches!(
                fun.instructions[*i].operation,
                Instruction::CallStatic { .. }
            )
        })
        .unwrap();
    fun.blocks[f.entry].instructions.insert(call, projection);
    f
}
#[test]
fn p3b2b16_parent_real_promotion_bridge_stays_accepted() {
    let (f, _) = single();
    OwnershipValidator::validate(&f.g.module).unwrap();
}
#[test]
fn p3b2b16_parent_parallel_promotions_forward_every_owner() {
    let f = parallel();
    OwnershipValidator::validate(&f.g.module).unwrap();
}
