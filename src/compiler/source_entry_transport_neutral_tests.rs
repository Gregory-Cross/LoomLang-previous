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
            &[1_048_576, 1_048_576],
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
                0 => meter.charge(TransportWork::Visit, 1_048_572),
                1 => meter.charge(TransportWork::Visit, usize::MAX),
                2 => meter.lookup(usize::MAX),
                _ => meter.store(usize::MAX),
            }
            .unwrap_err();
            assert_eq!(error, TransportError::Limit);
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
        assert_eq!(meter.charge(TransportWork::Operation, 1_048_571), Ok(()));
        call.success();
        assert_eq!(
            (meter.visits, meter.records, calls.get()),
            (1_048_576, 7, 4)
        );
        let call = neutral_front::ControlCall::begin(neutral_front::Site::TransportCharge);
        let error = meter.visit().unwrap_err();
        assert_eq!(error, TransportError::Limit);
        call.transport_expected(neutral_front::Site::TransportLimit, &error);
        window.finish(&[meter.visits as u64, meter.records as u64]);
    });
    assert_eq!(rows.len(), 1);
    assert_eq!(&rows[0][51..53], &[1_048_576, 7]);
    assert_eq!(&rows[0][121..123], &[5, 7]);
    assert_eq!(&rows[0][156..158], &[5, 7]);
    assert_eq!(rows[0][10], 40);
    assert_eq!(rows[0][12], 1_048_572);
    assert_eq!(rows[0][15], 1_048_576);
}
