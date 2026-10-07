//! S4-N13-PROBE-01 (card claude-c/0018). TEST-ONLY: mounted under `cfg(test)`.
//!
//! Runs Codex D's two translated N13 alias twins (`2026-10-07-CODEX-D-N13-TWINS-R1`,
//! records `ce5ef03c…` equal and `67ad6d05…` different) through the unchanged
//! named typed-fixture constructor `semantically_typed_fixture`, and reproduces
//! the two R0 raw attempts' refusal (`ac040110…`, `18b54f31…`) as negative
//! controls. Each module is built in the R1 `CONSTRUCTION_RECIPE.md` order with
//! IDs returned by the real allocators; the record coordinates are asserted, not
//! assumed. No production code, check or stand-in type is involved.

use super::{prepare_and_commit_fixture_for_test, semantically_typed_fixture};
use crate::compiler::semantic_signature::ExistingSemanticSignatureError;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
};
use crate::pcg::ids::DefId;
use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use cranelift_entity::EntityRef;
use smallvec::smallvec;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Twin {
    Equal,
    Different,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// R1 translation: owner domain X = Product(Unit, Callable(P1)), a separate
    /// object from the root source Y = Product(Unit, Callable(P2)).
    Translated,
    /// R0 raw attempt: owner domain Callable(P1); root source Y as above.
    RawAttempt,
}

/// The raw module, before any typing or source authority. Graph roots, exports,
/// entry point and callable topology stay at their `MonoCatModule::new` defaults.
fn n13_module(twin: Twin, shape: Shape) -> (MonoCatModule, DefId) {
    let mut graph = MonoCatGraph::new();
    let snd = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
    let unit = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let root = graph.add_node(
        MonoCatNode::CatEval {
            closure: snd,
            arguments: smallvec![unit],
        },
        SourceAnchor::Synthetic,
    );
    assert_eq!([snd.index(), unit.index(), root.index()], [0, 1, 2]);
    let mut module = MonoCatModule::new(graph);
    let name = match twin {
        Twin::Equal => "n13.alias.equal.owner",
        Twin::Different => "n13.alias.different.owner",
    };
    let definition = module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    assert_eq!(definition, DefId::new(0));

    let table = &mut module.callable_signatures;
    let pure = table.pure_effects;
    let unit_object = table.objects.push(SemanticObject::Unit);
    let result = match twin {
        Twin::Equal => unit_object,
        Twin::Different => table.objects.push(SemanticObject::Bool),
    };
    let callback = move |codomain| CallableEntrySignature {
        domain: unit_object,
        codomain,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: pure,
    };
    let p1 = table.declare(callback(unit_object));
    let p2 = table.declare(callback(result));
    let p1_object = table.objects.push(SemanticObject::Callable(p1));
    let p2_object = table.objects.push(SemanticObject::Callable(p2));
    let root_source = table
        .objects
        .push(SemanticObject::Product(smallvec![unit_object, p2_object]));
    let owner_domain = match shape {
        Shape::Translated => table
            .objects
            .push(SemanticObject::Product(smallvec![unit_object, p1_object])),
        Shape::RawAttempt => p1_object,
    };
    let owner = table.declare(CallableEntrySignature {
        domain: owner_domain,
        codomain: result,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: pure,
    });
    table.by_definition[definition] = Some(owner);
    table.outputs_by_definition[definition] = Some(result);

    // The record coordinates (P1 = entry0, P2 = entry1, owner = entry2; objects
    // Unit0 [Bool1] Callable(P1) Callable(P2) Y [X]) come from the allocators.
    let offset = usize::from(twin == Twin::Different);
    assert_eq!([p1.index(), p2.index(), owner.index()], [0, 1, 2]);
    assert_eq!(
        [unit_object.index(), result.index()],
        [0, offset] // the result is Unit0, or Bool1 in the different twin
    );
    assert_eq!(
        [p1_object.index(), p2_object.index(), root_source.index()],
        [1 + offset, 2 + offset, 3 + offset]
    );
    match shape {
        Shape::Translated => assert_eq!(owner_domain.index(), 4 + offset),
        Shape::RawAttempt => assert_eq!(owner_domain, p1_object),
    }
    assert_eq!(
        table.objects.len(),
        4 + offset + usize::from(shape == Shape::Translated)
    );
    assert_eq!(table.pure_effects.index(), 0);

    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: root_source,
        target: result,
    });
    (module, definition)
}

fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => payload
            .downcast_ref::<&str>()
            .map(|text| (*text).to_string())
            .unwrap_or_else(|| "<non-string panic payload>".to_string()),
    }
}

fn assert_translated_twin_is_typed(twin: Twin) {
    let (module, _) = n13_module(twin, Shape::Translated);
    // The helper returns the typed program or panics at its fixture boundary;
    // reaching the next line is the Ok of evidence and semantic validation.
    let _typed = semantically_typed_fixture(module);
}

fn assert_raw_attempt_is_refused(twin: Twin) {
    let (module, definition) = n13_module(twin, Shape::RawAttempt);
    let payload = catch_unwind(AssertUnwindSafe(move || {
        let _ = semantically_typed_fixture(module);
    }))
    .expect_err("the R0 raw attempt must be refused at the typed-fixture boundary");
    let expected = format!(
        "I2-P-A fixture must satisfy the real semantic fixture boundary: {:?}",
        ExistingSemanticSignatureError::DefinitionConcreteSemanticMismatch {
            definition,
            position: "input",
        }
    );
    assert_eq!(panic_text(payload), expected);
}

#[test]
fn n13_translated_equal_twin_is_typed_by_the_named_constructor() {
    assert_translated_twin_is_typed(Twin::Equal);
}

#[test]
fn n13_translated_different_twin_is_typed_by_the_named_constructor() {
    assert_translated_twin_is_typed(Twin::Different);
}

#[test]
fn n13_r0_equal_raw_attempt_refuses_with_definition_input_mismatch() {
    assert_raw_attempt_is_refused(Twin::Equal);
}

#[test]
fn n13_r0_different_raw_attempt_refuses_with_definition_input_mismatch() {
    assert_raw_attempt_is_refused(Twin::Different);
}

/// Classifier, not a pass/fail claim about P: after typing succeeds, report the
/// first outcome of the unchanged prepare-and-commit path with the recipe's
/// fixture ordinal [(Def0, 1)]. Only a typing-boundary panic fails this test.
#[test]
fn n13_translated_twins_report_their_first_prepare_outcome() {
    for twin in [Twin::Equal, Twin::Different] {
        let (module, definition) = n13_module(twin, Shape::Translated);
        let outcome = catch_unwind(AssertUnwindSafe(move || {
            prepare_and_commit_fixture_for_test(module, &[(definition, 1)])
        }));
        match outcome {
            Ok(Ok(_)) => println!("N13_PREPARE twin={twin:?} outcome=prepared-and-committed"),
            Ok(Err(error)) => println!("N13_PREPARE twin={twin:?} outcome=refused error={error:?}"),
            Err(payload) => {
                let text = panic_text(payload);
                assert!(
                    !text.starts_with("I2-P-A fixture must"),
                    "{twin:?}: typing failed: {text}"
                );
                println!("N13_PREPARE twin={twin:?} outcome=panic message={text:?}");
            }
        }
    }
}
