//! CP002-F01: the LIR validator refuses dictionary slots outside their payload.
//!
//! `dictionary_module` repeats the dictionary tables of
//! `backend_regression::native_jit::runtime_equality_dictionary_module`: one
//! method whose code pointer is at offset 0 and whose environment pointer is at
//! one pointer, a layout of the caller's size and a static dictionary of the
//! same size. The payload rule reads only these tables, representation sizes
//! and the target pointer size.

use crate::compiler::dictionary::{
    DictionaryCleanupAction, DictionaryLayout, DictionaryMethodMapping, DictionaryValueMapping,
    MaterializedStaticDictionary, MaterializedStaticDictionaryMethod, StackDictionaryCleanupPlan,
};
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::LirFunction;
use crate::lir::inst::Terminator;
use crate::lir::module::LirModule;
use crate::lir::types::{AbiSignature, ConcreteMorphismSignature};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::lir::validator::LirValidator;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, DictionarySchemaId, StructureId};

pub(crate) fn pointer_size() -> u32 {
    LirModule::new().selected_target.layout().pointer_size
}

/// The witness tables with a payload of `size` bytes for both the layout and
/// the static dictionary.
pub(crate) fn dictionary_module(size: u32) -> LirModule {
    let mut module = LirModule::new();
    let pointer = module.selected_target.layout().pointer_size;
    let alignment = module.selected_target.layout().pointer_alignment;
    let target = module.selected_target.compact_fingerprint();
    // Not read by the payload rule; the native fixture names its callable protocol.
    let callable_representation = module.representations.builtins.function_ref;

    // The static dictionary names a real function; its code is never run here.
    let mut method = LirFunction::new_declared(
        DefId::from_u32(0),
        "cp002_f01_method".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec::smallvec![],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    {
        let mut builder = LirFunctionBuilder::new(&mut method);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec::smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
    }
    let function = module.functions.push(method);

    let schema = module.dictionary_layouts.push(DictionaryLayout {
        schema: DictionarySchemaId::from_u32(0),
        methods: Box::new([DictionaryMethodMapping {
            theory_operation: 0,
            logical_ordinal: 0,
            unit_ordinal: 0,
            callable_representation,
            unit_offset: 0,
            function_offset: 0,
            environment_offset: pointer,
        }]),
        values: Box::new([]),
        size,
        alignment,
        target,
    });
    assert_eq!(schema, DictionarySchemaId::from_u32(0));
    module
        .static_dictionaries
        .entries
        .push(MaterializedStaticDictionary {
            layout: schema,
            methods: Box::new([MaterializedStaticDictionaryMethod {
                theory_operation: 0,
                function,
                function_offset: 0,
                environment_offset: pointer,
            }]),
            values_i64: Box::new([]),
            size,
            alignment,
        });
    module
}

fn refusal(module: &LirModule) -> String {
    format!(
        "{:#}",
        LirValidator::validate(module).expect_err("an out-of-payload slot must be refused")
    )
}

#[test]
fn cp002_f01_witness_eight_byte_payload_is_refused() {
    // The witness: the 16-byte fixture with its layout and static sizes set to 8.
    let error = refusal(&dictionary_module(pointer_size()));
    assert!(
        error.contains("method 0 slot exceeds its payload"),
        "{error}"
    );
}

#[test]
fn cp002_f01_exact_fit_is_admitted() {
    let module = dictionary_module(2 * pointer_size());
    LirValidator::validate(&module).unwrap();
    let validated = OwnershipValidatedLirModule::validate(module).unwrap();
    assert_eq!(
        validated.module().dictionary_layouts[DictionarySchemaId::from_u32(0)].size,
        2 * pointer_size()
    );
}

#[test]
fn cp002_f01_one_byte_short_is_refused() {
    let error = refusal(&dictionary_module(2 * pointer_size() - 1));
    assert!(
        error.contains("method 0 slot exceeds its payload"),
        "{error}"
    );
}

#[test]
fn cp002_f01_static_dictionary_short_of_its_slots_is_refused() {
    let pointer = pointer_size();
    let mut module = dictionary_module(2 * pointer);
    for dictionary in module.static_dictionaries.entries.values_mut() {
        dictionary.size = pointer;
    }
    let error = refusal(&module);
    assert!(error.contains("static dictionary of layout"), "{error}");
}

#[test]
fn cp002_f01_static_value_bounds() {
    let pointer = pointer_size();
    let with_value = |offset: u32| {
        let mut module = dictionary_module(3 * pointer);
        for dictionary in module.static_dictionaries.entries.values_mut() {
            dictionary.values_i64 = Box::new([(offset, 7)]);
        }
        module
    };
    LirValidator::validate(&with_value(2 * pointer)).unwrap();
    let error = refusal(&with_value(2 * pointer + 1));
    assert!(error.contains("static dictionary of layout"), "{error}");
}

#[test]
fn cp002_f01_layout_value_field_bounds() {
    let pointer = pointer_size();
    let with_value = |size: u32| {
        let mut module = dictionary_module(size);
        let representation = module.representations.builtins.machine_i64;
        for layout in module.dictionary_layouts.values_mut() {
            layout.values = Box::new([DictionaryValueMapping {
                theory_operation: 1,
                logical_ordinal: 1,
                unit_ordinal: 1,
                representation,
                unit_offset: 2 * pointer,
            }]);
        }
        module
    };
    let probe = LirModule::new();
    let width = probe.representations.entries[probe.representations.builtins.machine_i64].size;
    LirValidator::validate(&with_value(2 * pointer + width)).unwrap();
    let error = refusal(&with_value(2 * pointer + width - 1));
    assert!(error.contains("value 1 exceeds its payload"), "{error}");
}

#[test]
fn cp002_f01_cleanup_release_bounds() {
    let pointer = pointer_size();
    let with_release = |offset: u32| {
        let mut module = dictionary_module(2 * pointer);
        let representation = module.representations.builtins.managed_environment;
        module
            .dictionary_cleanup_plans
            .entries
            .push(StackDictionaryCleanupPlan {
                schema: DictionarySchemaId::from_u32(0),
                actions: Box::new([DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                    method: 0,
                    offset,
                    representation,
                }]),
            });
        module
    };
    LirValidator::validate(&with_release(pointer)).unwrap();
    let error = refusal(&with_release(2 * pointer));
    assert!(error.contains("cleanup plan of layout"), "{error}");
}
