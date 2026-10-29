//! PROPOSED: Synthetic qualification only. No registered graph/label/fit/outcome.
#![allow(non_snake_case)]
use super::registry::INTERACTIONS;
use super::variants::*;
use crate::loomlab::sre_model::EdgeRow;
use crate::loomlab::sre_model::preprocess::{
    DropReason, FeatureKind, FrozenPreprocessor, MaskedDataset, PrimaryBase, TermExpression,
    TransformBinding,
};
use std::collections::BTreeSet;

fn binding() -> TransformBinding {
    TransformBinding {
        protocol: "synthetic-g08-07".into(),
        protocol_sha256: "a".repeat(64),
        registry_sha256: "b".repeat(64),
        manifest_sha256: "c".repeat(64),
        source_sha256: "d".repeat(64),
        fold: "training-only".into(),
    }
}
fn rows(base: &str, n: u32) -> Vec<EdgeRow> {
    (0..n)
        .flat_map(|from| {
            ((from + 1)..n).map(move |to| EdgeRow {
                instance: format!("{base}-primary"),
                base_instance: base.into(),
                from,
                to,
            })
        })
        .collect()
}
fn manifest() -> Vec<PrimaryBase> {
    [("A", 3), ("B", 4)]
        .into_iter()
        .map(|(base, n)| PrimaryBase {
            base_instance: base.into(),
            instance: format!("{base}-primary"),
            vertices: n,
        })
        .collect()
}
fn fixture() -> MaskedDataset {
    let rows = [rows("A", 3), rows("B", 4)].concat();
    let values = (0..rows.len())
        .flat_map(|i| {
            (0..64).map(move |j| {
                Some(if j >= 60 {
                    0.0
                } else {
                    ((i + 2) as f64).powi(1 + (j % 3) as i32) + j as f64
                })
            })
        })
        .collect();
    MaskedDataset::new(feature_columns(), rows, values).unwrap()
}
fn values(data: &MaskedDataset) -> Vec<Option<f64>> {
    (0..data.rows().len())
        .flat_map(|i| data.row_values(i).unwrap().to_vec())
        .collect()
}
fn built(data: &MaskedDataset, v: Variant, mode: InteractionMode) -> FrozenVariant {
    build(data, &manifest(), v, mode, 0.01, binding()).unwrap()
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-11 * (1.0 + a.abs().max(b.abs())),
        "{a} vs {b}"
    );
}
fn expected_indices(v: Variant) -> Vec<usize> {
    (0..64)
        .filter(|&i| match v {
            Variant::Raw | Variant::RawCapacity => i < 42,
            Variant::Full | Variant::InteractionsOff => true,
            Variant::MinusProxy => !(42..47).contains(&i) && i != 60,
            Variant::MinusLandmark => !(47..51).contains(&i) && i != 61,
            Variant::MinusTree => !(51..57).contains(&i) && i != 62,
            Variant::MinusAlpha => !(57..60).contains(&i) && i != 63,
            Variant::PlusProxy => i < 47 || i == 60,
            Variant::PlusLandmark => i < 42 || (47..51).contains(&i) || i == 61,
            Variant::PlusTree => i < 42 || (51..57).contains(&i) || i == 62,
            Variant::PlusAlpha => i < 42 || (57..60).contains(&i) || i == 63,
            Variant::ReachedOff => {
                i < 8
                    || (12..14).contains(&i)
                    || (18..20).contains(&i)
                    || (24..26).contains(&i)
                    || (30..32).contains(&i)
                    || (36..38).contains(&i)
                    || i >= 42
            }
            Variant::StatusOnly => i < 42 || i >= 60,
        })
        .collect()
}

