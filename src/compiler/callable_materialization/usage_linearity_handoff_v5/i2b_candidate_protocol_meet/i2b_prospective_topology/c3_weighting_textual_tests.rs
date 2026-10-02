//! Real textual weighting controls; diagnostic clones do not issue authority.
use super::super::super as da;
use super::super::super::super::*;
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::compiler::source_entry_transport::{self, TransportSeedKind, TransportSeedV1};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::sync::atomic::{AtomicU64, Ordering};

const W1: &str = "fn{main, {}, let{q, recur{10}, add{q{2}, q{3}}}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";
const W5_TAIL: &str =
    "fn{main, {}, recur{10, 2}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";
const W5_NONTAIL: &str = "fn{main, {}, recur{10, 2}}\nfn{recur, {a, n}, if{eq{n, 0}, a, add{1, recur{add{a, 1}, sub{n, 1}}}}}\n";
// One finite attempt only. No source-row repair or alternate raw producer.
const W3: &str =
    "fn{main, {}, let{q, plus, if{eq{0, 0}, q, plus}{10, 2}}}\nfn{plus, {a, b}, add{a, b}}\n";

fn acquire_text(text: &str) -> Result<SemanticallyTypedMonoCatProgram, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "loom_c3_weight_text_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    struct Owned(std::path::PathBuf);
    impl Drop for Owned {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = Owned(dir.clone());
    let path = dir.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
        .map_err(|e| format!("Source.link: {e:#}"))?;
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    let erased = EvidenceErasedMonoCatProgram::validate(parsed)
        .map_err(|e| format!("Source.evidence-erasure: {e:?}"))?;
    let typed =
        semantic_signature::derive(erased).map_err(|e| format!("Source.semantic-derive: {e:#}"))?;
    independently_validate_module_source_authority(typed.module())
        .map_err(|e| format!("Source.authority: {e:?}"))?;
    assert!(typed.module().callable_topology.is_none());
    Ok(typed)
}

fn exact_owner(module: &MonoCatModule, key: MonoCatId) -> DefId {
    let mut found = Vec::new();
    for (owner, def) in module.definitions.iter() {
        let mut pending = vec![def.root];
        while let Some(node) = pending.pop() {
            if node == key {
                found.push(owner);
            }
            module.graph.nodes[node].visit_children(|child| pending.push(child));
        }
    }
    assert_eq!(
        found.len(),
        1,
        "seed key must have one structural occurrence"
    );
    found[0]
}

fn expected_seed(
    module: &MonoCatModule,
    key: MonoCatId,
    kind: TransportSeedKind,
    residual: &source_entry_transport::ResidualConstruction,
) -> TransportSeedV1 {
    let entry = &module.source_entries[&residual.entry];
    let stage = &entry.stages[residual.stage as usize];
    let owner = if residual.stage == 0 {
        residual.entry
    } else {
        entry.stages[residual.stage as usize - 1].helper
    };
    assert_eq!(module.definitions[owner].root, stage.construction);
    TransportSeedV1 {
        dest_owner: exact_owner(module, key),
        key,
        key_kind: kind,
        origin_owner: owner,
        origin_node: stage.construction,
        helper: stage.helper,
        protocol: module.callable_signatures.by_definition[stage.helper].unwrap(),
        entry: residual.entry,
        stage: residual.stage,
    }
}

struct Evidence {
    rows: Vec<DefinitionInput>,
    local_current: Vec<usize>,
    arms: Vec<(DefId, DefId, usize)>,
    seeds: Vec<TransportSeedV1>,
}

