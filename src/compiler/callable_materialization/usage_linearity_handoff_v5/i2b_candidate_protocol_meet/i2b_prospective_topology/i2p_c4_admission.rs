//! C4 Slice 1 early logical admission operand Q_L2. Checked scalar arithmetic
//! only: it authenticates no source, allocates nothing and charges no observer.

use super::*;

fn mul(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_mul(b).ok_or(Error::Arithmetic)
}

fn sum(values: impl IntoIterator<Item = usize>) -> Result<usize, Error> {
    values.into_iter().try_fold(0, add)
}

/// Scalar operands the caller has already acquired. Old and fresh residency
/// are distinct owners, even when their sizes are equal.
pub(super) struct Operands<'a> {
    pub(super) source_records: usize,
    pub(super) old_resident: Option<usize>,
    pub(super) fresh_resident: usize,
    pub(super) fixture_ordinals: usize,
    pub(super) extents: &'a transport::Extents,
}

/// Branch operands and their total. `sb` is the capacity of each of the two
/// seed buffers, not a successful seed count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Parts {
    pub(super) r0: usize,
    pub(super) sb: usize,
    pub(super) k: usize,
    pub(super) producer: usize,
    pub(super) transport: usize,
    pub(super) reverse: usize,
    pub(super) total: usize,
}

/// Q_L2 = R0 + max(producer, transport, reverse). Every active checked
/// operation returns `Error::Arithmetic` on overflow. Inactive selected-transport
/// and definition-array terms are never evaluated.
pub(super) fn q_l2(x: &Operands<'_>) -> Result<Parts, Error> {
    let t = x.extents;
    let r0 = sum([
        x.source_records,
        x.old_resident.unwrap_or(0),
        x.fresh_resident,
        16,
        x.fixture_ordinals,
    ])?;
    // The all-arena kind census gates the arrays, not definitions > 0: an
    // unreachable construction kind still selects structural storage.
    let structural = t.b12_kinds != [0; 3];
    let (seeds, k) = if t.selected {
        let sb = add(t.application_calls, t.binding_uses)?;
        let k = sum([
            mul(4, t.graph_nodes)?,
            t.child_edges,
            1,
            t.roots,
            t.origins,
            t.census_lets,
            t.census_lambdas,
            t.census_lambda_layers,
            mul(3, t.definitions)?,
            t.stages,
            t.parameters,
            mul(2, t.references)?,
            mul(3, t.application_calls)?,
            mul(4, t.bindings)?,
            mul(3, t.binding_uses)?,
        ])?;
        (Some(sb), k)
    } else {
        // The root map is retained without selected transport.
        (None, t.roots)
    };
    let arrays = |rate: usize, fixed: usize| -> Result<usize, Error> {
        if structural {
            add(mul(rate, t.definitions)?, fixed)
        } else {
            Ok(0)
        }
    };
    let producer = arrays(6, 1)?;
    let mut transport = add(arrays(5, 1)?, k)?;
    if let Some(sb) = seeds {
        // Captured and requeried seeds are two live buffers.
        transport = add(transport, mul(2, sb)?)?;
    }
    let mut reverse = arrays(11, 2)?;
    if let Some(sb) = seeds {
        reverse = add(reverse, sb)?;
    }
    let total = add(r0, producer.max(transport).max(reverse))?;
    Ok(Parts {
        r0,
        sb: seeds.unwrap_or(0),
        k,
        producer,
        transport,
        reverse,
        total,
    })
}

// Expected values below are hand-derived from the selected formula. Scalar
// operands are synthetic arithmetic controls, not lawful source populations or
// admission results; integrated exact/one-short controls remain the caller's.
#[cfg(test)]
mod tests {
    use super::*;

    const MAX: usize = usize::MAX;
    // Any nonzero all-arena census; only the gate enters Q_L2.
    const KINDS: [usize; 3] = [0, 0, 1];

