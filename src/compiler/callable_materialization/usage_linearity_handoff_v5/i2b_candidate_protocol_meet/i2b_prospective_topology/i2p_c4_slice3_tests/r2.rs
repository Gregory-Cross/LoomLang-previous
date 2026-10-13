//! R2 follow-up to the bounded source and accounting rechecks.
use super::*;
use smallvec::smallvec;

/// Immutable input operands for the W1 paper account. There is deliberately
/// no preparation, budget observer, counter snapshot or measured prefix here.
#[test]
fn c4s3_r2_w1_input_primitives() {
    fixtures::with_stack(|| {
        let typed = fixtures::acquire_text(fixtures::W1);
        println!("C4S3_R2_W1_INPUT_BEGIN");
        println!("{:#?}", typed.module());
        println!("C4S3_R2_W1_INPUT_END");
    });
}

/// Actual-only diagnostics for the failed OOI paper prefix. These readings
/// are never used to construct an expected amount or a resource limit.
#[test]
fn c4s3_r2_ooi_prefix_diagnostic() {
    let observed = ooi_run(Mutation::C4BoundaryLog);
    println!("C4S3_R2_OOI_INPUT {:#?}", observed.before.module());
    println!("C4S3_R2_OOI_OUTCOME {}", outcome(&observed));
    for (index, (name, after, counters)) in observed.trace.borrow().boundary_log.iter().enumerate()
    {
        println!(
            "C4S3_R2_OOI_ACTUAL index={index} name={name:?} after={after} rw={}",
            window_spent(counters, C4WindowResource::ReconstructionWork)
        );
    }
}

// ---------------------------------------------------------------------------
// Card 0067: the two charge changes after these 10-05 papers, which the U03
// hold masked (PIN_JUSTIFICATIONS.md P4-P9). Both precede every window here:
// prepare_early and acquire_from_early finish before F.
// ---------------------------------------------------------------------------

use super::super::super::hmeta_wire as hw;

/// S4-HMETA-WIRE (090f876) Operation on the owning route, in route order,
/// reached past the U03 gate under the card 0067 test permit. Plain 208,
/// loom_c4_m2_link 214. The two metadata kernel calls are priced separately.
fn hmeta_route_operations() -> usize {
    let acquire = hw::LAYOUT + hw::WINDOW + hw::R_SETUP + hw::PUBLISH; // acquire_metadata
    let requery = hw::R_SETUP + hw::LAYOUT + hw::WINDOW + hw::R_RETURN + 6 * hw::EXTERNAL_CHECK;
    hw::CONTEXT // after_policy_checks
        + hw::A_INPUTS
        + acquire
        + hw::EARLY_DELTA // EarlyInputs transfer 65 + delta
        + 2 * hw::TOKEN_DELTA // CheckedEarlyCensus publication and consumption
        + hw::EXTRACT_DELTA
        + hw::ACQUIRED_DELTA
        + hw::ATTACH_DELTA // checked B12 attachment
        + hw::PREFIX // CAT prefix publication (read_unchecked)
        + (1 + 2) // CAT prefix custody (catalogue check)
        + 1 // retained prefix access
        + hw::R_INPUTS
        + requery
        + hw::TRANSFER
        + hw::RESERVATION
        + 2 // the receiver's cfg(test) term (i2p_complete_reservation.rs:840)
}

/// S4-META-01 R1: one source_shape_metadata call, Operation = 29N + 15E + 2V
/// + P + 21 (N objects, E child positions, V children with a smaller id,
/// P objects that are no valid child).
fn meta_kernel_operations((n, e, v, p): (usize, usize, usize, usize)) -> usize {
    29 * n + 15 * e + 2 * v + p + 21
}

/// The kernel operands counted from the object table, independently of the
/// kernel's own traversal.
fn meta_operands(module: &MonoCatModule) -> (usize, usize, usize, usize) {
    let objects = &module.callable_signatures.objects;
    let mut referenced = vec![false; objects.len()];
    let (mut e, mut v) = (0, 0);
    for (id, object) in objects.iter() {
        let children: &[SemanticObjectId] = match object {
            SemanticObject::Product(c) | SemanticObject::Sum(c) => &c[..],
            _ => &[],
        };
        for child in children {
            e += 1;
            if child.index() < id.index() {
                v += 1;
                referenced[child.index()] = true;
            }
        }
    }
    (objects.len(), e, v, referenced.iter().filter(|r| !**r).count())
}

