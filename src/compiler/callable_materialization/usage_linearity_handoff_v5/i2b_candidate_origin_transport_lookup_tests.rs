//! Owning pre-effect controls for the three EI80 native-origin lookup sites.

use super::*;
use std::cell::Cell;
use std::cmp::Ordering;
use std::rc::Rc;

#[derive(Debug)]
struct CountedKey(u8, Rc<Cell<usize>>);
impl PartialEq for CountedKey {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for CountedKey {}
impl PartialOrd for CountedKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for CountedKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.1.set(self.1.get() + 1);
        self.0.cmp(&other.0)
    }
}

#[test]
fn ei80_native_transport_lookup_exact_and_one_short_authorize_before_comparison() {
    let comparisons = Rc::new(Cell::new(0));
    let mut entries = BTreeMap::new();
    entries.insert(CountedKey(7, comparisons.clone()), 91u8);
    comparisons.set(0);
    let used = Rc::new(Cell::new(0));
    let observed = used.clone();
    let exact = AuthorityObservationV1::new(move |work, amount| {
        assert_eq!(work, AuthorityWorkV1::Operation);
        assert_eq!(amount, 2); // one source entry plus the lookup operation
        observed.set(observed.get() + amount);
        Ok(())
    });
    assert_eq!(
        transport_map_get_observed(&entries, &CountedKey(7, comparisons.clone()), &exact).unwrap(),
        Some(&91),
    );
    assert_eq!(used.get(), 2);
    assert!(comparisons.get() > 0);

    comparisons.set(0);
    let denied = AuthorityObservationV1::new(|work, amount| {
        assert_eq!(work, AuthorityWorkV1::Operation);
        assert_eq!(amount, 2);
        Err(
            authority_observation::AuthorityObservationFailureV1::Limit {
                resource: "EI80 transport lookup test",
                limit: 1,
            },
        )
    });
    assert!(matches!(
        transport_map_get_observed(&entries, &CountedKey(7, comparisons.clone()), &denied),
        Err(I2bOriginError::Identity(I1Error::ObservationInterrupted)),
    ));
    assert_eq!(comparisons.get(), 0, "denial must precede BTree comparison");
    assert_eq!(entries.len(), 1);
}

#[test]
fn ei80_native_transport_lookup_miss_and_overflow_keep_independent_operands() {
    let entries = BTreeMap::<u8, u8>::new();
    let observer = AuthorityObservationV1::new(|work, amount| {
        assert_eq!(work, AuthorityWorkV1::Operation);
        assert_eq!(amount, 1); // empty lookup still costs one operation
        Ok(())
    });
    assert_eq!(
        transport_map_get_observed(&entries, &7, &observer).unwrap(),
        None
    );
    assert_eq!(transport_lookup_work(0).unwrap(), 1);
    assert_eq!(transport_lookup_work(3).unwrap(), 4);
    assert_eq!(
        transport_lookup_work(usize::MAX),
        Err(I2bOriginError::ResourceCounterOverflow(
            "source transport map lookup"
        )),
    );
}