#[test]
fn g08_07_all14_exact_parent_sets() {
    let ids = [
        "RAW",
        "FULL",
        "MINUS_PROXY",
        "MINUS_LANDMARK",
        "MINUS_TREE",
        "MINUS_ALPHA",
        "PLUS_PROXY",
        "PLUS_LANDMARK",
        "PLUS_TREE",
        "PLUS_ALPHA",
        "INTERACTIONS_OFF",
        "REACHED_OFF",
        "STATUS_ONLY",
        "RAW_CAPACITY",
    ];
    let counts = [42, 64, 58, 59, 57, 60, 48, 47, 49, 46, 64, 40, 46, 42];
    let on_counts = [2, 11, 8, 9, 8, 9, 5, 4, 4, 3, 0, 10, 6, 2];
    let data = fixture();
    for (i, &v) in VARIANTS.iter().enumerate() {
        assert_eq!(v.id(), ids[i]);
        for mode in [InteractionMode::Off, InteractionMode::On] {
            let schema = VariantSchema::new(v, mode);
            let expected = expected_indices(v);
            assert_eq!(schema.columns(), expected);
            assert_eq!(schema.columns().len(), counts[i]);
            let products = if mode == InteractionMode::Off || v == Variant::InteractionsOff {
                vec![]
            } else {
                INTERACTIONS
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| expected.contains(&t.left) && expected.contains(&t.right))
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>()
            };
            assert_eq!(schema.named_products(), products);
            assert_eq!(
                products.len(),
                if mode == InteractionMode::On {
                    on_counts[i]
                } else {
                    0
                }
            );
            let fitted = built(&data, v, mode);
            assert_eq!(fitted.schema(), &schema);
            let s = fitted.preprocessing().snapshot();
            assert!(s.terms.iter().all(|t| match t.expression {
                TermExpression::Product(a, b) => a < s.features.len() && b < s.features.len(),
                _ => true,
            }));
        }
    }
    let mut wrong = feature_columns();
    wrong.swap(0, 1);
    let wrong = MaskedDataset::new(wrong, data.rows().to_vec(), values(&data)).unwrap();
    assert!(
        build(
            &wrong,
            &manifest(),
            Variant::Full,
            InteractionMode::On,
            0.01,
            binding()
        )
        .is_err()
    );
    for lambda in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            build(
                &data,
                &manifest(),
                Variant::Raw,
                InteractionMode::Off,
                lambda,
                binding()
            )
            .is_err()
        );
    }
}

#[test]
fn g08_07_STATUS_ONLY_observed_indicators() {
    let data = fixture();
    let mut raw = values(&data);
    for i in 0..data.rows().len() {
        for (g, (lo, hi)) in [(42, 47), (47, 51), (51, 57), (57, 60)]
            .into_iter()
            .enumerate()
        {
            let missing = (i + g) % 3 == 0;
            for j in lo..hi {
                if missing {
                    raw[i * 64 + j] = None;
                }
            }
            raw[i * 64 + 60 + g] = Some(if missing { 1.0 } else { 0.0 });
        }
    }
    let data = MaskedDataset::new(feature_columns(), data.rows().to_vec(), raw).unwrap();
    let v = built(&data, Variant::StatusOnly, InteractionMode::On);
    let s = v.preprocessing().snapshot();
    assert_eq!(s.features.len(), 46);
    assert!(s.features.iter().all(|f| f.kind != FeatureKind::Optional));
    for name in [
        "proxy_missing",
        "landmark_missing",
        "tree_missing",
        "alpha_missing",
    ] {
        let t = s.terms.iter().find(|t| t.name == name).unwrap();
        assert_eq!(t.disposition, DropReason::Retained);
        assert_eq!(t.observed_rows, 9);
        assert_eq!(t.observed_bases, 2);
    }
    for i in 7..11 {
        let t = s
            .terms
            .iter()
            .find(|t| t.name == format!("named_{i:02}"))
            .unwrap();
        assert_eq!(t.disposition, DropReason::Retained);
        assert_eq!(t.observed_rows, 9);
    }
    assert_eq!(
        v.transform_row(&data, 0).unwrap().values.len(),
        v.preprocessing().columns().len()
    );
    assert!(v.transform_row(&data, 99).is_err());
}

