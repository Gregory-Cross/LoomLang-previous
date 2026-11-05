//! Round-trip and refusal controls for the pointer-format prototype. The
//! numbering follows the sketch's PROTOTYPE_PLAN controls (P01-P08); P09-P12
//! are outside this standalone crate (see README).

mod common;

use common::*;
use loom_pointer_format_prototype::archive::{self, Limits};
use loom_pointer_format_prototype::model::*;
use loom_pointer_format_prototype::produce::{produce, validate_source};
use loom_pointer_format_prototype::v1::{self, Rec};
use loom_pointer_format_prototype::{Archive, Handle, Table, check, graphfile, identity};

fn pipeline(s: &SourceGraph) -> (Completion, Vec<u8>, Archive) {
    let c = produce(s).expect("produce");
    let (bytes, _) = archive::encode(&c).expect("encode");
    let a = Archive::open(&bytes, Limits::UNLIMITED).expect("open");
    (c, bytes, a)
}

fn open(bytes: &[u8]) -> Result<Archive> {
    Archive::open(bytes, Limits::UNLIMITED)
}

#[test]
fn p01_roundtrip_rebuilds_every_field_and_unfolds_to_the_naive_v1_bytes() {
    for (name, s) in all_fixtures() {
        let (c, bytes, a) = pipeline(&s);
        assert_eq!(a.completion(), &c, "{name}: decoder rebuilds every field");
        let (again, _) = archive::encode(a.completion()).unwrap();
        assert_eq!(again, bytes, "{name}: re-encoding is byte-identical");
        check::against_source(a.completion(), &s).unwrap();
        let naive = naive::all(&c);
        let view = a.view();
        for k in 0..c.components.len() {
            let k32 = k as u32;
            assert_eq!(
                v1::materialize(view, Rec::ComponentCanonical(k32), u64::MAX).unwrap(),
                naive.canonical[k],
                "{name}: component {k} canonical"
            );
            assert_eq!(
                v1::materialize(view, Rec::ComponentIdentity(k32), u64::MAX).unwrap(),
                naive.identity[k]
            );
            assert!(
                v1::equals_bytes(view, Rec::ComponentIdentity(k32), &naive.identity[k]).unwrap()
            );
            let mut f = v1::Fingerprint::new();
            f.update(v1::COMPONENT_ID_DOMAIN);
            f.update(&naive.identity[k]);
            assert_eq!(
                v1::fingerprint(view, v1::COMPONENT_ID_DOMAIN, Rec::ComponentIdentity(k32))
                    .unwrap(),
                f.finish()
            );
        }
        for d in 0..c.definitions.len() {
            let d32 = d as u32;
            assert_eq!(
                v1::materialize(view, Rec::BehaviorIdentity(d32), u64::MAX).unwrap(),
                naive.behavior[d],
                "{name}: behavior {d}"
            );
            assert_eq!(
                v1::materialize(view, Rec::Summary(d32), u64::MAX).unwrap(),
                naive.summary[d],
                "{name}: summary {d}"
            );
        }
        let charges = v1::Charges::of(view).unwrap();
        let canonical: usize = naive.canonical.iter().map(Vec::len).sum();
        let summary: usize = naive.summary.iter().map(Vec::len).sum();
        assert_eq!(charges.component_total().unwrap(), canonical as u64);
        assert_eq!(charges.summary_total().unwrap(), summary as u64);
    }
}

#[test]
fn p01_orders_equal_the_naive_v1_byte_orders_and_the_scheduler_rule() {
    for (name, s) in all_fixtures() {
        let c = produce(&s).unwrap();
        let naive = naive::all(&c);
        // Reference order: strictly ascending naive reference bytes, read
        // back out of each member's naive manifest.
        for (k, comp) in c.components.iter().enumerate() {
            let ids: Vec<&Vec<u8>> = comp
                .dependencies
                .iter()
                .map(|&d| &naive.identity[d as usize])
                .collect();
            assert!(
                ids.windows(2).all(|w| w[0] < w[1]),
                "{name}: dependency order of {k}"
            );
            for (mi, refs) in naive.references[k].iter().enumerate() {
                assert!(
                    refs.windows(2).all(|w| w[0] < w[1]),
                    "{name}: reference order of member {mi} in component {k}"
                );
            }
        }
        // Members: ascending coordinates.
        for comp in &c.components {
            assert!(
                comp.members
                    .windows(2)
                    .all(|w| w[0].coordinate < w[1].coordinate)
            );
        }
    }
    // Hand-derived scheduler order for the diamond: leaf first, then the two
    // ready users by framed coordinate (equal lengths, so "a" < "b"), then main.
    let c = produce(&diamond()).unwrap();
    let order: Vec<&[u8]> = c
        .components
        .iter()
        .map(|k| k.members[0].coordinate.as_slice())
        .collect();
    assert_eq!(
        order,
        [
            &b"coordinate/leaf"[..],
            b"coordinate/a",
            b"coordinate/b",
            b"coordinate/main"
        ]
    );
    // compare_framed is length-bytes first: a shorter coordinate whose low
    // length byte is larger sorts later.
    let short = vec![b'z'; 0x10];
    let long = vec![b'a'; 0x101];
    assert_eq!(
        v1::compare_framed(&short, &long),
        std::cmp::Ordering::Greater
    );
}

