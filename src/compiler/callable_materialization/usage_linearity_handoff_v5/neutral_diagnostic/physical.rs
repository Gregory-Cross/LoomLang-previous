//! Fixed scalar snapshots of selected native representations, never owners.
//! Row identities and layout are proposal choices; sampled maxima are not a
//! simultaneous physical peak. BTreeMap allocator internals are unobserved.
use super::*;
use std::collections::BTreeMap;
use std::mem::{align_of, size_of};

pub(in super::super) const NOT_OBSERVED: u64 = u64::MAX;
pub(in super::super) const SOURCE: u64 = 1;
pub(in super::super) const TEMPORARY: u64 = 2;
pub(in super::super) const OUTPUT: u64 = 4;
pub(in super::super) const NATIVE: u64 = 8;

/// Stable physical role, not a native object identity or authority.
#[derive(Clone, Copy)]
#[repr(usize)]
pub(in super::super) enum Role {
    OwnerByIdentity = 0,
    ProtocolByDeclaration = 1,
    DirectByOwner = 2,
    CurrentByConstruction = 3,
    RequirementByIdentity = 4,
    ConstructionByIdentity = 5,
    CaptureByConstruction = 6,
    InitializerEntryByDefinition = 7,
    InitializerRequirementByDefinition = 8,
    UsageByDefinition = 9,
    RecursiveCurrentByHelper = 10,
    BorrowedCoreRecords = 11,
    CrossRelationRecords = 12,
    FamilyRecords = 13,
    OwnedByteVec = 14,
    OwnedByteBox = 15,
}

/// Column packing (24 u64): 0 disposition (0 NOT_OBSERVED, 1 ACTIVE,
/// 2 NO_SUBJECT = observed empty entries, not absence of a live allocation);
/// 1 sample count; 2 first sequence; 3 last sequence;
/// 4 known mask for columns 5..23; 5/6 object size/alignment;
/// 7/8 element size/alignment; 9/10 representation A size/alignment;
/// 11/12 representation B size/alignment; 13 length; 14 exposed capacity;
/// 15 backing payload bytes; 16/17/18 sampled max length/capacity/backing;
/// 19 borrowed descriptors; 20 owned descriptors; 21 owned logical bytes;
/// 22 sampled max owned logical bytes; 23 sampled positive stage bit union.
/// Unknown metadata is MAX plus a cleared mask bit, including unsampled rows.
/// A/B are key/value for map roles, borrowed-slice/owned-Vec descriptors for
/// record-buffer roles; both are NOT_OBSERVED for byte Vec/Box roles.
/// The stage union records sample composition, not durations or simultaneous
/// whole-program overlap. Missing F/replay bits do not prove absence.
#[derive(Clone, Copy)]
pub(in super::super) struct Sample([u64; 24]);

fn scalar(value: usize) -> Result<u64, Invalid> {
    let value = u64::try_from(value).map_err(|_| Invalid::Arithmetic)?;
    if value == NOT_OBSERVED {
        return Err(Invalid::Arithmetic);
    }
    Ok(value)
}

impl Sample {
    fn new<T>(len: usize, overlap: u64) -> Result<Self, Invalid> {
        let mut cells = [NOT_OBSERVED; 24];
        cells[..5].fill(0);
        cells[0] = if len == 0 { 2 } else { 1 };
        let mut sample = Self(cells);
        sample.put(5, scalar(size_of::<T>())?);
        sample.put(6, scalar(align_of::<T>())?);
        sample.put(13, scalar(len)?);
        sample.put(23, overlap);
        Ok(sample)
    }

    fn put(&mut self, column: usize, value: u64) {
        self.0[column] = value;
        self.0[4] |= 1 << column;
    }

