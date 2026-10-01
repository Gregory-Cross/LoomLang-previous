//! Comparator-only borrowed-source controls. These are not paired pipeline runs.
use super::*;
use std::cell::Cell;

struct BorrowedSource<'a> {
    topology: &'a [u8],
    definitions: Vec<Definition<'a>>,
    vertices: Vec<Vertex<'a>>,
    // Deliberately outside Source: matching digest claims never replace bytes.
    digest_hint: [u8; 32],
    operations: Cell<usize>,
}

impl Source for BorrowedSource<'_> {
    fn historical_topology<'a>(&'a self, meter: &mut Meter) -> Result<&'a [u8]> {
        meter.charge(Resource::SourceBytes, self.topology.len())?;
        self.operations.set(self.operations.get() + 1);
        Ok(self.topology)
    }
    fn definition_count(&self, meter: &mut Meter) -> Result<usize> {
        meter.read::<usize>()?;
        self.operations.set(self.operations.get() + 1);
        Ok(self.definitions.len())
    }
    fn definition<'a>(&'a self, i: usize, meter: &mut Meter) -> Result<Definition<'a>> {
        meter.read::<Definition<'_>>()?;
        self.operations.set(self.operations.get() + 1);
        self.definitions
            .get(i)
            .copied()
            .ok_or(Error::Missing("mock definition"))
    }
    fn vertex_count(&self, meter: &mut Meter) -> Result<usize> {
        meter.read::<usize>()?;
        self.operations.set(self.operations.get() + 1);
        Ok(self.vertices.len())
    }
    fn vertex<'a>(&'a self, i: usize, meter: &mut Meter) -> Result<Vertex<'a>> {
        meter.read::<Vertex<'_>>()?;
        self.operations.set(self.operations.get() + 1);
        self.vertices
            .get(i)
            .copied()
            .ok_or(Error::Missing("mock vertex"))
    }
}

fn source(v5: bool) -> BorrowedSource<'static> {
    BorrowedSource {
        topology: b"T",
        definitions: vec![Definition {
            historical: b"A",
            stable_owner: v5.then_some(b"owner-A"),
        }],
        vertices: vec![Vertex {
            definition: b"A",
            path: &[],
            role: 0,
            cases: if v5 {
                Cases::V5(&[1])
            } else {
                Cases::V4(&[RecoverableFailureIdentity::IntegerOverflow])
            },
            unknown: false,
        }],
        digest_hint: [7; 32],
        operations: Cell::new(0),
    }
}

fn controls(v5: bool) -> BorrowedSource<'static> {
    let mut source = source(v5);
    // Equal failure facts must not merge distinct role/path coordinates.
    let callable = source.vertices[0];
    source.vertices.push(Vertex {
        role: 1,
        path: &[2],
        ..callable
    });
    source.vertices.push(Vertex {
        role: 2,
        path: &[2],
        ..callable
    });
    source
}

fn compare(a: &impl Source, b: &impl Source) -> Result<Report> {
    compare_failure_membership(a, b, &mut Meter::new(Limits::default()))
}

#[test]
fn ei64_membership_equal_facts_keep_distinct_controls_and_ignore_record_order() {
    let a = controls(false);
    let mut b = controls(true);
    b.vertices.reverse();
    let result = compare(&a, &b).unwrap();
    assert_eq!(
        (result.callables, result.controls, result.compared_pairs),
        (1, 2, 3)
    );
    assert_eq!(result.differences, 0);
    assert!(result.first.is_none());
}

