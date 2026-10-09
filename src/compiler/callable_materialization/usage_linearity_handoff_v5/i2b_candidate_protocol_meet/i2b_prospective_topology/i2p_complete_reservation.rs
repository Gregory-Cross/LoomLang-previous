//! Selected private baseline acquisition and reservation (EI32/EI33).
//! This does not publish a production V5 caller or add a constructor limit.
use super::super::relationship_types::C12ErrorV1;
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::ScanTotals;

#[path = "i2p_reservation_catalogue.rs"]
mod catalogue;
#[path = "i2p_hmeta_wire.rs"]
pub(super) mod hmeta_wire;
#[path = "i2p_reservation_interval.rs"]
mod reservation_interval;
/// S4-HMETA-WIRE: private metered caller wrapper; U03 remains held.
#[path = "i2p_c4_semantic_shape_metadata.rs"]
mod semantic_shape_metadata;
pub(in super::super::super) use semantic_shape_metadata::{MetaErrorV1, MetaFieldV1};
#[cfg(test)]
pub(in super::super) fn baseline_probe_profile(
    observer: &AuthorityObservationV1,
) -> Result<SelectedProfile, I2paErrorV1> {
    crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::named_charge(
        observer, "hmeta Baseline probe profile owner", AuthorityWorkV1::Operation, hmeta_wire::PROFILE_PRODUCER,
    ).map_err(|e| observed_i2pa_error(observer, e.into()))?;
    Ok(SelectedProfile::default())
}

#[cfg(test)]
pub(in super::super) fn c4_relationship_actual_entry_layouts()
-> [(&'static str, &'static str, usize, usize); 12] {
    semantic_shape_metadata::actual_entry_layouts()
}

/// C4 Slice 3: BB's post-A uniqueness index reuses the reviewed allocation-free
/// heapsort and its precharge bound; these only forward to them.
pub(in super::super) fn boundary_index_sort_work_bound(
    len: usize,
    key_words: usize,
) -> Option<usize> {
    reservation_interval::index_sort_work_bound(len, key_words)
}

pub(in super::super) fn boundary_sort_index_by_key<T, K: Ord>(
    items: &mut [T],
    key: impl Fn(&T) -> K,
) {
    reservation_interval::sort_index_by_key(items, key)
}

/// Historical formula control only; no prepare route calls this estimator.
#[cfg(test)]
pub(in super::super) fn legacy_reservation(source_records: usize) -> Result<usize, I2paErrorV1> {
    let first = predecessor_stage_peak_upper_bound(source_records)?;
    let second = independently_reconstruct_predecessor_stage_peak(source_records)?;
    if first != second {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(first)
}

/// Scalar selection only. The allocating registry is materialized at the
/// existing D entry, not retained alongside acquisition or F's inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Baseline {
    direct: [DirectProducerSpecV1; 4],
    adapters: usize,
    matching: u32,
    eligibility: EligibilitySpecV1,
    limits: I2bDTopologyLimits,
}

impl Default for Baseline {
    fn default() -> Self {
        Self {
            direct: [
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::StaticDefinitionApplication,
                    stable_seed: 1,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::TailDefinitionApplication,
                    stable_seed: 2,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::TailSelfRecurrence,
                    stable_seed: 3,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::CurrentClosureInvocation,
                    stable_seed: 4,
                },
            ],
            adapters: 0,
            matching: 1,
            eligibility: EligibilitySpecV1 {
                policy_version: 1,
                blocker_profile_version: 1,
                block_rule_unavailable: true,
                block_no_common: true,
                block_unsupported: true,
                block_unadmitted_open: true,
            },
            limits: I2bDTopologyLimits::default(),
        }
    }
}

impl Baseline {
    fn check(&self, observer: &AuthorityObservationV1) -> Result<(), I2paErrorV1> {
        observer
            .charge(AuthorityWorkV1::Operation, 1)
            .map_err(|e| observed_i2pa_error(observer, e.into()))?;
        #[cfg(test)]
        note_profile_comparison(0);
        // Exact field equality (including every family-work lane), not entry
        // count equality. Baseline and caller-selected P limits are separate.
        // S4-E4-4 IMPL-01: the refusal is C12's typed rule-profile cause.
        if self != &Self::default() {
            return Err(I2paErrorV1::SourceRelationship(
                C12ErrorV1::RuleProfileMismatch,
            ));
        }
        Ok(())
    }

    fn registry(&self) -> RegistrySpecV1 {
        RegistrySpecV1 {
            direct_producers: Box::new(self.direct),
            adapter_producers: Box::new([]),
            matching_semantics_version: self.matching,
        }
    }
}

/// Fixed requested-payload acquisition policy, distinct from P/D limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct EntryV1 {
    base: Baseline,
    initializer_producers: [InitializerProducerSpecV1; 3],
    initializer_matching: u32,
    eligibility: EligibilitySpecV1,
}

