use super::*;
use crate::compiler::effect_audit::EffectAudit;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;

fn no_scc(_: OperationalSccFingerprint, _: &mut Encoder, _: &mut Meter) -> Result<()> {
    Err(Error::Missing("unexpected test SCC"))
}
fn covered() -> Projection {
    let mut p = Projection::new();
    for c in Channel::ALL {
        p.complete(c);
    }
    p
}
fn operand(priority: &[RecoverableFailureIdentity], total: Totality) -> Projection {
    let mut m = Meter::new(Limits::default());
    let mut p = covered();
    let key = || coordinate(b"owner", &[], 0, &mut Meter::new(Limits::default())).unwrap();
    let mut f = Encoder::new();
    failures(
        &OrderedFailureExpr::PrioritizedCases(priority.into()),
        &mut f,
        &mut m,
        no_scc,
    )
    .unwrap();
    p.add(Channel::OrderedFailures, key(), f, &mut m).unwrap();
    let mut t = Encoder::new();
    totality(total, &mut t, &mut m).unwrap();
    p.add(Channel::Totality, key(), t, &mut m).unwrap();
    let mut membership = Encoder::new();
    membership.tag(3, &mut m).unwrap();
    membership.bool(false, &mut m).unwrap();
    p.add(Channel::Membership, key(), membership, &mut m)
        .unwrap();
    p
}

#[test]
fn i3d66_priority_is_distinct_from_membership_and_totality() {
    use RecoverableFailureIdentity::{IntegerDivisionByZero as Zero, IntegerOverflow as Overflow};
    // Owning EA-1 primitive rule is the independent positive oracle, not the
    // comparator's membership tag order or an emitted event total.
    let facts = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
        primitive: PrimitiveId::I64DivChecked,
        arity: 2,
    })
    .unwrap();
    assert_eq!(
        facts.intrinsic.failure.ordered_failures,
        OrderedFailureExpr::PrioritizedCases(vec![Zero, Overflow].into_boxed_slice())
    );
    let mut left = operand(&[Zero, Overflow], Totality::StatusPartial);
    let mut right = operand(&[Overflow, Zero], Totality::StatusPartial);
    let report = compare(&mut left, &mut right, &mut Meter::new(Limits::default())).unwrap();
    assert_eq!(report.differences[Channel::Membership as usize], 0);
    assert_eq!(report.differences[Channel::Totality as usize], 0);
    assert_eq!(report.differences[Channel::OrderedFailures as usize], 1);
    assert!(!report.equivalent);
    let mut same = operand(&[Zero, Overflow], Totality::StatusPartial);
    assert!(
        compare(&mut left, &mut same, &mut Meter::new(Limits::default()))
            .unwrap()
            .equivalent
    );
}

#[test]
fn i3d66_failure_constructors_and_ordered_children_cannot_collapse_to_a_set() {
    use RecoverableFailureIdentity::{IntegerDivisionByZero as Zero, IntegerOverflow as Overflow};
    let expressions = [
        OrderedFailureExpr::PrioritizedCases(vec![Zero, Overflow].into_boxed_slice()),
        OrderedFailureExpr::Seq(
            vec![
                OrderedFailureExpr::Case(Zero),
                OrderedFailureExpr::Case(Overflow),
            ]
            .into_boxed_slice(),
        ),
        OrderedFailureExpr::Choice(
            vec![
                OrderedFailureExpr::Case(Zero),
                OrderedFailureExpr::Case(Overflow),
            ]
            .into_boxed_slice(),
        ),
        OrderedFailureExpr::Seq(
            vec![
                OrderedFailureExpr::Case(Overflow),
                OrderedFailureExpr::Case(Zero),
            ]
            .into_boxed_slice(),
        ),
    ];
    let mut encoded = Vec::new();
    for e in &expressions {
        let mut out = Encoder::new();
        failures(e, &mut out, &mut Meter::new(Limits::default()), no_scc).unwrap();
        encoded.push(out);
    }
    for i in 0..encoded.len() {
        for j in 0..i {
            assert_ne!(encoded[i].as_slice(), encoded[j].as_slice());
        }
    }
}

#[test]
fn i3d66_empty_failures_do_not_authorize_proven_total() {
    let mut a = operand(&[], Totality::GeneralRecursive);
    let mut b = operand(&[], Totality::ProvenTotal);
    let report = compare(&mut a, &mut b, &mut Meter::new(Limits::default())).unwrap();
    assert_eq!(report.differences[Channel::OrderedFailures as usize], 0);
    assert_eq!(report.differences[Channel::Membership as usize], 0);
    assert_eq!(report.differences[Channel::Totality as usize], 1);
}

