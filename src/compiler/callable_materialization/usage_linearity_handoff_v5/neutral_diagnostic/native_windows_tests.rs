//! Finite link controls; no make_adder values or expected zero are inferred.
use super::*;

#[test]
fn native_record_annotation_links_only_its_successful_generic_event() {
    let owner = Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    let before = [0; 35];
    let epoch = handle.window(5, 501, &before, &[100; 34], None).unwrap();
    let mut charged = before;
    charged[0] = 2;
    charged[6] = 2;
    let generic = handle
        .native_local_event(epoch, 1, &before, &charged, None, None)
        .unwrap();
    let mut records = charged;
    records[9] = 2;
    records[10] = 2;
    handle
        .native_local_event(epoch, 2, &charged, &records, None, Some(generic))
        .unwrap();
    handle.close(epoch, &records);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let row = report.window(0).unwrap();
    assert_eq!((row[211], row[212]), (1, 1));
    assert!(row[210] > 0 && row[210] < row[208]);
    assert_eq!(&row[51..86], &records);
}

#[test]
fn native_record_annotation_rejects_stale_generic_before_copying_state() {
    let owner = Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    let before = [0; 35];
    let epoch = handle.window(5, 501, &before, &[100; 34], None).unwrap();
    let mut first = before;
    first[0] = 1;
    first[6] = 1;
    let old = handle
        .native_local_event(epoch, 1, &before, &first, None, None)
        .unwrap();
    let mut second = first;
    second[0] = 2;
    second[6] = 2;
    handle
        .native_local_event(epoch, 1, &first, &second, None, None)
        .unwrap();
    let mut records = second;
    records[9] = 2;
    records[10] = 2;
    assert!(
        handle
            .native_local_event(epoch, 2, &second, &records, None, Some(old))
            .is_none()
    );
    handle.close(epoch, &second);
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::CauseLink as u64), 0);
    let row = report.window(0).unwrap();
    assert_eq!(&row[51..86], &second);
    assert_eq!((row[211], row[212]), (0, 2));
}
