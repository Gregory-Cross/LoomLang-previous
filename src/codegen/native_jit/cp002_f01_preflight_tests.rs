//! CP002-F01: native preflight refuses dictionary slots outside their payload.
//!
//! The backend module is legalized from the in-bounds 16-byte witness tables;
//! its own copies of the layout and static dictionary are then resized, so the
//! refusal is preflight's and not the LIR validator's.

use super::validate;
use crate::codegen::native_jit::NativeJitError;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::lir::validator::cp002_f01_validator_tests::{dictionary_module, pointer_size};

fn legalized_with_payload(size: u32) -> BackendLegalLirModule {
    let module = dictionary_module(2 * pointer_size());
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    for layout in legal.dictionary_layouts.values_mut() {
        layout.size = size;
    }
    for dictionary in legal.static_dictionaries.values_mut() {
        dictionary.size = size;
    }
    legal
}

fn assert_payload_refusal(legal: &BackendLegalLirModule) {
    let error = validate(legal).expect_err("preflight must refuse an out-of-payload slot");
    assert!(
        matches!(
            &error,
            NativeJitError::UnsupportedValueShape(message)
                if message.contains("method 0 slot exceeds its payload")
        ),
        "{error}"
    );
}

#[test]
fn cp002_f01_preflight_refuses_witness_eight_byte_payload() {
    assert_payload_refusal(&legalized_with_payload(pointer_size()));
}

#[test]
fn cp002_f01_preflight_admits_exact_fit() {
    validate(&legalized_with_payload(2 * pointer_size())).unwrap();
}

#[test]
fn cp002_f01_preflight_refuses_one_byte_short() {
    assert_payload_refusal(&legalized_with_payload(2 * pointer_size() - 1));
}
