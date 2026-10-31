//! PROPOSED / NOT RUN: existing-validator acceptance witnesses on the B2A parent.
use super::*;

pub(super) fn renamed_result(g: &mut Group, read: bool) -> (LirFunctionId, BlockId, Vec<ValueId>) {
    let (id, _, values) = super::p3b2_raw_parent_controls::result_body(g, false);
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let mut b = LirFunctionBuilder::new(f);
    let target = b.create_block();
    let parameters = g
        .abi
        .returns
        .iter()
        .map(|r| b.append_block_parameter(target, r.representation, r.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target,
        args: values.iter().copied().collect(),
    };
    if read {
        let rep = g.module.representations.builtins.machine_i64;
        b.append_instruction(
            target,
            Instruction::IAddWrapping {
                lhs: parameters[1],
                rhs: parameters[1],
            },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        );
    }
    b.terminate(
        target,
        Terminator::Return {
            values: parameters.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    (id, target, parameters)
}

#[test]
fn p3b2b_parent_complete_result_rename_forwarding_is_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    renamed_result(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b2b_parent_unguarded_renamed_result_read_is_currently_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
}
