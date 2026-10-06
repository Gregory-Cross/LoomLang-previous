//! C4 Slice 3 owning, native-entrance and run-count controls (C4-S3-PATCH-01).
//!
//! Every control here is NOT RUN at proposal delivery. All subjects are raw
//! (class R) and never stand in for genuine textual coverage:
//! - R-W2, the CB-WRITE-05 literal graph (`occurrence_origin_fixture(0)`),
//!   whose census operands are the independent PAPER_OPERANDS "W2" values
//!   also cited by i2p_c4_owning_tests.rs;
//! - OOI, the EI40 handoff subject (`open_ordinary_indirect_origin_fixture`):
//!   one ordinary use whose closure declares its protocol by node signature;
//! - RC, `recursive_current_origin_fixture`: a Fix-recursive helper holding
//!   one CurrentClosure, so B's helper set is not empty;
//! - ST, `static_reference_origin_fixture`: one static-definition reference.
//! A test-local census walk over `visit_children` recomputes every scan total
//! and population. Expected refusals come from the R1 T1 matrix, the selected
//! D-C4-S3-10(a) and the consumer's own source, before any producer output.

use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5 as h5;
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
};
use crate::pcg::callable_topology::CallableConstructionKind;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::DefinitionKind;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;
use h5::c4_source_scan::hooks::{self, Hook};
use h5::c4_source_scan::{ScanCheck, ScanField, ScanTotals};
use h5::i2b_candidate_origin::{self as origin, I2bOriginError};
use h5::i2b_subject_requirement::{self as subject, I2bSubjectError};

// R1 (card 0014): the review-finding controls, in their own leaf.
#[path = "i2p_c4_slice3_tests/r1.rs"]
pub(super) mod r1;

// S4-PROBE-01: existing layout readings and current ordinary-route observations.
#[path = "i2p_c4_slice4_probe_tests.rs"]
mod s4_probe_tests;

/// Resets this thread's hook state when a control ends, even on panic.
struct HookGuard;

impl Drop for HookGuard {
    fn drop(&mut self) {
        hooks::install(None);
    }
}

fn hook(installed: Option<Hook>) -> HookGuard {
    hooks::install(installed);
    HookGuard
}

fn totals(values: [usize; 7]) -> ScanTotals {
    ScanTotals {
        occurrences: values[0],
        path_elements: values[1],
        maximum_depth: values[2],
        direct_calls: values[3],
        iterations: values[4],
        current_closures: values[5],
        current_closure_work: values[6],
    }
}

/// R-W2: PAPER_OPERANDS "W2" (RW2_OCCURRENCES 35, RW2_PATH_ELEMENTS 140,
/// RW2_MAXIMUM_DEPTH 7, no direct call, Iterate or CurrentClosure), so W_cc 0.
const RW2: [usize; 7] = [35, 140, 7, 0, 0, 0, 0];
/// OOI, hand-derived: Eval [] with Fst [0] and Snd [1]: O 3, Z 2, depth 1.
const OOI: [usize; 7] = [3, 2, 1, 0, 0, 0, 0];
/// RC, hand-derived: helper Compose [] {VectorMap [0], Fanout [1] {Current
/// [1, 0], Snd [1, 1]}} gives O 5, Z 6, depth 2, one CurrentClosure; the
/// owner is one Fix. The Fix names the helper, so W_cc counts its one CC.
const RC: [usize; 7] = [6, 6, 2, 0, 0, 1, 1];
/// ST, hand-derived: helper Identity; owner Compose [] {VectorMap [0],
/// Fanout [1] {Constant [1, 0], Identity [1, 1]}}: O 6, Z 6, depth 2.
const ST: [usize; 7] = [6, 6, 2, 0, 0, 0, 0];

/// Independent census walk (i2p_b12_census.rs structural_census predicates):
/// every definition's tree unfolding; W_cc sums CurrentClosure occurrences in
/// definitions named by a Fix or by a recursive Curry anywhere.
fn census_walk(module: &MonoCatModule) -> ScanTotals {
    let mut out = totals([0; 7]);
    let mut candidates = Vec::new();
    let mut current = Vec::new();
    for (owner, definition) in module.definitions.iter() {
        let mut own = 0usize;
        let mut pending = vec![(definition.root, 0usize)];
        while let Some((value, depth)) = pending.pop() {
            out.occurrences += 1;
            out.path_elements += depth;
            out.maximum_depth = out.maximum_depth.max(depth);
            match &module.graph.nodes[value] {
                MonoCatNode::CatEval { closure, .. } => {
                    if matches!(module.graph.nodes[*closure], MonoCatNode::CatCurrentClosure) {
                        out.direct_calls += 1;
                    }
                }
                MonoCatNode::CatApplyStatic { .. } | MonoCatNode::CatTailRec { .. } => {
                    out.direct_calls += 1;
                }
                MonoCatNode::CatIterate { .. } => out.iterations += 1,
                MonoCatNode::CatCurrentClosure => {
                    out.current_closures += 1;
                    own += 1;
                }
                MonoCatNode::CatFix { func } => candidates.push(*func),
                MonoCatNode::CatCurry { func, .. } => {
                    if module
                        .recursive_callable_sites
                        .get(value)
                        .copied()
                        .unwrap_or(false)
                    {
                        candidates.push(*func);
                    }
                }
                _ => {}
            }
            module.graph.nodes[value].visit_children(|child| pending.push((child, depth + 1)));
        }
        current.push((owner, own));
    }
    out.current_closure_work = current
        .iter()
        .filter(|(owner, _)| candidates.contains(owner))
        .map(|(_, own)| own)
        .sum();
    out
}

