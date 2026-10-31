//! PROPOSED / NOT RUN: old-API acceptance witnesses, not N2 activation evidence.
use super::*;
use crate::lir::ids::InstId;

pub(super) fn result_body(
    g: &mut Group,
    unchecked_read: bool,
) -> (LirFunctionId, InstId, Vec<ValueId>) {
    let target = pass_through(g);
    let mut f = LirFunction::new_declared(
        g.definition,
        "p3b2.parent.result".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let args = g
        .abi
        .params
        .iter()
        .map(|p| b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default()))
        .collect();
    let reps = g
        .abi
        .returns
        .iter()
        .map(|r| r.representation)
        .collect::<Vec<_>>();
    let types = g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
    let values = b
        .append_instruction(
            entry,
            Instruction::CallStatic {
                function: target,
                args,
            },
            &reps,
            &types,
            SourceAnchor::default(),
        )
        .to_vec();
    let call = *b.function().blocks[entry].instructions.last().unwrap();
    if unchecked_read {
        let rep = g.module.representations.builtins.machine_i64;
        b.append_instruction(
            entry,
            Instruction::IAddWrapping {
                lhs: values[1],
                rhs: values[1],
            },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        );
    }
    b.terminate(
        entry,
        Terminator::Return {
            values: values.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    (g.module.functions.push(f), call, values)
}

#[test]
fn p3b2_parent_complete_call_result_forwarding_is_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    result_body(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b2_parent_unchecked_call_result_read_is_currently_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    result_body(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
}
