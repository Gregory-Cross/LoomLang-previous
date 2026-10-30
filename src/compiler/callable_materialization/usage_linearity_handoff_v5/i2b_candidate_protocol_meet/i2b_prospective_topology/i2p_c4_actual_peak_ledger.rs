// Test-only bounded source-derived peak reconstruction; this is not allocator telemetry.
// No reservation evaluator is called. Arithmetic overflow is a test failure.
// Only the two bound raw fixtures are supported; every unsupported family fails.
#[cfg(test)]
pub(super) fn c4_actual_peak_ledger_for_test(
    module: &MonoCatModule,
    f: &FrozenI2paSourceInputsV1,
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> serde_json::Value {
    use crate::pcg::mono_cat_node::MonoCatNode;
    fn shape(module: &MonoCatModule, id: SemanticObjectId) -> (usize, usize) {
        match &module.callable_signatures.objects[id] {
            SemanticObject::Callable(_) => (1, 1),
            SemanticObject::Product(xs) | SemanticObject::Sum(xs) => {
                assert!(xs.len() <= 2, "raw fixture shape arity");
                xs.iter().fold((1, 0), |(n, q), x| {
                    let (nn, qq) = shape(module, *x);
                    (n + nn, q + qq)
                })
            }
            SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => (1, 0),
        }
    }
    let s = &f.shadow;
    let b = &f.subjects;
    let c = &f.meets;
    let d = module.definitions.len();
    assert_eq!(d, 3);
    assert!(f.ordinary.invocations.is_empty());
    assert!(s.recursive_current.is_empty());
    assert!(core.direct_edges.is_empty() && core.direct_authority.is_empty());
    assert!(core.iterations.is_empty());
    assert!(module.source_entries.is_empty());
    assert!(module.source_identity_context.is_none());
    assert!(
        module
            .source_definition_origins
            .iter()
            .all(|(_, v)| v.is_none())
    );
    assert!(module.generated_let_bindings.is_empty() && module.nested_closure_layers.is_empty());
    assert!(module.source_entry_references.is_empty());
    assert!(module.source_applications.is_empty());
    assert!(module.source_tail_transfers.is_empty());
    let entry = s.initializer_entries.is_some();
    let ie = s
        .initializer_entries
        .as_ref()
        .map_or(0, |v| v.entries.len());
    assert_eq!(ie, 0, "raw fixtures have no GlobalInitializer owners");
    // Guard the complete arena, including unused nodes. These branches neither
    // manufacture origins nor expand a callable tree beyond the source shape.
    for (_, n) in module.graph.nodes.iter() {
        assert!(matches!(
            n,
            MonoCatNode::CatIdentity
                | MonoCatNode::CatUnit
                | MonoCatNode::CatFst
                | MonoCatNode::CatSnd
                | MonoCatNode::CatConstant(_)
                | MonoCatNode::CatCurry { .. }
                | MonoCatNode::CatFanout { .. }
                | MonoCatNode::CatCompose { .. }
                | MonoCatNode::CatSelect { .. }
                | MonoCatNode::CatPrimitive {
                    primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                    ..
                }
        ));
    }
    assert!(
        s.capture_contracts
            .iter()
            .all(|v| v.ordered_logical_capture_paths.is_empty())
    );
    let g = s.relations.constructions.len();
    assert_eq!(g, 2);
    let (mut t, mut q) = (1, 1);
    for (id, _) in module.callable_signatures.objects.iter() {
        let (nn, qq) = shape(module, id);
        t = t.max(nn);
        q = q.max(qq);
    }
    assert_eq!((t, q), (3, 1));
    // Raw fixture outputs can contain more product scaffolding than their
    // declared codomain. Count the actual Fanout/Compose/Select structure too.
    fn output_scaffold(module: &MonoCatModule, node: MonoCatId) -> usize {
        match &module.graph.nodes[node] {
            MonoCatNode::CatFanout { left, right } => {
                1 + output_scaffold(module, *left) + output_scaffold(module, *right)
            }
            MonoCatNode::CatCompose { outer, .. } => output_scaffold(module, *outer),
            MonoCatNode::CatSelect {
                then_branch,
                else_branch,
                ..
            } => output_scaffold(module, *then_branch).max(output_scaffold(module, *else_branch)),
            MonoCatNode::CatIdentity
            | MonoCatNode::CatUnit
            | MonoCatNode::CatFst
            | MonoCatNode::CatSnd
            | MonoCatNode::CatConstant(_)
            | MonoCatNode::CatCurry { .. }
            | MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                ..
            } => 1,
            _ => panic!("unsupported raw source scaffold"),
        }
    }
    for (node, _) in module.graph.nodes.iter() {
        t = t.max(output_scaffold(module, node));
    }
    assert!(matches!(t, 3 | 5));
    // This source walk supplies N, P and depth independently of SC/RI.
    let (mut n, mut paths, mut depth) = (0, 0, 0);
    for (_, def) in module.definitions.iter() {
        let mut todo = vec![(def.root, 0usize)];
        while let Some((node, r)) = todo.pop() {
            n += 1;
            paths += r;
            depth = depth.max(r);
            module.graph.nodes[node].visit_children(|child| todo.push((child, r + 1)));
        }
    }
    assert!(matches!((n, paths, depth), (10, 15, 3) | (15, 34, 4)));
    let u = f.traversal.invocations.len();
    let mut a_records = 1;
    let (mut a_arms, mut a_origins, mut a_open) = (0, 0, 0);
    for v in f.traversal.invocations.iter() {
        // AR-1: each retained callable-parameter leaf is its own record.
        a_records += 1 + v.open_parameters.len();
        match &v.candidates {
            OriginAwareCandidateKnowledgeV1::Open => a_open += 1,
            OriginAwareCandidateKnowledgeV1::Closed { arms } => {
                a_arms += arms.len();
                for arm in arms.iter() {
                    assert_eq!(arm.origins.len(), 1);
                    a_origins += arm.origins.len();
                    a_records += 1 + arm.origins.len();
                }
            }
        }
    }
    assert!(matches!((u, a_arms, a_open), (1, 2, 0) | (2, 1, 1)));
    let r = b.requirements.len();
    assert_eq!(r, 5);
    let b_records = 1
        + b.requirements
            .iter()
            .map(|v| 3 + v.parameter_profile.logical_parameters.len())
            .sum::<usize>()
        + b.origin_bindings.len()
        + b.projections.len()
        + b.initializer_requirements.len();
    assert_eq!(b.origin_bindings.len(), a_origins);
    assert_eq!(b.projections.len(), a_arms);
    let shadow_records_bound = 5
        + s.semantic.objects.len()
        + s.semantic.protocols.len()
        + 5 * s.owners.len()
        + 5 * g
        + s.definition_usage
            .iter()
            .map(|v| v.parameter_profile.logical_parameters.len())
            .sum::<usize>()
        + usize::from(entry)
        + ie;
    // Count the actual owned C success records, and separately bound the live
    // full clone plus contributor arrays in the constructors/validators.
    let (mut c_records, mut c_clone_envelope, mut c_extra) = (1, 1, 0);
    let mut arm_rows = Vec::new();
    let mut protocol_rows = Vec::new();
    for use_outcome in c
        .ordinary
        .iter()
        .map(|v| &v.outcome)
        .chain(c.traversal.iter().map(|v| &v.outcome))
    {
        match use_outcome {
            ProspectiveUseOutcomeV1::Open { .. } => {
                c_records += 4;
                c_clone_envelope += 4;
                c_extra = c_extra.max(1);
            }
            ProspectiveUseOutcomeV1::Closed {
                candidates,
                outcome,
                ..
            } => {
                let (mut owned, mut sum_e, mut sum_z, mut sum_l, mut max_z) = (0, 0, 0, 0, 0);
                for arm in candidates.iter() {
                    let CandidateDefinitionMeetOutcomeV1::Requirement(v) = &arm.outcome else {
                        panic!("raw fixture candidate rejection requires a different census");
                    };
                    let z = v.contributors.len();
                    let l = v.fields.parameter_profile.logical_parameters.len();
                    assert_eq!(v.subject.contributors.len(), z);
                    assert_eq!(v.candidate_origin_declarations.len(), z);
                    assert_eq!((z, l), (1, 1));
                    let e_owned = 5 + 3 * z + l;
                    let e_temp = e_owned.max(7 + 7 * z);
                    owned += e_owned;
                    sum_e += e_temp;
                    sum_z += z;
                    sum_l += l;
                    max_z = max_z.max(z);
                    arm_rows.push(serde_json::json!({"z":z,"l":l,"owned":e_owned,"temporary_envelope":e_temp}));
                }
                let a = candidates.len();
                match outcome {
                    ClosedProtocolUseMeetOutcomeV1::Requirement(v) => {
                        assert_eq!(a, 1, "mixed fixture's sole closed arm");
                        assert_eq!(v.candidate_requirements.len(), a);
                        let lp = v.fields.parameter_profile.logical_parameters.len();
                        assert_eq!(lp, 1);
                        c_records += 5 + owned + 2 + a + lp;
                        protocol_rows.push(
                            serde_json::json!({"kind":"Requirement","arms":a,"parameters":lp}),
                        );
                    }
                    ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(v) => {
                        // The two V1 profiles carry different source owner identities.
                        // Their mismatch retains another complete candidate population.
                        assert_eq!(a, 2);
                        assert_eq!(v.candidate_outcomes.as_ref(), candidates.as_ref());
                        assert_eq!(v.mismatch_facts.len(), 1);
                        let fact = &v.mismatch_facts[0];
                        assert_eq!(fact.stage, MeetMismatchStageV1::ProtocolCandidateMeet);
                        assert_eq!(fact.field, MeetMismatchFieldV1::LogicalParameterProfile);
                        assert_eq!(fact.observations.len(), a);
                        assert!(
                            fact.observations
                                .iter()
                                .all(|x| x.rule == InvocationCompatibilityRule::V1
                                    && x.compatibility.is_none()
                                    && x.lifted_candidate.is_none())
                        );
                        c_records += 5 + 2 * owned + 1 + fact.observations.len();
                        protocol_rows.push(serde_json::json!({"kind":"NoCommonProtocol",
                            "arms":a,"field":"LogicalParameterProfile","facts":1,
                            "observations":fact.observations.len(),"retained_candidate_copy":owned}));
                    }
                }
                c_clone_envelope += 5 + 2 * sum_e + (2 + sum_l + a).max(4 + 4 * sum_z);
                c_extra = c_extra.max(1 + 3 * a + 2 * max_z);
            }
        }
    }
    let c_peak = c_clone_envelope + 1 + c_extra;
    let c_validator_peak = c_peak.max(c_clone_envelope + 8 + 6 * r);
    // A: monotone source-origin lattice bounds every queued update. q>=1
    // includes the first installation of scalar/product scaffolds.
    let m = t + 2 * q * g;
    let queue = (depth + 1) * (1 + 2 * n * q * (g + 2));
    // The raw map key and its invocation record each own a complete path.
    let raw_invocations = u * (2 * depth + 4 + 2 * g);
    let raw_base =
        (2 * n + paths) + (n + paths) + (n + paths + 2 * n * m) + queue + raw_invocations + d;
    let a_peak = (raw_base + 6 * m + n + paths + 9)
        .max(5 * n + 2 * paths + 3 * (depth + 1))
        .max(raw_invocations + a_records + 6 * g + 9)
        .max(8 + 6 * d);
    let objects = module.callable_signatures.objects.len();
    let protocols = s.semantic.protocols.len();
    assert!(matches!(objects, 3 | 4));
    assert_eq!(protocols, 2);
    // Complete source shape degree<=2, plus two object links per protocol.
    let links_bound = 2 * objects + 2 * protocols;
    let entry_workspace = if entry {
        4 + 4 * objects * objects + objects * links_bound + 3 * d + objects + links_bound + 12
    } else {
        0
    };
    let b_peak = (b_records + ie + d + g + 3).max(entry_workspace);
    let predecessor = 1 + shadow_records_bound + a_records + 1 + b_records + c_records;
    let predecessor_peak = 1 + entry_workspace
        .max(a_peak)
        .max(b_peak)
        .max(c_validator_peak)
        .max(predecessor);
    let frozen_returned = predecessor + 1 + d;
    // A wrapped projection is a small borrowed/scalar pass on these fixtures;
    // the raw envelope dominates its retained replay and source key views.
    let frozen_peak = 1
        + (1 + d + shadow_records_bound + a_records + a_peak)
            .max(1 + d + shadow_records_bound + a_records + 1 + b_records + c_peak);
    let frozen_validator = a_peak
        .max(b_peak)
        .max(c_validator_peak)
        .max(shadow_records_bound + entry_workspace + 64);
    let owners = s.owners.len();
    let edges = core.candidate_edges.len();
    let opens = core.open_dependencies.len();
    let cross = core.cross_relations.len();
    let sccs = core.scc_authority.records.len();
    assert_eq!(cross, edges + opens);
    let assembly = 1 + core.occurrences.len() + edges + opens + cross;
    let lookup =
        3 * owners + s.relations.references.len() + r + g + s.capture_contracts.len() + 2 * ie;
    let assembly_peak = lookup + 1 + 2 * n + assembly + 3;
    let graph_peak = owners + 1;
    let scc = 2 + sccs + owners + edges + opens;
    let scc_peak = scc + 13 * owners + 5 * edges + opens + 2;
    let profile = if entry { 12 } else { 7 };
    let pe = profile + 1;
    let profile_peak = pe + if entry { 3 } else { 0 };
    let spec = if entry { 10 } else { 6 };
    let blockers = u + opens + r; // owning upper bound, not measured blocker count
    let blocker_peak = blockers + opens + 1;
    let j = 2 * owners
        + g
        + s.capture_contracts.len()
        + edges
        + opens
        + cross
        + blockers
        + 4
        + if entry { ie + 3 } else { 0 };
    let index_returned = j + 1;
    let index_peak = lookup + j + 2;
    let core_returned = 1 + predecessor + profile + assembly + 1 + scc;
    let native_returned = core_returned + blockers + index_returned + 4;
    let native_peak = 1 + [
        profile_peak,
        pe + assembly_peak,
        pe + assembly + graph_peak,
        pe + assembly + 1 + scc_peak,
        pe + assembly + 1 + scc + predecessor_peak,
        pe + assembly + 1 + scc + predecessor + graph_peak,
        pe + 2 * assembly + 1 + scc + predecessor + 1,
        assembly + core_returned + 1 + blocker_peak,
        assembly + core_returned + 1 + blockers + index_peak + 3,
        assembly + native_returned,
    ]
    .into_iter()
    .max()
    .unwrap();
    let copy = lookup + 1 + assembly + cross.max(opens).max(u);
    let pp = profile + spec;
    let validator_pre_peak = 1 + [
        predecessor_peak,
        predecessor + index_peak,
        predecessor + pp + 3,
        predecessor + pp + copy,
        predecessor + pp + assembly + assembly_peak,
        predecessor + pp + assembly + graph_peak,
        predecessor + pp + assembly + 1 + scc_peak,
        predecessor + pp + assembly + 1 + scc + graph_peak,
        assembly + spec + blocker_peak,
    ]
    .into_iter()
    .max()
    .unwrap();
    let residue = assembly + spec + 1;
    let validator_peak = validator_pre_peak
        .max(residue + native_peak)
        .max(residue + graph_peak.max(2 + blockers));
    let validator_returned = 2 + blockers;
    let native_projection = 1 + 2 * owners + 2 * u + edges + g + sccs;
    let native_projection_peak = native_projection + 2 * u + 2 * edges + opens + 2;
    let v4_projection = 1 + owners + 2 * u + a_arms + g + sccs + owners;
    let terminal_peak = 1 + native_projection_peak
        .max(native_projection + v4_projection + 2)
        .max(native_projection + v4_projection + 1);
    let wrapper_returned = native_returned + blockers + 4;
    let wrapper_peak = native_peak
        .max(native_returned + validator_peak)
        .max(native_returned + validator_returned + terminal_peak)
        .max(wrapper_returned);
    // Obsolete full-wrapper independent continuation is retained reservation
    // slack. The raw acquire/F/D/consume path does not execute this continuation.
    let obsolete_independent_slack = validator_peak
        .max(validator_returned + terminal_peak)
        .max(validator_returned + 1 + spec + wrapper_peak);
    let terms = [
        frozen_peak,
        frozen_returned + frozen_validator,
        frozen_returned + spec + wrapper_peak,
        frozen_returned + wrapper_returned,
        wrapper_returned + obsolete_independent_slack,
        wrapper_returned,
    ];
    serde_json::json!({
        "schema":"C4_raw_typed_source_ledger_v1",
        "units":"abstract owned records plus bounded temporary owners; not allocator bytes",
        "source":{"N":n,"P":paths,"depth":depth,"tree_nodes":t,"callable_leaves":q,"origin_universe":g},
        "retained":{"A_traversal":a_records,"A_ordinary":1,"B":b_records,"C":c_records,
            "shadow_bound":shadow_records_bound,"predecessor_bound":predecessor,"F_bound":frozen_returned},
        "C":{"arms":arm_rows,"protocol_outcomes":protocol_rows,
            "builder_peak_bound":c_peak,"validator_peak_bound":c_validator_peak},
        "D":{"owners":owners,"edges":edges,"opens":opens,"cross":cross,"sccs":sccs,
            "lookup":lookup,"assembly":assembly,"assembly_peak":assembly_peak,
            "scc":scc,"scc_peak":scc_peak,"predecessor_peak":predecessor_peak,
            "native_returned_bound":native_returned,"native_peak_bound":native_peak,
            "validator_pre_peak_bound":validator_pre_peak,"replay_residue":residue,
            "validator_peak_bound":validator_peak,"wrapper_returned_bound":wrapper_returned,
            "wrapper_peak_bound":wrapper_peak},
        "A_reconstruction_peak_bound":a_peak,"six_terms_bound":terms,
        "term5_kind":"conservative obsolete-wrapper slack, not actual execution",
        "local_max_bound":terms.into_iter().max().unwrap()
    })
}