/// Each subject's kernel operands (N, E, V, P) and source-catalogue paths O
/// (census_walk occurrences); `c4s3_r2_post_wire_operands_match_fixtures`
/// checks them against the fixtures.
fn post_wire_operands(subject: &str) -> ((usize, usize, usize, usize), usize) {
    match subject {
        "N5" => ((2, 0, 0, 2), 8),
        "N14" => ((2, 0, 0, 2), 26),
        "R-W2" => ((6, 7, 7, 3), 35),
        "RC" => ((5, 5, 5, 2), 6),
        "OOI" => ((3, 2, 2, 1), 3),
        "CA" => ((4, 5, 5, 2), 4),
        "W1" => ((95, 28, 28, 67), 40),
        _ => panic!("unpriced post-wire subject {subject}"),
    }
}

/// [H-META route + its two kernel calls (A and the catalogue check's R),
///  S4-EVID-01 R3 (4f2966d): +1 per path in the forward (read_unchecked) and
///  reverse (check) catalogue scans, the per-path charge 192 -> 193].
fn post_wire_stages(subject: &str) -> [usize; 2] {
    let (meta, paths) = post_wire_operands(subject);
    [hmeta_route_operations() + 2 * meta_kernel_operations(meta), 2 * paths]
}

#[test]
fn c4s3_r2_post_wire_operands_match_fixtures() {
    let check = |subject: &str, module: &MonoCatModule| {
        let (meta, paths) = post_wire_operands(subject);
        assert_eq!(meta_operands(module), meta, "{subject} kernel operands");
        assert_eq!(census_walk(module).occurrences, paths, "{subject} catalogue paths");
    };
    check("N5", &fixtures::n5().module);
    check("N14", &fixtures::n14().module);
    check("R-W2", &h5::tests::occurrence_origin_fixture(0).0);
    check("RC", &h5::tests::recursive_current_origin_fixture().0);
    check("OOI", &h5::tests::open_ordinary_indirect_origin_fixture().0);
    check("CA", &fixtures::ca(false).0);
}

/// W1's immutable producer operands, independent of any P meter reading.
/// The finite acquisition ledger and every post-acquisition term are in
/// W1_PREFIX_DERIVATION.md. The requested hit Operation 4 is excluded.
pub(super) fn w1_prefix(module: &MonoCatModule) -> usize {
    assert_eq!(module.definitions.len(), 5);
    assert_eq!(module.graph.nodes.len(), 40);
    assert_eq!(module.source_definition_authority_required.len(), 2);
    assert_eq!(module.capture_source_authorities.len(), 1);
    let bound_lengths: Vec<_> = module
        .source_definition_origins
        .iter()
        .filter_map(|(_, slot)| slot.as_ref())
        .map(|origin| {
            assert!(
                origin
                    .bound()
                    .generated_form_census()
                    .lambda_parameters()
                    .is_empty()
            );
            origin.bound().authority().canonical_bytes().len()
        })
        .collect();
    assert_eq!(bound_lengths, [434, 441]);
    let bound_bytes = bound_lengths.iter().sum::<usize>();
    let acquisition: usize = [
        23_235, 10, 2152, 2, 62, 32, 22_764, 13_231, 1, 2367, 62, 48, 22_766, 4614, 4, 51, 20,
    ]
    .into_iter()
    .sum();
    let source_issuer = 358 + 4 * bound_bytes;
    let transport = 6123 + 12 * bound_bytes;
    let stages = [
        acquisition,
        2,
        source_issuer,
        5105,
        transport + 1745,
        transport + 263,
    ];
    // Card 0067: W1's frontend-built table and paths, checked here because
    // only this function holds the module.
    assert_eq!(meta_operands(module), post_wire_operands("W1").0);
    assert_eq!(census_walk(module).occurrences, post_wire_operands("W1").1);
    let post = post_wire_stages("W1");
    let expected = stages.into_iter().sum::<usize>() + post.into_iter().sum::<usize>();
    println!(
        "C4S3_R2_PREFIX subject=W1 boundary=protocol_hit bound_lengths={bound_lengths:?} stages={stages:?} post={post:?} independent_start={expected}"
    );
    expected
}

