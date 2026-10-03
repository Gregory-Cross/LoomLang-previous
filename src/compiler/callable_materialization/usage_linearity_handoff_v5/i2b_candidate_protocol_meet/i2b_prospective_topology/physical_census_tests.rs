//! Finite native-operand controls for the proposed selected physical hooks.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

fn metered_observer(
    handle: Option<neutral_diagnostic::Handle>,
) -> (
    AuthorityObservationV1,
    Rc<RefCell<I2paMeterV1>>,
    Rc<RefCell<I2paFrozenObservationCensusV1>>,
) {
    let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
    if let Some(handle) = handle {
        handle.owner_event(2, 1);
        meter.neutral = Some(handle);
    }
    let meter = Rc::new(RefCell::new(meter));
    let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
    (i2pa_authority_observer(&meter, &census), meter, census)
}

#[test]
fn nd16_physical_selected_borrowed_helper_preserves_borrows_and_zero_native_charges() {
    let owner = neutral_diagnostic::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; neutral_diagnostic::COORDINATES]);
    let charges = Rc::new(RefCell::new(0usize));
    let observed_charges = Rc::clone(&charges);
    let observer = AuthorityObservationV1::new(move |_, amount| {
        *observed_charges.borrow_mut() += amount;
        Ok(())
    })
    .with_neutral(handle);
    let source = [1u8, 2, 3];
    let records = borrow_source_records_observed([source.as_slice()], &observer).unwrap();
    match &records[0] {
        C4CoreRecordV1::Borrowed(bytes) => assert_eq!(bytes.as_ptr(), source.as_ptr()),
        C4CoreRecordV1::Owned(_) => panic!("borrowed source became owned"),
    }
    assert_eq!(*charges.borrow(), 0);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let row = report
        .physical(neutral_physical::Role::BorrowedCoreRecords)
        .unwrap();
    assert_eq!(row[13], 1);
    assert_eq!(row[14], records.capacity() as u64);
    assert_eq!(row[7], std::mem::size_of::<C4CoreRecordV1<'_>>() as u64);
    assert_eq!(row[9], std::mem::size_of::<&[u8]>() as u64);
    assert_eq!(row[11], std::mem::size_of::<Vec<u8>>() as u64);
    assert_eq!(row[19], 1);
    assert_eq!(row[20], 0);
    assert_eq!(row[21], 0);
}

#[test]
fn nd16_physical_selected_family_encoding_preserves_payload_and_charges() {
    fn families<'a>(source: &'a [u8]) -> Vec<C4CoreFamilyEncodingV1<'a>> {
        (1..=19)
            .map(|tag| C4CoreFamilyEncodingV1 {
                tag,
                records: if tag == 1 {
                    vec![
                        C4CoreRecordV1::Borrowed(source),
                        C4CoreRecordV1::Owned(vec![4, 5]),
                    ]
                } else {
                    Vec::new()
                },
            })
            .collect()
    }
    let source = [1, 2, 3];
    let (plain, plain_meter, plain_census) = metered_observer(None);
    let expected = encode_c4_core_families_observed(&families(&source), &plain).unwrap();
    let owner = neutral_diagnostic::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; neutral_diagnostic::COORDINATES]);
    let (observed, observed_meter, observed_census) = metered_observer(Some(handle));
    let actual = encode_c4_core_families_observed(&families(&source), &observed).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(
        neutral_meter::vector(observed_meter.borrow().counters),
        neutral_meter::vector(plain_meter.borrow().counters)
    );
    assert_eq!(
        neutral_meter::census_vector(*observed_census.borrow()),
        neutral_meter::census_vector(*plain_census.borrow())
    );
    drop(observed);
    drop(observed_meter);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let family = report
        .physical(neutral_physical::Role::FamilyRecords)
        .unwrap();
    assert_eq!(family[1], 19);
    assert_eq!(family[16], 2);
    assert_eq!(family[22], 2);
    let bytes = report
        .physical(neutral_physical::Role::OwnedByteVec)
        .unwrap();
    assert_eq!(bytes[13], actual.len() as u64);
    assert_eq!(bytes[14], actual.capacity() as u64);
    assert!(bytes[1] > 19);
    // These controls have no selected map or published boxed-key subject.
    assert_eq!(
        report
            .physical(neutral_physical::Role::OwnerByIdentity)
            .unwrap()[0],
        0
    );
    assert_eq!(
        report
            .physical(neutral_physical::Role::OwnedByteBox)
            .unwrap()[0],
        0
    );
}

#[test]
fn nd16_physical_selected_cross_empty_subject_is_explicit() {
    let owner = neutral_diagnostic::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; neutral_diagnostic::COORDINATES]);
    let observer = AuthorityObservationV1::new(|_, _| Ok(())).with_neutral(handle);
    let records = cross_family_records_observed(&[], &observer).unwrap();
    assert!(records.is_empty());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let row = report
        .physical(neutral_physical::Role::CrossRelationRecords)
        .unwrap();
    assert_eq!(row[0], 2);
    assert_eq!(row[13], 0);
    assert_eq!(row[19], 0);
    assert_eq!(row[20], 0);
}