/// Every (owner, path, node) occurrence in increasing child order.
fn occurrences(module: &MonoCatModule) -> Vec<(DefId, Vec<u16>, MonoCatId)> {
    fn walk(
        module: &MonoCatModule,
        owner: DefId,
        value: MonoCatId,
        path: &mut Vec<u16>,
        out: &mut Vec<(DefId, Vec<u16>, MonoCatId)>,
    ) {
        out.push((owner, path.clone(), value));
        let mut kids = Vec::new();
        module.graph.nodes[value].visit_children(|child| kids.push(child));
        for (ordinal, child) in kids.into_iter().enumerate() {
            path.push(u16::try_from(ordinal).expect("fixture ordinal"));
            walk(module, owner, child, path, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    for (owner, definition) in module.definitions.iter() {
        walk(module, owner, definition.root, &mut Vec::new(), &mut out);
    }
    out
}

fn occurrence_node(module: &MonoCatModule, owner: DefId, path: &[u16]) -> MonoCatId {
    let mut value = module.definitions[owner].root;
    for ordinal in path {
        let mut kids = Vec::new();
        module.graph.nodes[value].visit_children(|child| kids.push(child));
        value = kids[usize::from(*ordinal)];
    }
    value
}

fn kind_tag(kind: CallableConstructionKind) -> u8 {
    match kind {
        CallableConstructionKind::Curry => 0,
        CallableConstructionKind::Fix => 1,
        CallableConstructionKind::Uncurry => 2,
        CallableConstructionKind::StaticDefinitionReference => 3,
        _ => 9,
    }
}

/// I1's noncurrent construction relations, from source: Curry, Fix, Uncurry
/// and statically targeted Constants (none of these fixtures targets a
/// global initializer, so the helper is the target).
fn expected_relations(module: &MonoCatModule) -> Vec<(DefId, Vec<u16>, MonoCatId, u8, DefId)> {
    let mut out = Vec::new();
    for (owner, path, value) in occurrences(module) {
        let (tag, helper) = match &module.graph.nodes[value] {
            MonoCatNode::CatCurry { func, .. } => (0, *func),
            MonoCatNode::CatFix { func } => (1, *func),
            MonoCatNode::CatUncurry { func } => (2, *func),
            MonoCatNode::CatConstant(_) => match module
                .static_definition_targets
                .get(value)
                .and_then(|target| *target)
            {
                Some(target) => {
                    assert_ne!(
                        module.definitions[target].kind,
                        DefinitionKind::GlobalInitializer
                    );
                    (3, target)
                }
                None => continue,
            },
            _ => continue,
        };
        out.push((owner, path, value, tag, helper));
    }
    out.sort();
    out
}

fn expected_uses(module: &MonoCatModule, traversal: bool) -> Vec<(DefId, Vec<u16>)> {
    let mut out: Vec<_> = occurrences(module)
        .into_iter()
        .filter(|(_, _, value)| match &module.graph.nodes[*value] {
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                ..
            } => traversal,
            MonoCatNode::CatEval { closure, .. } => {
                !traversal
                    && !matches!(module.graph.nodes[*closure], MonoCatNode::CatCurrentClosure)
            }
            _ => false,
        })
        .map(|(owner, path, _)| (owner, path))
        .collect();
    out.sort();
    out
}

struct Subject {
    name: &'static str,
    module: MonoCatModule,
    sources: h5::SourceOwnerAuthoritySetV1,
    totals: ScanTotals,
    /// O_R = O_tot: every occurrence lies in a recursive-authority helper.
    helpers_cover_all: bool,
    /// Some helper with recursive authority reaches max_depth.
    helper_reaches_depth: bool,
}

fn subjects() -> Vec<Subject> {
    let (rw2, _) = h5::tests::occurrence_origin_fixture(0);
    let rw2_pairs: Vec<(DefId, u32)> = rw2
        .definitions
        .keys()
        .enumerate()
        .map(|(ordinal, definition)| (definition, u32::try_from(ordinal).expect("ordinal")))
        .collect();
    let (ooi, ooi_owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let (rc, rc_owner, _) = h5::tests::recursive_current_origin_fixture();
    let (st, st_owner, st_helper) = h5::tests::static_reference_origin_fixture();
    vec![
        Subject {
            name: "R-W2",
            sources: h5::tests::sources(&rw2, &rw2_pairs),
            module: rw2,
            totals: totals(RW2),
            helpers_cover_all: false,
            helper_reaches_depth: false,
        },
        Subject {
            name: "OOI",
            sources: h5::tests::sources(&ooi, &[(ooi_owner, 1)]),
            module: ooi,
            totals: totals(OOI),
            helpers_cover_all: false,
            helper_reaches_depth: false,
        },
        Subject {
            name: "RC",
            sources: h5::tests::sources(&rc, &[(rc_owner, 1)]),
            module: rc,
            totals: totals(RC),
            helpers_cover_all: false,
            helper_reaches_depth: true,
        },
        Subject {
            name: "ST",
            sources: h5::tests::sources(&st, &[(st_owner, 1), (st_helper, 2)]),
            module: st,
            totals: totals(ST),
            helpers_cover_all: false,
            helper_reaches_depth: false,
        },
    ]
}

#[derive(Debug, PartialEq)]
struct Products {
    shadow: h5::ShadowCallableUsageAuthorityV1,
    traversal: origin::PrivateCandidateOriginReplayV1,
    ordinary: origin::PrivateOrdinaryOriginReplayV1,
    subjects: subject::PrivateSubjectRequirementDerivationV1,
}

#[derive(Debug, PartialEq)]
enum Refusal {
    I1(h5::I1Error),
    Origin(I2bOriginError),
    Subject(I2bSubjectError),
}

const STAGES: [&str; 8] = [
    "I1 forward",
    "A traversal forward",
    "A ordinary forward",
    "B forward",
    "I1 reverse",
    "A traversal reverse",
    "A ordinary reverse",
    "B reverse",
];

/// Checked run index -> native stage, in P's order: I1 makes two full scans
/// per derivation; A and B make one run each.
const RUN_STAGE: [usize; 10] = [0, 0, 1, 2, 3, 4, 4, 5, 6, 7];

/// P's eight F consumers natively, in P's order, every one fed `totals`.
fn native_route(
    module: &MonoCatModule,
    sources: &h5::SourceOwnerAuthoritySetV1,
    totals: Option<&ScanTotals>,
) -> Result<Products, (usize, Refusal)> {
    let off = AuthorityObservationV1::disabled();
    let mode = EntryDerivationModeV1::Baseline;
    let shadow = h5::derive_shadow_totals_observed(module, sources, totals, &off)
        .map_err(|error| (0, Refusal::I1(error)))?;
    let traversal = origin::derive_origin_replay_totals_observed(module, &shadow, totals, &off)
        .map_err(|error| (1, Refusal::Origin(error)))?;
    let ordinary =
        origin::derive_ordinary_origin_replay_totals_observed(module, &shadow, totals, &off)
            .map_err(|error| (2, Refusal::Origin(error)))?;
    let subjects = subject::derive_subject_requirements_totals_observed(
        module, &shadow, &traversal, &ordinary, mode, totals, &off,
    )
    .map_err(|error| (3, Refusal::Subject(error)))?;
    let reverse = h5::derive_shadow_with_order_totals_observed(
        module,
        sources,
        h5::I1Limits::default(),
        h5::TraversalOrder::Reverse,
        mode,
        totals,
        &off,
    )
    .map_err(|error| (4, Refusal::I1(error)))?;
    assert!(reverse.root == shadow.root, "reverse I1 root equality");
    origin::independently_reconstruct_origin_replay_totals_observed(
        module, &shadow, &traversal, totals, &off,
    )
    .map_err(|error| (5, Refusal::Origin(error)))?;
    origin::independently_reconstruct_ordinary_origin_replay_totals_observed(
        module, &shadow, &ordinary, totals, &off,
    )
    .map_err(|error| (6, Refusal::Origin(error)))?;
    subject::independently_reconstruct_subject_requirements_totals_observed(
        module, &shadow, &traversal, &ordinary, &subjects, mode, totals, &off,
    )
    .map_err(|error| (7, Refusal::Subject(error)))?;
    Ok(Products {
        shadow,
        traversal,
        ordinary,
        subjects,
    })
}

/// The forward native stack without any terminal V4 comparator: I1, the
/// native A replays and B. Used where the bootstrap is absent or foreign.
fn native_forward(
    module: &MonoCatModule,
    sources: &h5::SourceOwnerAuthoritySetV1,
) -> Result<Products, Refusal> {
    let off = AuthorityObservationV1::disabled();
    let shadow =
        h5::derive_shadow_totals_observed(module, sources, None, &off).map_err(Refusal::I1)?;
    let traversal =
        origin::derive_native_origin_replay_for_test(module, &shadow).map_err(Refusal::Origin)?;
    let ordinary = origin::derive_native_ordinary_origin_replay_for_test(module, &shadow)
        .map_err(Refusal::Origin)?;
    let subjects = subject::derive_subject_requirements_totals_observed(
        module,
        &shadow,
        &traversal,
        &ordinary,
        EntryDerivationModeV1::Baseline,
        None,
        &off,
    )
    .map_err(Refusal::Subject)?;
    Ok(Products {
        shadow,
        traversal,
        ordinary,
        subjects,
    })
}

fn scan_refusal(stage: usize, check: ScanCheck, field: ScanField) -> Refusal {
    match stage {
        0 | 4 => Refusal::I1(h5::I1Error::SourceScanMismatch { check, field }),
        1 | 2 | 5 | 6 => Refusal::Origin(I2bOriginError::SourceScanMismatch { check, field }),
        _ => Refusal::Subject(I2bSubjectError::SourceScanMismatch { check, field }),
    }
}

fn field_value(totals: &ScanTotals, field: ScanField) -> usize {
    match field {
        ScanField::Occurrences => totals.occurrences,
        ScanField::PathElements => totals.path_elements,
        ScanField::MaximumDepth => totals.maximum_depth,
        ScanField::DirectCalls => totals.direct_calls,
        ScanField::Iterations => totals.iterations,
        ScanField::CurrentClosures => totals.current_closures,
        ScanField::CurrentClosureWork => totals.current_closure_work,
        ScanField::Structure => unreachable!(),
    }
}

/// The R1 T1 matrix (CONTROL_MANIFEST_R1 section T): full scans guard O and
/// max_depth before the effect and reconcile the six scalars; B reconciles
/// only W_cc and guards O only when O_R = O_tot and max_depth only when a
/// helper reaches it.
fn t1_expected(
    subject: &Subject,
    stage: usize,
    field: ScanField,
    delta: i64,
) -> Option<(ScanCheck, ScanField)> {
    let helper_run = matches!(stage, 3 | 7);
    match (helper_run, field, delta) {
        (true, ScanField::CurrentClosureWork, _) => Some((ScanCheck::Reconcile, field)),
        (true, ScanField::Occurrences, -1) if subject.helpers_cover_all => {
            Some((ScanCheck::Guard, field))
        }
        (true, ScanField::MaximumDepth, -1) if subject.helper_reaches_depth => {
            Some((ScanCheck::Guard, field))
        }
        (true, _, _) => None,
        (false, ScanField::CurrentClosureWork, _) => None,
        (false, ScanField::Occurrences | ScanField::MaximumDepth, -1) => {
            Some((ScanCheck::Guard, field))
        }
        (false, _, _) => Some((ScanCheck::Reconcile, field)),
    }
}

// ---------------------------------------------------------------------------
// S3-E1: totals and populations equal the independent sheets
// ---------------------------------------------------------------------------

#[test]
fn c4s3_e1_independent_totals_match_hand_and_paper_operands() {
    for subject in subjects() {
        assert_eq!(
            census_walk(&subject.module),
            subject.totals,
            "{}",
            subject.name
        );
    }
}

#[test]
fn c4s3_e1_i1_relations_and_a_coordinates_equal_the_source_sheet() {
    for subject in subjects() {
        let products = native_route(&subject.module, &subject.sources, Some(&subject.totals))
            .unwrap_or_else(|failure| panic!("{}: {failure:?}", subject.name));
        let mut relations: Vec<_> = products
            .shadow
            .relations
            .constructions
            .iter()
            .map(|relation| {
                (
                    relation.owner,
                    relation.path.to_vec(),
                    relation.node,
                    kind_tag(relation.kind),
                    relation.helper,
                )
            })
            .collect();
        relations.sort();
        assert_eq!(
            relations,
            expected_relations(&subject.module),
            "{}",
            subject.name
        );
        let mut traversal: Vec<_> = products
            .traversal
            .invocations
            .iter()
            .map(|use_| (use_.owner_definition, use_.structural_occurrence.to_vec()))
            .collect();
        traversal.sort();
        assert_eq!(
            traversal,
            expected_uses(&subject.module, true),
            "{}",
            subject.name
        );
        let mut ordinary: Vec<_> = products
            .ordinary
            .invocations
            .iter()
            .map(|use_| (use_.owner_definition, use_.structural_occurrence.to_vec()))
            .collect();
        ordinary.sort();
        assert_eq!(
            ordinary,
            expected_uses(&subject.module, false),
            "{}",
            subject.name
        );
    }
}

// ---------------------------------------------------------------------------
// R1 T1: one consumer at a time sees a tampered view of the totals
// ---------------------------------------------------------------------------

#[test]
fn c4s3_t1_consumer_matrix_on_the_native_route() {
    let fields = [
        ScanField::Occurrences,
        ScanField::PathElements,
        ScanField::MaximumDepth,
        ScanField::DirectCalls,
        ScanField::Iterations,
        ScanField::CurrentClosures,
        ScanField::CurrentClosureWork,
    ];
    for subject in subjects() {
        let baseline = {
            let _guard = hook(None);
            let products = native_route(&subject.module, &subject.sources, Some(&subject.totals))
                .unwrap_or_else(|failure| panic!("{}: {failure:?}", subject.name));
            assert_eq!(
                (hooks::runs(), hooks::checked_runs()),
                (10, 10),
                "{}: eight full and two helper checked runs",
                subject.name
            );
            products
        };
        for (run, stage) in RUN_STAGE.iter().copied().enumerate() {
            for field in fields {
                for delta in [-1i64, 1] {
                    // -1 applies only where the true value is at least 1.
                    if delta < 0 && field_value(&subject.totals, field) == 0 {
                        continue;
                    }
                    let _guard = hook(Some(Hook::Totals { run, field, delta }));
                    let result =
                        native_route(&subject.module, &subject.sources, Some(&subject.totals));
                    let cell = format!(
                        "{} run {run} ({}) {field:?} {delta:+}",
                        subject.name, STAGES[stage]
                    );
                    match t1_expected(&subject, stage, field, delta) {
                        None => assert_eq!(result.as_ref().ok(), Some(&baseline), "{cell}"),
                        Some((check, named)) => assert_eq!(
                            result.err(),
                            Some((stage, scan_refusal(stage, check, named))),
                            "{cell}"
                        ),
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// R1 O2 and R0 O1: alias and omission at a named run
// ---------------------------------------------------------------------------

/// R-W2's owner holds two capture-free Curry siblings of helper 0 under one
/// Fanout at [1, 0] (equal one-node subtrees: the N12 shape).
fn rw2_pair() -> (Subject, DefId, MonoCatId) {
    let subject = subjects().remove(0);
    assert_eq!(subject.name, "R-W2");
    let owner = DefId::new(1);
    let pair = occurrence_node(&subject.module, owner, &[1, 0]);
    let MonoCatNode::CatFanout { left, right } = subject.module.graph.nodes[pair] else {
        panic!("R-W2 constructed pair");
    };
    for curry in [left, right] {
        assert!(matches!(
            subject.module.graph.nodes[curry],
            MonoCatNode::CatCurry { func, ref captures } if func == DefId::new(0) && captures.is_empty()
        ));
    }
    (subject, owner, pair)
}

fn forward_i1(subject: &Subject) -> Result<h5::ShadowCallableUsageAuthorityV1, h5::I1Error> {
    h5::derive_shadow_totals_observed(
        &subject.module,
        &subject.sources,
        Some(&subject.totals),
        &AuthorityObservationV1::disabled(),
    )
}

#[test]
fn c4s3_o2_i1a_pass_one_repeat_refuses_at_the_fresh_insert() {
    let (subject, owner, pair) = rw2_pair();
    // Checked run 0 is I1 forward pass 1. Under D-C4-S3-10(a) the repeated
    // coordinate refuses at once, although the tallies stay equal.
    let _guard = hook(Some(Hook::Alias {
        run: 0,
        owner,
        parent: pair,
        instead: 1,
        with: 0,
    }));
    assert_eq!(
        forward_i1(&subject).err(),
        Some(h5::I1Error::DuplicateConstructionCoordinate)
    );
    assert_eq!(hooks::checked_runs(), 1);
}

#[test]
fn c4s3_o2_i1b_pass_two_repeat_refuses_at_declaration_uniqueness() {
    let (subject, owner, pair) = rw2_pair();
    // Checked run 1 is I1 forward pass 2: the reconciliation passes (equal
    // tallies); the reference sort then finds the repeated declaration.
    let _guard = hook(Some(Hook::Alias {
        run: 1,
        owner,
        parent: pair,
        instead: 1,
        with: 0,
    }));
    assert_eq!(
        forward_i1(&subject).err(),
        Some(h5::I1Error::DuplicateProtocolDeclaration)
    );
    assert_eq!(hooks::checked_runs(), 2);
}

#[test]
fn c4s3_o2_a_repeated_path_refuses_at_the_owner_map_insert() {
    let (subject, owner, pair) = rw2_pair();
    // Checked run 2 is A traversal forward; I1 (runs 0 and 1) is untampered.
    let _guard = hook(Some(Hook::Alias {
        run: 2,
        owner,
        parent: pair,
        instead: 1,
        with: 0,
    }));
    let shadow = forward_i1(&subject).unwrap();
    assert_eq!(
        origin::derive_origin_replay_totals_observed(
            &subject.module,
            &shadow,
            Some(&subject.totals),
            &AuthorityObservationV1::disabled(),
        )
        .err(),
        Some(I2bOriginError::MissingOccurrenceState)
    );
    assert_eq!(hooks::checked_runs(), 3);
}

#[test]
fn c4s3_o1_omitted_subtree_refuses_at_the_first_reader() {
    let (subject, owner, pair) = rw2_pair();
    let skip = |run| {
        hook(Some(Hook::Skip {
            run,
            owner,
            parent: pair,
            step: 1,
        }))
    };
    {
        // I1 pass 1 reads no path state: only the reconciliation can see the
        // omission, and O_tot is the first field it compares.
        let _guard = skip(0);
        assert_eq!(
            forward_i1(&subject).err(),
            Some(h5::I1Error::SourceScanMismatch {
                check: ScanCheck::Reconcile,
                field: ScanField::Occurrences,
            })
        );
    }
    {
        // A's replay assigns the pair's input to [1, 0, 1] before its own
        // reconciliation, so the omitted path refuses there first.
        let _guard = skip(2);
        let shadow = forward_i1(&subject).unwrap();
        assert_eq!(
            origin::derive_origin_replay_totals_observed(
                &subject.module,
                &shadow,
                Some(&subject.totals),
                &AuthorityObservationV1::disabled(),
            )
            .err(),
            Some(I2bOriginError::MissingOccurrenceState)
        );
    }
}

// ---------------------------------------------------------------------------
// S3-I1 and S3-I3: native bytes with the bootstrap absent or foreign
// ---------------------------------------------------------------------------

#[test]
fn c4s3_i1_i3_native_bytes_ignore_absent_and_foreign_v4() {
    let (foreign, _) = h5::tests::occurrence_origin_fixture(3);
    let foreign = foreign
        .callable_topology
        .clone()
        .expect("published foreign topology");
    for subject in subjects() {
        assert!(subject.module.callable_topology.is_some());
        let present = native_forward(&subject.module, &subject.sources)
            .unwrap_or_else(|failure| panic!("{}: {failure:?}", subject.name));
        let mut absent = subject.module.clone();
        absent.callable_topology = None;
        assert_eq!(
            native_forward(&absent, &subject.sources).as_ref().ok(),
            Some(&present),
            "{}: bootstrap absent",
            subject.name
        );
        let mut tampered = subject.module.clone();
        tampered.callable_topology = Some(foreign.clone());
        assert_eq!(
            native_forward(&tampered, &subject.sources).as_ref().ok(),
            Some(&present),
            "{}: foreign V4",
            subject.name
        );
        // The terminal comparator is an observation here, not a claim.
        let off = AuthorityObservationV1::disabled();
        let comparator =
            origin::derive_origin_replay_totals_observed(&tampered, &present.shadow, None, &off)
                .map(|_| ());
        println!(
            "C4S3_I3_COMPARATOR subject={} foreign_v4_traversal={comparator:?}",
            subject.name
        );
    }
}

// ---------------------------------------------------------------------------
// P0: declared-protocol precedence and the N-a None route (OOI variants)
// ---------------------------------------------------------------------------

fn ooi_closure(module: &MonoCatModule, owner: DefId) -> MonoCatId {
    let MonoCatNode::CatEval { closure, .. } = module.graph.nodes[module.definitions[owner].root]
    else {
        panic!("OOI root is the ordinary use");
    };
    closure
}

#[test]
fn c4s3_p0_4_node_signature_declares_the_ordinary_protocol() {
    let (module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let sources = h5::tests::sources(&module, &[(owner, 1)]);
    let closure = ooi_closure(&module, owner);
    let declared = module.node_semantic_signatures[closure]
        .as_ref()
        .map(|signature| module.callable_signatures.objects[signature.target].clone());
    let Some(SemanticObject::Callable(protocol)) = declared else {
        panic!("OOI declares its closure by node signature");
    };
    let products = native_forward(&module, &sources).unwrap();
    assert_eq!(products.ordinary.invocations.len(), 1);
    assert_eq!(products.ordinary.invocations[0].local_protocol, protocol);
    // A one-fact mismatch: the node now declares a second, distinct protocol
    // while the flow still carries the first. Bootstrap absent, so no V4
    // refusal can come first; A-3a refuses at the use.
    let mut changed = module.clone();
    changed.callable_topology = None;
    let flag = changed
        .callable_signatures
        .objects
        .push(SemanticObject::Bool);
    let other = changed.callable_signatures.declare(CallableEntrySignature {
        domain: flag,
        codomain: flag,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: changed.callable_signatures.pure_effects,
    });
    assert_ne!(other, protocol);
    let other_callable = changed
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(other));
    let source = changed.node_semantic_signatures[closure]
        .as_ref()
        .expect("closure signature")
        .source;
    changed.node_semantic_signatures[closure] = Some(SemanticMorphismSignature {
        source,
        target: other_callable,
    });
    let shadow = h5::derive_shadow_totals_observed(
        &changed,
        &sources,
        None,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    assert_eq!(
        origin::derive_native_ordinary_origin_replay_for_test(&changed, &shadow).err(),
        Some(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)
    );
}

#[test]
fn c4s3_p0_1_none_route_with_and_without_bootstrap() {
    // N-a: no transport call, no construction at the closure and no node
    // signature. With the bootstrap, A-3b keeps V4's call and edge lookup
    // and compares; without it, A records the flow's protocol. INFERENCE
    // (R1 P0-1, CM:866-875): V4 infers the callback protocol from the use's
    // own source signature, so both cells carry the same protocol.
    let (mut module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let sources = h5::tests::sources(&module, &[(owner, 1)]);
    let closure = ooi_closure(&module, owner);
    let expected = match module.node_semantic_signatures[closure]
        .as_ref()
        .map(|signature| module.callable_signatures.objects[signature.target].clone())
    {
        Some(SemanticObject::Callable(protocol)) => protocol,
        _ => panic!("OOI declares its closure by node signature"),
    };
    module.node_semantic_signatures[closure] = None;
    module.callable_topology = None;
    let absent = native_forward(&module, &sources).unwrap();
    assert_eq!(absent.ordinary.invocations[0].local_protocol, expected);
    let mut present = module.clone();
    present.callable_topology = Some(
        crate::compiler::callable_materialization::build_topology_for_test(&present)
            .expect("P0-1 bootstrap-present cell: V4 infers the callback protocol"),
    );
    assert_eq!(native_forward(&present, &sources).ok(), Some(absent));
}

// ---------------------------------------------------------------------------
// Run counts on the selected P producer (S3-B1 multiplicities, K1 custody)
// ---------------------------------------------------------------------------

#[test]
fn c4s3_b1_checked_and_unchecked_run_counts_on_the_selected_route() {
    // OOI is the EI40 handoff subject whose F production, authentication, D
    // derivation and consumption all complete (i2p_checked_handoff_tests.rs);
    // it is prepared exactly as that control prepares it.
    let (module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let source = semantically_typed_fixture(module);
    let mut module = source.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let source_mode = PrivateI2paSourceModeV1::Fixture([(owner, 1)].into());
    let policy = Policy::default();
    let options = Options::default();
    let observer = AuthorityObservationV1::disabled();
    let _guard = hook(None);
    let mut reservation = acquire_checked(
        &module,
        None,
        &source_mode,
        &observer,
        &policy,
        &mut authorize_b12_stage,
        &options,
    )
    .unwrap();
    // L4: the census's checked walk scalars and W_cc moved out at finish.
    assert_eq!(reservation.totals, Some(census_walk(&module)));
    assert_eq!(reservation.totals, Some(totals(OOI)));
    assert_eq!((hooks::runs(), hooks::checked_runs()), (0, 0));
    let authenticated = reservation
        .produce_authenticated_inputs(&observer, None)
        .unwrap();
    // F: I1 2 + A 1 + A 1 + B 1, forward and reverse.
    assert_eq!((hooks::runs(), hooks::checked_runs()), (10, 10));
    let checked = authenticated.derive(&observer).unwrap();
    // D, INFERENCE from source: the native derivation and its validator build
    // three predecessor bundles (forward native, validator, validator's
    // reverse native), each re-running A traversal, A ordinary and B without
    // totals. These are metered and disclosed in ACCOUNT.md.
    assert_eq!((hooks::runs(), hooks::checked_runs()), (19, 10));
    checked.consume(None, &observer).unwrap();
    assert_eq!((hooks::runs(), hooks::checked_runs()), (19, 10));
}

struct Owned {
    result: PrivateI2paPrepareResultV1,
    before: SemanticallyTypedMonoCatProgram,
    trace: Rc<RefCell<Trace>>,
    terminal: Rc<RefCell<Option<I2paReadinessCountersV1>>>,
    runs: (usize, usize),
    /// R1: the effect taps of this preparation, in order.
    events: Vec<hooks::Event>,
    /// R1 K3: per checked run, the most frames and path ordinals live at a visit.
    windows: Vec<(usize, usize)>,
}

fn ordinals_of(module: &MonoCatModule) -> Vec<(DefId, u32)> {
    module
        .definitions
        .keys()
        .enumerate()
        .map(|(ordinal, definition)| (definition, u32::try_from(ordinal).expect("ordinal")))
        .collect()
}

/// The real P owner on one raw subject, as i2p_c4_owning_tests.rs runs R-W2,
/// with one test mutation and at most one scanner hook.
fn prepare_owned(
    module: MonoCatModule,
    ordinals: Vec<(DefId, u32)>,
    mutation: Mutation,
    installed: Option<Hook>,
) -> Owned {
    let source = typed_preserving_original(module);
    let before = source.clone();
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let options = Options {
        mutation,
        ..Options::default()
    };
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.reservation = Some(options);
    session.terminal = Some(terminal.clone());
    let _guard = hook(installed);
    hooks::record();
    let result = session.prepare();
    let runs = (hooks::runs(), hooks::checked_runs());
    let events = hooks::events();
    let windows = hooks::windows();
    Owned {
        result,
        before,
        trace,
        terminal,
        runs,
        events,
        windows,
    }
}

/// The real P owner on R-W2, as i2p_c4_owning_tests.rs runs it, with one hook.
fn prepare_rw2(installed: Option<Hook>) -> Owned {
    let (module, _) = h5::tests::occurrence_origin_fixture(0);
    let ordinals = ordinals_of(&module);
    prepare_owned(module, ordinals, Mutation::None, installed)
}

/// K1: the immediate rejected owner restores the original topology and every
/// source association, publishes nothing and keeps the spent prefix.
fn rejected(owned: Owned) -> (I2paErrorV1, Trace, (usize, usize)) {
    let Owned {
        result,
        before,
        trace,
        terminal,
        runs,
        events: _,
        windows: _,
    } = owned;
    let PrivateI2paPrepareResultV1::Rejected(failure) = result else {
        panic!("a scan tamper was admitted");
    };
    assert_eq!(
        failure.stage,
        I2paFailureStageV1::FrozenSourceDerivation,
        "{:?}",
        failure.error
    );
    assert!(failure.blocked.is_none());
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert_eq!(
        failure
            .source
            .module()
            .callable_topology
            .as_ref()
            .map(|topology| topology.canonical_bytes().to_vec()),
        before
            .module()
            .callable_topology
            .as_ref()
            .map(|topology| topology.canonical_bytes().to_vec()),
    );
    let counters = terminal
        .borrow()
        .expect("the rejected owner's meter records its terminal counters");
    assert!(counters.reconstruction_work > 0, "prior work stays spent");
    assert!(counters.aggregate_work >= counters.reconstruction_work);
    let trace = trace.borrow().clone();
    (failure.error, trace, runs)
}

#[test]
fn c4s3_k1_owning_scan_refusals_collapse_restore_and_keep_the_prefix() {
    let scan = |check, field| {
        I2paErrorV1::SourceAuthority(h5::I1Error::SourceScanMismatch { check, field })
    };
    // I1 forward pass 1, O + 1: P reports I1's own error.
    let (error, trace, runs) = rejected(prepare_rw2(Some(Hook::Totals {
        run: 0,
        field: ScanField::Occurrences,
        delta: 1,
    })));
    assert_eq!(error, scan(ScanCheck::Reconcile, ScanField::Occurrences));
    assert_eq!(runs, (1, 1));
    assert!(!trace.frozen_inputs_derived);
    // A traversal forward, O + 1: P collapses A's error.
    let (error, trace, runs) = rejected(prepare_rw2(Some(Hook::Totals {
        run: 2,
        field: ScanField::Occurrences,
        delta: 1,
    })));
    assert_eq!(error, I2paErrorV1::FrozenSourceFailure);
    assert_eq!(runs, (3, 3));
    assert!(!trace.frozen_inputs_derived);
    // B forward, W_cc + 1 (R-W2 has no helper): P collapses B's error.
    let (error, trace, runs) = rejected(prepare_rw2(Some(Hook::Totals {
        run: 4,
        field: ScanField::CurrentClosureWork,
        delta: 1,
    })));
    assert_eq!(error, I2paErrorV1::FrozenSourceFailure);
    assert_eq!(runs, (5, 5));
    assert!(!trace.frozen_inputs_derived);
    // I1 reverse pass 1, Z - 1: the forward F completed; authentication fails.
    let (error, trace, runs) = rejected(prepare_rw2(Some(Hook::Totals {
        run: 5,
        field: ScanField::PathElements,
        delta: -1,
    })));
    assert_eq!(error, scan(ScanCheck::Reconcile, ScanField::PathElements));
    assert_eq!(runs, (6, 6));
    assert!(trace.frozen_inputs_derived && !trace.frozen_inputs_validated);
}

#[test]
fn c4s3_k1_untampered_owner_runs_ten_checked_scans_before_d() {
    let owned = prepare_rw2(None);
    let trace = owned.trace.borrow().clone();
    assert!(trace.frozen_inputs_derived);
    assert!(trace.frozen_inputs_validated);
    assert!(owned.runs.1 == 10, "{:?}", owned.runs);
    let outcome = match &owned.result {
        PrivateI2paPrepareResultV1::Prepared(_) => "prepared".to_string(),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            format!(
                "rejected stage={:?} error={:?}",
                failure.stage, failure.error
            )
        }
    };
    // Observation only: the later D/P stages and their unchecked runs.
    println!(
        "C4S3_RW2_OWNER outcome={outcome} runs={} checked={}",
        owned.runs.0, owned.runs.1
    );
}