#[test]
fn g08_07_RAW_CAPACITY_FULL_count_only() {
    let a = fixture();
    let mut raw = values(&a);
    for i in 0..a.rows().len() {
        for j in 42..60 {
            raw[i * 64 + j] = raw[i * 64 + j].map(|x| 7.0 * x + 101.0);
        }
    }
    let b = MaskedDataset::new(feature_columns(), a.rows().to_vec(), raw).unwrap();
    for mode in [InteractionMode::Off, InteractionMode::On] {
        let full_a = built(&a, Variant::Full, mode);
        let full_b = built(&b, Variant::Full, mode);
        assert_ne!(
            full_a.preprocessing().snapshot(),
            full_b.preprocessing().snapshot()
        );
        let cap_a = built(&a, Variant::RawCapacity, mode);
        let cap_b = built(&b, Variant::RawCapacity, mode);
        assert_eq!(cap_a, cap_b);
        assert_eq!(
            cap_a.preprocessing().columns().len(),
            full_a.preprocessing().columns().len()
        );
        assert_eq!(
            cap_a.capacity().unwrap().full_retained_target,
            full_b.preprocessing().columns().len()
        );
        assert!(
            cap_a
                .preprocessing()
                .snapshot()
                .features
                .iter()
                .all(|f| f.group == "RAW" || f.group == "REACHED")
        );
        let projected = cap_a.projected_dataset(&a).unwrap();
        let replay = FrozenPreprocessor::fit(
            &projected,
            &manifest(),
            &cap_a.interactions(),
            binding(),
            945,
        )
        .unwrap();
        assert_eq!(cap_a.preprocessing(), &replay);
    }
}

