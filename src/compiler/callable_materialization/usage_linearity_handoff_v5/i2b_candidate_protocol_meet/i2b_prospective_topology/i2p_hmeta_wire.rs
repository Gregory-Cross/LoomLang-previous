//! S4-HMETA-WIRE R0: private caller bodies, with U03 held in production.
//! No default layout certificate exists in this revision. Diagnostic borrowing
//! below is M2-only and cannot certify production layout or issue Scope authority.
use super::super::super::relationship_types::C12ReceiverV1;
use super::semantic_shape_metadata::{
    self as meta, ObjectTable, SourceShapeMetadataV1, StorageAllowanceV1,
};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::named_charge;

// Logical fields/effects, not byte sizes. Whole receiving layouts remain U03.
pub(in super::super) const CONTEXT_FIELDS: usize = 1 + if cfg!(all(test, loom_c4_m2_link)) {
    2
} else {
    0
}; // profile, diagnostic Option selector/borrow
pub(in super::super) const ASSOCIATION_FIELDS: usize = 1 + 1 + 4; // source, mode, four scalars
pub(in super::super) const EARLY_DELTA: usize = CONTEXT_FIELDS + ASSOCIATION_FIELDS;
pub(in super::super) const ACQUIRED_DELTA: usize = EARLY_DELTA + 2; // two Some selectors
pub(in super::super) const EXTRACT_DELTA: usize = 2; // two owned product fields
pub(in super::super) const TOKEN_DELTA: usize = 2; // two new nested ownership fields
pub(in super::super) const ATTACH_DELTA: usize = 2; // added carriers' all-exit disposal
pub(in super::super) const RAW_ATTACH: usize = 2 + 2 + ATTACH_DELTA; // assignment/Some, return/error adapter, disposal
pub(in super::super) const RAW_ADAPTER: usize = 1 + 1 + 2 + 2; // checks' Result branches, complete DA/error transfer/disposal
pub(in super::super) const CONTEXT: usize = CONTEXT_FIELDS + 1 + 1 + 2 + 2; // construct/return; errors and all-exit disposal
pub(in super::super) const WINDOW: usize = 2 + 1 + 1 + 3 + 1 + 4; // C/J reads, guard/subtract, allowance fields, return, errors/disposal
pub(in super::super) const LAYOUT: usize = 1 + 1 + 1 + 1 + 1; // borrow/selector, branch, typed cause, adapter, return
pub(in super::super) const PUBLISH: usize = ASSOCIATION_FIELDS + 1 + 1 + 2 + 2; // whole result, success, error/disposal
pub(in super::super) const R_SETUP: usize = 1 + 1 + 1 + 1 + 1 + 2 + 2; // context/association Options, fresh source/profile/mode, error/cleanup
pub(in super::super) const R_RETURN: usize = 1 + 1 + 2 + 2; // fresh result/drop, Result receiver, errors/disposal
pub(in super::super) const EXTERNAL_CHECK: usize = 2 + 1 + 1 + 1 + 2 + 2; // operand reads, compare/branch, result, full typed error/disposal
pub(in super::super) const PREFIX: usize = 1 + 1 + 1 + 2; // guard provenance, field/owner publication, all-exit disposal
pub(in super::super) const A_INPUTS: usize = 1 + 1 + 1 + 1; // context/source/allowance argument reads and call receiver
pub(in super::super) const R_INPUTS: usize = 1 + 1 + 1 + 1 + 2; // Options/source/allowance and complete custody refusal
pub(in super::super) const PROFILE_PRODUCER: usize = 1 + 1 + 2; // fixed whole constructor, selection/result, all-exit adapter
pub(in super::super) const REBIND: usize = 2 + 1 + 1 + 1 + 2 + 2; // old custody/module reads, replacement/selectors, source write, error/cleanup
pub(in super::super) const TRANSFER: usize = 2 + 2 + 2 + 5 + 2 + 2; // take/selectors, custody guards, tuple fields, result/error/disposal
pub(in super::super) const RESERVATION: usize = 9 + 2 + 1 + 1 + 2 + 2; // whole old fields, new fields, profile feed, return/error/disposal

pub(in super::super) fn charge(
    observer: &AuthorityObservationV1,
    operation: &'static str,
    amount: usize,
) -> Result<(), Error> {
    named_charge(observer, operation, AuthorityWorkV1::Operation, amount)
        .map_err(|cause| metadata_error(observer, MetaErrorV1::Observed(cause)))
}

fn metadata_error(observer: &AuthorityObservationV1, cause: MetaErrorV1) -> Error {
    Error::Observed(observed_i2pa_error(
        observer,
        I2paErrorV1::SourceRelationship(C12ErrorV1::Metadata(cause)),
    ))
}

