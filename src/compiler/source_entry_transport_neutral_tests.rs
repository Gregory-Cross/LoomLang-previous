//! Actual native scalar transport controls; no reconstruction subject runs.
use super::*;
use std::cell::Cell;
#[test]
fn nd16_native_transport_two_counters_exact_limit_and_checked_refusals() {
    let calls = Cell::new(0usize);
    let (_, rows) = neutral_front::finite_control(|| {
        let mut observer = |_, _| {
            calls.set(calls.get() + 1);
            Ok(())
        };
        let mut meter = Meter {
            observer: &mut observer,
            visits: 0,
            records: 0,
        };
        let window = neutral_front::Guard::open(
            6,
            neutral_front::Site::Transport,
            neutral_front::key(&meter),
            &[0, 0],
            &[8_388_608, 1_048_576],
        );
        for (work, amount) in [
            (TransportWork::Visit, 2),
            (TransportWork::Operation, 3),
            (TransportWork::Reserve, 7),
        ] {
            let call = neutral_front::ControlCall::begin(neutral_front::Site::TransportCharge);
            assert_eq!(meter.charge(work, amount), Ok(()));
            call.success();
        }
        assert_eq!((meter.visits, meter.records, calls.get()), (5, 7, 3));
        for which in 0..4 {
            let site = match which {
                2 => neutral_front::Site::TransportLookup,
                3 => neutral_front::Site::TransportStore,
                _ => neutral_front::Site::TransportCharge,
            };
            let call = neutral_front::ControlCall::begin(site);
            let error = match which {
                0 => meter.charge(TransportWork::Visit, 8_388_604),
                1 => meter.charge(TransportWork::Visit, usize::MAX),
                2 => meter.lookup(usize::MAX),
                _ => meter.store(usize::MAX),
            }
            .unwrap_err();
            // Only the over-limit charge is a quota denial; the three overflow
            // cases are the generic `Limit`.
            let expected_error = if which == 0 {
                TransportError::QuotaExceeded(TransportQuota::Work)
            } else {
                TransportError::Limit
            };
            assert_eq!(error, expected_error);
            assert_eq!((meter.visits, meter.records, calls.get()), (5, 7, 3));
            let expected_origin = match which {
                0 => neutral_front::Site::TransportLimit,
                1 => neutral_front::Site::TransportAddOverflow,
                2 => neutral_front::Site::TransportLookupOverflow,
                _ => neutral_front::Site::TransportStoreOverflow,
            };
            call.transport_expected(expected_origin, &error);
        }
        let call = neutral_front::ControlCall::begin(neutral_front::Site::TransportCharge);
        assert_eq!(meter.charge(TransportWork::Operation, 8_388_603), Ok(()));
        call.success();
        assert_eq!(
            (meter.visits, meter.records, calls.get()),
            (8_388_608, 7, 4)
        );
        let call = neutral_front::ControlCall::begin(neutral_front::Site::TransportCharge);
        let error = meter.visit().unwrap_err();
        assert_eq!(error, TransportError::QuotaExceeded(TransportQuota::Work));
        call.transport_expected(neutral_front::Site::TransportLimit, &error);
        window.finish(&[meter.visits as u64, meter.records as u64]);
    });
    assert_eq!(rows.len(), 1);
    assert_eq!(&rows[0][51..53], &[8_388_608, 7]);
    assert_eq!(&rows[0][121..123], &[5, 7]);
    assert_eq!(&rows[0][156..158], &[5, 7]);
    assert_eq!(rows[0][10], 40);
    assert_eq!(rows[0][12], 8_388_604);
    assert_eq!(rows[0][15], 8_388_608);
}

#[test]
fn nd16_native_transport_quota_denials_name_their_own_meter_and_limit() {
    let mut observer = |_, _| Ok(());
    let mut meter = Meter {
        observer: &mut observer,
        visits: 0,
        records: 0,
    };
    assert_eq!(TransportQuota::Work.limit(), 8_388_608);
    assert_eq!(TransportQuota::Reserve.limit(), 1_048_576);
    // Visit and Operation share one work meter, exactly to its limit.
    assert_eq!(meter.charge(TransportWork::Visit, 8_388_600), Ok(()));
    assert_eq!(meter.charge(TransportWork::Operation, 8), Ok(()));
    assert_eq!(
        meter.visit(),
        Err(TransportError::QuotaExceeded(TransportQuota::Work))
    );
    // Reserve has its own, smaller limit and is unaffected by the full work meter.
    assert_eq!(meter.charge(TransportWork::Reserve, 1_048_576), Ok(()));
    assert_eq!(
        meter.charge(TransportWork::Reserve, 1),
        Err(TransportError::QuotaExceeded(TransportQuota::Reserve))
    );
    assert_eq!((meter.visits, meter.records), (8_388_608, 1_048_576));
    // Counter overflow is arithmetic failure, not a quota denial.
    assert_eq!(
        meter.charge(TransportWork::Reserve, usize::MAX),
        Err(TransportError::Limit)
    );
    assert_eq!((meter.visits, meter.records), (8_388_608, 1_048_576));
    assert_eq!(
        TransportError::QuotaExceeded(TransportQuota::Work).to_string(),
        "declared source transport visit/operation work quota exhausted"
    );
    assert_eq!(
        TransportError::QuotaExceeded(TransportQuota::Reserve).to_string(),
        "declared source transport reserve quota exhausted"
    );
}