/// Renumber components by `new_index[old]`, keeping every logical field.
fn remap(c: &Completion, new_index: &[u32]) -> Completion {
    let mut components = vec![None; c.components.len()];
    for (old, comp) in c.components.iter().enumerate() {
        let mut comp = comp.clone();
        for m in &mut comp.members {
            for r in &mut m.references {
                if let Target::External { component, .. } = &mut r.target {
                    *component = new_index[*component as usize];
                }
            }
        }
        for d in &mut comp.dependencies {
            *d = new_index[*d as usize];
        }
        components[new_index[old] as usize] = Some(comp);
    }
    let mut definitions = c.definitions.clone();
    for d in &mut definitions {
        d.component = new_index[d.component as usize];
    }
    Completion {
        profile: c.profile.clone(),
        components: components.into_iter().map(Option::unwrap).collect(),
        definitions,
    }
}

#[test]
fn p02_reindexing_independent_pools_and_noncanonical_physical_order() {
    let (c, bytes, a) = pipeline(&diamond());
    // leaf, a, b, main -> leaf, b, a, main: another dependency-first order.
    let reindexed = remap(&c, &[0, 2, 1, 3]);
    let (rbytes, _) = archive::encode(&reindexed).unwrap();
    assert_ne!(rbytes, bytes, "different physical table numbers");
    assert_eq!(
        open(&rbytes).err(),
        Some(Refusal::NonCanonical {
            what: "component order",
            component: u32::MAX
        })
    );
    let r = Archive::open_noncanonical(&rbytes, Limits::UNLIMITED).unwrap();
    assert!(
        identity::same_roots(a.completion(), r.completion())
            .unwrap()
            .into_iter()
            .all(|x| x)
    );
    for (ra, rr) in a.roots().into_iter().zip(r.roots()) {
        assert_eq!(
            a.summary_bytes(ra, u64::MAX).unwrap(),
            r.summary_bytes(rr, u64::MAX).unwrap(),
            "v1 identity is independent of table numbers"
        );
    }
    // Two independent pools of the same bytes compare by structure.
    let b = open(&bytes).unwrap();
    assert_ne!(a.pool(), b.pool());
    assert!(
        identity::same_roots(a.completion(), b.completion())
            .unwrap()
            .into_iter()
            .all(|x| x)
    );
    // A noncanonical member order is refused by the canonical check.
    let mut swapped = produce(&scc()).unwrap();
    let k = swapped
        .components
        .iter()
        .position(|k| k.members.len() == 2)
        .unwrap();
    swapped.components[k].members.swap(0, 1);
    for m in &mut swapped.components[k].members {
        for r in &mut m.references {
            if let Target::Internal { ordinal } = &mut r.target {
                *ordinal = 1 - *ordinal;
            }
        }
    }
    for d in &mut swapped.definitions {
        if d.component as usize == k {
            d.entry = 1 - d.entry;
        }
    }
    let (sbytes, _) = archive::encode(&swapped).unwrap();
    assert!(matches!(
        open(&sbytes),
        Err(Refusal::NonCanonical {
            what: "member order",
            ..
        })
    ));
}

