//! Actual prepare return/custody controls. No original sizing subject is run.
use super::*;

fn run(limit: usize, handle: Option<neutral_meter::nd::Handle>) -> PrivateI2paFailureV1 {
    let (module, ordinals) =
        super::super::tests::direct_fixture(super::super::tests::DirectFixtureKind::Static, 0);
    let mut limits = I2paLimitsV1::default();
    limits.aggregate_work = limit;
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        semantically_typed_fixture(module),
        ordinals.into_iter().collect(),
        limits,
        None,
    );
    if let Some(h) = handle {
        session = session.with_neutral(h);
    }
    match session.prepare() {
        PrivateI2paPrepareResultV1::Rejected(value) => value,
        PrivateI2paPrepareResultV1::Prepared(_) => panic!("bounded refusal expected"),
    }
}

#[test]
fn nd16_native_prepare_attaches_real_meter_and_exact_sticky_return() {
    for limit in [0, 1] {
        let ordinary = run(limit, None);
        let owner = neutral_meter::nd::Owner::new().unwrap();
        let handle = owner.handle();
        handle.begin(1, &[0; 16]);
        let context = neutral_meter::nd::ea_context::ContextGuard::install(handle.clone());
        let observed = run(limit, Some(handle));
        assert_eq!(observed.stage, ordinary.stage);
        assert_eq!(observed.error, ordinary.error);
        assert!(
            matches!(observed.error, I2paErrorV1::ResourceLimitExceeded {
            resource: "I2-P-A aggregate work", limit: actual,
        } if actual == limit)
        );
        assert_eq!(
            observed.source.module().graph.nodes.len(),
            ordinary.source.module().graph.nodes.len()
        );
        assert!(observed.source.module().callable_topology.is_none());
        assert!(observed.blocked.is_none());
        let report = owner.report();
        assert_eq!(
            report.invalid, 0,
            "before cleanup: diagnostic={:?}, compiler={:?}",
            report.diagnostic, report.compiler
        );
        assert_eq!(report.compiler[0], 2);
        let cells = report.slab.unwrap();
        assert_eq!(cells[83], 15);
        assert_eq!(cells[84], limit as u64);
        assert_eq!(cells[32 + 14], limit as u64);
        // This is a captured unexpected P return, not the original FT's
        // expected Blocked-to-EA continuation. Cleanup must not certify it.
        let published = report.compiler;
        assert!(!context.finish_control());
        assert_eq!(owner.report().compiler, published);
    }
}

#[test]
fn nd16_native_prepare_expired_sink_does_not_change_error_or_custody() {
    let ordinary = run(0, None);
    let owner = neutral_meter::nd::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    drop(owner);
    let observed = run(0, Some(handle));
    assert_eq!(observed.stage, ordinary.stage);
    assert_eq!(observed.error, ordinary.error);
    assert_eq!(
        observed.source.module().graph.nodes.len(),
        ordinary.source.module().graph.nodes.len()
    );
    assert!(observed.source.module().callable_topology.is_none());
}

#[test]
fn nd16_native_prepare_full_static_preserves_all_authority_and_marks_profile_stop() {
    fn prepared(
        handle: Option<neutral_meter::nd::Handle>,
    ) -> PreparedPrivateCallableMaterializedV5CommitV1 {
        let (module, ordinals) =
            super::super::tests::direct_fixture(super::super::tests::DirectFixtureKind::Static, 0);
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            semantically_typed_fixture(module),
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        if let Some(handle) = handle {
            session = session.with_neutral(handle);
        }
        match session.prepare() {
            PrivateI2paPrepareResultV1::Prepared(value) => value,
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                panic!("finite static subject: {failure:?}")
            }
        }
    }
    let plain = prepared(None);
    let owner = neutral_meter::nd::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    let context = neutral_meter::nd::ea_context::ContextGuard::install(handle.clone());
    let observed = prepared(Some(handle));
    assert_eq!(
        observed.exact_witness.identity,
        plain.exact_witness.identity
    );
    assert_eq!(
        observed.behavior_witness.identity,
        plain.behavior_witness.identity
    );
    assert_eq!(observed.binding.identity, plain.binding.identity);
    assert_eq!(observed.eligible.identity, plain.eligible.identity);
    assert_eq!(
        observed.adjuncts.readiness.identity,
        plain.adjuncts.readiness.identity
    );
    assert_eq!(
        observed.adjuncts.readiness.counters,
        plain.adjuncts.readiness.counters
    );
    assert!(observed.source.module().callable_topology.is_none());
    assert_eq!(
        observed.source.module().graph.nodes.len(),
        plain.source.module().graph.nodes.len()
    );
    let report = owner.report();
    // This finite transparency control deliberately reaches the Eligible
    // producers. MA-FIRST must flag that reachability rather than certify it
    // as the original Blocked subject; no other integrity failure is accepted.
    assert_eq!(
        report.invalid,
        1 << neutral_meter::nd::Invalid::UnexpectedProducer as u64,
        "diagnostic={:?}, compiler={:?}",
        report.diagnostic,
        report.compiler
    );
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.unwrap();
    assert_eq!(
        &cells[32..48],
        &neutral_meter::vector(observed.adjuncts.readiness.counters)
    );
    drop(observed);
    assert!(!context.finish_control());
}

#[test]
fn nd16_native_prepare_later_atomic_refusals_preserve_exact_return_and_cause() {
    // Fixed finite propagation subjects, not inferred exact/one-short accounts
    // for a selected operation. The original sizing subject is never called.
    for limit in [16, 128, 1024, 8192] {
        let ordinary = run(limit, None);
        let owner = neutral_meter::nd::Owner::new().unwrap();
        let handle = owner.handle();
        handle.begin(1, &[0; 16]);
        let context = neutral_meter::nd::ea_context::ContextGuard::install(handle.clone());
        let observed = run(limit, Some(handle));
        assert_eq!(observed.stage, ordinary.stage);
        assert_eq!(observed.error, ordinary.error);
        assert!(
            matches!(observed.error, I2paErrorV1::ResourceLimitExceeded {
            resource: "I2-P-A aggregate work", limit: actual } if actual == limit)
        );
        assert!(observed.source.module().callable_topology.is_none());
        assert_eq!(
            observed.source.module().graph.nodes.len(),
            ordinary.source.module().graph.nodes.len()
        );
        let report = owner.report();
        assert_eq!(
            report.invalid, 0,
            "limit={limit}, diagnostic={:?}, compiler={:?}",
            report.diagnostic, report.compiler
        );
        assert_eq!(report.compiler[0], 2);
        let cells = report.slab.unwrap();
        assert_eq!(cells[83], 15);
        assert_eq!(cells[84], limit as u64);
        assert!(cells[32 + 14] <= limit as u64);
        let published = report.compiler;
        assert!(!context.finish_control());
        assert_eq!(owner.report().compiler, published);
    }
}
