//! O1 CF3/CF5: genuine textual baselines, then test-only raw omissions.
//! These controls cover source/SET classification, not returned-callable
//! transport, EntryV1 preparation, native A, C8 conformance or capacity.

use super::*;
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::source_identity::SourceRootDeclarationOriginV1;

const MAKE_ADDER: &str = include_str!("../../tests/fixtures/lir/make_adder.loom");

// Resolve by complete source-declaration authority in the acquired context.
// The expected source name comes from the pinned text; no generated or
// post-BoundGraph definition display name participates in lookup.
fn source_root(m: &MonoCatModule, source_name: &str, parameters: u16) -> DefId {
    let context = m.source_identity_context.as_ref().unwrap();
    let expected = SourceRootDeclarationOriginV1::named_root(
        context,
        context.entry_unit().clone(),
        source_name.to_owned(),
    )
    .unwrap();
    let found: Vec<_> = m
        .source_definition_origins
        .iter()
        .filter_map(|(id, origin)| {
            origin.as_ref().and_then(|origin| {
                (origin.source_declaration().canonical_bytes()
                    == expected.declaration_identity().canonical_bytes())
                .then_some(id)
            })
        })
        .collect();
    assert_eq!(found.len(), 1, "one exact source-declaration authority");
    let root = found[0];
    let origin = m.source_definition_origins[root].as_ref().unwrap();
    assert_eq!(origin.bound().logical_parameter_count(), parameters);
    assert_eq!(m.definitions[root].user_parameter_count, parameters);
    assert_ne!(m.definitions[root].kind, DefinitionKind::Closure);
    assert!(m.source_root_binders.contains_key(&root));
    assert!(m.source_definition_authority_required.contains(&root));
    root
}

fn census(m: &MonoCatModule, root: DefId) -> (usize, Vec<u16>) {
    let forms = m.source_definition_origins[root]
        .as_ref()
        .unwrap()
        .bound()
        .generated_form_census();
    (forms.let_count(), forms.lambda_parameters().to_vec())
}

fn closure_definitions(m: &MonoCatModule) -> BTreeSet<DefId> {
    m.definitions
        .iter()
        .filter_map(|(id, data)| (data.kind == DefinitionKind::Closure).then_some(id))
        .collect()
}

// Diagnostic truth vector from the six actual input populations, independently
// of Completeness.selected(). Zero-count source root metadata is not a term.
fn selection_terms(m: &MonoCatModule) -> [bool; 6] {
    let forms: Vec<_> = m
        .source_definition_origins
        .values()
        .filter_map(|origin| origin.as_ref().map(|o| o.bound().generated_form_census()))
        .collect();
    [
        !m.source_entries.is_empty(),
        !m.generated_let_bindings.is_empty(),
        !m.nested_closure_layers.is_empty(),
        forms.iter().any(|f| f.let_count() != 0),
        forms.iter().any(|f| !f.lambda_parameters().is_empty()),
        m.source_identity_context.is_some() && !closure_definitions(m).is_empty(),
    ]
}

fn factory_baseline(m: &MonoCatModule) -> DefId {
    independently_validate_module_source_authority(m).unwrap();
    let factory = source_root(m, "factory", 0);
    let main = source_root(m, "main", 0);
    assert_eq!(m.source_root_binders.len(), 2);
    assert_eq!(census(m, factory), (0, vec![1]));
    assert_eq!(census(m, main), (0, vec![]));
    assert!(m.source_entries.is_empty());
    assert!(m.generated_let_bindings.is_empty());
    assert_eq!(m.nested_closure_layers.len(), 1);
    let row = &m.nested_closure_layers[0];
    assert_eq!(row.source_owner, m.source_root_binders[&factory]);
    assert_ne!(row.source, row.source_owner);
    assert_eq!((row.lambda_ordinal, row.layer_ordinal), (0, 0));
    assert_eq!(row.realization, SourceEntryRealizationV1::CurriedStages);
    assert_eq!(row.construction, m.definitions[factory].root);
    assert!(matches!(m.graph.get_node(row.construction),
        Some(MonoCatNode::CatCurry { func, captures })
        if *func == row.helper && captures.is_empty()));
    assert_eq!(m.definitions[row.helper].user_parameter_count, 1);
    assert_eq!(closure_definitions(m), BTreeSet::from([row.helper]));
    assert_eq!(selection_terms(m), [false, false, true, false, true, true]);
    emit(
        serde_json::json!({"case":"O-CF3-BASE","stage":"RawTransportOnly",
        "source_root":format!("{factory:?}"),
        "source_provenance":format!("{:?}",m.definitions[factory].provenance),
        "source_context":format!("{:?}",m.source_identity_context),
        "nested_helper":format!("{:?}",row.helper),
        "selection_terms":selection_terms(m),"native_A":"NOTRUN","full_preparation":"NOTRUN"}),
    );
    factory
}