/// Source-derived acquisition, source issuer, I1, any complete inactive A
/// stage, and the reached active A prefix. WORK_PREFIX_DERIVATION.md gives
/// every term; the window trace supplies only the actual side of the check.
fn fixture_i1_work(subject: &str) -> usize {
    let components = match subject {
        "N5" => [2, 31, 376, 440, 49, 18, 3, 40, 3],
        "N14" => [2, 22, 1174, 1356, 97, 52, 3, 66, 3],
        "R-W2" => [2, 69, 1525, 1642, 54, 21, 3, 50, 3],
        "RC" => [2, 59, 292, 356, 49, 18, 3, 46, 3],
        "OOI" => [2, 41, 148, 153, 30, 1, 3, 28, 3],
        "CA" => [2, 52, 209, 273, 49, 11, 3, 42, 3],
        _ => panic!("unpriced I1 subject {subject}"),
    };
    components.into_iter().sum()
}

pub(super) fn a_prefix(subject: &str, boundary: &str) -> usize {
    let i1 = fixture_i1_work(subject);
    let (stages, prior_request): ([usize; 5], usize) = match (subject, boundary) {
        ("R-W2", "c4 site rule") => ([41_041, 7, i1, 0, 1547], 0),
        ("R-W2", "c4 relation search") => ([41_041, 7, i1, 0, 1547], 40),
        ("RC", "c4 current site") => ([17_216, 5, i1, 0, 261], 0),
        ("RC", "c4 recursive search") => ([17_216, 5, i1, 0, 261], 40),
        ("OOI", "c4 protocol base") => ([10_537, 5, i1, 168, 170], 0),
        ("OOI", "c4 protocol probe") => ([10_537, 5, i1, 168, 170], 16),
        ("OOI", "c4 protocol node") => ([10_537, 5, i1, 168, 170], 17),
        // The inactive Identity helper skips root initialization (A:1521).
        ("CA", "c4 protocol construction") => ([14_109, 5, i1, 219, 238], 0),
        _ => panic!("unpriced A boundary {subject}/{boundary}"),
    };
    let post = post_wire_stages(subject);
    let expected =
        stages.into_iter().sum::<usize>() + post.into_iter().sum::<usize>() + prior_request;
    println!(
        "C4S3_R2_PREFIX subject={subject} boundary={boundary:?} stages={stages:?} post={post:?} prior_request={prior_request} independent_start={expected}"
    );
    expected
}

/// Independent source-priced helper prefixes. Byte lengths come from the
/// bound predecessor I1 products, not this run's counter snapshots.
/// Acquisition and BB have no canonical-byte debits on these two shapes;
/// their scalar work is included in the separate work-coordinate sheet.
pub(super) fn helper_prefix(name: &str, row: &str) -> usize {
    if matches!(row, "X21" | "X9-Op4") {
        // Source-priced acquisition; issuer; I1; AT; AO; BB; B pre-helper.
        // Each checked full scan costs 8+11D+40O+sum(child_count^2).
        let stages = match name {
            "N5" => [19_090, 5, fixture_i1_work(name), 387, 387, 22, 109],
            "N14" => [52_495, 5, fixture_i1_work(name), 1161, 1161, 26, 245],
            _ => panic!("unpriced helper source {name}"),
        };
        let post = post_wire_stages(name);
        let expected = stages.into_iter().sum::<usize>()
            + post.into_iter().sum::<usize>()
            + usize::from(row == "X9-Op4");
        println!(
            "C4S3_R2_PREFIX subject={name} row={row} stages={stages:?} post={post:?} independent_start={expected}"
        );
        return expected;
    }
    let stages: [usize; 9] = match (name, row) {
        ("N5", "X19") => [115, 876, 787, 3709, 3158, 2320, 8743, 156, 29908],
        ("N5", "X20") => [205, 1266, 1491, 7034, 4935, 4243, 17419, 188, 40471],
        ("N14", "X19") => [115, 481, 1909, 9804, 6597, 7056, 19673, 156, 77832],
        ("N14", "X20") => [205, 682, 3599, 18915, 9609, 12921, 39383, 188, 103165],
        _ => panic!("unpriced helper boundary {name}/{row}"),
    };
    let expected = stages.into_iter().sum();
    println!(
        "C4S3_R2_PREFIX subject={name} row={row} stages={stages:?} independent_start={expected}"
    );
    expected
}