impl Default for EntryV1 {
    fn default() -> Self {
        Self {
            base: Baseline::default(),
            initializer_producers: [
                InitializerProducerSpecV1 {
                    class: InitializerRuleClassV1::Static,
                    stable_seed: 1,
                },
                InitializerProducerSpecV1 {
                    class: InitializerRuleClassV1::TailDefinition,
                    stable_seed: 1,
                },
                InitializerProducerSpecV1 {
                    class: InitializerRuleClassV1::SelfTail,
                    stable_seed: 1,
                },
            ],
            initializer_matching: 1,
            eligibility: EligibilitySpecV1 {
                policy_version: 1,
                blocker_profile_version: 2,
                block_rule_unavailable: true,
                block_no_common: true,
                block_unsupported: true,
                block_unadmitted_open: true,
            },
        }
    }
}

impl EntryV1 {
    fn check(&self, observer: &AuthorityObservationV1) -> Result<(), I2paErrorV1> {
        observer
            .charge(AuthorityWorkV1::Operation, 1)
            .map_err(|e| observed_i2pa_error(observer, e.into()))?;
        #[cfg(test)]
        note_profile_comparison(1);
        // Includes B0's exact fields/limits, each initializer class/seed and
        // matching field, and every selected eligibility field. Counts alone
        // never establish applicability to the Entry interval derivation.
        if self != &Self::default() {
            return Err(I2paErrorV1::SourceRelationship(
                C12ErrorV1::RuleProfileMismatch,
            ));
        }
        Ok(())
    }

    fn initializer_registry(&self) -> InitializerRegistrySpecV1 {
        InitializerRegistrySpecV1 {
            producers: Box::new(self.initializer_producers),
            matching_semantics_version: self.initializer_matching,
        }
    }
}

// S4-E4-4 IMPL-01 (test builds): entries into each profile comparison,
// [Baseline, EntryV1], noted after its Operation(1) is admitted. Fixed size
// and thread-local; it charges, stores and returns nothing on any route.
#[cfg(test)]
thread_local! {
    static PROFILE_COMPARISONS: std::cell::Cell<[usize; 2]> =
        const { std::cell::Cell::new([0; 2]) };
}

#[cfg(test)]
fn note_profile_comparison(slot: usize) {
    let mut entries = PROFILE_COMPARISONS.get();
    entries[slot] += 1;
    PROFILE_COMPARISONS.set(entries);
}

#[cfg(test)]
fn profile_comparisons() -> [usize; 2] {
    PROFILE_COMPARISONS.get()
}

/// S4-E4-4 IMPL-01 layout readout, in this build's configuration: (size,
/// align) of C12ErrorV1, Option<C12ErrorV1>, I2paErrorV1, Option<I2paErrorV1>,
/// the checks' Result<(), I2paErrorV1> slot, DA's Error and Option<Error>.
/// Compile-time words only; no observer, authority or runtime path reads it.
#[used]
static E4_4_IMPL01_LAYOUT_WORDS: [usize; 14] = [
    std::mem::size_of::<C12ErrorV1>(),
    std::mem::align_of::<C12ErrorV1>(),
    std::mem::size_of::<Option<C12ErrorV1>>(),
    std::mem::align_of::<Option<C12ErrorV1>>(),
    std::mem::size_of::<I2paErrorV1>(),
    std::mem::align_of::<I2paErrorV1>(),
    std::mem::size_of::<Option<I2paErrorV1>>(),
    std::mem::align_of::<Option<I2paErrorV1>>(),
    std::mem::size_of::<Result<(), I2paErrorV1>>(),
    std::mem::align_of::<Result<(), I2paErrorV1>>(),
    std::mem::size_of::<super::Error>(),
    std::mem::align_of::<super::Error>(),
    std::mem::size_of::<Option<super::Error>>(),
    std::mem::align_of::<Option<super::Error>>(),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum SelectedProfile {
    Baseline(Baseline),
    EntryV1(EntryV1),
    InvocationV2Baseline(Baseline),
    InvocationV2Entry(EntryV1),
}

impl Default for SelectedProfile {
    fn default() -> Self {
        Self::Baseline(Baseline::default())
    }
}

impl SelectedProfile {
    pub(in super::super) fn with_invocation_v2(self) -> Self {
        match self {
            Self::Baseline(value) | Self::InvocationV2Baseline(value) => {
                Self::InvocationV2Baseline(value)
            }
            Self::EntryV1(value) | Self::InvocationV2Entry(value) => Self::InvocationV2Entry(value),
        }
    }
    pub(in super::super) fn meet_rule(&self) -> InvocationCompatibilityRule {
        match self {
            Self::Baseline(_) | Self::EntryV1(_) => InvocationCompatibilityRule::V1,
            Self::InvocationV2Baseline(_) | Self::InvocationV2Entry(_) => {
                InvocationCompatibilityRule::V2
            }
        }
    }

    pub(in super::super) fn entry() -> Self {
        Self::EntryV1(EntryV1::default())
    }

    pub(in super::super) fn mode(&self) -> EntryDerivationModeV1 {
        match self {
            Self::Baseline(_) | Self::InvocationV2Baseline(_) => EntryDerivationModeV1::Baseline,
            Self::EntryV1(_) | Self::InvocationV2Entry(_) => EntryDerivationModeV1::EntryV1,
        }
    }

    fn check(&self, observer: &AuthorityObservationV1) -> Result<(), I2paErrorV1> {
        match self {
            Self::Baseline(value) | Self::InvocationV2Baseline(value) => value.check(observer),
            Self::EntryV1(value) | Self::InvocationV2Entry(value) => value.check(observer),
        }
    }

    fn base(&self) -> &Baseline {
        match self {
            Self::Baseline(value) | Self::InvocationV2Baseline(value) => value,
            Self::EntryV1(value) | Self::InvocationV2Entry(value) => &value.base,
        }
    }

    fn registry(&self) -> RegistrySpecV1 {
        self.base().registry()
    }

    fn initializer_registry(&self) -> Option<InitializerRegistrySpecV1> {
        match self {
            Self::Baseline(_) | Self::InvocationV2Baseline(_) => None,
            Self::EntryV1(value) | Self::InvocationV2Entry(value) => {
                Some(value.initializer_registry())
            }
        }
    }

    fn eligibility(&self) -> &EligibilitySpecV1 {
        match self {
            Self::Baseline(value) | Self::InvocationV2Baseline(value) => &value.eligibility,
            Self::EntryV1(value) | Self::InvocationV2Entry(value) => &value.eligibility,
        }
    }

    fn limits(&self) -> I2bDTopologyLimits {
        self.base().limits
    }
}

pub(in super::super) struct Policy {
    profile: SelectedProfile,
    selected_mode: EntryDerivationModeV1,
    scratch_bytes: usize,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            profile: SelectedProfile::default(),
            selected_mode: EntryDerivationModeV1::Baseline,
            scratch_bytes: 8 * 1024 * 1024,
        }
    }
}