#[test]
fn p03_handles_are_checked_for_pool_table_range_and_staleness() {
    let (_, bytes, a) = pipeline(&diamond());
    let b = open(&bytes).unwrap();
    let root = a.roots()[0];
    assert!(a.definition(root).is_ok());
    assert_eq!(b.definition(root).err(), Some(Refusal::WrongPool));
    assert_eq!(a.component(root).err(), Some(Refusal::WrongTable));
    let component = a.component_of(root).unwrap();
    assert!(a.component(component).is_ok());
    assert_eq!(a.definition(component).err(), Some(Refusal::WrongTable));
    assert_eq!(
        a.component(Handle::forge(a.pool(), Table::Component, 99))
            .err(),
        Some(Refusal::IndexOutOfRange)
    );
    let stale = {
        let gone = open(&bytes).unwrap();
        gone.roots()[0]
    };
    let fresh = open(&bytes).unwrap();
    assert_eq!(fresh.definition(stale).err(), Some(Refusal::WrongPool));
}

type Mutation = (&'static str, fn(&mut Completion) -> bool);

fn first_ref(c: &mut Completion, pick: impl Fn(&Reference) -> bool) -> Option<&mut Reference> {
    c.components
        .iter_mut()
        .flat_map(|k| k.members.iter_mut())
        .flat_map(|m| m.references.iter_mut())
        .find(|r| pick(r))
}

const MUTATIONS: &[Mutation] = &[
    ("occurrence", |c| {
        first_ref(c, |_| true)
            .map(|r| r.occurrence.push(b'!'))
            .is_some()
    }),
    ("candidate arm value", |c| {
        first_ref(c, |r| r.candidate_arm.is_some())
            .map(|r| r.candidate_arm = r.candidate_arm.map(|a| a + 1))
            .is_some()
    }),
    ("candidate arm presence", |c| {
        first_ref(c, |r| r.candidate_arm.is_none())
            .map(|r| r.candidate_arm = Some(0))
            .is_some()
    }),
    ("callback path", |c| {
        first_ref(c, |_| true)
            .map(|r| r.callback_path.push(9))
            .is_some()
    }),
    ("edge kind", |c| {
        first_ref(c, |r| r.kind == 1).map(|r| r.kind = 3).is_some()
    }),
    ("external entry", |c| {
        first_ref(c, |r| matches!(r.target, Target::External { .. }))
            .map(|r| {
                if let Target::External { entry, .. } = &mut r.target {
                    *entry += 1;
                }
            })
            .is_some()
    }),
    ("internal ordinal", |c| {
        first_ref(c, |r| matches!(r.target, Target::Internal { .. }))
            .map(|r| {
                if let Target::Internal { ordinal } = &mut r.target {
                    *ordinal = 1 - *ordinal;
                }
            })
            .is_some()
    }),
    ("open protocol", |c| {
        first_ref(c, |r| matches!(r.target, Target::Open { .. }))
            .map(|r| {
                if let Target::Open { protocol, .. } = &mut r.target {
                    protocol.push(b'?');
                }
            })
            .is_some()
    }),
    ("open disposition", |c| {
        first_ref(c, |r| matches!(r.target, Target::Open { .. }))
            .map(|r| {
                if let Target::Open { disposition, .. } = &mut r.target {
                    *disposition = 3 - *disposition;
                }
            })
            .is_some()
    }),
    ("reference order", |c| {
        c.components
            .iter_mut()
            .flat_map(|k| k.members.iter_mut())
            .find(|m| m.references.len() >= 2)
            .map(|m| m.references.swap(0, 1))
            .is_some()
    }),
    ("multiplicity: drop one occurrence", |c| {
        c.components
            .iter_mut()
            .flat_map(|k| k.members.iter_mut())
            .find(|m| m.references.len() >= 2 && m.references[0].target == m.references[1].target)
            .map(|m| {
                m.references.remove(1);
            })
            .is_some()
    }),
    ("multiplicity: add one occurrence", |c| {
        c.components
            .iter_mut()
            .flat_map(|k| k.members.iter_mut())
            .find(|m| !m.references.is_empty())
            .map(|m| {
                let mut extra = m.references.last().unwrap().clone();
                extra.occurrence.extend_from_slice(b"~extra");
                m.references.push(extra);
            })
            .is_some()
    }),
    ("definition bytes", |c| {
        c.definitions[0].definition.push(b'!');
        true
    }),
    ("coordinate", |c| {
        c.components[0].members[0].coordinate.push(b'!');
        true
    }),
    ("refined summary", |c| {
        c.components[0].members[0].refined_summary.push(b'!');
        true
    }),
    ("endpoint outcome", |c| {
        c.components[0].members[0].endpoint_outcome.push(b'!');
        true
    }),
    ("completeness", |c| {
        let m = &mut c.components[0].members[0];
        m.completeness = match m.completeness {
            Completeness::ExactAcyclic => Completeness::ConservativeUnknown,
            _ => Completeness::ExactAcyclic,
        };
        true
    }),
    ("failure cases", |c| {
        let f = &mut c.components[0].members[0].may_failure;
        if f.known_cases.last() == Some(&4) {
            f.known_cases.pop();
        } else {
            f.known_cases.push(4);
        }
        true
    }),
    ("failure unknown flag", |c| {
        let f = &mut c.components[0].members[0].may_failure;
        f.contains_unknown = !f.contains_unknown;
        true
    }),
    ("dependency order", |c| {
        c.components
            .iter_mut()
            .find(|k| k.dependencies.len() >= 2)
            .map(|k| k.dependencies.swap(0, 1))
            .is_some()
    }),
    ("definition entry", |c| {
        c.definitions[0].entry += 1;
        true
    }),
];

#[test]
fn p04_every_field_order_and_multiplicity_change_refuses_or_changes_identity() {
    let mut applied = 0;
    for (fixture, s) in all_fixtures() {
        let (c, _, a) = pipeline(&s);
        for (what, mutate) in MUTATIONS {
            let mut m = c.clone();
            if !mutate(&mut m) {
                continue;
            }
            applied += 1;
            let outcome = archive::encode(&m).and_then(|(bytes, _)| open(&bytes));
            match outcome {
                Err(_) => {}
                Ok(mutated) => {
                    let same = identity::same_roots(a.completion(), mutated.completion()).unwrap();
                    assert!(
                        same.iter().any(|x| !x),
                        "{fixture}/{what}: accepted with an unchanged identity"
                    );
                    let changed = a.roots().into_iter().zip(mutated.roots()).any(|(x, y)| {
                        a.summary_bytes(x, u64::MAX).unwrap()
                            != mutated.summary_bytes(y, u64::MAX).unwrap()
                    });
                    assert!(changed, "{fixture}/{what}: v1 summary bytes unchanged");
                }
            }
        }
    }
    assert!(applied >= 60, "mutations applied: {applied}");
}

fn collide_everything(_: &[u8]) -> identity::Digest {
    [0; 4]
}

#[test]
fn p05_forced_digest_collision_is_a_refusal_never_equality() {
    let (c, ..) = pipeline(&diamond());
    identity::check_digest_table(&c, identity::stable_digest).unwrap();
    assert_eq!(
        identity::check_digest_table(&c, collide_everything),
        Err(Refusal::DigestCollision)
    );
    // Mutate main (the last component): only main's root depends on it.
    let mut m = c.clone();
    m.components.last_mut().unwrap().members[0]
        .refined_summary
        .push(1);
    assert_eq!(
        identity::equal_roots_checked(&c, &m, collide_everything),
        Err(Refusal::DigestCollision)
    );
    assert!(
        identity::equal_roots_checked(&c, &c.clone(), collide_everything)
            .unwrap()
            .into_iter()
            .all(|x| x)
    );
    let honest = identity::equal_roots_checked(&c, &m, identity::stable_digest).unwrap();
    assert_eq!(
        honest.iter().filter(|x| !**x).count(),
        1,
        "only main's root changed"
    );
}

#[test]
fn p06_framing_truncation_trailing_bytes_tags_counts_and_versions() {
    let c = produce(&open_control()).unwrap();
    let (bytes, stats) = archive::encode(&c).unwrap();
    for cut in 0..bytes.len() {
        assert!(open(&bytes[..cut]).is_err(), "prefix {cut} must refuse");
    }
    let mut t = bytes.clone();
    t.push(0);
    assert!(matches!(open(&t), Err(Refusal::TrailingBytes { .. })));
    let mut t = bytes.clone();
    t[0] ^= 1;
    assert_eq!(open(&t).err(), Some(Refusal::BadMagic));
    let mut t = bytes.clone();
    t[8] = 2;
    assert_eq!(open(&t).err(), Some(Refusal::UnsupportedFormat(2)));
    let header = stats.header_and_schema as usize;
    let mut t = bytes.clone();
    t[header..header + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        open(&t),
        Err(Refusal::CountExceedsInput {
            what: "components",
            ..
        })
    ));
    let mut t = bytes.clone();
    t[header + 4..header + 8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        open(&t),
        Err(Refusal::CountExceedsInput {
            what: "members",
            ..
        })
    ));
    let mut t = bytes.clone();
    t[header + 8] = 9;
    assert_eq!(
        open(&t).err(),
        Some(Refusal::BadTag {
            what: "vertex kind",
            value: 9
        })
    );
    let mut t = bytes.clone();
    t[header + 9..header + 13].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(open(&t), Err(Refusal::Truncated { .. })));
    let small = Limits {
        max_field: 4,
        ..Limits::UNLIMITED
    };
    assert!(matches!(
        Archive::open(&bytes, small),
        Err(Refusal::Budget {
            what: "field bytes",
            ..
        })
    ));
}