pub(in super::super) fn custody_error(observer: &AuthorityObservationV1, kind: u8) -> Error {
    // Private context (0x4d) and association (0x4e) custody, not a semantic Blocked.
    Error::Observed(observed_i2pa_error(
        observer,
        I2paErrorV1::SourceRelationship(C12ErrorV1::AssociationMismatch { kind }),
    ))
}

/// The exact immutable original SelectedProfile remains separate from the cache.
/// Move-only, with no public scalar/mode constructor and no cloned profile.
pub(in super::super) struct CheckedMetaProfileAnchorV1<'a> {
    profile: &'a SelectedProfile,
    #[cfg(all(test, loom_c4_m2_link))]
    diagnostic_layouts: Option<&'a DiagnosticLayoutsV1>,
}

impl<'a> CheckedMetaProfileAnchorV1<'a> {
    pub(in super::super) fn after_policy_checks(
        profile: &'a SelectedProfile,
        observer: &AuthorityObservationV1,
    ) -> Result<Self, Error> {
        charge(observer, "hmeta context", CONTEXT)?;
        Ok(Self {
            profile,
            #[cfg(all(test, loom_c4_m2_link))]
            diagnostic_layouts: None,
        })
    }
    pub(in super::super) fn profile(&self) -> &'a SelectedProfile {
        self.profile
    }

    fn layout_gate(&self, observer: &AuthorityObservationV1) -> Result<(), Error> {
        charge(observer, "hmeta U03 layout hold", LAYOUT)?;
        // U03 TEST PERMIT, cfg(test) only (see `U03_TEST_PERMIT_WITHHOLD_DEPTH`):
        // the charge above is paid, and no layout, capacity or price claim rests here.
        #[cfg(test)]
        if U03_TEST_PERMIT_WITHHOLD_DEPTH.get() == 0 {
            return Ok(());
        }
        #[cfg(all(test, loom_c4_m2_link))]
        if self.diagnostic_layouts.is_some() {
            return Ok(());
        }
        // Named refusal: the protected native-layout feed for this producer is
        // absent. Neither an ABI guess nor a full scratch allowance is a fallback.
        Err(Error::Observed(observed_i2pa_error(
            observer,
            I2paErrorV1::SourceRelationship(C12ErrorV1::ProtectedFeedUnavailable {
                receiver: C12ReceiverV1::Producer4a,
            }),
        )))
    }
}

// U03 TEST PERMIT (owner decision 2026-10-13, card 0067). In cfg(test) builds
// only, the ordinary private route passes `layout_gate` after paying its U03
// charge, so tests exercise the route's logic past the hold. It certifies no
// layout and issues no Scope authority, and no capacity, layout or price claim
// rests on it: the 27 whole layouts stay unmeasured, and non-test builds still
// refuse with the named hold. A named-hold control withholds it on its own
// thread with `withhold_u03_test_permit()`. Withholding nests: the thread's
// depth counts live guards, and the permit returns only at depth 0, whatever
// the drop order (R1, C0232-01).
#[cfg(test)]
thread_local! {
    static U03_TEST_PERMIT_WITHHOLD_DEPTH: std::cell::Cell<u32> =
        const { std::cell::Cell::new(0) };
}

/// The explicit no-permit path: while any such guard lives on this thread, the
/// thread's ordinary route refuses at `layout_gate` exactly as non-test builds
/// do. The guard is neither `Send` nor `Sync`, so it always drops on the thread
/// whose depth it raised (R1, C0232-02).
#[cfg(test)]
pub(in super::super) struct WithheldU03TestPermitV1 {
    _thread_bound: std::marker::PhantomData<*const ()>,
}
#[cfg(test)]
impl Drop for WithheldU03TestPermitV1 {
    fn drop(&mut self) {
        let depth = U03_TEST_PERMIT_WITHHOLD_DEPTH.get();
        debug_assert_ne!(depth, 0, "U03 test permit withheld depth underflow");
        U03_TEST_PERMIT_WITHHOLD_DEPTH.set(depth.saturating_sub(1));
    }
}
#[cfg(test)]
pub(in super::super) fn withhold_u03_test_permit() -> WithheldU03TestPermitV1 {
    let depth = U03_TEST_PERMIT_WITHHOLD_DEPTH.get();
    let raised = depth.checked_add(1).expect("U03 test permit withheld depth overflow");
    U03_TEST_PERMIT_WITHHOLD_DEPTH.set(raised);
    WithheldU03TestPermitV1 {
        _thread_bound: std::marker::PhantomData,
    }
}