#[cfg(test)]
impl Policy {
    pub(in super::super) fn for_test(
        options: &Options,
        selected_mode: EntryDerivationModeV1,
    ) -> Self {
        Self {
            profile: options.profile.clone(),
            selected_mode,
            scratch_bytes: options.scratch_bytes,
        }
    }
}

impl Policy {
    pub(in super::super) fn selected(profile: SelectedProfile) -> Self {
        Self {
            selected_mode: profile.mode(),
            profile,
            scratch_bytes: 8 * 1024 * 1024,
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Mutation {
    #[default]
    None,
    /// Deliberately corrupt an acquired keyed row before its source check.
    WrongAssociation,
    DuplicateDirectForward,
    DuplicateUseForward,
    /// Numeric evaluation exists, but required final checking must still fail.
    LateCheck,
    /// Fault after complete checker/requery; changes no population count.
    B12SeedField,
    /// CB-WRITE-05: change only the produced census before its checker.
    B12Census(b12::CensusTamper),
    /// Replace one checked retained weight after finish and before post-A.
    RetainedWeight {
        catalogue: bool,
        owner: usize,
        from: u64,
        to: u64,
    },
    C4EarlyLimit {
        expected: usize,
        limit: usize,
    },
    C4FullLimit {
        expected: usize,
        limit: usize,
    },
    C4Walk(b12::WalkFault),
    C4Release {
        late: bool,
    },
    C4ComparisonLimit {
        expected: usize,
        limit: usize,
    },
    /// C4 Slice 3 R1: one real meter window around the `occurrence`-th
    /// (0-based) entry to the named operation boundary. At the entry the
    /// resource's limit becomes its spent value + `limit`; at the exit the
    /// window's spending must equal `expected` and the previous limit returns.
    /// Debits are unchanged; only the selected window is bounded.
    C4BoundaryLimit {
        name: &'static str,
        occurrence: usize,
        resource: C4WindowResource,
        expected: usize,
        limit: usize,
    },
    /// C4 Slice 3 R1 (K2, S3-B1): log every operation boundary with a meter
    /// snapshot.
    C4BoundaryLog,
}

/// The meter coordinate a `C4BoundaryLimit` window bounds.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum C4WindowResource {
    ReconstructionWork,
    SourceCanonicalBytes,
    CanonicalOutputBytes,
}

#[cfg(test)]
#[derive(Clone, Debug, Default)]
pub(in super::super) struct Trace {
    pub(in super::super) computed: Option<usize>,
    pub(in super::super) checked: bool,
    pub(in super::super) authorizer_operand: Option<usize>,
    pub(in super::super) b12_authorizer_operand: Option<usize>,
    pub(in super::super) protected_entered: bool,
    pub(in super::super) frozen_inputs_derived: bool,
    pub(in super::super) frozen_inputs_validated: bool,
    pub(in super::super) prospective_derived: bool,
    pub(in super::super) derive_profile: Option<SelectedProfile>,
    pub(in super::super) post_d_operand: Option<usize>,
    pub(in super::super) releases: [Option<I2paReadinessCountersV1>; 10],
    pub(in super::super) comparison: [Option<I2paReadinessCountersV1>; 2],
    pub(in super::super) comparison_after_failure_attempts: usize,
    /// C4BoundaryLimit: the bounded coordinate's spent value at the window's
    /// entry, and whether the window's exit was reached.
    pub(in super::super) window: Option<(usize, bool)>,
    /// C4BoundaryLog: every operation boundary, its side and the meter snapshot.
    pub(in super::super) boundary_log: Vec<(&'static str, bool, I2paReadinessCountersV1)>,
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(in super::super) struct Options {
    pub(in super::super) profile: SelectedProfile,
    pub(in super::super) scratch_bytes: usize,
    pub(in super::super) mutation: Mutation,
    pub(in super::super) trace: Rc<RefCell<Trace>>,
}

#[cfg(test)]
impl Default for Options {
    fn default() -> Self {
        let policy = Policy::default();
        Self {
            profile: policy.profile,
            // Same fixed policy as ordinary private entry. These test-only
            // controls can vary it without selecting another prepare route.
            scratch_bytes: policy.scratch_bytes,
            mutation: Mutation::None,
            trace: Rc::new(RefCell::new(Trace::default())),
        }
    }
}

#[cfg(test)]
impl Options {
    pub(in super::super) fn c4_limit(&self, early: bool, actual: usize) -> Result<(), I2paErrorV1> {
        let selected = match self.mutation {
            Mutation::C4EarlyLimit { expected, limit } if early => Some((expected, limit)),
            Mutation::C4FullLimit { expected, limit } if !early => Some((expected, limit)),
            _ => None,
        };
        if let Some((expected, limit)) = selected {
            assert_eq!(
                actual, expected,
                "source-bound complete reservation operand"
            );
            if actual > limit {
                return Err(I2paErrorV1::ResourceLimitExceeded {
                    resource: if early {
                        "C4 Q owning control"
                    } else {
                        "C4 R_pre owning control"
                    },
                    limit,
                });
            }
        }
        Ok(())
    }
}

/// No public constructor; only completed acquisition can produce this value.
/// The original/fresh/source-mode/profile borrows preserve the exact subject
/// until the real constructors consume it. No acquisition tables survive.
pub(in super::super) struct CheckedReservation<'a> {
    module: &'a MonoCatModule,
    _original: Option<&'a CallableTopology>,
    source_mode: &'a PrivateI2paSourceModeV1,
    profile: &'a SelectedProfile,
    value: usize,
    census: Option<super::b12::Retained>,
    /// C4 Slice 3: the checked scan totals, the +1 resident record from L4
    /// until reverse F authentication returns. Never part of `census`.
    totals: Option<ScanTotals>,
    _meta_context: hmeta_wire::CheckedMetaProfileAnchorV1<'a>,
    _meta_association: hmeta_wire::AssociatedMetaV1<'a>,
    #[cfg(test)]
    trace: &'a Rc<RefCell<Trace>>,
}

fn error(error: Error, scratch_bytes: usize) -> I2paErrorV1 {
    let kind = match error {
        Error::Observed(error) => return error,
        Error::TransportLimit { resource, limit } => {
            return I2paErrorV1::ResourceLimitExceeded { resource, limit };
        }
        Error::ScratchAllowance => {
            return I2paErrorV1::ResourceLimitExceeded {
                resource: "EI25 preparatory scalar storage",
                limit: scratch_bytes,
            };
        }
        Error::Arithmetic => FailureKind::ArithmeticUnavailable,
        Error::AllocationInterrupted => FailureKind::AllocationInterrupted,
        Error::ProjectionDepth => FailureKind::ProjectionDepth,
        Error::MissingObject => FailureKind::MissingObject,
        Error::Cycle => FailureKind::ConsultedCycle,
        Error::SummaryMismatch => FailureKind::SummaryMismatch,
        Error::ExtentMismatch => FailureKind::ExtentMismatch,
        Error::InvalidSourceTransport(reason) => FailureKind::InvalidSourceTransport(reason),
        Error::SeedRequeryMismatch => FailureKind::SeedRequeryMismatch,
    };
    I2paErrorV1::AcquisitionCandidate(kind)
}

/// Separate diagnostic invocation, not called by the selected prepare
/// branch. All source copies and JSON are dropped before real preparation.
#[cfg(test)]
pub(in super::super) fn export_oracle_before_prepare(
    source: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
) -> usize {
    let profile = SelectedProfile::default();
    export_oracle_before_prepare_selected(source, mode, EntryDerivationModeV1::Baseline, &profile)
}

#[cfg(test)]
pub(in super::super) fn export_oracle_before_prepare_selected(
    source: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    selected: EntryDerivationModeV1,
    profile: &SelectedProfile,
) -> usize {
    let mut module = source.clone();
    let original = module.callable_topology.take();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let observer = AuthorityObservationV1::disabled();
    let allowance = Allowance {
        scratch_bytes: Options::default().scratch_bytes,
    };
    let mut acquired = acquire_selected(
        &module,
        original.as_ref(),
        mode,
        &observer,
        allowance,
        selected == EntryDerivationModeV1::EntryV1,
        profile,
    )
    .unwrap();
    acquired.b12 =
        Some(super::b12::acquire(&acquired, &observer, &mut authorize_b12_stage).unwrap());
    if selected == EntryDerivationModeV1::Baseline {
        assert_eq!(acquired.extents.projection_seed_nodes, 0);
    } else if module.projection_bodies.roots().next().is_some() {
        assert!(acquired.extents.projection_seed_nodes > 0);
    }
    let catalogue = catalogue::read_checked(&acquired, &observer, allowance).unwrap();
    let evaluated = catalogue
        .evaluate_selected(selected, &observer, allowance)
        .unwrap();
    println!(
        "EI25_ORACLE {}",
        catalogue
            .oracle_json_selected(selected, &evaluated)
            .unwrap()
    );
    usize::try_from(catalogue::Catalogue::reservation_value(&evaluated).unwrap()).unwrap()
}

/// Move-only proof of the selected source entrance and completed L2 checks.
/// No Clone, public fields, alternate source tuple or unchecked constructor.
pub(in super::super) struct CheckedEarlyCensus<'a> {
    inputs: EarlyInputs<'a>,
    census: b12::Census,
    policy: &'a Policy,
}

pub(in super::super) fn prepare_early<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    policy: &'a Policy,
    authorize_b12: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
    #[cfg(test)] options: &'a Options,
) -> Result<CheckedEarlyCensus<'a>, I2paErrorV1> {
    policy.profile.check(observer)?;
    observer
        .charge(AuthorityWorkV1::Operation, 1)
        .map_err(|e| observed_i2pa_error(observer, e.into()))?;
    if policy.profile.mode() != policy.selected_mode {
        return Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ProfileMismatch,
        ));
    }
    let meta_context =
        hmeta_wire::CheckedMetaProfileAnchorV1::after_policy_checks(&policy.profile, observer)
            .map_err(|e| error(e, policy.scratch_bytes))?;
    prepare_early_with_context(
        module,
        original,
        mode,
        observer,
        policy,
        authorize_b12,
        meta_context,
        #[cfg(test)]
        options,
    )
}

