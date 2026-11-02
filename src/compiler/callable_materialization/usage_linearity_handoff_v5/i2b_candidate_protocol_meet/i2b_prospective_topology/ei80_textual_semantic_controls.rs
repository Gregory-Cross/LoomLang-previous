//! Genuine textual scalar, whole-product, and zero-actual application controls.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::{semantic_signature, source_entry_transport};
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_entry::SourceApplicationV1;
use std::sync::atomic::{AtomicU64, Ordering};

const RECUR: &str = "fn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";

fn text_with_main(body: &str) -> String {
    format!("fn{{main, {{}}, {body}}}\n{RECUR}")
}

fn acquire_text(label: &str, text: &str) -> MonomorphizedMonoCatProgram {
    static NEXT_CONTROL: AtomicU64 = AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "loom_ei80_semantic_control_{}_{}",
        std::process::id(),
        NEXT_CONTROL.fetch_add(1, Ordering::Relaxed),
    ));
    std::fs::create_dir(&directory).expect("control must own a newly created directory");
    let _owned = super::OwnedText(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    let program = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context())
        .unwrap_or_else(|error| {
            panic!("{label}: source/link failure is not a semantic negative: {error:#}")
        });
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    assert_source_context(program.module()).unwrap();
    assert!(program.module().callable_topology.is_none());
    program
}

fn derive_text(
    label: &str,
    source: MonomorphizedMonoCatProgram,
) -> SemanticallyTypedMonoCatProgram {
    let erased = EvidenceErasedMonoCatProgram::validate(source)
        .unwrap_or_else(|error| panic!("{label}: evidence erasure: {error:?}"));
    semantic_signature::derive(erased)
        .unwrap_or_else(|error| panic!("{label}: expected genuine semantic success: {error:#}"))
}

fn assert_unification_rejection(source: MonomorphizedMonoCatProgram, expected_root_cause: &str) {
    let erased = EvidenceErasedMonoCatProgram::validate(source)
        .expect("negative must reach the semantic derivation boundary");
    let error = match semantic_signature::derive(erased) {
        Ok(_) => panic!("invalid scalar application unexpectedly became semantically typed"),
        Err(error) => error,
    };
    // TypeSolver::unify owns this exact concrete mismatch. Parser, linker,
    // arity, source transport, unconstrained-type and generic errors do not pass.
    assert_eq!(
        error.root_cause().to_string(),
        expected_root_cause,
        "{error:#}"
    );
    assert!(
        error
            .chain()
            .any(|cause| cause.to_string() == "while deriving definition 'main'"),
        "mismatch must arise while deriving the owned main expression: {error:#}"
    );
    // Semantic definition contexts are chain links (C469-F02): look through
    // every link, as anyhow's downcast looked through its context layers.
    assert!(
        error
            .chain()
            .find_map(|cause| cause.downcast_ref::<source_entry_transport::TransportError>())
            .is_none()
    );
}

fn definition(module: &MonoCatModule, name: &str) -> DefId {
    let matches: Vec<_> = module
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == name).then_some(id))
        .collect();
    assert_eq!(matches.len(), 1, "fixture declaration {name}");
    matches[0]
}

fn direct_main_application<'a>(
    module: &'a MonoCatModule,
    target: &str,
) -> &'a SourceApplicationV1<MonoCatId> {
    let main = definition(module, "main");
    let declared = definition(module, target);
    let main_binder = module.source_root_binders[&main];
    let applications: Vec<_> = module
        .source_applications
        .iter()
        .filter(|row| {
            row.source_owner == main_binder
                && module.source_entry_references.get(&row.reference) == Some(&declared)
        })
        .collect();
    assert_eq!(
        applications.len(),
        1,
        "one direct declaration application in main"
    );
    let row = applications[0];
    assert_eq!(
        module.static_definition_targets[row.reference],
        Some(declared)
    );
    assert!(matches!(
        module.graph.nodes[row.reference],
        MonoCatNode::CatConstant(_)
    ));
    row
}

fn assert_literal(module: &MonoCatModule, node: MonoCatId, expected: &str) {
    assert!(
        matches!(&module.graph.nodes[node], MonoCatNode::CatConstant(value) if value == expected)
    );
}

fn assert_one_whole_argument(
    module: &MonoCatModule,
    row: &SourceApplicationV1<MonoCatId>,
) -> MonoCatId {
    assert_eq!(row.actuals.len(), 1);
    assert_eq!(row.stage_calls.len(), 1);
    let call = row.stage_calls[0];
    let MonoCatNode::CatEval { closure, arguments } = &module.graph.nodes[call] else {
        panic!("one source actual must produce exactly one unary stage call");
    };
    assert_eq!(*closure, row.reference);
    assert_eq!(arguments.as_slice(), row.actuals.as_ref());
    assert_eq!(module.graph.application_argument_counts[call], Some(1));
    call
}