// These small fixed fixtures are structural trees. Bound the test-only walk so
// malformed input cannot hang a control. Definition references are not children.
fn occurrence_owners(m: &MonoCatModule, sought: MonoCatId) -> Vec<DefId> {
    let mut owners = Vec::new();
    let mut visits = 0;
    for (owner, definition) in m.definitions.iter() {
        let mut pending = vec![definition.root];
        while let Some(node) = pending.pop() {
            visits += 1;
            assert!(visits <= 4096, "bounded O1 fixture structural walk");
            if node == sought {
                owners.push(owner);
            }
            m.graph
                .get_node(node)
                .unwrap()
                .visit_children(|child| pending.push(child));
        }
    }
    owners
}

fn make_adder_baseline(m: &MonoCatModule) -> DefId {
    assert_eq!(MAKE_ADDER.len(), 117);
    independently_validate_module_source_authority(m).unwrap();
    let main = source_root(m, "main", 2);
    let apply = source_root(m, "apply", 2);
    let factory = source_root(m, "make_adder", 1);
    assert_eq!(m.source_root_binders.len(), 3);
    assert_eq!(m.source_entries.len(), 3);
    assert_eq!(census(m, main), (0, vec![]));
    assert_eq!(census(m, apply), (0, vec![]));
    assert_eq!(census(m, factory), (0, vec![1]));
    assert!(m.generated_let_bindings.is_empty());
    let mut declared_helpers = BTreeSet::new();
    for (root, parameters) in [(main, 2), (apply, 2), (factory, 1)] {
        let entry = &m.source_entries[&root];
        assert_eq!(entry.source_binder, m.source_root_binders[&root]);
        assert_eq!(entry.root, m.definitions[root].root);
        assert_eq!(entry.parameter_binders.len(), parameters);
        assert_eq!(entry.stages.len(), parameters);
        assert_eq!(entry.realization, SourceEntryRealizationV1::CurriedStages);
        let mut owner = root;
        for (ordinal, stage) in entry.stages.iter().enumerate() {
            assert_eq!(stage.construction, m.definitions[owner].root);
            assert_eq!(occurrence_owners(m, stage.construction), [owner]);
            assert_eq!(
                stage.applied_parameters.as_ref(),
                &entry.parameter_binders[..ordinal]
            );
            assert!(matches!(m.graph.get_node(stage.construction),
                Some(MonoCatNode::CatCurry { func, .. }) if *func == stage.helper));
            assert_eq!(m.definitions[stage.helper].user_parameter_count, 1);
            assert!(declared_helpers.insert(stage.helper));
            owner = stage.helper;
        }
    }
    assert_eq!(declared_helpers.len(), 5);
    let entry = &m.source_entries[&factory];
    let stage_owner = entry.stages[0].helper;
    let x = entry.parameter_binders[0];
    let construction = m.definitions[stage_owner].root;
    let Some(MonoCatNode::CatCurry { func, captures }) = m.graph.get_node(construction) else {
        panic!("the source body is a nested Curry");
    };
    let helper = *func;
    assert_eq!(captures.as_slice(), &[x]);
    assert_eq!(
        m.capture_source_authorities.get(&(construction, x)),
        Some(&CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 })
    );
    assert_eq!(occurrence_owners(m, construction), [stage_owner]);
    assert_ne!(stage_owner, factory);
    assert!(!declared_helpers.contains(&helper));
    assert_eq!(m.definitions[helper].user_parameter_count, 1);
    assert_eq!(m.nested_closure_layers.len(), 1);
    let row = &m.nested_closure_layers[0];
    assert_eq!(row.source_owner, entry.source_binder);
    assert_ne!(row.source, row.source_owner);
    assert_ne!(row.source, x);
    assert_eq!((row.lambda_ordinal, row.layer_ordinal), (0, 0));
    assert_eq!(row.realization, SourceEntryRealizationV1::CurriedStages);
    assert_eq!((row.construction, row.helper), (construction, helper));
    let mut all_classes = declared_helpers.clone();
    assert!(all_classes.insert(helper));
    assert_eq!(closure_definitions(m), all_classes);
    emit(
        serde_json::json!({"case":"O-CF5-BASE","stage":"RawTransportOnly",
        "source_root":format!("{factory:?}"),"source_binder":format!("{:?}",entry.source_binder),
        "source_provenance":format!("{:?}",m.definitions[factory].provenance),
        "source_context":format!("{:?}",m.source_identity_context),
        "physical_owner":format!("{stage_owner:?}"),"construction":format!("{construction:?}"),
        "nested_helper":format!("{helper:?}"),"capture_binder":format!("{x:?}"),
        "declared_helpers":format!("{declared_helpers:?}"),"closure_population":format!("{all_classes:?}"),
        "native_A":"NOTRUN","full_preparation":"NOTRUN"}),
    );
    factory
}

