use super::*;

#[test]
fn obs_context_and_state_layouts() {
    // B203 already binds cfg(test) context/state sizes and state alignment.
    // Observe only its missing context alignment; do not repeat those parents
    // or manufacture a production layout / historical predecessor by subtraction.
    let context_alignment = std::mem::align_of::<NativeInvocationContext>();
    let pointer_alignment = std::mem::align_of::<NonNull<NativeRuntimeContext>>();
    eprintln!(
        "W18 OBS-CONTEXT cfg(test) actual_context_alignment={context_alignment} pointer_field_alignment={pointer_alignment}"
    );
    assert!(context_alignment >= pointer_alignment);
    assert!(context_alignment.is_power_of_two());
}