#[test]
fn g08_07_lex_pairs_squares_no_duplicate_tuples() {
    let data = fixture();
    let schema = VariantSchema::new(Variant::RawCapacity, InteractionMode::On);
    let (raw, fit) = super::variants::fit_schema(&data, &manifest(), &schema, binding()).unwrap();
    let (fit, audit) =
        super::variants::fill_capacity(&raw, &manifest(), fit, 945, &binding()).unwrap();
    let s = fit.snapshot();
    assert_eq!(fit.columns().len(), 945);
    assert_eq!(audit.additional_pairs_examined, 901);
    assert_eq!(audit.additional_pairs_retained, 901);
    let pairs = s
        .terms
        .iter()
        .filter_map(|t| match t.expression {
            TermExpression::Product(a, b) => Some(super::variants::ordered_pair(
                &s.features[a].name,
                &s.features[b].name,
            )),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(pairs.len(), RAW_PAIR_COUNT);
    assert_eq!(pairs.iter().collect::<BTreeSet<_>>().len(), 903);
    assert_eq!(pairs.iter().filter(|(a, b)| a == b).count(), 42);
    let mut names = s
        .features
        .iter()
        .map(|f| f.name.clone())
        .collect::<Vec<_>>();
    names.sort();
    let mut expected = Vec::new();
    for (i, a) in names.iter().enumerate() {
        for b in &names[i..] {
            if !pairs[..2].contains(&(a.clone(), b.clone())) {
                expected.push((a.clone(), b.clone()));
            }
        }
    }
    assert_eq!(&pairs[2..], expected);
    // SOURCE: Identical numeric vectors with different operands are retained.
    assert_eq!(s.terms[0].scale, s.terms[3].scale);
    assert!(pairs.contains(&("cost".into(), "cost".into())));
    assert!(pairs.contains(&("rank_min".into(), "rank_min".into())));
}

#[test]
fn g08_07_ON_and_OFF_capacity_exception() {
    let data = fixture();
    for mode in [InteractionMode::Off, InteractionMode::On] {
        let v = built(&data, Variant::RawCapacity, mode);
        let full = built(&data, Variant::Full, mode);
        let raw = built(&data, Variant::Raw, mode);
        assert_eq!(
            v.preprocessing().columns().len(),
            full.preprocessing().columns().len()
        );
        assert!(v.capacity().unwrap().additional_pairs_retained > 0);
        assert_eq!(
            v.capacity().unwrap().starting_retained,
            raw.preprocessing().columns().len()
        );
        assert_eq!(v.requested_mode(), mode);
        assert_eq!(v.lambda(), 0.01);
        assert_eq!(v.variant(), Variant::RawCapacity);
    }
    let off = built(&data, Variant::InteractionsOff, InteractionMode::On);
    assert!(off.interactions().is_empty());
    assert!(
        built(&data, Variant::Raw, InteractionMode::Off)
            .interactions()
            .is_empty()
    );
}

#[test]
fn g08_07_original_mask_moments_and_drop() {
    let data = fixture();
    let mut raw = values(&data);
    for i in 0..data.rows().len() {
        raw[i * 64] = Some(5.0);
        let x = match i {
            0 => Some(2.0),
            1 => Some(6.0),
            3 => Some(10.0),
            _ => None,
        };
        for j in 42..47 {
            raw[i * 64 + j] = x.map(|x| x + (j - 42) as f64);
        }
        raw[i * 64 + 60] = Some(if x.is_some() { 0.0 } else { 1.0 });
        for j in 47..51 {
            raw[i * 64 + j] = None;
        }
        raw[i * 64 + 61] = Some(1.0);
    }
    let data = MaskedDataset::new(feature_columns(), data.rows().to_vec(), raw).unwrap();
    let fit = built(&data, Variant::Full, InteractionMode::On);
    let s = fit.preprocessing().snapshot();
    let closure = &s.terms[42];
    near(closure.mean.unwrap(), 7.0);
    near(closure.scale.unwrap(), 11.0_f64.sqrt());
    assert_eq!((closure.observed_bases, closure.observed_rows), (2, 3));
    assert_eq!(s.terms[0].disposition, DropReason::Constant);
    assert_eq!(s.terms[47].disposition, DropReason::AllMissing);
    assert_eq!(s.terms[61].disposition, DropReason::Constant);
    for name in ["named_04", "named_08"] {
        assert_eq!(
            s.terms.iter().find(|t| t.name == name).unwrap().disposition,
            DropReason::ParentDropped
        );
    }
    let product = s.terms.iter().find(|t| t.name == "named_01").unwrap();
    assert_eq!((product.observed_bases, product.observed_rows), (2, 3));
    let observed = [(0, 0.25), (1, 0.25), (3, 0.5)].map(|(i, w)| {
        let row = data.row_values(i).unwrap();
        (
            ((row[42].unwrap() - closure.mean.unwrap()) / closure.scale.unwrap())
                * ((row[1].unwrap() - s.terms[1].mean.unwrap()) / s.terms[1].scale.unwrap()),
            w,
        )
    });
    let mean = observed.iter().map(|(x, w)| x * w).sum::<f64>();
    let sd = observed
        .iter()
        .map(|(x, w)| (x - mean).powi(2) * w)
        .sum::<f64>()
        .sqrt();
    near(product.mean.unwrap(), mean);
    near(product.scale.unwrap(), sd);
    let pos = fit
        .preprocessing()
        .columns()
        .iter()
        .position(|n| n == "named_01")
        .unwrap();
    assert_eq!(fit.transform_row(&data, 2).unwrap().values[pos], 0.0);
    // SOURCE: Frozen dropped indicators/products stay dropped on unseen states.
    let mut eval = values(&data);
    for j in 47..51 {
        eval[2 * 64 + j] = Some(123.0);
    }
    eval[2 * 64 + 61] = Some(0.0);
    let eval = MaskedDataset::new(feature_columns(), data.rows().to_vec(), eval).unwrap();
    let result = fit.transform_row(&eval, 2).unwrap();
    assert!(
        result
            .changed_dropped_columns
            .contains(&"landmark_missing".into())
    );
    assert_eq!(result.values.len(), fit.preprocessing().columns().len());
}

#[test]
fn g08_07_target_exceeds_or_exhaustion_unavailable() {
    let data = fixture();
    let schema = VariantSchema::new(Variant::RawCapacity, InteractionMode::Off);
    let (raw, fit) = super::variants::fit_schema(&data, &manifest(), &schema, binding()).unwrap();
    assert!(matches!(
        super::variants::fill_capacity(&raw, &manifest(), fit, 0, &binding()),
        Err(VariantError::CapacityUnavailable {
            reason: CapacityFailure::StartingCountExceedsTarget,
            ..
        })
    ));
    let mut v = values(&data);
    for i in 0..data.rows().len() {
        for j in 0..42 {
            v[i * 64 + j] = Some(1.0);
        }
    }
    let data = MaskedDataset::new(feature_columns(), data.rows().to_vec(), v).unwrap();
    for mode in [InteractionMode::Off, InteractionMode::On] {
        assert!(
            matches!(build(&data,&manifest(),Variant::RawCapacity,mode,0.01,binding()),
            Err(VariantError::CapacityUnavailable{reason:CapacityFailure::CandidatesExhausted,target,retained:0}) if target>0)
        );
    }
    // SOURCE: A fully constant FULL target0 succeeds without examining a pair.
    let rows = data.rows().to_vec();
    let v = (0..rows.len())
        .flat_map(|_| (0..64).map(|j| Some(if j < 60 { 1.0 } else { 0.0 })))
        .collect();
    let constant = MaskedDataset::new(feature_columns(), rows, v).unwrap();
    let zero = built(&constant, Variant::RawCapacity, InteractionMode::Off);
    assert_eq!(zero.capacity().unwrap().full_retained_target, 0);
    assert_eq!(zero.capacity().unwrap().additional_pairs_examined, 0);
}

#[test]
fn g08_07_fold_local_no_calibration_or_final_values() {
    let data = fixture();
    let mut row_list = data.rows().to_vec();
    row_list.extend(rows("CALIBRATION", 3));
    row_list.extend(rows("FINAL", 3));
    let mut ordinary = values(&data);
    let mut poison = ordinary.clone();
    for _ in 0..6 {
        for j in 0..64 {
            ordinary.push(Some(if j < 60 { 3.0 } else { 0.0 }));
            poison.push(Some(if j < 60 { f64::MAX / 8.0 } else { 0.0 }));
        }
    }
    let a = MaskedDataset::new(feature_columns(), row_list.clone(), ordinary).unwrap();
    let b = MaskedDataset::new(feature_columns(), row_list, poison).unwrap();
    for mode in [InteractionMode::Off, InteractionMode::On] {
        for variant in [Variant::Full, Variant::RawCapacity] {
            let x = built(&a, variant, mode);
            let y = built(&b, variant, mode);
            assert_eq!(x, y);
            assert_eq!(x.preprocessing().snapshot().training_rows, 9);
            assert_eq!(x.preprocessing().snapshot().training_bases, 2);
            let first_fold = build(&a, &manifest()[..1], variant, mode, 0.01, binding()).unwrap();
            assert_eq!(first_fold.preprocessing().snapshot().training_rows, 3);
            assert_ne!(
                first_fold.preprocessing().snapshot().terms[0].mean,
                x.preprocessing().snapshot().terms[0].mean
            );
        }
    }
    let mut bad = binding();
    bad.registry_sha256 = "not-a-hash".into();
    assert!(
        build(
            &data,
            &manifest(),
            Variant::RawCapacity,
            InteractionMode::On,
            0.01,
            bad
        )
        .is_err()
    );
    assert!(
        build(
            &data,
            &[],
            Variant::RawCapacity,
            InteractionMode::On,
            0.01,
            binding()
        )
        .is_err()
    );
}