#[test]
fn ei64_membership_definition_missing_extra_and_substitution_reject_both_sides() {
    for change_v5 in [false, true] {
        let (mut a, mut b) = (source(false), source(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.definitions.clear();
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::DifferentUniverse("definitions")
        );

        let (mut a, mut b) = (source(false), source(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.definitions.push(Definition {
            historical: b"B",
            stable_owner: Some(b"owner-B"),
        });
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::DifferentUniverse("definitions")
        );

        let (mut a, mut b) = (source(false), source(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.definitions[0].historical = b"B";
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::DifferentUniverse("definition correspondence")
        );
    }
}

#[test]
fn ei64_membership_duplicate_definition_rejects_on_each_side() {
    for change_v5 in [false, true] {
        let (mut a, mut b) = (source(false), source(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.definitions.push(changed.definitions[0]);
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::Duplicate("historical definition")
        );
    }
    let a = source(false);
    let mut b = source(true);
    b.definitions.push(Definition {
        historical: b"B",
        stable_owner: Some(b"owner-A"),
    });
    assert_eq!(
        compare(&a, &b).unwrap_err(),
        Error::Duplicate("stable V5 owner")
    );
    b.definitions.pop();
    b.definitions[0].stable_owner = None;
    assert_eq!(
        compare(&a, &b).unwrap_err(),
        Error::Missing("definition identity")
    );
}

#[test]
fn ei64_membership_control_missing_extra_and_duplicate_reject_both_sides() {
    for change_v5 in [false, true] {
        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices.pop();
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::DifferentUniverse("vertices")
        );

        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices.push(Vertex {
            role: 3,
            path: &[4],
            ..changed.vertices[0]
        });
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::DifferentUniverse("vertices")
        );

        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices.push(changed.vertices[1]);
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::Duplicate("vertex coordinate")
        );
    }
}

#[test]
fn ei64_membership_callable_vertex_census_is_complete_on_each_side() {
    for change_v5 in [false, true] {
        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices.remove(0);
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::DifferentUniverse("callable definitions")
        );
        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices.push(changed.vertices[0]);
        assert_eq!(
            compare(&a, &b).unwrap_err(),
            Error::Duplicate("vertex coordinate")
        );
    }
}

#[test]
fn ei64_membership_role_path_and_foreign_owner_are_not_erased() {
    for change_v5 in [false, true] {
        for mutate_role in [false, true] {
            let (mut a, mut b) = (controls(false), controls(true));
            let changed = if change_v5 { &mut b } else { &mut a };
            if mutate_role {
                changed.vertices[1].role = 3;
            } else {
                changed.vertices[1].path = &[9];
            }
            assert_eq!(
                compare(&a, &b).unwrap_err(),
                Error::DifferentUniverse("vertex correspondence")
            );
        }
        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices[1].definition = b"foreign";
        assert_eq!(compare(&a, &b).unwrap_err(), Error::Missing("vertex owner"));
    }
}

#[test]
fn ei64_membership_known_and_unknown_mutations_are_independent() {
    for change_v5 in [false, true] {
        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices[1].unknown = true;
        let result = compare(&a, &b).unwrap();
        assert_eq!(result.compared_pairs, 3);
        assert_eq!(result.differences, 1);
        let first = result.first.unwrap();
        assert_eq!((first.v4_vertex, first.v5_vertex), (1, 1));
        assert_eq!((first.v4.known, first.v5.known), (1, 1));
        assert_eq!(
            (first.v4.unknown, first.v5.unknown),
            (!change_v5, change_v5)
        );

        let (mut a, mut b) = (controls(false), controls(true));
        let changed = if change_v5 { &mut b } else { &mut a };
        changed.vertices[1].cases = if change_v5 {
            Cases::V5(&[2])
        } else {
            Cases::V4(&[RecoverableFailureIdentity::IntegerDivisionByZero])
        };
        let result = compare(&a, &b).unwrap();
        assert_eq!(result.differences, 1);
        let first = result.first.unwrap();
        assert!(!first.v4.unknown && !first.v5.unknown);
        assert_eq!(
            (first.v4.known, first.v5.known),
            if change_v5 { (1, 2) } else { (2, 1) }
        );
    }
}

#[test]
fn ei64_membership_reports_all_mismatching_pairs_after_the_first() {
    let a = controls(false);
    let mut b = controls(true);
    b.vertices[1].cases = Cases::V5(&[2]);
    b.vertices[2].unknown = true;
    let result = compare(&a, &b).unwrap();
    assert_eq!((result.compared_pairs, result.differences), (3, 2));
    let first = result.first.unwrap();
    assert_eq!((first.v4_vertex, first.v5_vertex), (1, 1));
}