#[test]
fn i3d66_record_census_is_bidirectional_and_rejects_duplicates() {
    for side in [false, true] {
        let mut a = covered();
        let mut b = covered();
        let mut m = Meter::new(Limits::default());
        let changed = if side { &mut b } else { &mut a };
        changed
            .add(
                Channel::Definitions,
                coordinate(b"extra", &[], 0, &mut m).unwrap(),
                Encoder::new(),
                &mut m,
            )
            .unwrap();
        let report = compare(&mut a, &mut b, &mut m).unwrap();
        assert_eq!(report.differences[Channel::Definitions as usize], 1);
        assert!(!report.equivalent);
        let changed = if side { &mut b } else { &mut a };
        changed
            .add(
                Channel::Definitions,
                coordinate(b"extra", &[], 0, &mut m).unwrap(),
                Encoder::new(),
                &mut m,
            )
            .unwrap();
        assert_eq!(
            compare(&mut a, &mut b, &mut m).unwrap_err(),
            Error::Duplicate("operational record")
        );
    }
}

#[test]
fn i3d66_equal_partial_encoding_or_unexamined_channel_never_establishes_equivalence() {
    let (mut a, mut b) = (covered(), covered());
    let mut m = Meter::new(Limits::default());
    a.gap(
        Channel::Endpoints,
        "unmapped semantic point",
        coordinate(b"owner", &[1], 4, &mut m).unwrap(),
        &mut m,
    )
    .unwrap();
    let report = compare(&mut a, &mut b, &mut m).unwrap();
    assert!(report.canonical_equal);
    assert_eq!(report.gaps, [1, 0]);
    assert!(!report.equivalent);
    b.covered[Channel::Endpoints as usize] = false;
    assert_eq!(
        compare(&mut a, &mut b, &mut m).unwrap_err(),
        Error::Missing("unexamined operational channel")
    );
}

#[test]
fn i3d66_encoder_precharges_the_actual_owned_copy_and_preserves_input_on_refusal() {
    // From an empty buffer: reserve 3 bytes + its cleanup (6), then write 3.
    // This independent census intentionally excludes any successful event total.
    let source = [9, 8, 7];
    let mut l = Limits::default();
    l.channels[Resource::Records.index()] = 9;
    let mut exact = Meter::new(l);
    let mut out = Encoder::new();
    out.raw(&source, &mut exact).unwrap();
    assert_eq!(out.as_slice(), &source);
    assert_eq!(exact.used[Resource::Records.index()], 9);
    l.channels[Resource::Records.index()] = 8;
    let mut short = Meter::new(l);
    let mut out = Encoder::new();
    assert_eq!(
        out.raw(&source, &mut short),
        Err(Error::Interrupted(Resource::Records))
    );
    assert!(out.as_slice().is_empty());
    assert_eq!(short.used[Resource::Records.index()], 6);
    assert_eq!(source, [9, 8, 7]);
}

#[test]
fn i3d66_ordering_compares_complete_keys_before_swapping() {
    let mut m = Meter::new(Limits::default());
    let mut p = covered();
    for owner in [b"B", b"A"] {
        p.add(
            Channel::Definitions,
            coordinate(owner, &[], 0, &mut m).unwrap(),
            Encoder::new(),
            &mut m,
        )
        .unwrap();
    }
    // key = framed one-byte owner (9), empty path length (8), role (1).
    // Two channel tags + both complete keys authorize the first sort comparison.
    let expected = 2 + 2 * (8 + 1 + 8 + 1);
    let mut l = Limits::default();
    l.channels[Resource::ComparedBytes.index()] = expected;
    p.sort(&mut Meter::new(l)).unwrap();
    assert_eq!(p.records[0].key[8], b'A');
    p.records.reverse();
    l.channels[Resource::ComparedBytes.index()] = expected - 1;
    let mut short = Meter::new(l);
    assert_eq!(
        p.sort(&mut short),
        Err(Error::Interrupted(Resource::ComparedBytes))
    );
    assert_eq!(p.records[0].key[8], b'B');
    assert_eq!(short.used[Resource::ComparedBytes.index()], 2);
}

#[test]
fn i3d66_recursive_fingerprint_is_only_a_resolver_key() {
    let v = OrderedFailureExpr::RecursiveScc {
        scc: OperationalSccFingerprint([1; 4]),
        body: Box::new(OrderedFailureExpr::Empty),
    };
    let mut out = Encoder::new();
    assert_eq!(
        failures(&v, &mut out, &mut Meter::new(Limits::default()), no_scc),
        Err(Error::Missing("unexpected test SCC"))
    );
    let mut a = Encoder::new();
    let mut b = Encoder::new();
    failures(
        &v,
        &mut a,
        &mut Meter::new(Limits::default()),
        |_, out, m| out.bytes(b"owner-A", m),
    )
    .unwrap();
    let other = OrderedFailureExpr::RecursiveScc {
        scc: OperationalSccFingerprint([9; 4]),
        body: Box::new(OrderedFailureExpr::Empty),
    };
    failures(
        &other,
        &mut b,
        &mut Meter::new(Limits::default()),
        |_, out, m| out.bytes(b"owner-A", m),
    )
    .unwrap();
    assert_eq!(a.as_slice(), b.as_slice());
}