/// A raw, pre-sealing extension of ST: use its exact static callable once
/// through VectorMap and once through ordinary Eval. No sealed owner is
/// changed, no candidate population is forged, and the V4 bootstrap is fresh.
fn positive_both() -> (MonoCatModule, Vec<(DefId, u32)>) {
    let (mut module, owner, _) = h5::tests::static_reference_origin_fixture();
    let previous = module.definitions[owner].root;
    let MonoCatNode::CatCompose { inner, .. } = module.graph.nodes[previous] else {
        panic!("ST owner root");
    };
    let MonoCatNode::CatFanout {
        left: closure,
        right: argument,
    } = module.graph.nodes[inner]
    else {
        panic!("ST callback pair");
    };
    let protocol = module.callable_signatures.by_definition[owner].unwrap();
    let signature = module.callable_signatures.semantic(protocol).unwrap();
    let scalar = crate::pcg::callable_signature::SemanticMorphismSignature {
        source: signature.domain,
        target: signature.codomain,
    };
    let eval = module.graph.add_node(
        MonoCatNode::CatEval {
            closure,
            arguments: smallvec![argument],
        },
        SourceAnchor::Synthetic,
    );
    module.graph.application_argument_counts[eval] = Some(1);
    module.node_semantic_signatures[eval] = Some(scalar.clone());
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: eval,
            inner: previous,
        },
        SourceAnchor::Synthetic,
    );
    module.node_semantic_signatures[root] = Some(scalar);
    module.definitions[owner].root = root;
    module.callable_topology = None;
    module.callable_topology = Some(build_topology(&module).expect("ST_TO fresh bootstrap"));
    assert_eq!(census_walk(&module), totals([10, 16, 3, 0, 0, 0, 0]));
    assert_eq!(expected_uses(&module, true), vec![(owner, vec![1, 0])]);
    assert_eq!(expected_uses(&module, false), vec![(owner, vec![0])]);
    let ordinals = fixtures::source_ordinals(&module);
    (module, ordinals)
}

fn positive_both_run(mutation: Mutation) -> Owned {
    let (module, ordinals) = positive_both();
    prepare_owned(module, ordinals, mutation, None)
}

/// Full, independently enumerated operands in INTERVAL_DERIVATION.md.
/// No current trace, evaluator result or previously observed total supplies
/// any operand. Original and fresh V4 populations are counted separately.
fn independent_interval(positive: bool) -> usize {
    let (source, original, fresh, fixture, b12, f, f_peak, f_validate, w, w_peak, independent) =
        if positive {
            // Two definitions, eight arena nodes, four populated signatures.
            let source = 2 + 8 + 3 + 2 + 1 + 4 + 2 + 2;
            let v4 = 2 + 2 + 2 + 2 + 1 + 1 + 2 + 1 + 2 + 2 + 2 + 12 + 16;
            (
                source,
                v4,
                v4,
                2,
                5 * 2 + 1,
                2806,
                5707,
                5020,
                2886,
                7944,
                7961,
            )
        } else {
            // One definition; Identity + Select + seventy Compose nodes.
            let source = 1 + 72 + 2 + 1 + 1 + 1 + 1;
            let v4 = 2 + 1 + 1 + 1 + 1 + 1 + 73 + 5183;
            (source, v4, v4, 1, 0, 27, 1406, 1387, 57, 1463, 1473)
        };
    let resident = source + original + fresh + 16 + fixture + b12 + 1;
    let windows = [
        f_peak,
        f + f_validate,
        f + 6 + w_peak,
        f + w,
        w + independent,
        w,
    ];
    let expected = resident + windows.into_iter().max().unwrap();
    assert_eq!(expected, if positive { 10_995 } else { 12_153 });
    println!(
        "C4S3_R2_INTERVAL subject={} source={source} original={original} fresh={fresh} b12={b12} resident={resident} windows={windows:?} expected={expected}",
        if positive { "ST_TO" } else { "N8" }
    );
    expected
}