    fn q(
        source_records: usize,
        old_resident: Option<usize>,
        fresh_resident: usize,
        fixture_ordinals: usize,
        extents: &transport::Extents,
    ) -> Result<Parts, Error> {
        q_l2(&Operands {
            source_records,
            old_resident,
            fresh_resident,
            fixture_ordinals,
            extents,
        })
    }

    #[track_caller]
    fn edge(fits: Result<Parts, Error>, over: Result<Parts, Error>) {
        assert_eq!(fits.map(|p| p.total), Ok(MAX));
        assert_eq!(over, Err(Error::Arithmetic));
    }

    // Growth of (K, sb, transport, reverse) when one field grows by one, on a
    // selected structural base with d = 0.
    fn growth(change: fn(&mut transport::Extents)) -> (usize, usize, usize, usize) {
        let base = transport::Extents {
            selected: true,
            b12_kinds: KINDS,
            ..Default::default()
        };
        let mut x = base;
        change(&mut x);
        let before = q(0, None, 0, 0, &base).unwrap();
        let after = q(0, None, 0, 0, &x).unwrap();
        (
            after.k - before.k,
            after.sb - before.sb,
            after.transport - before.transport,
            after.reverse - before.reverse,
        )
    }

    // Selected without arrays: Q = 17 + rate*n + child_edges, where the rate
    // includes both seed buffers and child_edges pads the remainder.
    #[track_caller]
    fn selected_edge(set: fn(&mut transport::Extents, usize), coefficient: usize, rate: usize) {
        let at = |n, child_edges| {
            let mut x = transport::Extents {
                selected: true,
                child_edges,
                ..Default::default()
            };
            set(&mut x, n);
            q(0, None, 0, 0, &x)
        };
        let (n, pad) = ((MAX - 17) / rate, (MAX - 17) % rate);
        edge(at(n, pad), at(n, pad + 1));
        // The multiplication itself overflows.
        assert_eq!(at(MAX / coefficient + 1, 0), Err(Error::Arithmetic));
    }

    #[test]
    fn c4_q_l2_w2_branches_and_distinct_residency() {
        // R-W2: d = 2, selected = false, roots = 0, no seeds. R0's operands
        // are synthetic; the fixture's owning-field census is A's operand.
        let w2 = transport::Extents {
            definitions: 2,
            b12_kinds: KINDS,
            ..Default::default()
        };
        // R0 = 100 + 7 + 9 + 16 + 3 = 135; branches 13 / 11 / 24.
        assert_eq!(
            q(100, Some(7), 9, 3, &w2),
            Ok(Parts {
                r0: 135,
                sb: 0,
                k: 0,
                producer: 13,
                transport: 11,
                reverse: 24,
                total: 159,
            })
        );
        // Each resident owner contributes on its own.
        assert_eq!(q(100, Some(8), 9, 3, &w2).map(|p| p.total), Ok(160));
        assert_eq!(q(100, Some(7), 10, 3, &w2).map(|p| p.total), Ok(160));
        assert_eq!(q(100, None, 9, 3, &w2).map(|p| p.total), Ok(152));
        // Equal sizes are still two owners: 100 + 9 + 9 + 16 + 3.
        assert_eq!(q(100, Some(9), 9, 3, &w2).map(|p| p.r0), Ok(137));
    }

    #[test]
    fn c4_q_l2_empty_and_root_only_skip_arrays_and_seeds() {
        let empty = transport::Extents::default();
        // R0 = 5 + 11 + 16 = 32.
        assert_eq!(
            q(5, None, 11, 0, &empty),
            Ok(Parts {
                r0: 32,
                sb: 0,
                k: 0,
                producer: 0,
                transport: 0,
                reverse: 0,
                total: 32,
            })
        );
        let root = transport::Extents { roots: 1, ..empty };
        assert_eq!(
            q(5, None, 11, 0, &root),
            Ok(Parts {
                r0: 32,
                sb: 0,
                k: 1,
                producer: 0,
                transport: 1,
                reverse: 0,
                total: 33,
            })
        );
    }

