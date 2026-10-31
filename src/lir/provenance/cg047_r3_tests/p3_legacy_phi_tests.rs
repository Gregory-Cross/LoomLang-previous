//! PROPOSED / NOT RUN: preservation controls mountable on the raw parent.
use super::*;

pub(super) fn parallel_chain() -> Chain {
    let (mut module, id, roots) = same_atom_chain(1);
    let function = &mut module.functions[id];
    let entry = function.entry_block.unwrap();
    let terminal = function.blocks[entry].terminator.as_mut().unwrap();
    let Terminator::Jump { target, args } = terminal.operation.clone() else {
        unreachable!()
    };
    terminal.operation = Terminator::Switch {
        discriminant: args[0],
        arms: vec![crate::lir::inst::SwitchArm {
            value: 0,
            target,
            args: args.clone(),
        }],
        default_target: target,
        default_args: args,
    };
    (module, id, roots)
}

#[test]
fn p3a_legacy_parallel_edges_preserve_the_complete_group() {
    let (module, id, roots) = parallel_chain();
    let (tag, atom) = roots[1];
    let function = &module.functions[id];
    let result = local_sum_cleanup(&module, function, tag, atom)
        .unwrap()
        .unwrap();
    assert_eq!(
        function.ownership_provenance.bundles[result.0].values[0],
        tag
    );
    assert_eq!(result.2, SumVariant::Left);
    assert_eq!(
        native_roots(&module, id),
        std::collections::HashSet::from([atom])
    );
}

#[test]
fn p3a_legacy_cold_queries_preserve_cached_answers_and_refusals() {
    let (module, id, roots) = same_atom_chain(12);
    let function = &module.functions[id];
    let mut memo = LocalSumCleanupMemo::default();
    let (tag, atom) = roots[12];
    let final_answer = local_sum_cleanup_in(&module, function, tag, atom, &mut memo).unwrap();
    assert!(final_answer.is_some());
    let work = memo.visits();
    for (tag, atom) in roots {
        assert!(
            local_sum_cleanup_in(&module, function, tag, atom, &mut memo)
                .unwrap()
                .is_some()
        );
    }
    assert_eq!(memo.visits(), work);
    assert_eq!(
        local_sum_cleanup_in(&module, function, tag, atom, &mut memo).unwrap(),
        final_answer
    );
    assert_eq!(
        native_roots(&module, id),
        std::collections::HashSet::from([atom])
    );
}