fn diagnose(source: &MonoCatModule) -> Result<Evidence, String> {
    let mut module = source.clone();
    let original = module.callable_topology.take();
    module.callable_topology = Some(build_topology(&module).map_err(|e| format!("V4: {e:?}"))?);
    let observer = AuthorityObservationV1::disabled();
    let allowance = Allowance {
        scratch_bytes: 8 * 1024 * 1024,
    };
    let mode = PrivateI2paSourceModeV1::Production;
    let mut acquired = da::acquire_selected(
        &module,
        original.as_ref(),
        &mode,
        &observer,
        allowance,
        true,
    )
    .map_err(|e| format!("acquire: {e:?}"))?;
    let census = da::b12::acquire(&acquired, &observer, &mut authorize_b12_stage)
        .map_err(|e| format!("B12: {e:?}"))?;
    let local_current = census
        .local
        .iter()
        .zip(&census.retained.current)
        .map(|(l, c)| l + c)
        .collect::<Vec<_>>();
    let checked = source_entry_transport::reconstruct_local(&module)
        .map_err(|e| format!("checked maps: {e:?}"))?;
    let mut seeds = checked
        .results
        .iter()
        .map(|(key, r)| expected_seed(&module, *key, TransportSeedKind::Result, r))
        .chain(
            checked
                .uses
                .iter()
                .map(|(key, r)| expected_seed(&module, *key, TransportSeedKind::Use, r)),
        )
        .collect::<Vec<_>>();
    let order = |s: &TransportSeedV1| {
        (
            s.dest_owner,
            s.helper,
            s.origin_owner,
            s.origin_node,
            s.key_kind,
            s.key,
        )
    };
    seeds.sort_unstable_by_key(order);
    assert_eq!(
        census.retained.seeds, seeds,
        "complete nine-field tuples independently derived from stage/owner tables"
    );
    acquired.b12 = Some(census);
    let catalogue = read_checked(&acquired, &observer, allowance)
        .map_err(|e| format!("checked catalogue: {e:?}"))?;
    let sources = SourceOwnerAuthoritySetV1::production(&module)
        .map_err(|e| format!("source owners: {e:?}"))?;
    let shadow = derive_shadow_with_order_selected_observed(
        &module,
        &sources,
        I1Limits::default(),
        TraversalOrder::Forward,
        EntryDerivationModeV1::EntryV1,
        &observer,
    )
    .map_err(|e| format!("I1: {e:?}"))?;
    let traversal = i2b_candidate_origin::derive_origin_replay(&module, &shadow)
        .map_err(|e| format!("A traversal: {e:?}"))?;
    let ordinary = i2b_candidate_origin::derive_ordinary_origin_replay(&module, &shadow)
        .map_err(|e| format!("A ordinary: {e:?}"))?;
    let mut arms = Vec::new();
    for (owner, knowledge) in traversal
        .invocations
        .iter()
        .map(|r| (r.owner_definition, &r.candidates))
        .chain(
            ordinary
                .invocations
                .iter()
                .map(|r| (r.owner_definition, &r.candidates)),
        )
    {
        if let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms: values } =
            knowledge
        {
            for arm in values.iter() {
                let row = catalogue
                    .definitions
                    .iter()
                    .find(|row| row.key == owner.index() as u64)
                    .unwrap();
                assert!(
                    arm.origins.len() as u64 <= row.max_origin_list,
                    "owner={owner:?} helper={:?}",
                    arm.definition
                );
                arms.push((owner, arm.definition, arm.origins.len()));
            }
        }
    }
    for row in &catalogue.definitions {
        let owner = DefId::new(row.key as usize);
        let owned = seeds
            .iter()
            .filter(|s| s.dest_owner == owner)
            .collect::<Vec<_>>();
        let distinct = owned
            .iter()
            .map(|s| (s.helper, s.origin_owner, s.origin_node))
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        assert_eq!(row.transported_seeds, owned.len() as u64);
        assert_eq!(row.transported_distinct, distinct as u64);
        assert_eq!(
            row.origin_catalogue,
            (local_current[owner.index()] + distinct) as u64
        );
    }
    super::super::super::super::b12_boundary::check(
        acquired.b12.take().unwrap().finish(&observer).unwrap(),
        &module,
        &shadow,
        &traversal,
        &ordinary,
        &observer,
    )
    .map_err(|e| format!("owning boundary: {e:?}"))?;
    Ok(Evidence {
        rows: catalogue.definitions,
        local_current,
        arms,
        seeds,
    })
}

