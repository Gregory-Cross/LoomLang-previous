//! SOURCE Q53-F01 author controls: real suffix scalar metadata, both orders.
use super::*;
use crate::lir::function::{NativeEnvironmentOrigin, OwnedOrigin, ValueOwnership};
use crate::lir::provenance::OwnershipAtomSource;
fn scalar_site(c: &CaseWitness, site: usize) -> BlockId {
    [c.p.w.declaration.destination, c.left, c.right][site]
}
fn append_scalar(c: &mut CaseWitness, site: usize, count: usize) -> (InstId, Vec<ValueId>) {
    let block = scalar_site(c, site);
    let repr = c.p.w.module.representations.builtins.machine_i64;
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    let mut b = LirFunctionBuilder::new(f);
    let values = b.append_instruction(
        block,
        Instruction::IConst { value: 7 },
        &vec![repr; count],
        &vec![LirType::I64; count],
        SourceAnchor::default(),
    );
    let instruction = *b.function().blocks[block].instructions.last().unwrap();
    b.finish().unwrap();
    (instruction, values.iter().copied().collect())
}
fn own_result(c: &mut CaseWitness, value: ValueId) {
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    let atom = f.ownership_provenance.create_owned_atom(
        f.values[value].representation,
        OwnershipAtomSource::CallResult,
    );
    f.values[value].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    f.values[value].ownership_atom = Some(atom).into();
}
fn scalar_result(c: &CaseWitness, instruction: InstId) -> ValueId {
    c.p.w.module.functions[c.p.w.declaration.function].instructions[instruction].results[0]
}
fn bad_result(c: &CaseWitness) {
    refuse(c, "scalar suffix result metadata is not inert machine I64");
}
#[test]
fn k4ar2_plain_iconst_all_suffix_sites_preserves_full_source_cleanup_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let before = observe_case(&c.p.w.module, pair_declaration(&c.p))
                .unwrap()
                .source()
                .edges()
                .iter()
                .map(|e| e.cleanup().to_vec())
                .collect::<Vec<_>>();
            append_scalar(&mut c, site, 1);
            baseline(&c.p.w);
            let a = observe_case(&c.p.w.module, pair_declaration(&c.p)).unwrap();
            assert_eq!(
                a.source()
                    .edges()
                    .iter()
                    .map(|e| e.cleanup().to_vec())
                    .collect::<Vec<_>>(),
                before
            );
            assert_eq!(a.payload_reads().len(), 4);
            assert!(!a.case_consumption_examined());
        }
    }
}
#[test]
fn k4ar2_fresh_coherent_owned_iconst_at_join_is_refused_both_orders() {
    for order in [false, true] {
        let mut c = valid_case(order);
        let (_, v) = append_scalar(&mut c, 0, 1);
        own_result(&mut c, v[0]);
        bad_result(&c);
    }
}
#[test]
fn k4ar2_fresh_coherent_owned_left_iadd_result_is_refused_both_orders() {
    for order in [false, true] {
        let mut c = valid_case(order);
        let v = scalar_result(&c, c.left_read);
        own_result(&mut c, v);
        bad_result(&c);
    }
}
#[test]
fn k4ar2_fresh_coherent_owned_right_iadd_result_is_refused_both_orders() {
    for order in [false, true] {
        let mut c = valid_case(order);
        let v = scalar_result(&c, c.right_read);
        own_result(&mut c, v);
        bad_result(&c);
    }
}
#[test]
fn k4ar2_static_scalar_result_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].ownership =
                ValueOwnership::Static;
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_borrowed_scalar_result_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].ownership =
                ValueOwnership::Borrowed {
                    source: crate::lir::types::BorrowSource::Static,
                };
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_consumed_scalar_result_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].ownership =
                ValueOwnership::Consumed;
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_atom_bearing_trivial_scalar_result_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            own_result(&mut c, v[0]);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].ownership =
                ValueOwnership::Trivial;
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_wrong_physical_scalar_result_type_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].lir_type =
                LirType::Bool;
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_wrong_scalar_result_representation_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].representation =
                c.p.w.module.representations.builtins.boolean;
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_scalar_result_environment_root_metadata_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            let (_, v) = append_scalar(&mut c, site, 1);
            c.p.w.module.functions[c.p.w.declaration.function].values[v[0]].environment_origin =
                Some(NativeEnvironmentOrigin::RcHeap);
            bad_result(&c);
        }
    }
}
#[test]
fn k4ar2_missing_scalar_result_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            append_scalar(&mut c, site, 0);
            refuse(&c, "scalar suffix needs exactly one result");
        }
    }
}
#[test]
fn k4ar2_extra_scalar_result_is_refused_all_sites_both_orders() {
    for order in [false, true] {
        for site in 0..3 {
            let mut c = valid_case(order);
            append_scalar(&mut c, site, 2);
            refuse(&c, "scalar suffix needs exactly one result");
        }
    }
}
#[test]
fn k4ar2_unrelated_owner_is_not_an_inert_add_operand_both_orders() {
    for order in [false, true] {
        let mut c = valid_case(order);
        let function = c.p.w.declaration.function;
        let rep = c.p.w.module.representations.builtins.machine_i64;
        let unrelated = c.p.w.declaration.unrelated;
        let mut b = LirFunctionBuilder::new(&mut c.p.w.module.functions[function]);
        b.append_instruction(
            c.left,
            Instruction::IAddWrapping {
                lhs: c.left_value,
                rhs: unrelated,
            },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        b.finish().unwrap();
        refuse(
            &c,
            "scalar suffix operand metadata is not inert machine I64",
        );
    }
}