fn interval_control(positive: bool) {
    let expected = independent_interval(positive);
    let run = |mutation| {
        if positive {
            positive_both_run(mutation)
        } else {
            n8_run(mutation)
        }
    };
    let baseline = run(Mutation::None);
    assert_eq!(outcome(&baseline), "prepared");
    assert_eq!(baseline.trace.borrow().computed, Some(expected));
    let exact = run(Mutation::C4FullLimit {
        expected,
        limit: expected,
    });
    assert_eq!(outcome(&exact), "prepared");
    assert_eq!(
        (exact.runs, &exact.events),
        (baseline.runs, &baseline.events)
    );
    assert!(exact.trace.borrow().protected_entered && exact.trace.borrow().frozen_inputs_derived);
    let short = run(Mutation::C4FullLimit {
        expected,
        limit: expected - 1,
    });
    let (error, trace, runs) = rejected(short);
    assert_eq!(
        error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "C4 R_pre owning control",
            limit: expected - 1,
        }
    );
    assert_eq!(trace.computed, Some(expected));
    assert_eq!(runs, (0, 0));
    assert!(!trace.protected_entered && !trace.frozen_inputs_derived);
}

#[test]
fn c4s3_r2_x18_n8_independent_full_interval() {
    interval_control(false);
}

#[test]
fn c4s3_r2_x18_positive_traversal_and_ordinary_independent_interval() {
    // Independent native populations establish that this is a both-positive
    // source, separately from its reservation and owning exact/short results.
    let (module, ordinals) = positive_both();
    let sources = h5::tests::sources(&module, &ordinals);
    let checked = census_walk(&module);
    let product = native_route(&module, &sources, Some(&checked)).unwrap();
    assert_eq!(product.traversal.invocations.len(), 1);
    assert_eq!(product.ordinary.invocations.len(), 1);
    interval_control(true);
}

