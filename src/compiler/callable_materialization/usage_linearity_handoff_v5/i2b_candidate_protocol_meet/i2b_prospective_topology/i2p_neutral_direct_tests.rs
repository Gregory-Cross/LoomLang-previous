//! Finite native P cause-transfer controls. No original sizing or publication.
use super::*;
use nd::ea_context as context;

fn invoke(meter: &mut I2paMeterV1, kind: usize, amount: usize) -> Result<(), I2paErrorV1> {
    match kind {
        0 => meter.charge(I2paMeteredResourceV1::SourceRecords, amount),
        1 => meter.charge_aggregate_only(amount),
        _ => meter.observe_peak(amount),
    }
}

fn site(kind: usize) -> u64 {
    match kind {
        0 => DIRECT_CHARGE_SITE,
        1 => DIRECT_AGGREGATE_SITE,
        _ => DIRECT_PEAK_SITE,
    }
}

fn info(error: &I2paErrorV1, amount: usize) -> context::ErrorInfo {
    context::ErrorInfo {
        failure: error_identity(error, amount),
        presence: context::LIMIT | context::AMOUNT,
        detail: 0,
        lane: 0,
        prior: 0,
    }
}

#[test]
fn nd16_native_direct_category_aggregate_peak_retains_exact_token_and_prefix() {
    for kind in 0..3 {
        let mut limits = I2paLimitsV1::default();
        limits.source_records = 3;
        limits.aggregate_work = 3;
        limits.peak_live_authority_records = 3;
        let mut initial = I2paReadinessCountersV1::default();
        match kind {
            0 => {
                initial.source_records = 2;
                initial.aggregate_work = 2;
            }
            1 => initial.aggregate_work = 2,
            _ => initial.peak_live_authority_records = 2,
        }
        let amount = if kind == 2 { 4 } else { 2 };
        let mut plain = I2paMeterV1::new(limits);
        plain.counters = initial;
        let (owner, mut meter) = traced(limits, initial);
        let handle = owner.handle();
        let routing = context::ContextGuard::install(handle.clone());
        let operation = context::operation(0, 0x5541);
        let native =
            context::call_mapped_erased(0x5542, 0x5543, || invoke(&mut meter, kind, amount));
        assert_eq!(native, invoke(&mut plain, kind, amount));
        assert_eq!(meter.counters, plain.counters);
        assert_eq!(meter.counters, initial);
        let error = native.unwrap_err();
        let expected = info(&error, amount);
        assert!(
            operation
                .handle_expected(site(kind), expected, true)
                .is_some()
        );
        drop(meter);
        assert!(routing.finish_control());
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        assert_eq!(report.compiler[0], 0);
        let cells = report.slab.unwrap();
        assert_eq!(cells[10], 1);
        let row = cells.len() - 16 * 96;
        assert_eq!(cells[row + 4], 3);
        assert_eq!(cells[row + 13], context::OriginKind::PPrivate as u64);
        assert_eq!(cells[row + 14], 0);
        assert_eq!(cells[row + 91], site(kind));
        assert_eq!(&cells[row + 16..row + 32], &vector(initial));
        assert_eq!(&cells[row + 51..row + 67], &vector(initial));
        assert_eq!(&cells[114..117], &[0; 3]);
        assert_eq!(cells[96], nd::P_ACTIVE);
    }
}

#[test]
fn nd16_native_direct_inactive_and_success_create_no_cause() {
    for kind in 0..3 {
        for armed in [false, true] {
            for denied in [false, true] {
                if armed && denied {
                    continue;
                }
                let mut limits = I2paLimitsV1::default();
                limits.source_records = if denied { 0 } else { 1 };
                limits.aggregate_work = if denied { 0 } else { 1 };
                limits.peak_live_authority_records = if denied { 0 } else { 1 };
                let (owner, mut meter) = traced(limits, Default::default());
                let mut plain = I2paMeterV1::new(limits);
                let routing = armed.then(|| context::ContextGuard::install(owner.handle()));
                let operation = armed.then(|| context::operation(0, 0x5544));
                assert_eq!(invoke(&mut meter, kind, 1), invoke(&mut plain, kind, 1));
                assert_eq!(meter.counters, plain.counters);
                if let Some(operation) = operation {
                    let _ = operation.finish(false);
                }
                drop(meter);
                if let Some(routing) = routing {
                    assert!(routing.finish_control());
                }
                let report = owner.report();
                assert_eq!(report.invalid, 0);
                assert_eq!(report.slab.as_ref().unwrap()[10], 0);
                assert_eq!(report.compiler[0], 0);
            }
        }
    }
}

#[test]
fn nd16_native_ao_primitive_custody_finishes_before_explicit_token_link() {
    let mut limits = I2paLimitsV1::default();
    limits.source_records = 0;
    let (owner, meter) = traced(limits, Default::default());
    let meter = Rc::new(RefCell::new(meter));
    let independent = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
    let observer = i2pa_authority_observer(&meter, &independent);
    let handle = owner.handle();
    let routing = context::ContextGuard::install(handle.clone());
    let operation = context::operation(0, 0x5545);
    assert_eq!(
        observer.charge(AuthorityWorkV1::RecordVisit, 1),
        Err(I1Error::ObservationInterrupted)
    );
    let cause = observer.neutral_cause().unwrap();
    let from = handle.origin_context(cause).unwrap();
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[5], 0);
    assert_eq!(&cells[11..16], &[0; 5]);
    assert_eq!(cells[10], 1);
    let row = cells.len() - 16 * 96;
    assert_eq!(cells[row + 13], 1);
    assert_eq!(cells[row + 5], from);
    assert_eq!(cells[row + 91], 0);
    assert_ne!(from, operation.context());
    assert_eq!(
        observer.charge(AuthorityWorkV1::RecordVisit, 1),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(observer.neutral_cause(), Some(cause));
    assert_eq!(owner.report().slab.as_ref().unwrap()[10], 1);
    assert_eq!(meter.borrow().counters, I2paReadinessCountersV1::default());
    assert_eq!(
        *independent.borrow(),
        I2paFrozenObservationCensusV1::default()
    );
    assert_eq!(context::link_cause(cause, from, 0x5546), Some(cause));
    let error = I2paErrorV1::ResourceLimitExceeded {
        resource: "I2-P-A source records",
        limit: 0,
    };
    assert_eq!(
        operation.handle_expected(0x5546, info(&error, 1), true),
        Some(cause)
    );
    drop(observer);
    drop(meter);
    assert!(routing.finish_control());
    assert_eq!(owner.report().invalid, 0);
    assert_eq!(owner.report().compiler[0], 0);
}