    #[test]
    fn c4_q_l2_selected_transport_counts_every_k_term_and_both_seed_buffers() {
        // Every K term is nonzero and distinct. Origin slots, layers and
        // occurrences are not K terms. sb is calls + uses, a capacity.
        let x = transport::Extents {
            selected: true,
            definitions: 3,
            source_authority: true,
            origin_slots: 1000,
            origins: 3,
            census_lets: 4,
            census_lambdas: 6,
            census_lambda_layers: 8,
            layers: 2000,
            graph_nodes: 5,
            occurrences: 3000,
            child_edges: 7,
            roots: 2,
            stages: 10,
            parameters: 11,
            references: 12,
            application_calls: 13,
            bindings: 14,
            binding_uses: 15,
            b12_kinds: KINDS,
        };
        // K = 4*5 + 7 + 1 + 2 + 3 + 4 + 6 + 8 + 3*3 + 10 + 11 + 2*12
        //     + 3*13 + 4*14 + 3*15 = 245; sb = 13 + 15 = 28; d = 3.
        // producer 6*3 + 1 = 19; transport 5*3 + 1 + 245 + 2*28 = 317;
        // reverse 11*3 + 2 + 28 = 63. R0 = 40 + 6 + 8 + 16 = 70.
        assert_eq!(
            q(40, Some(6), 8, 0, &x),
            Ok(Parts {
                r0: 70,
                sb: 28,
                k: 245,
                producer: 19,
                transport: 317,
                reverse: 63,
                total: 387,
            })
        );
    }

    #[test]
    fn c4_q_l2_each_k_term_has_its_selected_coefficient() {
        assert_eq!(growth(|x| x.graph_nodes += 1), (4, 0, 4, 0));
        assert_eq!(growth(|x| x.child_edges += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.roots += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.origins += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.census_lets += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.census_lambdas += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.census_lambda_layers += 1), (1, 0, 1, 0));
        // K's 3 plus transport's 5 per definition; reverse's 11.
        assert_eq!(growth(|x| x.definitions += 1), (3, 0, 8, 11));
        assert_eq!(growth(|x| x.stages += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.parameters += 1), (1, 0, 1, 0));
        assert_eq!(growth(|x| x.references += 1), (2, 0, 2, 0));
        // K's 3 plus one slot in each seed buffer; reverse holds one.
        assert_eq!(growth(|x| x.application_calls += 1), (3, 1, 5, 1));
        assert_eq!(growth(|x| x.bindings += 1), (4, 0, 4, 0));
        assert_eq!(growth(|x| x.binding_uses += 1), (3, 1, 5, 1));
        // Not K terms.
        assert_eq!(growth(|x| x.occurrences += 1), (0, 0, 0, 0));
        assert_eq!(growth(|x| x.origin_slots += 1), (0, 0, 0, 0));
        assert_eq!(growth(|x| x.layers += 1), (0, 0, 0, 0));
        assert_eq!(growth(|x| x.source_authority = true), (0, 0, 0, 0));
    }

    #[test]
    fn c4_q_l2_transport_then_reverse_branch_wins() {
        // K = 1 + 3d + 3*2 + 3*3 and sb = 5, so transport = 8d + 27 and
        // reverse = 11d + 7: transport wins at d = 6, reverse at d = 7.
        let x = |definitions| transport::Extents {
            selected: true,
            definitions,
            application_calls: 2,
            binding_uses: 3,
            b12_kinds: KINDS,
            ..Default::default()
        };
        assert_eq!(
            q(0, None, 0, 0, &x(6)),
            Ok(Parts {
                r0: 16,
                sb: 5,
                k: 34,
                producer: 37,
                transport: 75,
                reverse: 73,
                total: 91,
            })
        );
        assert_eq!(
            q(0, None, 0, 0, &x(7)),
            Ok(Parts {
                r0: 16,
                sb: 5,
                k: 37,
                producer: 43,
                transport: 83,
                reverse: 84,
                total: 100,
            })
        );
    }