#[test]
fn p07_cycles_are_unrepresentable_and_open_or_unknown_cases_stay_typed() {
    let (c, _, a) = pipeline(&open_control());
    // Open terminals round-trip as typed open targets and add no dependency.
    let control = a
        .completion()
        .components
        .iter()
        .find(|k| k.members[0].kind == VertexKind::Control)
        .unwrap();
    let opens: Vec<u8> = control.members[0]
        .references
        .iter()
        .filter_map(|r| match r.target {
            Target::Open { disposition, .. } => Some(disposition),
            _ => None,
        })
        .collect();
    assert_eq!(opens.len(), 2);
    assert!(opens.contains(&1) && opens.contains(&2));
    assert_eq!(
        control.dependencies.len(),
        1,
        "only the closed callback target"
    );
    assert_eq!(
        control.members[0].may_failure,
        MayFailure {
            known_cases: vec![],
            contains_unknown: true
        },
        "unknown failure is not an empty closed list"
    );
    // A self or forward reference is refused by the writer and the reader.
    let mut m = c.clone();
    let last = m.components.len() as u32 - 1;
    let r = m.components[last as usize]
        .members
        .iter_mut()
        .flat_map(|x| x.references.iter_mut())
        .find(|r| matches!(r.target, Target::External { .. }))
        .unwrap();
    r.target = Target::External {
        component: last,
        entry: 0,
    };
    assert!(matches!(
        archive::encode(&m),
        Err(Refusal::ForwardOrCyclicReference { .. })
    ));
    // A dependency list that omits or invents a dependency is refused.
    let mut m = c.clone();
    let k = m
        .components
        .iter()
        .position(|k| !k.dependencies.is_empty())
        .unwrap();
    m.components[k].dependencies.clear();
    assert_eq!(
        check::validate(&m),
        Err(Refusal::DependencyListMismatch {
            component: k as u32
        })
    );
    // Components here: leaf (0), control (1), main (2); main depends on the
    // control only. Inventing a dependency on the leaf is refused.
    let mut m = c.clone();
    assert_eq!(m.components[2].dependencies, vec![1]);
    m.components[2].dependencies.insert(0, 0);
    assert_eq!(
        check::validate(&m),
        Err(Refusal::DependencyListMismatch { component: 2 })
    );
    // Unsupported or contradictory inputs are refused before production.
    let mut s = open_control();
    s.vertices[1].definition = Some(b"definition/control".to_vec());
    assert_eq!(
        validate_source(&s),
        Err(Refusal::MalformedVertex { vertex: 1 })
    );
    let mut s = open_control();
    s.edges[0].kind = 12;
    assert_eq!(validate_source(&s), Err(Refusal::MalformedEdge { edge: 0 }));
    let mut s = open_control();
    s.vertices[1].fresh_may_failure.contains_unknown = false;
    assert_eq!(
        validate_source(&s),
        Err(Refusal::MayFailureMismatch { vertex: 1 })
    );
    let mut s = open_control();
    s.vertices[0].may_failure.known_cases = vec![4, 2];
    s.vertices[0].fresh_may_failure.known_cases = vec![4, 2];
    assert_eq!(
        validate_source(&s),
        Err(Refusal::MalformedVertex { vertex: 0 })
    );
    let mut s = diamond();
    s.vertices[3].coordinate = s.vertices[2].coordinate.clone();
    assert_eq!(validate_source(&s), Err(Refusal::DuplicateCoordinate));
    let mut s = multiplicity();
    s.edges[1].occurrence = s.edges[0].occurrence.clone();
    assert_eq!(validate_source(&s), Err(Refusal::DuplicateEdge));
    let mut g = G::new();
    let main = g.callable("main");
    let orphan = g.control("orphan");
    let _ = (main, orphan);
    assert_eq!(produce(&g.0).err(), Some(Refusal::OrphanControl));
}

