//! RC1 regression, compilable on the parent: a Closed call whose arms name
//! two distinct candidate owners must not derive an Eligible topology.
use super::*;

#[test]
fn rc1_two_owner_closed_call_is_not_eligible() {
    let (mut module, owner, [a, z], _) =
        crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::ordinary_declaration_multiplicity_fixture(0);
    assert!(
        module
            .callable_topology
            .as_mut()
            .unwrap()
            .force_all_sccs_closed_for_test()
    );
    let inputs = derive_inputs(&module, &[(a, 2), (z, 1), (owner, 3)]);
    let native = derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
    let blockers = match &native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible { .. } => {
            panic!("a two-owner Closed call was admitted as Eligible")
        }
        NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } => blockers.len(),
    };
    println!("RC1 regression blockers={blockers}");
}
