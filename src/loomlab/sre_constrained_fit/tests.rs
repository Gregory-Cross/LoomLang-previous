//! SOURCE: Own synthetic controls; no study graphs, labels or outcomes.
use super::*;
fn row(base: &str, u: u32, v: u32, x: f64, y: bool) -> ScalarRow {
    ScalarRow {
        base_id: base.into(),
        u,
        v,
        x,
        y,
    }
}
fn data(kind: InputKind, values: &[(f64, bool)]) -> ScalarData {
    ScalarData::new(
        kind,
        values
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| row("synthetic|a", 0, i as u32 + 1, x, y))
            .collect(),
    )
    .unwrap()
}
fn cal(values: &[(f64, bool)]) -> ScalarData {
    data(InputKind::FrozenRawLogit, values)
}
fn baseline(values: &[(f64, bool)]) -> ScalarData {
    data(InputKind::BaselineScalar, values)
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-10, "{a} != {b}");
}
fn identity(c: &Calibration, status: CalibrationStatus) {
    assert_eq!(c.status(), status);
    assert_eq!(
        c.parameters(),
        Parameters {
            slope: 1.0,
            intercept: 0.0
        }
    );
    assert_eq!(c.logit(-0.0).unwrap().to_bits(), (-0.0_f64).to_bits());
    assert_eq!(c.logit(f64::MAX).unwrap(), f64::MAX);
}
#[test]
fn g08_09_projected_gradient_boundary_reference() {
    let k = FitKind::Calibration;
    assert_eq!(
        project(
            k,
            Parameters {
                slope: -1.0,
                intercept: 21.0
            }
        )
        .unwrap(),
        Parameters {
            slope: 0.0,
            intercept: 20.0
        }
    );
    assert_eq!(
        project(
            k,
            Parameters {
                slope: 11.0,
                intercept: -21.0
            }
        )
        .unwrap(),
        Parameters {
            slope: 10.0,
            intercept: -20.0
        }
    );
    for p in [
        Parameters {
            slope: 0.0,
            intercept: -20.0,
        },
        Parameters {
            slope: 10.0,
            intercept: 20.0,
        },
    ] {
        assert_eq!(project(k, p).unwrap(), p);
    }
    let zero = project(
        k,
        Parameters {
            slope: -0.0,
            intercept: -0.0,
        },
    )
    .unwrap();
    assert_eq!(zero.slope.to_bits(), 0);
    assert_eq!(zero.intercept.to_bits(), 0);
    let p = Parameters {
        slope: 0.0,
        intercept: 20.0,
    };
    near(projected_gradient_norm(k, p, [2.0, -3.0]).unwrap(), 0.0);
    near(projected_gradient_norm(k, p, [-2.0, 3.0]).unwrap(), 3.0);
    let k = FitKind::Monotone { lambda: 1.0 };
    let p = Parameters {
        slope: 0.0,
        intercept: 5.0,
    };
    assert_eq!(
        project(
            k,
            Parameters {
                slope: 2.0,
                intercept: 5.0
            }
        )
        .unwrap(),
        p
    );
    near(projected_gradient_norm(k, p, [-0.25, 0.0]).unwrap(), 0.0);
    near(projected_gradient_norm(k, p, [0.25, 0.0]).unwrap(), 0.25);
    assert_eq!(
        project(
            k,
            Parameters {
                slope: f64::INFINITY,
                intercept: 0.0
            }
        ),
        Err(IntegrityError::InvalidParameters)
    );

    // SOURCE: ULP-adjacent closed boundaries and exact signed-zero/subnormal rules.
    let tiny = f64::from_bits(1);
    let lo20 = f64::from_bits(20.0_f64.to_bits() - 1);
    let hi20 = f64::from_bits(20.0_f64.to_bits() + 1);
    let lo10 = f64::from_bits(10.0_f64.to_bits() - 1);
    let hi10 = f64::from_bits(10.0_f64.to_bits() + 1);
    for (a, expected) in [(-tiny, 0.0), (tiny, tiny), (lo10, lo10), (hi10, 10.0)] {
        assert_eq!(
            project(
                FitKind::Calibration,
                Parameters {
                    slope: a,
                    intercept: 0.0
                }
            )
            .unwrap()
            .slope
            .to_bits(),
            expected.to_bits()
        );
    }
    for (b, expected) in [(-hi20, -20.0), (-lo20, -lo20), (lo20, lo20), (hi20, 20.0)] {
        assert_eq!(
            project(
                FitKind::Calibration,
                Parameters {
                    slope: 1.0,
                    intercept: b
                }
            )
            .unwrap()
            .intercept
            .to_bits(),
            expected.to_bits()
        );
    }
    assert_eq!(
        project(
            FitKind::Monotone { lambda: 1.0 },
            Parameters {
                slope: tiny,
                intercept: -tiny
            }
        )
        .unwrap(),
        Parameters {
            slope: 0.0,
            intercept: -tiny
        }
    );
    assert_eq!(
        project(
            FitKind::Monotone { lambda: 1.0 },
            Parameters {
                slope: -tiny,
                intercept: tiny
            }
        )
        .unwrap(),
        Parameters {
            slope: -tiny,
            intercept: tiny
        }
    );
    for kind in [FitKind::Calibration, FitKind::Monotone { lambda: 1.0 }] {
        for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for p in [
                Parameters {
                    slope: v,
                    intercept: 0.0,
                },
                Parameters {
                    slope: 0.0,
                    intercept: v,
                },
            ] {
                assert_eq!(project(kind, p), Err(IntegrityError::InvalidParameters));
                assert_eq!(
                    projected_gradient_norm(kind, p, [0.0, 0.0]),
                    Err(FitError::Stop(IntegrityError::InvalidParameters))
                );
            }
            for g in [[v, 0.0], [0.0, v]] {
                assert_eq!(
                    projected_gradient_norm(
                        kind,
                        Parameters {
                            slope: 0.0,
                            intercept: 0.0
                        },
                        g
                    ),
                    Err(FitError::Stop(IntegrityError::InvalidParameters))
                );
            }
        }
    }
    let p = Parameters {
        slope: -f64::MAX,
        intercept: 0.0,
    };
    assert!(matches!(
        projected_gradient_norm(FitKind::Monotone { lambda: 1.0 }, p, [f64::MAX, 0.0]),
        Err(FitError::Unavailable(FitFailure {
            reason: FailureReason::Numerical(NumericalFailure::Arithmetic),
            ..
        }))
    ));
    for p in [
        Parameters {
            slope: -tiny,
            intercept: 0.0,
        },
        Parameters {
            slope: hi10,
            intercept: 0.0,
        },
        Parameters {
            slope: 1.0,
            intercept: -hi20,
        },
        Parameters {
            slope: 1.0,
            intercept: hi20,
        },
    ] {
        assert_eq!(
            objective_gradient(&cal(&[(0.0, true)]), FitKind::Calibration, p),
            Err(FitError::Stop(IntegrityError::InvalidParameters))
        );
    }
    assert_eq!(
        objective_gradient(
            &baseline(&[(0.0, true)]),
            FitKind::Monotone { lambda: 1.0 },
            Parameters {
                slope: tiny,
                intercept: 0.0
            }
        ),
        Err(FitError::Stop(IntegrityError::InvalidParameters))
    );
}
#[test]
fn g08_09_calibration_constraints_ridge_and_init() {
    // SOURCE: B344-R01 first assertion is the R0 z40 tail regression witness.
    let witness = cal(&[(1e20, true), (1.6e-5, false), (0.0, true), (1e20, true)]);
    let p = Parameters {
        slope: 4e-19,
        intercept: 0.0,
    };
    let e = objective_gradient(&witness, FitKind::Calibration, p).unwrap();
    assert!(
        e.gradient[0] < -200.0,
        "B344-R01: z40 positive-label tail must survive before multiplication by large x; got {}",
        e.gradient[0]
    );
    assert!((e.gradient[0] - (-212.41771276457966)).abs() < 1e-10);
    assert!((e.objective - 0.34657459027997266).abs() < 2e-16);
    assert!((e.gradient[1] - (-2.1241767276457966e-18)).abs() < 1e-17);
    assert_eq!(
        projected_gradient_norm(FitKind::Calibration, p, e.gradient).unwrap(),
        10.0
    );
    // SOURCE: Independent90-digit Decimal constants, not sigmoid-derived refs.
    for (z, tail) in [
        (40.0, 4.248354255291589e-18),
        (100.0, 3.720075976020836e-44),
        (500.0, 7.124576406741286e-218),
        (700.0, 9.85967654375977e-305),
    ] {
        for positive in [true, false] {
            let x = if positive { z } else { -z };
            let e = objective_gradient(
                &cal(&[(x, positive)]),
                FitKind::Calibration,
                Parameters {
                    slope: 1.0,
                    intercept: 0.0,
                },
            )
            .unwrap();
            let sign = if positive { -1.0 } else { 1.0 };
            assert!(e.objective > 0.0);
            assert!((e.gradient[1] - sign * tail).abs() <= tail * 1e-13);
            assert!((e.gradient[0] + z * tail).abs() <= z * tail * 1e-13);
            assert!(e.gradient[0] < 0.0);
        }
    }

    let d = cal(&[(0.0, false), (0.0, true)]);
    let k = FitKind::Calibration;
    let e = objective_gradient(
        &d,
        k,
        Parameters {
            slope: 0.0,
            intercept: 0.0,
        },
    )
    .unwrap();
    near(e.objective, 2.0_f64.ln() + 1e-6);
    near(e.gradient[0], -2e-6);
    near(e.gradient[1], 0.0);
    let e = objective_gradient(
        &d,
        k,
        Parameters {
            slope: 2.0,
            intercept: 3.0,
        },
    )
    .unwrap();
    near(e.objective, (1.0 + 3.0_f64.exp()).ln() - 1.5 + 1e-5);
    near(e.gradient[0], 2e-6);
    near(e.gradient[1], sigmoid(3.0) - 0.5 + 6e-6);
    let c = calibrate(&d).unwrap();
    assert_eq!(c.status(), CalibrationStatus::Fit);
    if let CalibrationEvidence::Fitted(r) = c.evidence() {
        assert_eq!(
            r.initial_parameters,
            Parameters {
                slope: 1.0,
                intercept: 0.0
            }
        );
        assert_eq!(r.iterations, 0);
        near(r.projected_gradient_inf, 0.0);
    } else {
        panic!("expected fitted evidence");
    }
    let c = calibrate(&cal(&[(-0.3, false), (0.3, true)])).unwrap();
    assert_eq!(c.status(), CalibrationStatus::Fit);
    let p = c.parameters();
    assert!((0.0..=10.0).contains(&p.slope) && (-20.0..=20.0).contains(&p.intercept));
}
#[test]
fn g08_09_monotone_slope_nonpositive() {
    let wrong = baseline(&[(0.0, false), (1.0, true)]);
    let m = fit_monotone(&wrong, 1.0).unwrap();
    assert_eq!(
        m.parameters(),
        Parameters {
            slope: 0.0,
            intercept: 0.0
        }
    );
    assert_eq!(m.report().iterations, 0);
    assert_eq!(
        m.report().initial_parameters,
        Parameters {
            slope: 0.0,
            intercept: 0.0
        }
    );
    let d = baseline(&[(0.0, true), (1.0, false)]);
    let m = fit_monotone(&d, 1.0).unwrap();
    assert!(m.parameters().slope < 0.0);
    assert!(m.probability(0.0).unwrap() >= m.probability(1.0).unwrap());
    let p = Parameters {
        slope: -0.5,
        intercept: 2.0,
    };
    let a = objective_gradient(&d, FitKind::Monotone { lambda: 1.0 }, p).unwrap();
    let b = objective_gradient(&d, FitKind::Monotone { lambda: 0.1 }, p).unwrap();
    near(a.objective - b.objective, 0.1125);
    near(a.gradient[0] - b.gradient[0], -0.45);
    near(a.gradient[1], b.gradient[1]);
    assert!(matches!(
        fit_monotone(&d, 0.5),
        Err(FitError::Stop(IntegrityError::InvalidLambda))
    ));

    for lambda in [0.0, -1.0, 0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let kind = FitKind::Monotone { lambda };
        let p = Parameters {
            slope: 0.0,
            intercept: 0.0,
        };
        assert_eq!(project(kind, p), Err(IntegrityError::InvalidLambda));
        assert_eq!(
            objective_gradient(&baseline(&[(0.0, true)]), kind, p),
            Err(FitError::Stop(IntegrityError::InvalidLambda))
        );
        assert_eq!(
            fit_monotone(&baseline(&[(0.0, true)]), lambda),
            Err(FitError::Stop(IntegrityError::InvalidLambda))
        );
    }
    // SOURCE: Equal-base optimum differs from edge pooling (one versus3edges).
    let rows = vec![
        row("a", 0, 1, 0.0, false),
        row("b", 0, 1, 0.0, true),
        row("b", 0, 2, 0.0, true),
        row("b", 1, 2, 0.0, true),
    ];
    let d = ScalarData::new(InputKind::BaselineScalar, rows.clone()).unwrap();
    let expected = fit_monotone(&d, 1.0).unwrap();
    assert_eq!(
        expected.parameters(),
        Parameters {
            slope: 0.0,
            intercept: 0.0
        }
    );
    assert_eq!(expected.report().iterations, 0);
    let raw = ScalarData::new(InputKind::FrozenRawLogit, rows.clone()).unwrap();
    let expected_cal = calibrate(&raw).unwrap();
    let mut permutations = 0;
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                for l in 0..4 {
                    let ids = [i, j, k, l];
                    if (0..4).any(|a| (a + 1..4).any(|b| ids[a] == ids[b])) {
                        continue;
                    }
                    let perm = ids.iter().map(|&n| rows[n].clone()).collect::<Vec<_>>();
                    assert_eq!(
                        fit_monotone(
                            &ScalarData::new(InputKind::BaselineScalar, perm.clone()).unwrap(),
                            1.0
                        )
                        .unwrap(),
                        expected
                    );
                    assert_eq!(
                        calibrate(&ScalarData::new(InputKind::FrozenRawLogit, perm).unwrap())
                            .unwrap(),
                        expected_cal
                    );
                    permutations += 1;
                }
            }
        }
    }
    assert_eq!(permutations, 24);
}
#[test]
fn g08_09_equal_base_unclipped_objective_gradient() {
    let rows = vec![
        row("a", 0, 1, 0.0, false),
        row("b", 0, 1, 0.0, true),
        row("b", 0, 2, 0.0, true),
        row("b", 1, 2, 0.0, true),
    ];
    let d = ScalarData::new(InputKind::FrozenRawLogit, rows.clone()).unwrap();
    assert_eq!(d.base_count(), 2);
    near(d.weights()[0], 0.5);
    near(d.weights()[1], 1.0 / 6.0);
    let p = Parameters {
        slope: 1.0,
        intercept: 0.0,
    };
    let e = objective_gradient(&d, FitKind::Calibration, p).unwrap();
    near(e.objective, 2.0_f64.ln());
    near(e.gradient[1], 0.0);
    assert!((e.gradient[1] + 0.25).abs() > 0.2);
    let extreme = objective_gradient(
        &cal(&[(1000.0, false), (-1000.0, true)]),
        FitKind::Calibration,
        p,
    )
    .unwrap();
    near(extreme.objective, 1000.0);
    near(extreme.gradient[0], 1000.0);
    near(extreme.gradient[1], 0.0);
    let d = ScalarData::new(
        InputKind::FrozenRawLogit,
        vec![
            row("a", 0, 1, -0.4, false),
            row("b", 0, 1, 0.2, true),
            row("b", 0, 2, 0.8, false),
        ],
    )
    .unwrap();
    let p = Parameters {
        slope: 1.3,
        intercept: -0.2,
    };
    let evaluated = objective_gradient(&d, FitKind::Calibration, p).unwrap();
    let loss = |p: Parameters| {
        d.rows()
            .iter()
            .zip(d.weights())
            .map(|(r, w)| {
                let z = p.slope * r.x + p.intercept;
                w * ((1.0 + z.exp()).ln() - if r.y { z } else { 0.0 })
            })
            .sum::<f64>()
            + 1e-6 * ((p.slope - 1.0).powi(2) + p.intercept.powi(2))
    };
    near(loss(p), evaluated.objective);
    for j in 0..2 {
        let mut plus = p;
        let mut minus = p;
        if j == 0 {
            plus.slope += 1e-6;
            minus.slope -= 1e-6;
        } else {
            plus.intercept += 1e-6;
            minus.intercept -= 1e-6;
        }
        assert!(((loss(plus) - loss(minus)) / 2e-6 - evaluated.gradient[j]).abs() < 1e-8);
    }
    let mut reversed = d.rows().to_vec();
    reversed.reverse();
    let reordered = ScalarData::new(InputKind::FrozenRawLogit, reversed).unwrap();
    assert_eq!(d, reordered);
    assert_eq!(
        objective_gradient(&reordered, FitKind::Calibration, p).unwrap(),
        evaluated
    );
}
#[test]
fn g08_09_one_class_and_each_identity_reason() {
    identity(
        &calibrate(&cal(&[(0.5, true), (1.0, true)])).unwrap(),
        CalibrationStatus::IdentityOneClass,
    );
    let numeric = cal(&[(f64::MAX, true), (0.5, true), (-0.5, false)]);
    let c = calibrate(&numeric).unwrap();
    identity(&c, CalibrationStatus::IdentityNumericalFailure);
    let d = cal(&[(-0.5, false), (0.5, true)]);
    let mut m = FitMonitor::registered();
    m.iteration_cap = Some(0);
    identity(
        &calibrate_with_monitor(&d, &mut m).unwrap(),
        CalibrationStatus::IdentityIterationLimit,
    );
    let mut m = FitMonitor::registered();
    m.clock = Some(Box::new(|| Duration::from_secs(300)));
    identity(
        &calibrate_with_monitor(&d, &mut m).unwrap(),
        CalibrationStatus::IdentityWallLimit,
    );
    let mut resource = |_: Progress| FitSignal::ControlledResourceRefusal;
    identity(
        &calibrate_with_monitor(&d, &mut FitMonitor::with_observer(&mut resource)).unwrap(),
        CalibrationStatus::IdentityResourceRefusal,
    );
    assert_eq!(CalibrationStatus::Fit.as_str(), "FIT");
    assert_eq!(
        CalibrationStatus::IdentityOneClass.as_str(),
        "IDENTITY_ONE_CLASS"
    );
    assert_eq!(
        CalibrationStatus::IdentityNumericalFailure.as_str(),
        "IDENTITY_NUMERICAL_FAILURE"
    );
    assert_eq!(
        CalibrationStatus::IdentityIterationLimit.as_str(),
        "IDENTITY_ITERATION_LIMIT"
    );
    assert_eq!(
        CalibrationStatus::IdentityWallLimit.as_str(),
        "IDENTITY_WALL_LIMIT"
    );
    assert_eq!(
        CalibrationStatus::IdentityResourceRefusal.as_str(),
        "IDENTITY_RESOURCE_REFUSAL"
    );
}
#[test]
fn g08_09_corrupt_raw_logit_never_identity() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            ScalarData::new(InputKind::FrozenRawLogit, vec![row("a", 0, 1, x, true)]),
            Err(IntegrityError::NonFiniteRawLogit)
        );
    }
    assert_eq!(
        ScalarData::new(
            InputKind::FrozenRawLogit,
            vec![row("bad\u{e9}", 0, 1, 0.0, true)]
        ),
        Err(IntegrityError::InvalidIdentity)
    );
    assert_eq!(
        ScalarData::new(
            InputKind::FrozenRawLogit,
            vec![row("a", 0, 1, 0.0, true), row("a", 0, 1, 0.0, false)]
        ),
        Err(IntegrityError::DuplicateEdge)
    );
    let mut stop = |_: Progress| FitSignal::UncontrolledStop;
    let mut monitor = FitMonitor::with_observer(&mut stop);
    monitor.clock = Some(Box::new(|| Duration::from_secs(300)));
    assert_eq!(
        calibrate_with_monitor(&cal(&[(0.0, true)]), &mut monitor),
        Err(IntegrityError::UncontrolledStop)
    );
    let fitted = calibrate(&cal(&[(0.0, false), (0.0, true)])).unwrap();
    let mut report = match fitted.evidence() {
        CalibrationEvidence::Fitted(r) => r.clone(),
        _ => panic!("expected fitted"),
    };
    report.parameters.slope = f64::NAN;
    let corrupted = Calibration {
        evidence: CalibrationEvidence::Fitted(report),
    };
    assert_eq!(
        corrupted.logit(0.0),
        Err(IntegrityError::NonFiniteInference)
    );
    let identity = calibrate(&cal(&[(0.0, true)])).unwrap();
    assert_eq!(
        identity.logit(f64::NAN),
        Err(IntegrityError::NonFiniteRawLogit)
    );
    assert_eq!(
        calibrate(&baseline(&[(0.0, true)])),
        Err(IntegrityError::WrongInputKind)
    );

    for kind in [InputKind::FrozenRawLogit, InputKind::BaselineScalar] {
        assert_eq!(
            ScalarData::new(kind, vec![]),
            Err(IntegrityError::EmptyData)
        );
        for (u, v) in [(0, 0), (1, 0), (u32::MAX, u32::MAX)] {
            assert_eq!(
                ScalarData::new(kind, vec![row("a", u, v, 0.0, true)]),
                Err(IntegrityError::InvalidEdge)
            );
        }
        for bad in [
            "".to_string(),
            "a".repeat(257),
            "a b".into(),
            "a/b".into(),
            "a\0b".into(),
        ] {
            assert_eq!(
                ScalarData::new(kind, vec![row(&bad, 0, 1, 0.0, true)]),
                Err(IntegrityError::InvalidIdentity)
            );
        }
        assert!(ScalarData::new(kind, vec![row(&"a".repeat(256), 0, 1, 0.0, true)]).is_ok());
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            ScalarData::new(InputKind::BaselineScalar, vec![row("a", 0, 1, v, true)]),
            Err(IntegrityError::NonFiniteScalar)
        );
    }
    let raw = cal(&[(0.0, false), (0.0, true)]);
    let base = baseline(&[(0.0, false), (0.0, true)]);
    let p = Parameters {
        slope: 0.0,
        intercept: 0.0,
    };
    assert_eq!(
        objective_gradient(&base, FitKind::Calibration, p),
        Err(FitError::Stop(IntegrityError::WrongInputKind))
    );
    assert_eq!(
        objective_gradient(&raw, FitKind::Monotone { lambda: 1.0 }, p),
        Err(FitError::Stop(IntegrityError::WrongInputKind))
    );
    assert_eq!(
        fit_monotone(&raw, 1.0),
        Err(FitError::Stop(IntegrityError::WrongInputKind))
    );
    let model = fit_monotone(&base, 1.0).unwrap();
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(model.logit(v), Err(IntegrityError::NonFiniteScalar));
        assert_eq!(model.probability(v), Err(IntegrityError::NonFiniteScalar));
        assert_eq!(
            calibrate(&raw).unwrap().probability(v),
            Err(IntegrityError::NonFiniteRawLogit)
        );
    }
    let mut report = model.report().clone();
    report.parameters = Parameters {
        slope: -2.0,
        intercept: 0.0,
    };
    let overflow = MonotoneModel { report };
    assert_eq!(
        overflow.logit(f64::MAX),
        Err(IntegrityError::NonFiniteInference)
    );
    let mut report = model.report().clone();
    report.parameters.slope = f64::NAN;
    assert_eq!(
        MonotoneModel { report }.logit(0.0),
        Err(IntegrityError::NonFiniteInference)
    );
    let mut report = match calibrate(&raw).unwrap().evidence() {
        CalibrationEvidence::Fitted(r) => r.clone(),
        _ => panic!("expected fitted"),
    };
    report.parameters.slope = 2.0;
    assert_eq!(
        Calibration {
            evidence: CalibrationEvidence::Fitted(report)
        }
        .logit(f64::MAX),
        Err(IntegrityError::NonFiniteInference)
    );
}
#[test]
fn g08_09_iteration_deadline_resource_refusal() {
    let d = baseline(&[(0.0, true), (1.0, false)]);
    let mut m = FitMonitor::registered();
    m.iteration_cap = Some(0);
    assert!(matches!(
        fit_monotone_with_monitor(&d, 1.0, &mut m),
        Err(FitError::Unavailable(FitFailure {
            reason: FailureReason::IterationLimit,
            ..
        }))
    ));
    let mut m = FitMonitor::registered();
    m.clock = Some(Box::new(|| Duration::from_secs(300)));
    assert!(matches!(
        fit_monotone_with_monitor(&d, 1.0, &mut m),
        Err(FitError::Unavailable(FitFailure {
            reason: FailureReason::WallLimit,
            ..
        }))
    ));
    let mut resource = |_: Progress| FitSignal::ControlledResourceRefusal;
    assert!(matches!(
        fit_monotone_with_monitor(&d, 1.0, &mut FitMonitor::with_observer(&mut resource)),
        Err(FitError::Unavailable(FitFailure {
            reason: FailureReason::ResourceRefusal,
            ..
        }))
    ));
    let elapsed = std::cell::Cell::new(Duration::ZERO);
    let mut late = |p: Progress| {
        if p.phase == Phase::Publish {
            elapsed.set(Duration::from_secs(300));
        }
        FitSignal::Continue
    };
    let mut m = FitMonitor::with_observer(&mut late);
    m.clock = Some(Box::new(|| elapsed.get()));
    identity(
        &calibrate_with_monitor(&cal(&[(0.0, false), (0.0, true)]), &mut m).unwrap(),
        CalibrationStatus::IdentityWallLimit,
    );
    let mut m = FitMonitor::registered();
    m.clock = Some(Box::new(|| Duration::from_millis(299_999)));
    let d = cal(&[(0.0, false), (0.0, true)]);
    assert_eq!(
        calibrate_with_monitor(&d, &mut m).unwrap().status(),
        CalibrationStatus::Fit
    );
    assert_eq!(
        calibrate_with_monitor(&d, &mut m),
        Err(IntegrityError::ReusedMonitor)
    );

    // SOURCE: Typed precedence before one-class recovery, and after callbacks.
    for one_class in [false, true] {
        let d = if one_class {
            cal(&[(0.0, true)])
        } else {
            cal(&[(0.0, false), (0.0, true)])
        };
        let mut refuse = |_: Progress| FitSignal::ControlledResourceRefusal;
        let mut m = FitMonitor::with_observer(&mut refuse);
        m.clock = Some(Box::new(|| WALL_LIMIT));
        identity(
            &calibrate_with_monitor(&d, &mut m).unwrap(),
            CalibrationStatus::IdentityWallLimit,
        );
        let mut refuse = |_: Progress| FitSignal::ControlledResourceRefusal;
        identity(
            &calibrate_with_monitor(&d, &mut FitMonitor::with_observer(&mut refuse)).unwrap(),
            CalibrationStatus::IdentityResourceRefusal,
        );
    }
    let calls = std::cell::Cell::new(0);
    let mut stop = |_: Progress| {
        calls.set(calls.get() + 1);
        FitSignal::UncontrolledStop
    };
    assert_eq!(
        fit_monotone_with_monitor(
            &cal(&[(0.0, true)]),
            1.0,
            &mut FitMonitor::with_observer(&mut stop)
        ),
        Err(FitError::Stop(IntegrityError::WrongInputKind))
    );
    assert_eq!(calls.get(), 0);
    let elapsed = std::cell::Cell::new(Duration::ZERO);
    let mut late = |_: Progress| {
        elapsed.set(WALL_LIMIT);
        FitSignal::ControlledResourceRefusal
    };
    let mut m = FitMonitor::with_observer(&mut late);
    m.clock = Some(Box::new(|| elapsed.get()));
    assert!(matches!(
        fit_monotone_with_monitor(&baseline(&[(0.0, false), (0.0, true)]), 1.0, &mut m),
        Err(FitError::Unavailable(FitFailure {
            reason: FailureReason::WallLimit,
            ..
        }))
    ));
    for signal in [
        FitSignal::ControlledResourceRefusal,
        FitSignal::UncontrolledStop,
    ] {
        let mut publish = |p: Progress| {
            if p.phase == Phase::Publish {
                signal
            } else {
                FitSignal::Continue
            }
        };
        let result = calibrate_with_monitor(
            &cal(&[(0.0, false), (0.0, true)]),
            &mut FitMonitor::with_observer(&mut publish),
        );
        match signal {
            FitSignal::ControlledResourceRefusal => {
                identity(&result.unwrap(), CalibrationStatus::IdentityResourceRefusal)
            }
            FitSignal::UncontrolledStop => {
                assert_eq!(result, Err(IntegrityError::UncontrolledStop))
            }
            _ => unreachable!(),
        }
    }
}
#[test]
fn g08_09_deterministic_line_search_reduction_binding() {
    let b = algorithm_binding();
    assert_eq!(b.version, "sre-constrained-fit-v1");
    assert_eq!(b.max_iterations, 10_000);
    assert_eq!(b.wall_seconds, 300);
    assert_eq!(b.line_search_trials, 64);
    assert_eq!(b.initial_step_bits, 1.0_f64.to_bits());
    assert_eq!(b.halving_bits, 0.5_f64.to_bits());
    assert_eq!(b.armijo_bits, 1e-4_f64.to_bits());
    assert_eq!(b.gradient_tolerance_bits, 1e-7_f64.to_bits());
    let d = baseline(&[(0.0, true), (100.0, false)]);
    let mut trials = Vec::new();
    let mut callback = |p: Progress| {
        if p.phase == Phase::LineSearch && p.iterations == 0 {
            trials.push(p.trial);
        }
        FitSignal::Continue
    };
    let mut m = FitMonitor::with_observer(&mut callback);
    m.iteration_cap = Some(1);
    let failure = match fit_monotone_with_monitor(&d, 1.0, &mut m) {
        Err(FitError::Unavailable(f)) => f,
        _ => panic!("expected one-step exhaustion"),
    };
    drop(m);
    assert_eq!(trials, vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(
        failure.last_parameters,
        Parameters {
            slope: -25.0 / 32.0,
            intercept: 0.0
        }
    );
    assert_eq!(failure.line_search_evaluations, 6);
    assert_eq!(failure.iterations, 1);
    let d = baseline(&[(0.0, true), (1.0, false)]);
    let a = fit_monotone(&d, 1.0).unwrap();
    let mut reversed = d.rows().to_vec();
    reversed.reverse();
    let reversed = ScalarData::new(InputKind::BaselineScalar, reversed).unwrap();
    assert_eq!(a, fit_monotone(&reversed, 1.0).unwrap());

    // SOURCE: B344-R02 all64 finite candidates reject Armijo; not iteration cap.
    let d = baseline(&[(1e15, true), (1e15, false), (1e15, false), (1e15, false)]);
    let mut trials = Vec::new();
    let mut watch = |p: Progress| {
        if p.phase == Phase::LineSearch {
            trials.push((p.iterations, p.trial));
        }
        FitSignal::Continue
    };
    let mut m = FitMonitor::with_observer(&mut watch);
    let failure = match fit_monotone_with_monitor(&d, 1.0, &mut m) {
        Err(FitError::Unavailable(f)) => f,
        other => panic!("expected precise line search exhaustion: {other:?}"),
    };
    drop(m);
    assert_eq!(
        failure.reason,
        FailureReason::Numerical(NumericalFailure::LineSearchExhausted)
    );
    assert_eq!(failure.iterations, 0);
    assert_eq!(failure.line_search_evaluations, 64);
    assert_eq!(
        failure.last_parameters,
        Parameters {
            slope: 0.0,
            intercept: 0.0
        }
    );
    assert_eq!(trials, (0..64).map(|trial| (0, trial)).collect::<Vec<_>>());
    near(failure.last_objective.unwrap(), 2.0_f64.ln());
    // SOURCE: Pure status mapping from the actual typed cause; this is not a
    // claim that calibration optimization reached this baseline coefficient path.
    identity(
        &Calibration {
            evidence: CalibrationEvidence::Failure(failure),
        },
        CalibrationStatus::IdentityNumericalFailure,
    );
}