#[test]
fn ei64_membership_matching_digest_hint_cannot_hide_unequal_complete_bytes() {
    let a = source(false);
    let mut b = source(true);
    assert_eq!(a.digest_hint, b.digest_hint);
    b.topology = b"U";
    assert_eq!(compare(&a, &b).unwrap_err(), Error::DifferentSource);
    b.topology = a.topology;
    b.definitions[0].historical = b"B";
    assert_eq!(
        compare(&a, &b).unwrap_err(),
        Error::DifferentUniverse("definition correspondence")
    );
}

#[test]
fn ei64_membership_case_domain_rejects_duplicates_disorder_and_unknown_tags() {
    for invalid in [&[0][..], &[5][..], &[1, 1][..], &[2, 1][..]] {
        let mut meter = Meter::new(Limits::default());
        let vertex = Vertex {
            definition: b"A",
            path: &[],
            role: 0,
            cases: Cases::V5(invalid),
            unknown: false,
        };
        assert_eq!(
            membership(&mut meter, vertex).unwrap_err(),
            Error::InvalidCases
        );
    }
    let mut meter = Meter::new(Limits::default());
    let vertex = Vertex {
        definition: b"A",
        path: &[],
        role: 0,
        cases: Cases::V4(&[
            RecoverableFailureIdentity::IntegerOverflow,
            RecoverableFailureIdentity::IntegerOverflow,
        ]),
        unknown: false,
    };
    assert_eq!(
        membership(&mut meter, vertex).unwrap_err(),
        Error::InvalidCases
    );
}

#[test]
fn ei64_membership_final_pair_comparison_has_independent_exact_and_one_short_census() {
    // One-byte topology (2), one definition bridge (2), two owner checks
    // (2 + 2), and one vertex key (role 2 + definition 2 + empty path 0)
    // precede the two complete memberships (known byte + bool each: 4).
    // No total is derived from a successful comparator's accounting output.
    const BEFORE_PAIR: u64 = 2 + 2 + 2 + 2 + (2 + 2);
    const PAIR: u64 = 2 * (size_of::<u8>() + size_of::<bool>()) as u64;
    let a = source(false);
    let mut b = source(true);
    b.vertices[0].cases = Cases::V5(&[2]);
    let mut limits = Limits::default();
    limits.channels[Resource::ComparedBytes.index()] = BEFORE_PAIR + PAIR;
    let mut exact = Meter::new(limits);
    let report = compare_failure_membership(&a, &b, &mut exact).unwrap();
    assert_eq!(report.differences, 1);
    assert_eq!(report.compared_pairs, 1);
    assert_eq!(
        exact.used[Resource::ComparedBytes.index()],
        BEFORE_PAIR + PAIR
    );
    limits.channels[Resource::ComparedBytes.index()] -= 1;
    let mut short = Meter::new(limits);
    assert_eq!(
        compare_failure_membership(&a, &b, &mut short).unwrap_err(),
        Error::Interrupted(Resource::ComparedBytes)
    );
    assert_eq!(short.used[Resource::ComparedBytes.index()], BEFORE_PAIR);
    // Both memberships were read before this named comparison was refused:
    // 2 topology bytes, 4 population counts, 6 definition reads, 4 vertices,
    // the V4 case, the V5 tag and both unknown flags.
    let expected_reads = 2
        + 4 * size_of::<usize>()
        + 6 * size_of::<Definition<'_>>()
        + 4 * size_of::<Vertex<'_>>()
        + size_of::<RecoverableFailureIdentity>()
        + size_of::<u8>()
        + 2 * size_of::<bool>();
    assert_eq!(
        short.used[Resource::SourceBytes.index()],
        expected_reads as u64
    );
}

