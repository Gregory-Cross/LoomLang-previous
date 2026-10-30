//! CP011-F01 row controls: the census claims the capture binding only through
//! its exact elaboration row and that lambda's checked layer 0, never by shape.

use super::cp011_f01_tests::{ALIAS, ANONYMOUS, COUNTING, NAMED, link, on_stack, refuses, typed};
use super::*;
use crate::pcg::source_entry::{NestedCaptureBindingV1, NestedClosureLayerV1};

/// The capture row's own layer-0 row, by its exact owner and lambda ordinal.
fn first_layer<'a>(
    module: &'a MonoCatModule,
    row: &NestedCaptureBindingV1<MonoCatId, DefId>,
) -> &'a NestedClosureLayerV1<MonoCatId, DefId> {
    let layers: Vec<_> = module
        .nested_closure_layers
        .iter()
        .filter(|layer| {
            layer.source_owner == row.source_owner
                && layer.lambda_ordinal == row.lambda_ordinal
                && layer.layer_ordinal == 0
        })
        .collect();
    assert_eq!(layers.len(), 1, "one layer-0 row for the capturing lambda");
    layers[0]
}

/// The one capture row, checked against the exact rows it relies on.
fn capture_row(module: &MonoCatModule) -> NestedCaptureBindingV1<MonoCatId, DefId> {
    assert_eq!(module.nested_capture_bindings.len(), 1);
    let row = module.nested_capture_bindings[0].clone();
    assert!(matches!(
        module.graph.get_node(row.construction),
        Some(MonoCatNode::CatCurry { func, .. }) if *func == row.helper
    ));
    let helper = &module.definitions[row.helper];
    assert_eq!(helper.kind, DefinitionKind::Closure);
    let layer = first_layer(module, &row);
    assert_eq!(layer.source, row.source);
    assert_eq!(helper.root, layer.construction);
    row
}

#[test]
fn cp011_f01_rows_are_exact_and_only_on_the_capture_path() {
    on_stack(|| {
        for text in [NAMED, ANONYMOUS, COUNTING] {
            capture_row(typed(text).module());
        }
        assert!(typed(ALIAS).module().nested_capture_bindings.is_empty());
        // The path-only route records no source rows at all.
        let program = link(NAMED, false);
        assert!(program.module().nested_capture_bindings.is_empty());
        assert!(program.module().nested_closure_layers.is_empty());
    });
}

#[test]
fn cp011_f01_capture_row_is_the_only_claim() {
    on_stack(|| {
        refuses("removed row", "unclassified closure definition", |m| {
            m.nested_capture_bindings.clear();
        });
    });
}

#[test]
fn cp011_f01_forged_row_whose_helper_root_is_not_layer_zero_refuses() {
    on_stack(|| {
        refuses("other lambda", "nested capture binding spine", |m| {
            let row = capture_row(m);
            let other: Vec<_> = m
                .nested_closure_layers
                .iter()
                .filter(|layer| {
                    layer.source_owner == row.source_owner
                        && layer.lambda_ordinal != row.lambda_ordinal
                        && layer.layer_ordinal == 0
                })
                .map(|layer| (layer.source, layer.lambda_ordinal, layer.construction))
                .collect();
            assert_eq!(other.len(), 1, "NAMED has one other nested lambda");
            let (source, lambda_ordinal, construction) = other[0];
            assert_ne!(m.definitions[row.helper].root, construction);
            let forged = &mut m.nested_capture_bindings[0];
            forged.source = source;
            forged.lambda_ordinal = lambda_ordinal;
        });
    });
}

#[test]
fn cp011_f01_capture_helper_parameter_count_is_checked() {
    on_stack(|| {
        // Claude G's N1: B takes exactly the one CurrentClosure argument.
        for count in [0, 2] {
            refuses(
                "helper parameter count",
                "nested capture binding helper convention",
                |m| {
                    let row = capture_row(m);
                    assert_eq!(m.definitions[row.helper].user_parameter_count, 1);
                    m.definitions[row.helper].user_parameter_count = count;
                },
            );
        }
    });
}

#[test]
fn cp011_f01_association_and_duplicate_controls() {
    on_stack(|| {
        refuses("wrong source", "nested capture binding association", |m| {
            let forged = &mut m.nested_capture_bindings[0];
            forged.source = forged.source_owner;
        });
        refuses("duplicate row", "duplicate closure classification", |m| {
            let row = capture_row(m);
            m.nested_capture_bindings.push(row);
        });
    });
}