    #[test]
    fn c4_q_l2_any_arena_kind_selects_structural_storage() {
        let branches = |x: &transport::Extents| {
            q(0, None, 0, 0, x).map(|p| (p.producer, p.transport, p.reverse, p.total))
        };
        // A kind with no reachable use still selects the arrays; definition
        // count and graph size alone never do.
        for kinds in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let x = transport::Extents {
                definitions: 2,
                graph_nodes: MAX,
                b12_kinds: kinds,
                ..Default::default()
            };
            assert_eq!(branches(&x), Ok((13, 11, 24, 40)));
        }
        let no_kind = transport::Extents {
            definitions: 2,
            graph_nodes: MAX,
            ..Default::default()
        };
        assert_eq!(branches(&no_kind), Ok((0, 0, 0, 16)));
        // A kind with no definitions keeps storage_bound's fixed 1 and 1; the
        // card's new reverse branch adds its own fixed 2, so Q = R0 + 2.
        let no_definitions = transport::Extents {
            b12_kinds: KINDS,
            ..Default::default()
        };
        assert_eq!(branches(&no_definitions), Ok((1, 1, 2, 18)));
    }

    #[test]
    fn c4_q_l2_inactive_terms_with_max_operands_are_not_evaluated() {
        // selected = false: every selected-transport field holds usize::MAX.
        let unselected = transport::Extents {
            origins: MAX,
            census_lets: MAX,
            census_lambdas: MAX,
            census_lambda_layers: MAX,
            graph_nodes: MAX,
            child_edges: MAX,
            stages: MAX,
            parameters: MAX,
            references: MAX,
            application_calls: MAX,
            bindings: MAX,
            binding_uses: MAX,
            ..Default::default()
        };
        // Neither arrays nor seeds, so definitions is inactive too.
        let empty = transport::Extents {
            definitions: MAX,
            ..unselected
        };
        assert_eq!(q(5, None, 11, 0, &empty).map(|p| p.total), Ok(32));
        let root = transport::Extents { roots: 1, ..empty };
        assert_eq!(q(5, None, 11, 0, &root).map(|p| p.total), Ok(33));
        // Arrays without seeds: W2's result is unchanged.
        let w2 = transport::Extents {
            definitions: 2,
            b12_kinds: KINDS,
            ..unselected
        };
        assert_eq!(q(100, Some(7), 9, 3, &w2).map(|p| p.total), Ok(159));
        // Seeds without arrays: 5d, 6d and 11d would overflow; K's 3d fits.
        let d = MAX / 4;
        assert!(d.checked_mul(5).is_none());
        let x = transport::Extents {
            selected: true,
            definitions: d,
            ..Default::default()
        };
        assert_eq!(q(0, None, 0, 0, &x).map(|p| p.total), Ok(16 + 3 * d + 1));
    }

    #[test]
    fn c4_q_l2_exact_usize_boundary_and_overflow_per_family() {
        let none = transport::Extents::default();
        // Residency and fixture ordinals: R0 = operand + 16.
        edge(
            q(MAX - 16, None, 0, 0, &none),
            q(MAX - 15, None, 0, 0, &none),
        );
        edge(
            q(0, Some(MAX - 16), 0, 0, &none),
            q(0, Some(MAX - 15), 0, 0, &none),
        );
        edge(
            q(0, None, MAX - 16, 0, &none),
            q(0, None, MAX - 15, 0, &none),
        );
        edge(
            q(0, None, 0, MAX - 16, &none),
            q(0, None, 0, MAX - 15, &none),
        );
        // All four R0 operands nonzero: every partial sum fits.
        let quarter = MAX / 4;
        let rest = MAX - 16 - 3 * quarter;
        edge(
            q(quarter, Some(quarter), quarter, rest, &none),
            q(quarter, Some(quarter), quarter, rest + 1, &none),
        );
        // K without selected transport is the root map.
        let roots = |roots| transport::Extents { roots, ..none };
        edge(
            q(0, None, 0, 0, &roots(MAX - 16)),
            q(0, None, 0, 0, &roots(MAX - 15)),
        );
        // Selected K. Calls and uses also fill both seed buffers (rate 5).
        // A doubled seed capacity cannot overflow alone: K >= 3 * sb.
        let child_edges = |c| transport::Extents {
            selected: true,
            child_edges: c,
            ..none
        };
        edge(
            q(0, None, 0, 0, &child_edges(MAX - 17)),
            q(0, None, 0, 0, &child_edges(MAX - 16)),
        );
        selected_edge(|x, n| x.graph_nodes = n, 4, 4);
        selected_edge(|x, n| x.definitions = n, 3, 3);
        selected_edge(|x, n| x.references = n, 2, 2);
        selected_edge(|x, n| x.bindings = n, 4, 4);
        selected_edge(|x, n| x.application_calls = n, 3, 5);
        selected_edge(|x, n| x.binding_uses = n, 3, 5);
        // Arrays without seeds: reverse 11d + 2 is the largest branch, and
        // source_records pads the remainder.
        let arrays = |d| transport::Extents {
            definitions: d,
            b12_kinds: KINDS,
            ..none
        };
        let (d, pad) = ((MAX - 18) / 11, (MAX - 18) % 11);
        edge(
            q(pad, None, 0, 0, &arrays(d)),
            q(pad + 1, None, 0, 0, &arrays(d)),
        );
        // The producer's 6d and the reverse 11d multiplications overflow alone.
        assert_eq!(
            q(0, None, 0, 0, &arrays(MAX / 6 + 1)),
            Err(Error::Arithmetic)
        );
        assert_eq!(
            q(0, None, 0, 0, &arrays(MAX / 11 + 1)),
            Err(Error::Arithmetic)
        );
        // Arrays and selected transport, transport largest: with d = 1,
        // producer 7, reverse 13, transport 6 + (1 + 3 + child_edges).
        let both = |c| transport::Extents {
            selected: true,
            definitions: 1,
            child_edges: c,
            b12_kinds: KINDS,
            ..none
        };
        edge(
            q(0, None, 0, 0, &both(MAX - 26)),
            q(0, None, 0, 0, &both(MAX - 25)),
        );
        // Final R0 + max: R0 = MAX - 24 and max = 24 fit; one more does not.
        edge(
            q(MAX - 40, None, 0, 0, &arrays(2)),
            q(MAX - 39, None, 0, 0, &arrays(2)),
        );
    }

    #[test]
    fn c4_q_l2_first_overflow_inside_k_transport_and_reverse_sums() {
        // Each input first overflows inside the named sum, before R0 + max;
        // every earlier operation fits. A wrapping sum there would return a
        // small Ok total instead of the error.
        // K's fold: 0 + 0 + MAX, then its constant 1.
        let k = transport::Extents {
            selected: true,
            child_edges: MAX,
            ..Default::default()
        };
        assert_eq!(q(0, None, 0, 0, &k), Err(Error::Arithmetic));
        // Transport + K: K = (MAX - 5) + 1 + 3*1 = MAX - 1; 6 + K overflows.
        let transport_k = transport::Extents {
            selected: true,
            definitions: 1,
            child_edges: MAX - 5,
            b12_kinds: KINDS,
            ..Default::default()
        };
        assert_eq!(q(0, None, 0, 0, &transport_k), Err(Error::Arithmetic));
        // Transport + 2sb: sb = 3 and K = (MAX - 12) + 1 + 3*3 = MAX - 2 is
        // the whole transport so far; adding 6 overflows.
        let transport_seeds = transport::Extents {
            selected: true,
            child_edges: MAX - 12,
            application_calls: 3,
            ..Default::default()
        };
        assert_eq!(q(0, None, 0, 0, &transport_seeds), Err(Error::Arithmetic));
        // Reverse + sb: d = MAX / 11 leaves 11d + 2 within 2 of MAX (MAX - 2
        // on 64 bits); producer 6d + 1 and transport 8d + 17 fit; adding
        // sb = 3 overflows.
        let reverse_seeds = transport::Extents {
            selected: true,
            definitions: MAX / 11,
            application_calls: 3,
            b12_kinds: KINDS,
            ..Default::default()
        };
        assert_eq!(q(0, None, 0, 0, &reverse_seeds), Err(Error::Arithmetic));
    }
}