fn prepare_early_with_context<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    policy: &'a Policy,
    authorize_b12: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
    meta_context: hmeta_wire::CheckedMetaProfileAnchorV1<'a>,
    #[cfg(test)] options: &'a Options,
) -> Result<CheckedEarlyCensus<'a>, I2paErrorV1> {
    operation(observer, 1).map_err(|e| error(e, policy.scratch_bytes))?;
    let allowance = Allowance {
        scratch_bytes: policy.scratch_bytes,
    };
    let inputs = query_early_checked(module, original, mode, observer, allowance, meta_context)
        .map_err(|e| error(e, policy.scratch_bytes))?;
    let census = b12::acquire_early(
        &inputs,
        observer,
        authorize_b12,
        #[cfg(test)]
        {
            options.mutation == Mutation::B12SeedField
        },
        #[cfg(test)]
        {
            match options.mutation {
                Mutation::C4Walk(fault) => Some(fault),
                _ => None,
            }
        },
        #[cfg(test)]
        {
            match options.mutation {
                Mutation::B12Census(tamper) => Some(tamper),
                _ => None,
            }
        },
    )
    .map_err(|e| error(e, policy.scratch_bytes))?;
    hmeta_wire::charge(
        observer,
        "hmeta CheckedEarlyCensus publication",
        4 + hmeta_wire::TOKEN_DELTA,
    )
    .map_err(|e| error(e, policy.scratch_bytes))?;
    Ok(CheckedEarlyCensus {
        inputs,
        census,
        policy,
    })
}

