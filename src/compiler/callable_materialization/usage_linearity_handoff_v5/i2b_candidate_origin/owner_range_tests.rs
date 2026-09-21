use super::*;
use std::cell::RefCell;
use std::rc::Rc;

fn corpus() -> BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>> {
    let mut rows = BTreeMap::new();
    for owner in [0, 2, u32::MAX - 1] {
        for node in [0, 7, u32::MAX - 1] {
            rows.insert(
                (DefId::from_u32(owner), MonoCatId::from_u32(node)),
                vec![vec![node as u16, 0].into(), vec![node as u16, 1, 9].into()],
            );
        }
    }
    rows
}

#[test]
fn i2b_a_owner_range_matches_full_filter_in_both_outer_orders() {
    let rows = corpus();
    let before = rows.clone();
    for order in [TraversalOrder::Forward, TraversalOrder::Reverse] {
        let owners = vec![0, 1, 2, 3, u32::MAX - 1]
            .into_iter()
            .map(DefId::from_u32)
            .collect();
        for owner in ordered(owners, order) {
            let selected: Vec<_> = rows.iter().filter(|((o, _), _)| *o == owner).collect();
            let range: Vec<_> = rows
                .range((owner, MonoCatId::from_u32(0))..=(owner, MonoCatId::from_u32(u32::MAX - 1)))
                .collect();
            assert_eq!(range, selected, "node order and every stored path");
            let expected: BTreeMap<_, _> = selected
                .iter()
                .flat_map(|((_, node), paths)| paths.iter().map(move |path| (path.to_vec(), *node)))
                .collect();
            let events = Rc::new(RefCell::new(Vec::new()));
            let sink = events.clone();
            let observer = AuthorityObservationV1::new(move |kind, amount| {
                sink.borrow_mut().push((kind, amount));
                Ok(())
            });
            let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
            let actual =
                owner_nodes_by_path_observed(&rows, owner, &mut budget, &observer).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(budget.counters.coordinates, expected.len());
            assert_eq!(
                budget.counters.path_ordinals,
                expected.keys().map(Vec::len).sum::<usize>()
            );
            let mut expected_events = vec![(AuthorityWorkV1::Operation, 1)];
            for (_, paths) in selected {
                expected_events.push((AuthorityWorkV1::RecordVisit, 1));
                expected_events.extend(paths.iter().map(|_| (AuthorityWorkV1::RecordVisit, 1)));
            }
            assert_eq!(*events.borrow(), expected_events, "no foreign-owner visits");
        }
    }
    assert_eq!(rows, before);
}

#[test]
fn i2b_a_owner_range_denial_retains_prior_work_and_input() {
    let rows = corpus();
    let before = rows.clone();
    // Lookup; first node; first path; second path; second node; etc.
    for denied_at in 0..10 {
        let accepted = Rc::new(RefCell::new(Vec::new()));
        let sink = accepted.clone();
        let observer = AuthorityObservationV1::new(move |kind, amount| {
            if sink.borrow().len() == denied_at {
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "owner range test",
                    limit: denied_at,
                });
            }
            sink.borrow_mut().push((kind, amount));
            Ok(())
        });
        let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
        assert!(
            owner_nodes_by_path_observed(&rows, DefId::from_u32(2), &mut budget, &observer)
                .is_err()
        );
        assert_eq!(accepted.borrow().len(), denied_at);
        let paths_before = (0..denied_at)
            .filter(|i| *i > 0 && (*i - 1) % 3 != 0)
            .count();
        let ordinals_before: usize = (0..denied_at)
            .filter(|i| *i > 0 && (*i - 1) % 3 != 0)
            .map(|i| if (i - 1) % 3 == 1 { 2 } else { 3 })
            .sum();
        assert_eq!(budget.counters.coordinates, paths_before);
        assert_eq!(budget.counters.path_ordinals, ordinals_before);
        assert_eq!(rows, before);
        // Failure is sticky; retry neither refunds nor performs more work.
        assert!(
            owner_nodes_by_path_observed(&rows, DefId::from_u32(2), &mut budget, &observer)
                .is_err()
        );
        assert_eq!(accepted.borrow().len(), denied_at);
        assert_eq!(budget.counters.coordinates, paths_before);
        let mut fresh = I2bOriginBudget::new(I2bOriginLimits::default());
        assert_eq!(
            owner_nodes_by_path_observed(
                &rows,
                DefId::from_u32(2),
                &mut fresh,
                &AuthorityObservationV1::disabled()
            )
            .unwrap()
            .len(),
            6
        );
    }
}

#[test]
fn i2b_a_owner_range_preserves_duplicate_and_path_budget_checks() {
    let mut rows = corpus();
    let owner = DefId::from_u32(2);
    rows.get_mut(&(owner, MonoCatId::from_u32(7)))
        .unwrap()
        .push(vec![0, 0].into());
    let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
    assert_eq!(
        owner_nodes_by_path_observed(
            &rows,
            owner,
            &mut budget,
            &AuthorityObservationV1::disabled()
        )
        .unwrap_err(),
        I2bOriginError::MissingOccurrenceState
    );
    let rows = corpus();
    for coordinates in [0, 1, 5] {
        let mut budget = I2bOriginBudget::new(I2bOriginLimits {
            coordinates,
            ..I2bOriginLimits::default()
        });
        assert!(matches!(
            owner_nodes_by_path_observed(
                &rows,
                owner,
                &mut budget,
                &AuthorityObservationV1::disabled()
            ),
            Err(I2bOriginError::ResourceLimitExceeded {
                resource: "origin-flow coordinates",
                ..
            })
        ));
    }
    let mut budget = I2bOriginBudget::new(I2bOriginLimits {
        path_ordinals: 14,
        ..I2bOriginLimits::default()
    });
    assert!(matches!(
        owner_nodes_by_path_observed(
            &rows,
            owner,
            &mut budget,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2bOriginError::ResourceLimitExceeded {
            resource: "origin structural-path ordinals",
            ..
        })
    ));
}
