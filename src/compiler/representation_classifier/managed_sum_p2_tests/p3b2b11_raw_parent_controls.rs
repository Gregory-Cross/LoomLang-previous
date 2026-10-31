//! PROPOSED / NOT RUN: old API controls; no new semantic-edge API call.
use super::*;
use crate::lir::function::BlockOrigin;
use crate::lir::provenance::CfgEdgeId;

pub(super) fn trampoline(
    g: &mut Group,
) -> (
    LirFunctionId,
    BlockId,
    BlockId,
    Vec<ValueId>,
    Vec<ValueId>,
    Vec<ValueId>,
) {
    let (id, via, middle) = super::p3b2b_raw_parent_controls::renamed_result(g, false);
    let fun = &mut g.module.functions[id];
    let entry = fun.entry_block.unwrap();
    let Terminator::Jump { args, .. } = &fun.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let input = args.to_vec();
    let mut b = LirFunctionBuilder::new(fun);
    let destination = b.create_block();
    let parameters = g
        .abi
        .returns
        .iter()
        .map(|r| {
            b.append_block_parameter(destination, r.representation, r.ty, SourceAnchor::default())
        })
        .collect::<Vec<_>>();
    b.function_mut().blocks[via].origin = BlockOrigin::OwnershipTrampoline {
        original_edge: CfgEdgeId {
            source: entry,
            successor_ordinal: 0,
        },
        destination,
    };
    b.function_mut().blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: middle.iter().copied().collect(),
    };
    b.terminate(
        destination,
        Terminator::Return {
            values: parameters.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    (id, via, destination, input, middle, parameters)
}

#[test]
fn p3b2b11_parent_whole_tuple_trampoline_forwarding_stays_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_existing_promotion(&mut g, id, via, destination);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b2b11_parent_unsafe_unguarded_phi_read_stays_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
}