#[test]
fn i3d66_record_order_does_not_change_canonical_projection() {
    let (mut a, mut b) = (covered(), covered());
    let mut m = Meter::new(Limits::default());
    for channel in Channel::ALL {
        a.add(
            channel,
            coordinate(b"same", &[1, 2], 0, &mut m).unwrap(),
            Encoder::new(),
            &mut m,
        )
        .unwrap();
    }
    for channel in Channel::ALL.into_iter().rev() {
        b.add(
            channel,
            coordinate(b"same", &[1, 2], 0, &mut m).unwrap(),
            Encoder::new(),
            &mut m,
        )
        .unwrap();
    }
    assert!(compare(&mut a, &mut b, &mut m).unwrap().equivalent);
}

#[test]
fn i3d66_complete_canonical_comparison_exact_and_one_short() {
    // Empty, examined populations still encode the versioned migration grammar,
    // each of the fifteen channel tags and their zero record counts.
    let bytes = 8 + b"LOOM_I3D_OPERATIONAL_PROJECTION_V1".len() + 15 * (1 + 8);
    let mut limits = Limits::default();
    limits.channels[Resource::ComparedBytes.index()] = (2 * bytes) as u64;
    let (mut a, mut b) = (covered(), covered());
    let mut exact = Meter::new(limits);
    assert!(compare(&mut a, &mut b, &mut exact).unwrap().equivalent);
    assert_eq!(
        exact.used[Resource::ComparedBytes.index()],
        (2 * bytes) as u64
    );
    limits.channels[Resource::ComparedBytes.index()] -= 1;
    let mut short = Meter::new(limits);
    assert_eq!(
        compare(&mut a, &mut b, &mut short).unwrap_err(),
        Error::Interrupted(Resource::ComparedBytes)
    );
    assert_eq!(short.used[Resource::ComparedBytes.index()], 0);
    assert!(a.records.is_empty() && b.records.is_empty());
}

#[test]
fn i3d66_occurrence_descriptor_is_bounded_complete_and_borrowed() {
    // Independent descriptor: owner length, owner, path length, two u16s,
    // kind, role, Some flag and arm u32. No event replay supplies allowances.
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&3u64.to_le_bytes());
    bytes.extend_from_slice(b"own");
    bytes.extend_from_slice(&2u64.to_le_bytes());
    bytes.extend_from_slice(&[1, 0, 9, 0]);
    bytes.extend_from_slice(&[2, 1, 1]);
    bytes.extend_from_slice(&7u32.to_le_bytes());
    let allowance = 8 + 3 + 8 + 4 + 3 + 4 + size_of::<usize>();
    let mut limits = Limits::default();
    limits.channels[Resource::SourceBytes.index()] = allowance as u64;
    let mut m = Meter::new(limits);
    let mut c = Cursor::new(&bytes);
    let owner = c.framed(&mut m).unwrap();
    assert_eq!(owner, b"own");
    assert_eq!(owner.as_ptr(), bytes[8..].as_ptr());
    assert_eq!(c.path(&mut m).unwrap(), (2, &[1, 0, 9, 0][..]));
    assert_eq!(c.byte(&mut m).unwrap(), 2);
    assert_eq!(c.byte(&mut m).unwrap(), 1);
    assert_eq!(c.byte(&mut m).unwrap(), 1);
    assert_eq!(c.u32(&mut m).unwrap(), 7);
    c.end(&mut m).unwrap();
    assert_eq!(m.used[Resource::SourceBytes.index()], allowance as u64);
    limits.channels[Resource::SourceBytes.index()] = 10;
    let mut m = Meter::new(limits);
    let mut c = Cursor::new(&bytes);
    assert_eq!(
        c.framed(&mut m),
        Err(Error::Interrupted(Resource::SourceBytes))
    );
    assert_eq!(m.used[Resource::SourceBytes.index()], 8);
    assert_eq!(c.remaining, &bytes[8..]);
    let mut m = Meter::new(Limits::default());
    assert_eq!(
        Cursor::new(&bytes).end(&mut m),
        Err(Error::Missing("trailing occurrence descriptor"))
    );
    assert_eq!(
        Cursor::new(&[1, 0]).framed(&mut m),
        Err(Error::Missing("truncated occurrence descriptor"))
    );
}

#[test]
fn i3d66_encoder_growth_accounts_spare_storage_relocation_and_write() {
    for short in [false, true] {
        let mut out = Encoder { data: vec![7; 3] };
        // Fill any allocator-provided spare capacity before the named growth.
        let old = out.data.capacity();
        out.data.resize(old, 7);
        // New buffer has 2*old slots; allocate+release it (4*old),
        // relocate the old live prefix (old), then write the new byte (1).
        let expected = 5 * old + 1;
        let mut limits = Limits::default();
        limits.channels[Resource::Records.index()] = (expected - usize::from(short)) as u64;
        let mut meter = Meter::new(limits);
        let result = out.raw(&[8], &mut meter);
        if short {
            assert_eq!(result, Err(Error::Interrupted(Resource::Records)));
            assert_eq!(out.as_slice(), vec![7; old]);
            assert_eq!(meter.used[Resource::Records.index()], (5 * old) as u64);
        } else {
            result.unwrap();
            assert_eq!(out.data.len(), old + 1);
            assert_eq!(out.data[old], 8);
            assert_eq!(meter.used[Resource::Records.index()], expected as u64);
        }
    }
}