pub(in super::super) fn acquire_from_early<'a>(
    early: CheckedEarlyCensus<'a>,
    observer: &AuthorityObservationV1,
    #[cfg(test)] options: &'a Options,
) -> Result<CheckedReservation<'a>, I2paErrorV1> {
    // Token fields3, borrowed owner tuple5, selected projection predicate2.
    hmeta_wire::charge(
        observer,
        "hmeta CheckedEarlyCensus consumption",
        10 + hmeta_wire::TOKEN_DELTA,
    )
    .map_err(|e| error(e, early.policy.scratch_bytes))?;
    let CheckedEarlyCensus {
        inputs,
        census,
        policy,
    } = early;
    let (module, original, mode, allowance) = (
        inputs.module,
        inputs.original,
        inputs.mode,
        inputs.allowance,
    );
    let result = (|| {
        let mut acquired = complete_early(
            inputs,
            observer,
            policy.selected_mode == EntryDerivationModeV1::EntryV1,
        )?;
        hmeta_wire::charge(
            observer,
            "hmeta checked B12 attachment",
            2 + hmeta_wire::ATTACH_DELTA,
        )?; // ownership attachment and Some selector
        acquired.b12 = Some(census);
        #[cfg(test)]
        let mut acquired = b12::release_owner(acquired, observer, "c4 acquired release");
        // The checked leaf table was released by acquire. Only its scalar
        // maximum overlaps the following source catalogues.
        let catalogue = catalogue::read_unchecked(&acquired, observer, allowance)?;
        #[cfg(test)]
        let mut catalogue = b12::release_owner(catalogue, observer, "c4 catalogue release");
        #[cfg(test)]
        if options.mutation == Mutation::WrongAssociation
            && !catalogue.swap_origin_catalogues_for_test(DefId::new(0), DefId::new(1))
        {
            return Err(Error::ExtentMismatch);
        }
        #[cfg(test)]
        if matches!(
            options.mutation,
            Mutation::DuplicateDirectForward | Mutation::DuplicateUseForward
        ) && !catalogue
            .duplicate_forward_row_for_test(options.mutation == Mutation::DuplicateDirectForward)
        {
            return Err(Error::ExtentMismatch);
        }
        let evaluated = catalogue.evaluate_selected(policy.profile.mode(), observer, allowance)?;
        // Compact evaluation retains only scalar results; consuming the
        // interval is one operation, not diagnostic-name formatting work.
        operation(observer, 1)?;
        let value = usize::try_from(catalogue::Catalogue::reservation_value(&evaluated)?)
            .map_err(|_| Error::Arithmetic)?;
        #[cfg(test)]
        {
            options.trace.borrow_mut().computed = Some(value);
            if let Some(h) = observer.neutral_handle() {
                h.dimension(6, &[value as u64]);
            }
        }
        // Sequential peaks: evaluator output dies before the reverse source
        // checker allocates. No large evaluation/catalogue product crosses F.
        drop(evaluated);
        #[cfg(test)]
        if options.mutation == Mutation::LateCheck
            || options.mutation == (Mutation::C4Release { late: true })
        {
            acquired.extents.fresh[11] = add(acquired.extents.fresh[11], 1)?;
        }
        catalogue::check(&catalogue, &acquired, observer, allowance)?;
        operation(observer, 4)?; // definition length and three kind comparisons
        let weights = catalogue.copy_checked_weights(
            module.definitions.len(),
            acquired.extents.transport.b12_kinds != [0; 3],
            observer,
        )?;
        drop(catalogue);
        #[cfg(test)]
        {
            options.trace.borrow_mut().checked = true;
            if let Some(h) = observer.neutral_handle() {
                h.dimension(7, &[1]);
            }
        }
        let finished = acquired
            .b12
            .take()
            .ok_or(Error::ExtentMismatch)?
            .finish_with_totals(weights, observer);
        #[cfg(test)]
        if let Some(h) = observer.neutral_handle() {
            h.dimension(8, &[u64::from(finished.is_ok())]);
        }
        let (census, totals) = finished?;
        #[cfg(test)]
        let census = {
            let mut census = census;
            if let Mutation::RetainedWeight {
                catalogue,
                owner,
                from,
                to,
            } = options.mutation
            {
                tamper_retained_weight(&mut census, catalogue, owner, from, to)?;
            }
            census
        };
        hmeta_wire::charge(
            observer,
            "hmeta extraction and whole closure transfer",
            hmeta_wire::TRANSFER,
        )?;
        let meta_context = acquired
            .meta_context
            .take()
            .ok_or_else(|| hmeta_wire::custody_error(observer, 0x4d))?;
        let meta_association = acquired
            .meta_association
            .take()
            .ok_or_else(|| hmeta_wire::custody_error(observer, 0x4e))?;
        Ok((value, census, totals, meta_context, meta_association))
    })();
    #[cfg(test)]
    if let Some(h) = observer.neutral_handle() {
        h.dimension(9, &[u64::from(result.is_ok())]);
    }
    let (value, census, totals, meta_context, meta_association) =
        result.map_err(|e| error(e, policy.scratch_bytes))?;
    hmeta_wire::charge(
        observer,
        "hmeta complete reservation receiver",
        hmeta_wire::RESERVATION + if cfg!(test) { 2 } else { 0 },
    )
    .map_err(|e| error(e, policy.scratch_bytes))?;
    let profile = meta_context.profile();
    Ok(CheckedReservation {
        module,
        _original: original,
        source_mode: mode,
        profile,
        _meta_context: meta_context,
        _meta_association: meta_association,
        value,
        census: Some(census),
        totals: Some(totals),
        #[cfg(test)]
        trace: &options.trace,
    })
}