pub(in super::super) fn raw_context<'a>(
    profile: &'a SelectedProfile,
    expected: EntryDerivationModeV1,
    observer: &AuthorityObservationV1,
) -> Result<CheckedMetaProfileAnchorV1<'a>, Error> {
    // Raw checks have their own complete adapter envelope, disjoint from A0.
    charge(observer, "hmeta raw adapter", RAW_ADAPTER)?;
    profile.check(observer).map_err(Error::Observed)?;
    operation(observer, 1)?;
    if profile.mode() != expected {
        return Err(Error::Observed(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ProfileMismatch,
        )));
    }
    CheckedMetaProfileAnchorV1::after_policy_checks(profile, observer)
}

pub(in super::super) struct AssociatedMetaV1<'a> {
    source: &'a ObjectTable,
    mode: EntryDerivationModeV1,
    metadata: SourceShapeMetadataV1,
}

/// Installed into the owning CAT only after its successful existing storage
/// guard. No Clone/Copy/getter on a semantic mutation reconstructs this custody.
#[derive(Debug, PartialEq, Eq)]
pub(in super::super) struct RetainedMetaPrefixV1 {
    bytes: usize,
}
impl RetainedMetaPrefixV1 {
    pub(in super::super) fn from_catalogue_guard(
        bytes: usize,
        observer: &AuthorityObservationV1,
    ) -> Result<Self, Error> {
        charge(observer, "hmeta CAT prefix publication", PREFIX)?;
        Ok(Self { bytes })
    }
    pub(in super::super) fn bytes(&self) -> usize {
        self.bytes
    }
}

fn window(
    capacity: usize,
    predecessor: usize,
    observer: &AuthorityObservationV1,
) -> Result<StorageAllowanceV1, Error> {
    charge(observer, "hmeta exclusive C-J window", WINDOW)?;
    if predecessor > capacity {
        return Err(metadata_error(
            observer,
            MetaErrorV1::Storage {
                requested: predecessor,
                live: 0,
                limit: capacity,
            },
        ));
    }
    let remaining = capacity
        .checked_sub(predecessor)
        .ok_or_else(|| metadata_error(observer, MetaErrorV1::Arithmetic("hmeta C-J")))?;
    Ok(StorageAllowanceV1::new(remaining))
}

pub(in super::super) fn acquire_metadata<'a>(
    context: &CheckedMetaProfileAnchorV1<'a>,
    source: &'a ObjectTable,
    capacity: usize,
    observer: &AuthorityObservationV1,
) -> Result<AssociatedMetaV1<'a>, Error> {
    // Old DA queries precede this call. No caller container allocates on U03 hold.
    context.layout_gate(observer)?;
    let mut local = window(capacity, 0, observer)?;
    charge(observer, "hmeta A setup", R_SETUP)?;
    let mode = context.profile.mode();
    let metadata = meta::source_shape_metadata(source, mode, observer, &mut local)
        .map_err(|cause| metadata_error(observer, cause))?;
    charge(observer, "hmeta A publication", PUBLISH)?;
    Ok(AssociatedMetaV1 {
        source,
        mode,
        metadata,
    })
}

pub(in super::super) fn requery(
    context: &CheckedMetaProfileAnchorV1<'_>,
    associated: &AssociatedMetaV1<'_>,
    source: &ObjectTable,
    capacity: usize,
    prefix: Option<&RetainedMetaPrefixV1>,
    retained: usize,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    charge(observer, "hmeta R setup", R_SETUP)?;
    let predecessor = match prefix {
        Some(prefix) => prefix.bytes(),
        None if retained == 0 => 0,
        None => return Err(custody_error(observer, 0x4f)),
    };
    context.layout_gate(observer)?;
    let mut local = window(capacity, predecessor, observer)?;
    let mode = context.profile.mode();
    let fresh = meta::source_shape_metadata(source, mode, observer, &mut local)
        .map_err(|cause| metadata_error(observer, cause))?;
    // Prepay fresh value/adapter/error disposal before the first comparison.
    charge(observer, "hmeta R return and cleanup", R_RETURN)?;
    macro_rules! check {
        ($name:literal, $left:expr, $right:expr, $field:ident) => {{
            charge(observer, $name, EXTERNAL_CHECK)?;
            if $left != $right {
                return Err(metadata_error(
                    observer,
                    MetaErrorV1::Mismatch(MetaFieldV1::$field),
                ));
            }
        }};
    }
    charge(observer, "hmeta external Source", EXTERNAL_CHECK)?;
    if !std::ptr::eq(associated.source, source) {
        return Err(metadata_error(
            observer,
            MetaErrorV1::Mismatch(MetaFieldV1::Source),
        ));
    }
    check!("hmeta external Mode", associated.mode, mode, Mode);
    check!(
        "hmeta external Nobj",
        associated.metadata.nobj,
        fresh.nobj,
        Nobj
    );
    check!("hmeta external F", associated.metadata.f, fresh.f, F);
    check!("hmeta external Fp", associated.metadata.fp, fresh.fp, Fp);
    check!(
        "hmeta external Smax",
        associated.metadata.smax,
        fresh.smax,
        Smax
    );
    Ok(())
}