/// SOURCE: unchanged `bound_iterate_source` has eight nodes: an Eval of an
/// opaque callable plus its argument, then an Iterate whose step is a Compose
/// of checked-negation and Inr. Its enclosing Compose gives depths
/// 0, 1, 1, 2, 2, 2, 3, 3 (sum 14). There are no constructors, captures,
/// static references or CurrentClosure nodes. These facts precede AO.
pub(super) fn explicit_bound_sheet(
    input: &MonoCatModule,
    ordinals: &[(DefId, u32)],
    entry_v1: bool,
) {
    assert!(!entry_v1, "retain the selected Baseline entrance");
    let mode = EntryDerivationModeV1::Baseline;
    let mut absent = input.clone();
    absent.callable_topology = None;
    let mut present = absent.clone();
    present.callable_topology = Some(build_topology(&present).expect("unchanged bootstrap"));
    let sources = h5::tests::sources(&absent, ordinals);
    assert_eq!(absent.definitions.len(), 1);
    assert_eq!(absent.graph.nodes.len(), 8);
    let owner = absent.definitions.keys().next().unwrap();
    let expected = totals([8, 14, 3, 0, 1, 0, 0]);
    assert_eq!(census_walk(&absent), expected);
    assert!(source_relation_sheet(&absent).is_empty());
    assert!(recursive_helpers(&absent).is_empty());
    assert!(reference_sheet(&absent, &[], false).is_empty());
    assert!(reference_sheet(&absent, &[], true).is_empty());
    let et = expected_uses(&absent, true);
    let eo = expected_uses(&absent, false);
    assert!(et.is_empty());
    // MonoCat's Compose visits outer first; the Eval is its inner child.
    assert_eq!(eo, vec![(owner, vec![1])]);
    assert_eq!(per_owner(&absent, &et), BTreeMap::from([(owner, 0)]));
    assert_eq!(per_owner(&absent, &eo), BTreeMap::from([(owner, 1)]));
    let zero_use: Vec<_> = absent
        .definitions
        .keys()
        .filter(|id| !et.iter().chain(eo.iter()).any(|(owner, _)| owner == id))
        .collect();
    assert!(zero_use.is_empty());
    println!(
        "C4S3_R2_EXPLICIT_SOURCE totals={expected:?} constructions=0 captures=0 helpers=0 references=0 E_T={:?} E_O={:?} zero_use={zero_use:?}",
        per_owner(&absent, &et),
        per_owner(&absent, &eo)
    );

    let off = AuthorityObservationV1::disabled();
    let mut reference: Option<h5::ShadowCallableUsageAuthorityV1> = None;
    let mut by_order = [None, None];
    let mut traversal_reference = None;
    for (bootstrap, module) in [("NONE", &absent), ("PRESENT", &present)] {
        for (order_index, (direction, order)) in [
            ("FORWARD", h5::TraversalOrder::Forward),
            ("REVERSE", h5::TraversalOrder::Reverse),
        ]
        .into_iter()
        .enumerate()
        {
            let shadow = h5::derive_shadow_with_order_totals_observed(
                module,
                &sources,
                h5::I1Limits::default(),
                order,
                mode,
                Some(&expected),
                &off,
            )
            .expect("unchanged I1 prefix");
            assert!(shadow_relation_sheet(&shadow).is_empty());
            assert!(shadow.capture_contracts.is_empty());
            assert!(shadow.recursive_current.is_empty());
            // Complete I1, including readiness, is equal across bootstrap
            // states at each fixed order. Its traversal-stack peak can vary
            // with order; that is not semantic authority or A's result.
            if let Some(prior) = &by_order[order_index] {
                assert_eq!(&shadow, prior);
            } else {
                by_order[order_index] = Some(shadow.clone());
            }
            if let Some(prior) = &reference {
                let h5::ShadowCallableUsageAuthorityV1 {
                    semantic,
                    owners,
                    relations,
                    definition_usage,
                    capture_contracts,
                    recursive_current,
                    ordinary_rule,
                    initializer_entries,
                    root,
                    readiness,
                } = &shadow;
                assert_eq!(semantic, &prior.semantic);
                assert_eq!(owners, &prior.owners);
                assert_eq!(relations, &prior.relations);
                assert_eq!(definition_usage, &prior.definition_usage);
                assert_eq!(capture_contracts, &prior.capture_contracts);
                assert_eq!(recursive_current, &prior.recursive_current);
                assert_eq!(ordinary_rule, &prior.ordinary_rule);
                assert_eq!(initializer_entries, &prior.initializer_entries);
                assert_eq!(root, &prior.root);
                println!(
                    "C4S3_R2_EXPLICIT_I1_READINESS bootstrap={bootstrap} order={direction} value={readiness:?}"
                );
            } else {
                println!(
                    "C4S3_R2_EXPLICIT_I1_READINESS bootstrap={bootstrap} order={direction} value={:?}",
                    shadow.readiness
                );
                reference = Some(shadow.clone());
            }
            let (traversal, ordinary) =
                origin::c4_r2_native_origin_pair_for_test(module, &shadow, order, &expected);
            let traversal = traversal.expect("unchanged AT succeeds");
            assert!(traversal.invocations.is_empty());
            if let Some(prior) = &traversal_reference {
                assert_eq!(&traversal, prior);
            } else {
                traversal_reference = Some(traversal.clone());
            }
            assert_eq!(ordinary, Err(I2bOriginError::CandidateFlowShapeMismatch));
            println!(
                "C4S3_R2_EXPLICIT_A bootstrap={bootstrap} order={direction} AT=OK_EMPTY AO=CandidateFlowShapeMismatch B=UNREACHED C=UNREACHED"
            );
        }
    }
}