/// Existing test-only entrance uses exactly the new preparer and consumer.
#[cfg(test)]
pub(in super::super) fn acquire_checked<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    policy: &'a Policy,
    authorize_b12: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
    options: &'a Options,
) -> Result<CheckedReservation<'a>, I2paErrorV1> {
    acquire_from_early(
        prepare_early(
            module,
            original,
            mode,
            observer,
            policy,
            authorize_b12,
            options,
        )?,
        observer,
        options,
    )
}

impl<'source> CheckedReservation<'source> {
    pub(in super::super) fn mode(&self) -> EntryDerivationModeV1 {
        self.profile.mode()
    }

    pub(in super::super) fn value(&self) -> usize {
        self.value
    }

    /// F provenance comes from this producer, not merely F's consistency check.
    /// No arbitrary raw-F argument can enter the checked-result issuing route.
    /// P calls this only after reservation authorization, using its one observer
    /// for production, validation, D, censuses and terminal consumption.
    pub(in super::super) fn produce_authenticated_inputs<'context>(
        &'context mut self,
        observer: &AuthorityObservationV1,
        #[cfg(test)] diagnostic: Option<&Rc<RefCell<capacity_diagnostic::PrepareDiagnosticV1>>>,
    ) -> Result<AuthenticatedFrozenInputs<'context, 'source>, I2paErrorV1> {
        let census = self.census.take().ok_or(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ExtentMismatch,
        ))?;
        // Owned here until reverse authentication returns; dropped on refusal too.
        let totals = self.totals.take().ok_or(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ExtentMismatch,
        ))?;
        // K2 (test builds): the totals' release is marked on every exit, a
        // refusal's early return included; it spends and refunds nothing.
        #[cfg(test)]
        let totals_release = ReleaseMark(observer, "c4 scan totals release");
        let inputs = derive_frozen_source_inputs_with_totals_observed(
            self.mode(),
            self.profile.meet_rule(),
            self.module,
            self.source_mode,
            observer,
            Some(census),
            Some(&totals),
        )?;
        #[cfg(test)]
        let inputs = {
            self.trace.borrow_mut().frozen_inputs_derived = true;
            let mut inputs = inputs;
            inputs.drop_sentinel = capacity_diagnostic::FrozenInputsDropSentinelV1::new(diagnostic)
                .with_neutral(observer.neutral_handle().cloned());
            inputs
        };
        #[cfg(test)]
        observer.operation_boundary("P F authentication", false);
        independently_validate_frozen_source_inputs_with_totals_observed(
            self.mode(),
            self.profile.meet_rule(),
            self.module,
            &inputs,
            Some(&totals),
            observer,
        )?;
        drop(totals);
        #[cfg(test)]
        {
            drop(totals_release);
            observer.operation_boundary("P F authentication", true);
            self.trace.borrow_mut().frozen_inputs_validated = true;
        }
        Ok(AuthenticatedFrozenInputs {
            reservation: self,
            inputs,
        })
    }

    // Raw construction is not an issuing interface; only the authenticated
    // producer-bound inputs below can expose the stronger checked result.
    fn derive(
        &self,
        inputs: &FrozenI2paSourceInputsV1,
        observer: &AuthorityObservationV1,
    ) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
        #[cfg(test)]
        {
            self.trace.borrow_mut().derive_profile = Some(self.profile.clone());
        }
        // Identical wrapper charge and real D implementation. The selected
        // descriptor supplies both the theorem assumptions and this registry.
        observer.charge(AuthorityWorkV1::Operation, 1)?;
        if inputs.meets.rule != self.profile.meet_rule() {
            return Err(I2bDTopologyError::InvalidPredecessorAuthority);
        }
        derive_with_order_selected_observed(
            self.profile.mode(),
            self.profile.initializer_registry().as_ref(),
            self.module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &self.profile.registry(),
            self.profile.eligibility(),
            self.profile.limits(),
            TraversalOrder::Forward,
            true,
            observer,
        )
    }
}