fn assert_main_i64(module: &MonoCatModule) {
    let main = definition(module, "main");
    let result = module.callable_signatures.outputs_by_definition[main].unwrap();
    assert_eq!(
        module.callable_signatures.objects[result],
        SemanticObject::I64
    );
}

fn ei80_textual_proper_prefix_is_callable_and_rejects_i64_arithmetic_body() {
    let source = acquire_text("prefix-used-as-I64", &text_with_main("add{recur{10}, 1}"));
    let module = source.module();
    let declared = definition(module, "recur");
    assert_eq!(module.source_entries[&declared].stages.len(), 2);
    let row = direct_main_application(module, "recur");
    let prefix_call = assert_one_whole_argument(module, row);
    assert_literal(module, row.actuals[0], "10");
    assert_ne!(prefix_call, row.reference);
    let main = definition(module, "main");
    let MonoCatNode::CatCompose { outer, inner } =
        &module.graph.nodes[module.definitions[main].root]
    else {
        panic!("main must apply its arithmetic primitive to the actual residual operand");
    };
    assert!(matches!(
        module.graph.nodes[*outer],
        MonoCatNode::CatPrimitive {
            primitive: crate::pcg::primitive::PrimitiveId::I64AddChecked,
            arity: 2,
        }
    ));
    let MonoCatNode::CatFanout { left, right } = &module.graph.nodes[*inner] else {
        panic!("arithmetic operands must preserve their complete source expressions");
    };
    assert_eq!(*left, prefix_call);
    assert_literal(module, *right, "1");
    assert_unification_rejection(
        source,
        "incompatible semantic types: Callable { domain: I64, codomain: I64 } and I64",
    );

    let control = acquire_text(
        "prefix-constructed-and-invoked",
        &text_with_main("let{q, recur{10}, q{2}}"),
    );
    let typed = derive_text("prefix-constructed-and-invoked", control);
    let module = typed.module();
    assert_source_context(module).unwrap();
    assert_main_i64(module);
    let declared = definition(module, "recur");
    let entry = &module.source_entries[&declared];
    let row = direct_main_application(module, "recur");
    let prefix_call = assert_one_whole_argument(module, row);
    let checked = source_entry_transport::reconstruct_local(module).unwrap();
    assert_eq!(checked.calls[&prefix_call], entry.stages[0].helper);
    let residual = checked.results[&prefix_call];
    assert_eq!(
        (residual.entry, residual.stage, residual.helper),
        (declared, 1, entry.stages[1].helper)
    );
    let bindings: Vec<_> = module
        .generated_let_bindings
        .iter()
        .filter(|binding| binding.value == prefix_call)
        .collect();
    assert_eq!(bindings.len(), 1);
    let binding = bindings[0];
    assert!(!binding.uses.is_empty());
    for use_node in &binding.uses {
        let associated = checked.uses[use_node];
        assert_eq!((associated.entry, associated.stage), (declared, 1));
    }
    let invocations: Vec<_> = module
        .source_applications
        .iter()
        .filter(|app| binding.uses.contains(&app.reference))
        .collect();
    assert_eq!(invocations.len(), 1);
    let last_call = assert_one_whole_argument(module, invocations[0]);
    assert_eq!(checked.calls[&last_call], entry.stages[1].helper);
    assert!(!checked.results.contains_key(&last_call));
}

fn ei80_textual_one_product_is_not_spread_into_two_declared_parameters_body() {
    // Anonymous BRACES are the supported textual product constructor.
    // Parentheses desugar to legacy Pair and are intentionally not used here.
    let control = acquire_text(
        "one-whole-product-control",
        "fn{main, {}, whole{{10, 2}}}\nfn{whole, {p}, p}\n",
    );
    let module = control.module();
    let row = direct_main_application(module, "whole");
    assert_one_whole_argument(module, row);
    let MonoCatNode::CatFanout { left, right } = &module.graph.nodes[row.actuals[0]] else {
        panic!("anonymous braces must elaborate to one complete product operand");
    };
    assert_literal(module, *left, "10");
    assert_literal(module, *right, "2");
    let typed = derive_text("one-whole-product-control", control);
    let module = typed.module();
    let whole = definition(module, "whole");
    let entry = &module.source_entries[&whole];
    assert_eq!(entry.parameter_binders.len(), 1);
    assert_eq!(entry.stages.len(), 1);
    let protocol = module.callable_signatures.by_definition[entry.stages[0].helper].unwrap();
    let semantic = module.callable_signatures.semantic(protocol).unwrap();
    for object in [semantic.domain, semantic.codomain] {
        let SemanticObject::Product(fields) = &module.callable_signatures.objects[object] else {
            panic!("one declared parameter and its unchanged result retain complete products");
        };
        assert_eq!(fields.len(), 2);
        for field in fields {
            assert_eq!(
                module.callable_signatures.objects[*field],
                SemanticObject::I64
            );
        }
    }

    let source = acquire_text(
        "one-product-not-two-actuals",
        &text_with_main("recur{{10, 2}}"),
    );
    let module = source.module();
    let recur = definition(module, "recur");
    assert_eq!(module.source_entries[&recur].parameter_binders.len(), 2);
    let row = direct_main_application(module, "recur");
    assert_one_whole_argument(module, row);
    let MonoCatNode::CatFanout { left, right } = &module.graph.nodes[row.actuals[0]] else {
        panic!("negative must retain the same single product actual as its valid control");
    };
    assert_literal(module, *left, "10");
    assert_literal(module, *right, "2");
    assert_unification_rejection(
        source,
        "incompatible semantic types: I64 and Product([I64, I64])",
    );

    let separate = acquire_text(
        "two-separate-actuals-control",
        &text_with_main("recur{10, 2}"),
    );
    let row = direct_main_application(separate.module(), "recur");
    assert_eq!(row.actuals.len(), 2);
    assert_eq!(row.stage_calls.len(), 2);
    let separate = derive_text("two-separate-actuals-control", separate);
    assert_main_i64(separate.module());
}