    pub(in super::super) fn map<K, V>(
        map: &BTreeMap<K, V>,
        borrowed_keys: bool,
        overlap: u64,
    ) -> Result<Self, Invalid> {
        let mut sample = Self::new::<BTreeMap<K, V>>(map.len(), overlap)?;
        sample.put(9, scalar(size_of::<K>())?);
        sample.put(10, scalar(align_of::<K>())?);
        sample.put(11, scalar(size_of::<V>())?);
        sample.put(12, scalar(align_of::<V>())?);
        if borrowed_keys {
            sample.put(19, scalar(map.len())?);
            sample.put(20, 0);
            sample.put(21, 0);
        }
        // No public capacity or node backing-size contract for BTreeMap.
        Ok(sample)
    }

    pub(in super::super) fn vec<T>(values: &Vec<T>, overlap: u64) -> Result<Self, Invalid> {
        let mut sample = Self::new::<Vec<T>>(values.len(), overlap)?;
        sample.put(7, scalar(size_of::<T>())?);
        sample.put(8, scalar(align_of::<T>())?);
        sample.put(14, scalar(values.capacity())?);
        sample.put(
            15,
            scalar(
                values
                    .capacity()
                    .checked_mul(size_of::<T>())
                    .ok_or(Invalid::Arithmetic)?,
            )?,
        );
        Ok(sample)
    }

    pub(in super::super) fn byte_vec(values: &Vec<u8>, overlap: u64) -> Result<Self, Invalid> {
        let mut sample = Self::vec(values, overlap)?;
        sample.put(19, 0);
        sample.put(20, 1);
        sample.put(21, scalar(values.len())?);
        Ok(sample)
    }

    pub(in super::super) fn record_vec<T>(values: &Vec<T>, overlap: u64) -> Result<Self, Invalid> {
        let mut sample = Self::vec(values, overlap)?;
        sample.put(9, scalar(size_of::<&[u8]>())?);
        sample.put(10, scalar(align_of::<&[u8]>())?);
        sample.put(11, scalar(size_of::<Vec<u8>>())?);
        sample.put(12, scalar(align_of::<Vec<u8>>())?);
        Ok(sample)
    }

    pub(in super::super) fn byte_box(values: &Box<[u8]>, overlap: u64) -> Result<Self, Invalid> {
        let mut sample = Self::new::<Box<[u8]>>(values.len(), overlap)?;
        sample.put(7, scalar(size_of::<u8>())?);
        sample.put(8, scalar(align_of::<u8>())?);
        // Box slice exposes its payload length, not Vec capacity or allocator footprint.
        sample.put(15, scalar(values.len())?);
        sample.put(19, 0);
        sample.put(20, 1);
        sample.put(21, scalar(values.len())?);
        Ok(sample)
    }

    pub(in super::super) fn descriptors(
        mut self,
        borrowed: u64,
        owned: u64,
        bytes: u64,
    ) -> Result<Self, Invalid> {
        if borrowed == NOT_OBSERVED
            || owned == NOT_OBSERVED
            || bytes == NOT_OBSERVED
            || plus(borrowed, owned)? != self.0[13]
        {
            return Err(Invalid::Shape);
        }
        self.put(19, borrowed);
        self.put(20, owned);
        self.put(21, bytes);
        Ok(self)
    }
}

/// Scalar tally used only inside already existing record loops.
#[derive(Default)]
pub(in super::super) struct Tally {
    borrowed: u64,
    owned: u64,
    bytes: u64,
    invalid: bool,
}

impl Tally {
    pub(in super::super) fn overlap(&self) -> u64 {
        NATIVE | TEMPORARY | if self.borrowed != 0 { SOURCE } else { 0 }
    }

    pub(in super::super) fn record(&mut self, owned: Option<usize>) {
        let updated = match owned {
            None => plus(self.borrowed, 1).map(|value| self.borrowed = value),
            Some(bytes) => scalar(bytes).and_then(|bytes| {
                let count = plus(self.owned, 1)?;
                let bytes = plus(self.bytes, bytes)?;
                self.owned = count;
                self.bytes = bytes;
                Ok(())
            }),
        };
        self.invalid |= updated.is_err()
            || self.borrowed == NOT_OBSERVED
            || self.owned == NOT_OBSERVED
            || self.bytes == NOT_OBSERVED;
    }

