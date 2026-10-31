//! CG058-R2: proving a same-variant phi DAG is linear in its atoms and edges.
use super::*;
use crate::lir::ids::MaterializedSumLayoutId;
use crate::lir::inst::SumVariant;
use crate::lir::module::LirModule;
use smallvec::smallvec;

fn edge(source: u32, atom: OwnershipAtomId) -> OwnershipPhiIncoming {
    OwnershipPhiIncoming {
        edge: CfgEdgeId {
            source: BlockId::from_u32(source),
            successor_ordinal: 0,
        },
        atom,
    }
}

fn construction(variant: SumVariant) -> OwnershipAtomSource {
    OwnershipAtomSource::SumConstruction {
        layout: MaterializedSumLayoutId::from_u32(0),
        variant,
    }
}

/// Each level joins the previous outer atom with a fresh Left construction in
/// two inner phis, then joins the inner phis. Without a memo the proof
/// re-traverses the shared outer atom from both inner phis: about k * 2^k.
fn dag(levels: u32) -> (OwnershipProvenance, OwnershipAtomId) {
    let representation = LirModule::new().representations.builtins.sum_tag;
    let mut p = OwnershipProvenance::new();
    let mut outer = p.create_owned_atom(representation, construction(SumVariant::Left));
    let mut block = 0;
    let mut next = || {
        block += 1;
        block
    };
    for _ in 0..levels {
        let a = p.create_owned_atom(representation, construction(SumVariant::Left));
        let b = p.create_owned_atom(representation, construction(SumVariant::Left));
        let j = p.create_owned_phi(
            representation,
            smallvec![edge(next(), outer), edge(next(), a)],
        );
        let k = p.create_owned_phi(
            representation,
            smallvec![edge(next(), outer), edge(next(), b)],
        );
        outer = p.create_owned_phi(representation, smallvec![edge(next(), j), edge(next(), k)]);
    }
    (p, outer)
}

#[test]
fn cg058_r2_same_variant_phi_dag_proof_is_linear() {
    let proved = Some((MaterializedSumLayoutId::from_u32(0), SumVariant::Left));
    for levels in [1u32, 8, 24] {
        let (p, top) = dag(levels);
        let mut memo = LocalSumCleanupMemo::default();
        assert_eq!(local_sum_lineage(&p, top, &mut memo), proved);
        // Each of the 1 + 5k atoms expands once and each of the 6k phi edges
        // is examined once: 1 + 11k visits, against about k * 2^k without it.
        let expected = 1 + 11 * u64::from(levels);
        assert_eq!(memo.visits(), expected);
        // A second proof within the same function costs nothing more.
        assert_eq!(local_sum_lineage(&p, top, &mut memo), proved);
        assert_eq!(memo.visits(), expected);
        println!("CG058_R2 levels={levels} visits={}", memo.visits());
    }
}

#[test]
fn cg058_r2_memo_keeps_cycle_and_mixed_variant_refusals() {
    let representation = LirModule::new().representations.builtins.sum_tag;
    let mut p = OwnershipProvenance::new();
    let left = p.create_owned_atom(representation, construction(SumVariant::Left));
    let right = p.create_owned_atom(representation, construction(SumVariant::Right));
    let cyclic = p.create_owned_phi(representation, smallvec![edge(1, left)]);
    let phi = OwnershipPhiId::from_u32(p.phis.len() as u32 - 1);
    p.phis[phi].incoming.push(edge(2, cyclic));
    let mixed = p.create_owned_phi(representation, smallvec![edge(3, left), edge(4, right)]);
    let above_cycle = p.create_owned_phi(representation, smallvec![edge(5, cyclic)]);
    let mut memo = LocalSumCleanupMemo::default();
    assert_eq!(local_sum_lineage(&p, cyclic, &mut memo), None);
    assert_eq!(local_sum_lineage(&p, mixed, &mut memo), None);
    assert_eq!(local_sum_lineage(&p, above_cycle, &mut memo), None);
    // A memoized refusal never leaks into an independent proved atom.
    assert_eq!(
        local_sum_lineage(&p, left, &mut memo),
        Some((MaterializedSumLayoutId::from_u32(0), SumVariant::Left))
    );
    // The same answers from fresh memos: memoization changes no result.
    for (atom, expected) in [
        (cyclic, None),
        (mixed, None),
        (above_cycle, None),
        (
            right,
            Some((MaterializedSumLayoutId::from_u32(0), SumVariant::Right)),
        ),
    ] {
        assert_eq!(
            local_sum_lineage(&p, atom, &mut LocalSumCleanupMemo::default()),
            expected
        );
    }
}