fn omit_layer(m: &mut MonoCatModule, root: DefId, coherent: bool) {
    let original = m.clone();
    assert_eq!(m.nested_closure_layers.len(), 1);
    assert_eq!(
        m.nested_closure_layers[0].source_owner,
        m.source_root_binders[&root]
    );
    m.nested_closure_layers.clear();
    if coherent {
        m.source_definition_origins[root]
            .as_mut()
            .unwrap()
            .test_remint_generated_forms(0, &[])
            .unwrap();
    }
    independently_validate_module_source_authority(m).unwrap();
    for origin in m.source_definition_origins.values().flatten() {
        origin
            .bound()
            .validate_generated_forms_observed(&mut |_, _| Ok(()))
            .unwrap();
    }
    // Undo precisely the nominated corruption and compare every module field.
    // Graph, definitions, declared stages, source roots, captures, context and
    // applications must therefore be unchanged, not merely equal in count.
    let mut restored = m.clone();
    restored.nested_closure_layers = original.nested_closure_layers.clone();
    if coherent {
        restored.source_definition_origins[root] = original.source_definition_origins[root].clone();
    }
    assert_eq!(format!("{restored:?}"), format!("{original:?}"));
    emit(
        serde_json::json!({"case":if m.source_entries.is_empty() {"O-CF3"} else {"O-CF5"},
        "coherent_remint":coherent,"selection_terms":selection_terms(m),
        "mutation_scope":"one layer and, only when coherent, its sibling census",
        "g0_seals":"valid","raw_republished":false}),
    );
}

#[test]
fn o1_cf3_factory_baseline_population() {
    on_stack(|| {
        let typed = acquire(S_FACTORY, "S-FACTORY", "O-CF3-BASE", true);
        factory_baseline(typed.module());
        assert!(observed(typed.module(), "O-CF3-BASE", "unchanged_retry").is_ok());
    });
}

#[test]
fn o1_cf3_honest_layer_omission_reaches_g1() {
    on_stack(|| {
        raw_control(
            S_FACTORY,
            "S-FACTORY",
            "O-CF3-G1",
            "delete only the nested layer",
            Expected::Refused("missing nested closure layer"),
            |m| {
                let root = factory_baseline(m);
                omit_layer(m, root, false);
                assert_eq!(selection_terms(m), [false, false, false, false, true, true]);
            },
        );
    });
}

#[test]
fn o1_cf3_source_closure_alone_selects_g3() {
    on_stack(|| {
        raw_control(
            S_FACTORY,
            "S-FACTORY",
            "O-CF3-ISOLATED",
            "delete the layer and coherently remint only its sibling census empty",
            Expected::Refused("unclassified closure definition"),
            |m| {
                let root = factory_baseline(m);
                omit_layer(m, root, true);
                assert_eq!(
                    selection_terms(m),
                    [false, false, false, false, false, true]
                );
                let mut observer = |_, _| Ok(());
                let mut meter = Meter {
                    observer: &mut observer,
                    visits: 0,
                    records: 0,
                };
                let checked = completeness::Completeness::prepare(m, &mut meter).unwrap();
                assert!(
                    checked.selected(),
                    "source Closure must prevent the empty shortcut"
                );
            },
        );
    });
}

#[test]
fn o1_cf5_make_adder_baseline_owner_chain() {
    on_stack(|| {
        let typed = acquire(MAKE_ADDER, "MA-CF5", "O-CF5-BASE", true);
        make_adder_baseline(typed.module());
        assert!(observed(typed.module(), "O-CF5-BASE", "unchanged_retry").is_ok());
    });
}

#[test]
fn o1_cf5_honest_layer_omission_reaches_g1() {
    on_stack(|| {
        raw_control(
            MAKE_ADDER,
            "MA-CF5",
            "O-CF5-G1",
            "delete only the nested layer",
            Expected::Refused("missing nested closure layer"),
            |m| {
                let root = make_adder_baseline(m);
                omit_layer(m, root, false);
                assert_eq!(selection_terms(m), [true, false, false, false, true, true]);
            },
        );
    });
}

#[test]
fn o1_cf5_coherent_omission_leaves_nested_helper_unclassified() {
    on_stack(|| {
        raw_control(
            MAKE_ADDER,
            "MA-CF5",
            "O-CF5-G3",
            "delete the layer and coherently remint only make_adder's sibling census empty",
            Expected::Refused("unclassified closure definition"),
            |m| {
                let root = make_adder_baseline(m);
                let unclassified = m.nested_closure_layers[0].helper;
                omit_layer(m, root, true);
                assert_eq!(selection_terms(m), [true, false, false, false, false, true]);
                let declared: BTreeSet<_> = m
                    .source_entries
                    .values()
                    .flat_map(|e| e.stages.iter().map(|s| s.helper))
                    .collect();
                assert_eq!(declared.len(), 5);
                assert_eq!(
                    closure_definitions(m)
                        .difference(&declared)
                        .copied()
                        .collect::<Vec<_>>(),
                    [unclassified]
                );
            },
        );
    });
}