    pub(in super::super) fn apply(
        &self,
        sample: Result<Sample, Invalid>,
    ) -> Result<Sample, Invalid> {
        if self.invalid {
            return Err(Invalid::Arithmetic);
        }
        sample?.descriptors(self.borrowed, self.owned, self.bytes)
    }
}

impl Handle {
    /// Does not return native success/failure or debit/refund any native meter.
    pub(in super::super) fn physical(&self, role: Role, sample: Result<Sample, Invalid>) {
        self.with(|cells| {
            check_active(cells)?;
            let sample = sample?;
            let start = PHYSICAL + role as usize * 24;
            let previous: [u64; 24] = cells[start..start + 24]
                .try_into()
                .map_err(|_| Invalid::Shape)?;
            if previous[1] != 0 {
                // A slot may aggregate native instances, but never type layouts.
                for column in 5..=12 {
                    if previous[4] & (1 << column) != 0
                        && sample.0[4] & (1 << column) != 0
                        && previous[column] != sample.0[column]
                    {
                        return Err(Invalid::Shape);
                    }
                }
            }
            let count = plus(previous[1], 1)?;
            let stamp = sequence(cells)?;
            let mut next = sample;
            next.0[1] = count;
            next.0[2] = if previous[1] == 0 { stamp } else { previous[2] };
            next.0[3] = stamp;
            for (source, peak) in [(13, 16), (14, 17), (15, 18), (21, 22)] {
                let mut maximum = None;
                if previous[4] & (1 << peak) != 0 {
                    maximum = Some(previous[peak]);
                }
                if next.0[4] & (1 << source) != 0 {
                    maximum = Some(maximum.map_or(next.0[source], |old| old.max(next.0[source])));
                }
                if let Some(value) = maximum {
                    next.put(peak, value);
                }
            }
            next.put(
                23,
                sample.0[23] | if previous[1] == 0 { 0 } else { previous[23] },
            );
            cells[start..start + 24].copy_from_slice(&next.0);
            Ok(())
        });
    }
}