/// Owns the original F bundle until P's existing post-D drop point. This is
/// produced and independently checked in the selected source context; it is
/// deliberately not constructible from a caller-supplied, self-consistent F.
pub(in super::super) struct AuthenticatedFrozenInputs<'context, 'source> {
    reservation: &'context CheckedReservation<'source>,
    inputs: Box<FrozenI2paSourceInputsV1>,
}

impl<'context, 'source> AuthenticatedFrozenInputs<'context, 'source> {
    pub(in super::super) fn derive(
        &self,
        observer: &AuthorityObservationV1,
    ) -> Result<CheckedDResult<'context, 'source>, I2bDTopologyError> {
        // The returned borrow is of the context, not this F owner's lifetime.
        // All N/V/T work must complete before a checked result exists.
        let frozen = self.reservation.derive(&self.inputs, observer)?;
        Ok(CheckedDResult {
            reservation: self.reservation,
            frozen,
        })
    }
}

/// Exact completed N/V/T products in the fresh-topology context, NOT final P
/// publication authority. No Clone, mutable/raw accessor or unchecked unwrap.
/// Carries no F borrow, observer handle, old session or duplicate native owner.
pub(in super::super) struct CheckedDResult<'context, 'source> {
    reservation: &'context CheckedReservation<'source>,
    frozen: PrivateProspectiveCallableTopologyV5Outcome,
}

impl CheckedDResult<'_, '_> {
    pub(in super::super) fn core(&self) -> &PrivateCallableTopologyV5AssemblyCore {
        self.frozen.core()
    }

    #[cfg(test)]
    pub(in super::super) fn native(&self) -> &NativeProspectiveCallableTopologyV5Outcome {
        &self.frozen.native
    }

    /// Only successful terminal checking AND both retained injections release
    /// raw ownership. Consume before P restores the module's original topology.
    pub(in super::super) fn consume(
        self,
        requested_failure: Option<I2paFailureStageV1>,
        observer: &AuthorityObservationV1,
    ) -> Result<PrivateProspectiveCallableTopologyV5Outcome, RejectedAuthorityWithoutSourceV1> {
        injected(requested_failure, I2paFailureStageV1::EligibilityValidation)?;
        let validated = (|| -> Result<(), I2bDTopologyError> {
            // Same entrance operation as the general validator. No charge is
            // refunded or discounted for work that actually executes.
            observer.charge(AuthorityWorkV1::Operation, 1)?;
            validate_private_prospective_topology_terminal_observed(
                self.reservation.mode(),
                &self.frozen,
                observer,
            )
        })();
        validated.map_err(|error| {
            reject(
                I2paFailureStageV1::SuccessfulSourceValidation,
                observed_i2pa_error(observer, I2paErrorV1::ProspectiveTopology(error)),
            )
        })?;
        injected(
            requested_failure,
            I2paFailureStageV1::SuccessfulSourceValidation,
        )?;
        Ok(self.frozen)
    }
}