fn ei80_textual_zero_actuals_preserve_reference_callable_without_invocation_body() {
    let source = acquire_text("zero-actual-reference", &text_with_main("recur{}"));
    let module = source.module();
    let main = definition(module, "main");
    let row = direct_main_application(module, "recur");
    assert!(row.actuals.is_empty());
    assert!(row.stage_calls.is_empty());
    assert_eq!(module.definitions[main].root, row.reference);
    assert!(
        module
            .graph
            .application_argument_counts
            .get(row.reference)
            .and_then(|n| *n)
            .is_none()
    );
    let typed = derive_text("zero-actual-reference", source);
    let module = typed.module();
    let main = definition(module, "main");
    let declared = definition(module, "recur");
    let entry = &module.source_entries[&declared];
    let expected_protocol =
        module.callable_signatures.by_definition[entry.stages[0].helper].unwrap();
    let output = module.callable_signatures.outputs_by_definition[main].unwrap();
    assert_eq!(
        module.callable_signatures.objects[output],
        SemanticObject::Callable(expected_protocol)
    );
    let row = direct_main_application(module, "recur");
    let checked = source_entry_transport::reconstruct_local(module).unwrap();
    assert_eq!(
        checked.declared_references[&row.reference],
        entry.stages[0].helper
    );
    assert!(!checked.calls.contains_key(&row.reference));
    assert!(!checked.results.contains_key(&row.reference));

    let control = acquire_text(
        "zero-reference-then-invoke",
        &text_with_main("let{q, recur{}, q{10, 2}}"),
    );
    let typed = derive_text("zero-reference-then-invoke", control);
    let module = typed.module();
    assert_main_i64(module);
    let zero = direct_main_application(module, "recur");
    assert!(zero.actuals.is_empty() && zero.stage_calls.is_empty());
    let binding = module
        .generated_let_bindings
        .iter()
        .find(|binding| binding.value == zero.reference)
        .expect("zero call returns the exact reference");
    let invocations: Vec<_> = module
        .source_applications
        .iter()
        .filter(|app| binding.uses.contains(&app.reference))
        .collect();
    assert_eq!(invocations.len(), 1);
    assert_eq!(invocations[0].actuals.len(), 2);
    assert_eq!(invocations[0].stage_calls.len(), 2);
    let checked = source_entry_transport::reconstruct_local(module).unwrap();
    let declared = definition(module, "recur");
    let entry = &module.source_entries[&declared];
    for (ordinal, call) in invocations[0].stage_calls.iter().enumerate() {
        assert_eq!(checked.calls[call], entry.stages[ordinal].helper);
        assert_eq!(module.graph.application_argument_counts[*call], Some(1));
    }
}

#[test]
fn ei80_textual_proper_prefix_is_callable_and_rejects_i64_arithmetic() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(ei80_textual_proper_prefix_is_callable_and_rejects_i64_arithmetic_body)
        .unwrap()
        .join()
        .unwrap();
    println!(
        "EI80_SEMANTIC case=ei80_textual_proper_prefix_is_callable_and_rejects_i64_arithmetic exact_controls=Complete"
    );
}

#[test]
fn ei80_textual_one_product_is_not_spread_into_two_declared_parameters() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(ei80_textual_one_product_is_not_spread_into_two_declared_parameters_body)
        .unwrap()
        .join()
        .unwrap();
    println!(
        "EI80_SEMANTIC case=ei80_textual_one_product_is_not_spread_into_two_declared_parameters exact_controls=Complete"
    );
}

#[test]
fn ei80_textual_zero_actuals_preserve_reference_callable_without_invocation() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(ei80_textual_zero_actuals_preserve_reference_callable_without_invocation_body)
        .unwrap()
        .join()
        .unwrap();
    println!(
        "EI80_SEMANTIC case=ei80_textual_zero_actuals_preserve_reference_callable_without_invocation exact_controls=Complete"
    );
}