#[test]
fn p07_reader_refuses_self_and_forward_references_and_bad_entries() {
    // Components: leaf (0), main (1); main has two external references.
    let c = produce(&multiplicity()).unwrap();
    let mut m = c.clone();
    m.components[1].members[0].references[0].target = Target::External {
        component: 1,
        entry: 0,
    };
    let (bytes, _) = archive::encode_unchecked(&m).unwrap();
    assert_eq!(
        open(&bytes).err(),
        Some(Refusal::ForwardOrCyclicReference { from: 1, to: 1 })
    );
    let mut m = c.clone();
    m.components[1].members[0].references[0].target = Target::External {
        component: 0,
        entry: 7,
    };
    let (bytes, _) = archive::encode_unchecked(&m).unwrap();
    assert_eq!(
        open(&bytes).err(),
        Some(Refusal::EntryOutOfRange {
            component: 0,
            entry: 7
        })
    );
    let mut m = c.clone();
    m.components[1].dependencies = vec![1];
    let (bytes, _) = archive::encode_unchecked(&m).unwrap();
    assert_eq!(
        open(&bytes).err(),
        Some(Refusal::ForwardOrCyclicReference { from: 1, to: 1 })
    );
    let mut m = c.clone();
    m.definitions[0].component = 9;
    let (bytes, _) = archive::encode_unchecked(&m).unwrap();
    assert_eq!(
        open(&bytes).err(),
        Some(Refusal::DefinitionBindingMismatch { definition: 0 })
    );
}