#[test]
fn i2pa_complete_baseline_matches_existing_profile_and_rejects_same_size_changes() {
    let baseline = Baseline::default();
    assert_eq!(baseline.registry(), RegistrySpecV1::default());
    assert_eq!(baseline.eligibility, EligibilitySpecV1::default());
    let observer = AuthorityObservationV1::disabled();
    assert_eq!(baseline.check(&observer), Ok(()));
    // S4-E4-4 IMPL-01: each same-size change returns the exact typed cause.
    let rule = Err(I2paErrorV1::SourceRelationship(
        C12ErrorV1::RuleProfileMismatch,
    ));
    let mut changed = baseline.clone();
    changed.direct[0].stable_seed += 1;
    assert_eq!(changed.check(&observer), rule);
    changed = baseline.clone();
    changed.direct.swap(0, 1);
    assert_eq!(changed.check(&observer), rule);
    changed = baseline.clone();
    changed.eligibility.block_unadmitted_open = false;
    assert_eq!(changed.check(&observer), rule);
    changed = baseline;
    changed.limits.aggregate_work -= 1;
    assert_eq!(changed.check(&observer), rule);
}

#[cfg(test)]
#[path = "i2p_complete_reservation_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "i2p_c4_e4_4_impl01_tests.rs"]
mod e4_4_impl01_tests;

#[cfg(test)]
#[path = "i2p_checked_handoff_tests.rs"]
mod checked_handoff_tests;

#[cfg(test)]
#[path = "i2p_complete_reservation_c3_raw_weighting_tests.rs"]
mod c3_raw_weighting_tests;

#[cfg(test)]
#[path = "i2p_c4_reservation_tests.rs"]
mod c4_reservation_tests;

/// K2 (C4 Slice 3 R1, test builds): marks one release boundary when dropped,
/// on every exit of its scope, a refusal's early return included. It spends
/// and refunds nothing.
#[cfg(test)]
struct ReleaseMark<'a>(&'a AuthorityObservationV1, &'static str);

#[cfg(test)]
impl Drop for ReleaseMark<'_> {
    fn drop(&mut self) {
        self.0.operation_boundary(self.1, false);
        self.0.operation_boundary(self.1, true);
    }
}

/// CB-WRITE-05: replace exactly one copied checked weight, only while it still
/// holds the independently expected source value. No count, containment,
/// seed or reservation operand changes, so the post-A boundary must refuse.
#[cfg(test)]
fn tamper_retained_weight(
    census: &mut super::b12::Retained,
    catalogue: bool,
    owner: usize,
    from: u64,
    to: u64,
) -> Result<(), Error> {
    let weights = census.weights.as_mut().ok_or(Error::ExtentMismatch)?;
    let values = if catalogue {
        &mut weights.origin_catalogue
    } else {
        &mut weights.max_origin_list
    };
    let slot = values.get_mut(owner).ok_or(Error::ExtentMismatch)?;
    if *slot != from {
        return Err(Error::ExtentMismatch);
    }
    *slot = to;
    Ok(())
}

#[cfg(test)]
#[path = "i2p_c4_owning_tests.rs"]
mod c4_owning_tests;

#[cfg(test)]
#[path = "i2p_c4_slice3_tests.rs"]
mod c4_slice3_tests;

// C4 Slice 3 R1: shared raw fixtures and the two-build dumps. The same three
// lines mount the same file in the integrated Slice 2 tree for the before run.
#[cfg(test)]
#[path = "i2p_c4_slice3_tests/two_build.rs"]
mod c4_slice3_two_build;

#[cfg(test)]
pub(in super::super) fn c4_id_products(
    name: &str,
    module: &crate::pcg::module::MonoCatModule,
    ordinals: &[(crate::pcg::ids::DefId, u32)],
    entry_v1: bool,
    invocation_v2: bool,
) {
    c4_slice3_two_build::dump_id_products(name, module, ordinals, entry_v1, invocation_v2);
}

#[cfg(test)]
pub(in super::super) fn c4_id_sheet(
    name: &str,
    module: &crate::pcg::module::MonoCatModule,
    ordinals: &[(crate::pcg::ids::DefId, u32)],
    entry_v1: bool,
) {
    c4_slice3_tests::r1::id_sheet(name, module, ordinals, entry_v1);
}

#[cfg(test)]
pub(in super::super) fn c4_r2_explicit_bound_sheet(
    module: &crate::pcg::module::MonoCatModule,
    ordinals: &[(crate::pcg::ids::DefId, u32)],
    entry_v1: bool,
) {
    c4_slice3_tests::r1::explicit_bound_r2_sheet(module, ordinals, entry_v1);
}
