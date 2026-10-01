use super::*;
use crate::compiler::effect_preparation::effect_control::{
    DefinitionOperationalSummaryCompleteness as Completeness,
    OperationalEquationRequirement as Requirement,
};
use crate::compiler::effect_resolution::{
    Ea3dResolvedAuthority, OperationalEquationEntry, OperationalSccEquationSetId,
};
use failure_closure::seed_acquisition;

#[test]
fn ei65_seed_control_borrows_retained_input_with_operand_derived_allowance() {
    let fixtures = [
        ea3e_control(PrimitiveId::OptionMap),
        ea3e_control(PrimitiveId::VectorMap),
        ea3e_iterate(false),
        ea3e_recursive_traversal(),
    ];
    let mut saw_requirements = false;
    let mut saw_other_channel = false;
    for ea3e in fixtures {
        let base = &ea3e.propagation.base;
        let Ea3dResolvedAuthority::ControlBearing(ready) = &base.source.authority else {
            panic!("control-bearing source required")
        };
        for manifest in base.source_binding.snapshot.control_dependencies.iter() {
            let equation = manifest.equation();
            // The complete owned projection is test-only preservation evidence,
            // produced outside the calculation and its account.
            let before = ready.control.current_projection(equation).unwrap();
            let (retained, completeness) =
                ready.control.current_failure_seed_inputs(equation).unwrap();
            let requirements = match completeness {
                Completeness::EquationDependent {
                    required_equations, ..
                } => required_equations.len(),
                Completeness::Complete | Completeness::ConservativeUnknown => 0,
            };
            saw_requirements |= requirements > 0;
            saw_other_channel |= before.summary.effects != SemanticEffectExpr::Empty
                || before.summary.resources != ResourceObservationExpr::Empty;
            // Authority selection, projection lookup, completeness inspection,
            // then one inspection per retained requirement. No event-total oracle.
            let required = 1 + 1 + 1 + requirements;
            for resource in [
                Ea4bResource::ReconstructionWork,
                Ea4bResource::AggregateWork,
            ] {
                let mut exact =
                    Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required));
                let borrowed = seed_acquisition::control(base, equation, &mut |n| {
                    exact.charge(Ea4bResource::ReconstructionWork, n)
                })
                .unwrap();
                assert!(std::ptr::eq(borrowed, retained));
                assert_eq!(borrowed, &before.summary.failure.ordered_failures);
                assert_eq!(exact.aggregate(), required);
                let mut short =
                    Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required - 1));
                let error = seed_acquisition::control(base, equation, &mut |n| {
                    short.charge(Ea4bResource::ReconstructionWork, n)
                })
                .unwrap_err();
                assert!(
                    matches!(failure_error(error), Ea4bError::BudgetExceeded {resource:r,..} if r==resource)
                );
                assert_eq!(short.aggregate(), required - 1);
                assert_eq!(
                    short.usage.values[&Ea4bResource::ReconstructionWork],
                    required - 1
                );
                assert_eq!(ready.control.current_projection(equation).unwrap(), before);
            }
        }
    }
    assert!(
        saw_requirements,
        "source-bound equation-dependent input reached"
    );
    assert!(
        saw_other_channel,
        "retained non-failure content must be nontrivial"
    );
}

#[test]
fn ei65_seed_validity_scan_distinguishes_mid_scan_refusal_from_symbolic_source_error() {
    let equation = ResolvedControlEquationId::new(0);
    let current = vec![
        Requirement::CurrentControl(equation),
        Requirement::Control {
            occurrence: crate::compiler::effect_structure::OperationalOccurrenceKey {
                owner_definition: DefId::new(0),
                structural_path: vec![1, 2].into_boxed_slice(),
            },
            equation,
        },
        Requirement::CurrentCallableMember(OperationalEquationEntry {
            equation_set: OperationalSccEquationSetId::new(0),
            entry_member: 2,
        }),
    ];
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        for unknown in [false, true] {
            let valid = Completeness::EquationDependent {
                required_equations: current.clone().into_boxed_slice(),
                contains_conservative_unknown: unknown,
            };
            let mut exact =
                Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 1 + current.len()));
            seed_acquisition::validate_control_requirements(&valid, &mut |n| {
                exact.charge(Ea4bResource::ReconstructionWork, n)
            })
            .unwrap();
            assert_eq!(exact.aggregate(), 4);
        }
        for valid in [Completeness::Complete, Completeness::ConservativeUnknown] {
            let mut exact = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 1));
            seed_acquisition::validate_control_requirements(&valid, &mut |n| {
                exact.charge(Ea4bResource::ReconstructionWork, n)
            })
            .unwrap();
            assert_eq!(exact.aggregate(), 1);
        }
        // Isolated malformed operand, never admitted as source authority. Two
        // valid retained requirements precede a symbolic callable requirement.
        let malformed = Completeness::EquationDependent {
            required_equations: vec![
                current[0].clone(),
                current[1].clone(),
                Requirement::CallableMember {
                    scc_identity: vec![4, 5, 6].into_boxed_slice(),
                    member: 0,
                },
            ]
            .into_boxed_slice(),
            contains_conservative_unknown: false,
        };
        let before = malformed.clone();
        // Discriminator + two visits succeed; refusal protects the third visit.
        let mut short = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 3));
        let error = seed_acquisition::validate_control_requirements(&malformed, &mut |n| {
            short.charge(Ea4bResource::ReconstructionWork, n)
        })
        .unwrap_err();
        assert!(
            matches!(failure_error(error), Ea4bError::BudgetExceeded {resource:r,..} if r==resource)
        );
        assert_eq!(short.aggregate(), 3);
        assert_eq!(short.usage.values[&Ea4bResource::ReconstructionWork], 3);
        let mut enough = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 4));
        let error = seed_acquisition::validate_control_requirements(&malformed, &mut |n| {
            enough.charge(Ea4bResource::ReconstructionWork, n)
        })
        .unwrap_err();
        assert!(matches!(
            &error,
            failure_closure::Error::Source(EndpointPropagationError::SourceTopologyMismatch)
        ));
        assert!(matches!(
            failure_error(error),
            Ea4bError::MayFailureIndexMismatch
        ));
        assert_eq!(enough.aggregate(), 4);
        assert_eq!(malformed, before);
    }
}