impl Report {
    pub(in super::super) fn physical(&self, role: Role) -> Option<&[u64]> {
        let start = PHYSICAL + role as usize * 24;
        self.slab.as_ref()?.get(start..start + 24)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active() -> (Owner, Handle) {
        let owner = Owner::new().unwrap();
        let handle = owner.handle();
        handle.begin(1, &[0; COORDINATES]);
        (owner, handle)
    }

    #[test]
    fn physical_unsampled_and_map_allocator_metadata_are_not_observed() {
        let (owner, handle) = active();
        let report = owner.report();
        let unsampled = report.physical(Role::OwnerByIdentity).unwrap();
        assert_eq!(unsampled[0], 0);
        assert_eq!(unsampled[4], 0);
        assert!(unsampled[5..].iter().all(|value| *value == NOT_OBSERVED));
        let mut map = BTreeMap::<&[u8], usize>::new();
        handle.physical(
            Role::ProtocolByDeclaration,
            Sample::map(&map, true, SOURCE | TEMPORARY),
        );
        let report = owner.report();
        let row = report.physical(Role::ProtocolByDeclaration).unwrap();
        assert_eq!(report.invalid, 0);
        assert_eq!(row[0], 2);
        assert_eq!(row[13], 0);
        assert_eq!(row[9], size_of::<&[u8]>() as u64);
        for column in [7, 8, 14, 15, 17, 18] {
            assert_eq!(row[column], NOT_OBSERVED);
            assert_eq!(row[4] & (1 << column), 0);
        }
        let key = [4u8, 5];
        map.insert(key.as_slice(), 3);
        handle.physical(
            Role::ProtocolByDeclaration,
            Sample::map(&map, true, SOURCE | TEMPORARY),
        );
        let report = owner.report();
        let row = report.physical(Role::ProtocolByDeclaration).unwrap();
        assert_eq!(report.invalid, 0);
        assert_eq!(row[0], 1);
        assert_eq!(row[1], 2);
        assert_eq!(row[13], 1);
        assert_eq!(row[16], 1);
        assert_eq!(row[19], 1);
        assert_eq!(row[14], NOT_OBSERVED);
    }

    #[test]
    fn physical_repeated_snapshots_preserve_sampled_maxima_and_native_state() {
        let (owner, handle) = active();
        let before = owner.report().slab.unwrap();
        let mut bytes = Vec::<u8>::with_capacity(23);
        bytes.extend_from_slice(&[7; 13]);
        let capacity = bytes.capacity();
        handle.physical(
            Role::OwnedByteVec,
            Sample::byte_vec(&bytes, NATIVE | TEMPORARY),
        );
        bytes.truncate(2);
        handle.physical(
            Role::OwnedByteVec,
            Sample::byte_vec(&bytes, NATIVE | OUTPUT),
        );
        assert_eq!(bytes, [7, 7]);
        assert_eq!(bytes.capacity(), capacity);
        let report = owner.report();
        let row = report.physical(Role::OwnedByteVec).unwrap();
        assert_eq!(report.invalid, 0);
        assert_eq!(row[1], 2);
        assert!(row[3] > row[2]);
        assert_eq!(row[13], 2);
        assert_eq!(row[16], 13);
        assert_eq!(row[17], capacity as u64);
        assert_eq!(row[18], capacity as u64);
        assert_eq!(row[22], 13);
        assert_eq!(row[23], NATIVE | TEMPORARY | OUTPUT);
        let after = report.slab.unwrap();
        assert_eq!(
            before[INITIAL..UNATTRIBUTED + COORDINATES],
            after[INITIAL..UNATTRIBUTED + COORDINATES]
        );
        assert_eq!(before[OWNERS..], after[OWNERS..]);
    }

    #[test]
    fn physical_box_capacity_unknown_and_vec_box_roles_are_distinct() {
        let (owner, handle) = active();
        let bytes = vec![2; 7].into_boxed_slice();
        handle.physical(
            Role::OwnedByteBox,
            Sample::byte_box(&bytes, OUTPUT | NATIVE),
        );
        let report = owner.report();
        let row = report.physical(Role::OwnedByteBox).unwrap();
        assert_eq!(report.invalid, 0);
        assert_eq!(row[5], size_of::<Box<[u8]>>() as u64);
        assert_eq!(row[13], 7);
        assert_eq!(row[15], 7);
        assert_eq!(row[14], NOT_OBSERVED);
        assert_eq!(report.physical(Role::OwnedByteVec).unwrap()[0], 0);
    }

    #[test]
    fn physical_type_drift_and_inactive_lifecycle_fail_closed() {
        let (owner, handle) = active();
        handle.physical(Role::OwnedByteVec, Sample::vec(&vec![1u8], TEMPORARY));
        handle.physical(Role::OwnedByteVec, Sample::vec(&vec![1u64], TEMPORARY));
        assert_ne!(owner.report().invalid, 0);
        let owner = Owner::new().unwrap();
        owner
            .handle()
            .physical(Role::OwnedByteVec, Sample::byte_vec(&vec![1], OUTPUT));
        assert_ne!(owner.report().invalid, 0);
        assert_eq!(owner.report().physical(Role::OwnedByteVec).unwrap()[1], 0);
    }

    #[test]
    fn physical_descriptor_tally_overflow_and_shape_fail_closed() {
        let (owner, handle) = active();
        let mut tally = Tally {
            borrowed: u64::MAX - 1,
            ..Tally::default()
        };
        tally.record(None);
        handle.physical(
            Role::BorrowedCoreRecords,
            tally.apply(Sample::vec(&vec![1u8], SOURCE)),
        );
        assert_ne!(owner.report().invalid, 0);
        let (owner, handle) = active();
        handle.physical(
            Role::BorrowedCoreRecords,
            Sample::vec(&vec![1u8], SOURCE).and_then(|sample| sample.descriptors(0, 0, 0)),
        );
        assert_ne!(owner.report().invalid, 0);
    }
}