#[test]
fn p08_budgets_fit_exactly_and_refuse_one_short_before_allocation() {
    let c = produce(&open_control()).unwrap();
    let (bytes, _) = archive::encode(&c).unwrap();
    let needed = Limits::needed(&c, bytes.len());
    Archive::open(&bytes, needed).expect("exact fit");
    let one_short = [
        (
            "archive bytes",
            Limits {
                max_bytes: needed.max_bytes - 1,
                ..needed
            },
        ),
        (
            "components",
            Limits {
                max_components: needed.max_components - 1,
                ..needed
            },
        ),
        (
            "members",
            Limits {
                max_members: needed.max_members - 1,
                ..needed
            },
        ),
        (
            "references",
            Limits {
                max_references: needed.max_references - 1,
                ..needed
            },
        ),
        (
            "definitions",
            Limits {
                max_definitions: needed.max_definitions - 1,
                ..needed
            },
        ),
        (
            "field bytes",
            Limits {
                max_field: needed.max_field - 1,
                ..needed
            },
        ),
    ];
    for (what, limits) in one_short {
        match Archive::open(&bytes, limits) {
            Err(Refusal::Budget { what: refused, .. }) => assert_eq!(refused, what),
            other => panic!("{what}: {:?}", other.err()),
        }
    }
    let a = Archive::open(&bytes, needed).unwrap();
    let root = a.roots()[0];
    let size = a.view().size(Rec::Summary(0)).unwrap();
    assert_eq!(a.summary_bytes(root, size).unwrap().len() as u64, size);
    assert_eq!(
        a.summary_bytes(root, size - 1).err(),
        Some(Refusal::Budget {
            what: "v1 materialization bytes",
            limit: size - 1,
            attempted: size
        })
    );
}

#[test]
fn v4_meter_replay_matches_cumulative_charges() {
    let c = produce(&chain(5)).unwrap();
    let sizes = v1::Sizes::for_completion(&c).unwrap();
    let view = v1::View::new(&c, &sizes).unwrap();
    let charges = v1::Charges::of(view).unwrap();
    let component_total = charges.component_total().unwrap();
    let summary_total = charges.summary_total().unwrap();
    assert_eq!(
        charges.replay(component_total, summary_total).unwrap(),
        v1::Replay::Accepted {
            component: component_total,
            summary: summary_total
        }
    );
    let last = *charges.component.last().unwrap();
    assert_eq!(
        charges.replay(component_total - 1, u64::MAX).unwrap(),
        v1::Replay::Refused {
            resource: "ComponentCanonicalBytes",
            index: charges.component.len() - 1,
            accepted: component_total - last,
            amount: last,
            attempted: component_total,
            limit: component_total - 1
        }
    );
}

#[test]
fn graph_file_roundtrip_and_refusals() {
    for (_, s) in all_fixtures() {
        let bytes = graphfile::write(&s);
        assert_eq!(graphfile::read(&bytes).unwrap(), s);
        for cut in 0..bytes.len() {
            assert!(graphfile::read(&bytes[..cut]).is_err());
        }
        let mut t = bytes.clone();
        t.push(0);
        assert!(graphfile::read(&t).is_err());
    }
}