#[test]
fn ei65_seed_control_missing_authority_preserves_error_and_debit_boundaries() {
    let ea3e = ea3e_control(PrimitiveId::OptionMap);
    let base = &ea3e.propagation.base;
    let missing = ResolvedControlEquationId::new(u16::MAX as usize);
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let mut short = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 1));
        let error = seed_acquisition::control(base, missing, &mut |n| {
            short.charge(Ea4bResource::ReconstructionWork, n)
        })
        .unwrap_err();
        assert!(
            matches!(failure_error(error), Ea4bError::BudgetExceeded {resource:r,..} if r==resource)
        );
        assert_eq!(short.aggregate(), 1);
        let mut enough = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 2));
        let error = seed_acquisition::control(base, missing, &mut |n| {
            enough.charge(Ea4bResource::ReconstructionWork, n)
        })
        .unwrap_err();
        assert!(matches!(
            failure_error(error),
            Ea4bError::MayFailureIndexMismatch
        ));
        assert_eq!(enough.aggregate(), 2);
    }
    let pass_through = ea3e_identity();
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    let error = seed_acquisition::control(&pass_through.propagation.base, missing, &mut |n| {
        meter.charge(Ea4bResource::ReconstructionWork, n)
    })
    .unwrap_err();
    assert!(matches!(
        failure_error(error),
        Ea4bError::MayFailureIndexMismatch
    ));
    assert_eq!(meter.aggregate(), 1);
}

#[test]
fn ei65_seed_accessor_overflow_preserves_source_and_prior_account() {
    let ea3e = ea3e_control(PrimitiveId::VectorMap);
    let base = &ea3e.propagation.base;
    let equation = base.source_binding.snapshot.control_dependencies[0].equation();
    let Ea3dResolvedAuthority::ControlBearing(ready) = &base.source.authority else {
        panic!("control owner")
    };
    let before = ready.control.current_projection(equation).unwrap();
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        for scan in [false, true] {
            let mut budgets = Ea4bBudgets::default();
            budgets.limits.fill(usize::MAX);
            let mut meter = Ea4bMeter::new(budgets);
            meter.usage.values.insert(resource, usize::MAX);
            let previous = meter.usage.clone();
            let error = if scan {
                seed_acquisition::validate_control_requirements(&Completeness::Complete, &mut |n| {
                    meter.charge(Ea4bResource::ReconstructionWork, n)
                })
                .unwrap_err()
            } else {
                seed_acquisition::control(base, equation, &mut |n| {
                    meter.charge(Ea4bResource::ReconstructionWork, n)
                })
                .unwrap_err()
            };
            assert!(
                matches!(failure_error(error), Ea4bError::BudgetArithmeticOverflow(r) if r==resource)
            );
            assert_eq!(meter.usage, previous);
            assert_eq!(ready.control.current_projection(equation).unwrap(), before);
        }
    }
}

#[test]
fn ei65_seed_mid_scan_overflow_retains_prior_debits() {
    let input = Completeness::EquationDependent {
        required_equations: vec![
            Requirement::CurrentControl(ResolvedControlEquationId::new(0)),
            Requirement::CurrentControl(ResolvedControlEquationId::new(1)),
            Requirement::CurrentControl(ResolvedControlEquationId::new(2)),
        ]
        .into_boxed_slice(),
        contains_conservative_unknown: false,
    };
    let before = input.clone();
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let other = if resource == Ea4bResource::ReconstructionWork {
            Ea4bResource::AggregateWork
        } else {
            Ea4bResource::ReconstructionWork
        };
        let mut budgets = Ea4bBudgets::default();
        budgets.limits.fill(usize::MAX);
        let mut meter = Ea4bMeter::new(budgets);
        meter.usage.values.insert(resource, usize::MAX - 2);
        // Header and first requirement succeed; the next requirement cannot
        // authorize its visit. These are independently enumerated operations.
        let error = seed_acquisition::validate_control_requirements(&input, &mut |n| {
            meter.charge(Ea4bResource::ReconstructionWork, n)
        })
        .unwrap_err();
        assert!(
            matches!(failure_error(error), Ea4bError::BudgetArithmeticOverflow(r) if r==resource)
        );
        assert_eq!(meter.usage.values[&resource], usize::MAX);
        assert_eq!(meter.usage.values[&other], 2);
        assert_eq!(input, before);
    }
}