#[cfg(test)]
pub(in super::super) fn rebind_source<'a>(
    acquired: &mut Acquired<'a>,
    module: &'a MonoCatModule,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    charge(observer, "hmeta SL2 rebind", REBIND)?;
    let context = acquired
        .meta_context
        .as_ref()
        .ok_or_else(|| custody_error(observer, 0x4d))?;
    if acquired.meta_association.is_none() {
        return Err(custody_error(observer, 0x4e));
    }
    let fresh = acquire_metadata(
        context,
        &module.callable_signatures.objects,
        acquired.allowance.scratch_bytes,
        observer,
    )?;
    // New publication succeeded. Consume the old association, preserving all
    // deliberately stale extent/topology/B12 inputs and the original profile.
    let old = acquired.meta_association.replace(fresh);
    acquired.module = module;
    drop(old);
    Ok(())
}

#[cfg(all(test, loom_c4_m2_link))]
pub(in super::super) struct DiagnosticLayoutsV1 {
    _scope: (),
}
#[cfg(all(test, loom_c4_m2_link))]
impl DiagnosticLayoutsV1 {
    fn new() -> Self {
        Self { _scope: () }
    }
    fn context<'a>(
        &'a self,
        profile: &'a SelectedProfile,
        expected: EntryDerivationModeV1,
        observer: &AuthorityObservationV1,
    ) -> Result<CheckedMetaProfileAnchorV1<'a>, Error> {
        let mut context = raw_context(profile, expected, observer)?;
        charge(observer, "hmeta diagnostic permit borrow", 2)?;
        context.diagnostic_layouts = Some(self);
        Ok(context)
    }
}

// Default/test layouts are separate compiled collections. These are whole
// types, never field sums. The static is inert and issues no layout permit.
#[used]
static HMETA_WHOLE_LAYOUTS: [usize; 54] = {
    type Closure = (usize, super::super::b12::Retained,
        crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::ScanTotals,
        CheckedMetaProfileAnchorV1<'static>, AssociatedMetaV1<'static>);
    macro_rules! sa {
        ($t:ty) => {
            [std::mem::size_of::<$t>(), std::mem::align_of::<$t>()]
        };
    }
    let a = sa!(CheckedMetaProfileAnchorV1<'static>);
    let b = sa!(AssociatedMetaV1<'static>);
    let c = sa!(RetainedMetaPrefixV1);
    let d = sa!(EarlyInputs<'static>);
    let e = sa!(Acquired<'static>);
    let f = sa!(CheckedEarlyCensus<'static>);
    let g = sa!(CheckedReservation<'static>);
    let h = sa!(Option<CheckedMetaProfileAnchorV1<'static>>);
    let i = sa!(Option<AssociatedMetaV1<'static>>);
    let j = sa!(Closure);
    let k = sa!(Result<Closure, Error>);
    let l = sa!(Result<CheckedReservation<'static>, I2paErrorV1>);
    let m = sa!(catalogue::Catalogue);
    let n = sa!(SelectedProfile);
    let o = sa!(Policy);
    let p = sa!(Result<AssociatedMetaV1<'static>, Error>);
    let q = sa!(Result<StorageAllowanceV1, Error>);
    let r = sa!(AuthorityObservationV1);
    let s = sa!(Error);
    let t = sa!(Option<RetainedMetaPrefixV1>);
    let u = sa!(Result<CheckedMetaProfileAnchorV1<'static>, Error>);
    let v = sa!(Result<RetainedMetaPrefixV1, Error>);
    let w = sa!(Result<EarlyInputs<'static>, Error>);
    let x = sa!(Result<Acquired<'static>, Error>);
    let y = sa!(Result<CheckedEarlyCensus<'static>, I2paErrorV1>);
    let z = sa!(Result<(), Error>);
    let aa = sa!(Option<&'static RetainedMetaPrefixV1>);
    [
        a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1], e[0], e[1], f[0], f[1], g[0], g[1], h[0],
        h[1], i[0], i[1], j[0], j[1], k[0], k[1], l[0], l[1], m[0], m[1], n[0], n[1], o[0], o[1],
        p[0], p[1], q[0], q[1], r[0], r[1], s[0], s[1], t[0], t[1], u[0], u[1], v[0], v[1], w[0],
        w[1], x[0], x[1], y[0], y[1], z[0], z[1], aa[0], aa[1],
    ]
};
#[used]
static HMETA_KERNEL_LAYOUTS: [usize; 8] = meta::hmeta_layout_words();

#[path = "i2p_p12_object.rs"]
mod p12_object;

#[cfg(test)]
#[path = "i2p_hmeta_wire_tests.rs"]
mod tests;