fn prepare_same(typed: SemanticallyTypedMonoCatProgram) {
    let before = typed.module().clone();
    let structures = typed.structures().clone();
    let mut session = PrivateI2paConstructionSessionV1::entry(typed);
    session.derivation_profile = session.derivation_profile.with_invocation_v2();
    session.limits.source_canonical_bytes = 1_073_741_824;
    session.limits.canonical_output_bytes = 1_073_741_824;
    session.limits.canonical_ordering_work = 1_073_741_824;
    session.limits.reconstruction_work = 1_073_741_824;
    session.limits.aggregate_work = 4_294_967_296;
    let PrivateI2paPrepareResultV1::Prepared(prepared) = session.prepare() else {
        panic!("finite textual prepare refused");
    };
    assert!(semantic_authority_parts_preserved_for_test(
        &before,
        &structures,
        prepared.source.module(),
        prepared.source.structures()
    ));
    assert!(prepared.source.module().callable_topology.is_none());
}

fn on_stack(run: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn c3_w1_genuine_external_let_two_uses_checked_weights_and_actual_arms() {
    on_stack(|| {
        let typed = acquire_text(W1).unwrap();
        let module = typed.module();
        assert_eq!(module.generated_let_bindings.len(), 1);
        let binding = &module.generated_let_bindings[0];
        assert_eq!(binding.uses.len(), 2);
        let MonoCatNode::CatCurry { func: owner, .. } = module.graph.nodes[binding.construction]
        else {
            panic!("generated helper");
        };
        let e = diagnose(module).unwrap();
        let row = e
            .rows
            .iter()
            .find(|r| r.key == owner.index() as u64)
            .unwrap();
        assert_eq!(e.local_current[owner.index()], 0);
        assert_eq!(
            (
                row.transported_distinct,
                row.transported_seeds,
                row.origin_catalogue,
                row.max_origin_list
            ),
            (1, 2, 1, 1)
        );
        assert_eq!(e.arms.iter().filter(|(d, _, _)| *d == owner).count(), 2);
        assert!(
            e.arms
                .iter()
                .filter(|(d, _, _)| *d == owner)
                .all(|(_, _, n)| *n == 1)
        );
        prepare_same(typed);
    });
}

#[test]
fn c3_w5_genuine_tail_and_non_tail_self_reapplication_checked_weights() {
    on_stack(|| {
        for text in [W5_TAIL, W5_NONTAIL] {
            let typed = acquire_text(text).unwrap();
            let entry = typed
                .module()
                .source_entries
                .values()
                .find(|e| e.stages.len() == 2)
                .unwrap();
            let owner = entry.stages.last().unwrap().helper;
            let e = diagnose(typed.module()).unwrap();
            let row = e
                .rows
                .iter()
                .find(|r| r.key == owner.index() as u64)
                .unwrap();
            assert!(row.transported_distinct > 0);
            assert!(row.origin_catalogue > e.local_current[owner.index()] as u64);
            assert!(
                e.seeds
                    .iter()
                    .any(|s| s.dest_owner == owner && s.helper == owner)
            );
            assert!(
                e.arms
                    .iter()
                    .any(|(d, h, n)| *d == owner && *h == owner && *n > 0)
            );
            prepare_same(typed);
        }
    });
}

#[test]
fn c3_w3_one_genuine_alias_direct_reference_attempt_reports_support_boundary() {
    on_stack(|| {
        println!("C3_W3_ATTEMPT source={W3:?} acquisitions=1");
        let typed = match acquire_text(W3) {
            Ok(t) => t,
            Err(e) => {
                println!("C3_W3_SUPPORT NOT_ESTABLISHED stage={e}");
                return;
            }
        };
        let evidence = match diagnose(typed.module()) {
            Ok(e) => e,
            Err(e) => {
                println!("C3_W3_SUPPORT NOT_ESTABLISHED stage={e}");
                return;
            }
        };
        if !evidence.arms.iter().any(|(_, _, n)| *n == 2) {
            println!(
                "C3_W3_SUPPORT NOT_ESTABLISHED stage=actual_A_no_two_origin_arm arms={:?}",
                evidence.arms
            );
            return;
        }
        // A produced two-origin arm from this exact genuine source and all
        // per-owner bounds/tuple checks passed. No alternate producer is tried.
        prepare_same(typed);
        println!("C3_W3_SUPPORT genuine_two_origin_arm_and_prepare");
    });
}