#[test]
fn ei64_membership_adapter_read_refusal_precedes_source_access() {
    let source = source(true);
    let amount = size_of::<Vertex<'_>>() as u64;
    let mut limits = Limits::default();
    limits.channels[Resource::SourceBytes.index()] = amount - 1;
    let mut meter = Meter::new(limits);
    assert!(matches!(
        source.vertex(0, &mut meter),
        Err(Error::Interrupted(Resource::SourceBytes))
    ));
    assert_eq!(source.operations.get(), 0);
    assert_eq!(meter.used, [0; 4]);
    assert_eq!(meter.aggregate, 0);
    meter.limits.channels[Resource::SourceBytes.index()] = amount;
    assert!(source.vertex(0, &mut meter).is_ok());
    assert_eq!(source.operations.get(), 1);
    assert_eq!(meter.used[Resource::SourceBytes.index()], amount);
}

#[test]
fn ei64_membership_meter_denial_and_overflow_leave_every_counter_unchanged() {
    let all = [
        Resource::SourceBytes,
        Resource::Records,
        Resource::Lookups,
        Resource::ComparedBytes,
    ];
    for resource in all {
        let mut limits = Limits {
            channels: [u64::MAX; 4],
            aggregate: u64::MAX,
        };
        limits.channels[resource.index()] = 2;
        let mut meter = Meter::new(limits);
        meter.charge(resource, 2).unwrap();
        let before = (meter.used, meter.aggregate);
        assert_eq!(meter.charge(resource, 1), Err(Error::Interrupted(resource)));
        assert_eq!((meter.used, meter.aggregate), before);
        meter.limits.channels[resource.index()] = u64::MAX;
        meter.used[resource.index()] = u64::MAX;
        let before = (meter.used, meter.aggregate);
        assert_eq!(meter.charge(resource, 1), Err(Error::Overflow));
        assert_eq!((meter.used, meter.aggregate), before);
    }
    let mut meter = Meter::new(Limits {
        channels: [u64::MAX; 4],
        aggregate: 2,
    });
    meter.charge(Resource::Records, 2).unwrap();
    let before = (meter.used, meter.aggregate);
    assert_eq!(
        meter.charge(Resource::Lookups, 1),
        Err(Error::AggregateInterrupted)
    );
    assert_eq!((meter.used, meter.aggregate), before);
    meter.limits.aggregate = u64::MAX;
    meter.aggregate = u64::MAX;
    let before = (meter.used, meter.aggregate);
    assert_eq!(meter.charge(Resource::Lookups, 1), Err(Error::Overflow));
    assert_eq!((meter.used, meter.aggregate), before);
}

#[test]
fn ei64_membership_flat_borrowed_controls_compare_on_512k_stack() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let paths: Vec<[u16; 1]> = (0..256).map(|i| [i]).collect();
            let mut a = source(false);
            let mut b = source(true);
            let a_base = a.vertices[0];
            let b_base = b.vertices[0];
            // These owners contain only flat, borrowed records. This checks the
            // comparator's traversal/drop, not large source-pipeline capacity.
            let mut av: Vec<_> = vec![a_base];
            let mut bv: Vec<_> = vec![b_base];
            for path in &paths {
                av.push(Vertex {
                    path,
                    role: 1,
                    ..a_base
                });
                bv.push(Vertex {
                    path,
                    role: 1,
                    ..b_base
                });
            }
            bv.reverse();
            let left = BorrowedSource {
                topology: a.topology,
                definitions: std::mem::take(&mut a.definitions),
                vertices: av,
                digest_hint: a.digest_hint,
                operations: Cell::new(0),
            };
            let right = BorrowedSource {
                topology: b.topology,
                definitions: std::mem::take(&mut b.definitions),
                vertices: bv,
                digest_hint: b.digest_hint,
                operations: Cell::new(0),
            };
            let report = compare(&left, &right).unwrap();
            assert_eq!(
                (
                    report.callables,
                    report.controls,
                    report.compared_pairs,
                    report.differences
                ),
                (1, 256, 257, 0)
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
