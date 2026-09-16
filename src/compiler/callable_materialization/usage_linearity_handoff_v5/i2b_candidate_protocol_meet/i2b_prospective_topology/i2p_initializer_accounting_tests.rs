use super::*;
#[cfg(test)]
mod tests {
    use super::*;
    const DOMAIN: &[u8] = b"LOOM\0EI35_MINT_COMPONENT";

    #[test]
    fn i2pa_initializer_entry_root_mint_counts_real_collision_paths() {
        let n = DOMAIN.len() + 3;
        let mut session = i2pa_identity_session();
        session.force_digest = Some(StableDigestV1([13; 4]));
        let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
        let first = entry_root_mint(
            &mut session,
            DOMAIN,
            vec![1, 2, 3],
            &mut meter,
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            meter.entry_root_cost,
            EntryRootCostV1 {
                source: DOMAIN.len() + n,
                output: 2 * n,
                reconstruction: 2,
            }
        );
        assert_eq!(session.collision_index.len(), 1);
        let before = meter.entry_root_cost;
        let second = entry_root_mint(
            &mut session,
            DOMAIN,
            vec![1, 2, 3],
            &mut meter,
            false,
            false,
        )
        .unwrap();
        assert_eq!(first, second);
        assert_eq!(
            meter.entry_root_cost,
            EntryRootCostV1 {
                source: before.source + DOMAIN.len() + 2 * n,
                output: before.output + n,
                reconstruction: before.reconstruction + 2,
            }
        );
        let retained = session.collision_index.clone();
        let before = meter.entry_root_cost;
        assert_eq!(
            entry_root_mint(
                &mut session,
                DOMAIN,
                vec![1, 2, 4],
                &mut meter,
                false,
                false
            ),
            Err(I2paErrorV1::StableDigestCollision)
        );
        assert_eq!(
            meter.entry_root_cost.source - before.source,
            DOMAIN.len() + 2 * n
        );
        assert_eq!(meter.entry_root_cost.output - before.output, n);
        assert_eq!(session.collision_index, retained);
        let before = meter.entry_root_cost;
        assert_eq!(
            entry_root_mint(&mut session, DOMAIN, vec![1, 2], &mut meter, false, false),
            Err(I2paErrorV1::StableDigestCollision)
        );
        assert_eq!(
            meter.entry_root_cost.source - before.source,
            DOMAIN.len() + n - 1
        );
        assert_eq!(meter.entry_root_cost.output - before.output, n - 1);
        assert_eq!(session.collision_index, retained);
    }

    #[test]
    fn i2pa_initializer_entry_root_meter_denials_precede_index_effects() {
        for hit in [false, true] {
            for deny in 0..5 {
                let mut session = i2pa_identity_session();
                if hit {
                    session.mint(DOMAIN, vec![1, 2, 3]).unwrap();
                }
                let retained = session.collision_index.clone();
                let mut events = Vec::new();
                let result = session.mint_with_meter(DOMAIN, vec![1, 2, 3], |kind, size| {
                    if events.len() == deny {
                        return Err(I2paErrorV1::ResourceCounterOverflow("component denial"));
                    }
                    events.push((kind, size));
                    Ok(())
                });
                assert_eq!(
                    result,
                    Err(I2paErrorV1::ResourceCounterOverflow("component denial"))
                );
                assert_eq!(events.len(), deny);
                assert_eq!(session.collision_index, retained);
            }
        }
    }

    #[test]
    fn i2pa_initializer_entry_root_charges_use_exact_limits_without_rollback() {
        let n = DOMAIN.len() + 3;
        let limits = I2paLimitsV1 {
            canonical_output_bytes: 2 * n,
            source_canonical_bytes: DOMAIN.len() + n,
            reconstruction_work: 2,
            aggregate_work: DOMAIN.len() + 3 * n + 2,
            ..I2paLimitsV1::default()
        };
        let mut exact = I2paMeterV1::new(limits);
        entry_root_mint(
            &mut i2pa_identity_session(),
            DOMAIN,
            vec![1, 2, 3],
            &mut exact,
            false,
            false,
        )
        .unwrap();
        for lane in 0..4 {
            let mut short = limits;
            match lane {
                0 => short.canonical_output_bytes -= 1,
                1 => short.source_canonical_bytes -= 1,
                2 => short.reconstruction_work -= 1,
                _ => short.aggregate_work -= 1,
            }
            let mut meter = I2paMeterV1::new(short);
            let mut session = i2pa_identity_session();
            assert!(matches!(
                entry_root_mint(
                    &mut session,
                    DOMAIN,
                    vec![1, 2, 3],
                    &mut meter,
                    false,
                    false
                ),
                Err(I2paErrorV1::ResourceLimitExceeded { .. })
            ));
            assert!(session.collision_index.is_empty());
            // Successful earlier charges remain. No transaction-wide refund is invented.
            assert!(meter.snapshot().aggregate_work > 0);
        }
        let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
        meter.entry_root_cost.output = usize::MAX;
        let before = meter.snapshot();
        assert!(matches!(
            entry_root_charge(&mut meter, I2paMeteredResourceV1::CanonicalOutputBytes, 1),
            Err(I2paErrorV1::ResourceCounterOverflow(_))
        ));
        assert_eq!(meter.snapshot(), before);
        assert_eq!(meter.entry_root_cost.output, usize::MAX);
    }

    #[test]
    fn i2pa_initializer_entry_root_modes_are_closed_and_baseline_costs_unchanged() {
        let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
        let baseline = ExactSourceWitnessRootV1::mint_metered(
            &mut i2pa_identity_session(),
            vec![1],
            EntryDerivationModeV1::Baseline,
            &mut meter,
            false,
        )
        .unwrap();
        assert_eq!(meter.entry_root_cost, EntryRootCostV1::default());
        assert_eq!(meter.snapshot(), I2paReadinessCountersV1::default());
        assert_eq!(
            baseline.validate_for(EntryDerivationModeV1::EntryV1),
            Err(I1Error::EntryDerivationModeMismatch)
        );
        assert_eq!(
            entry_root_validate_precharge(
                EntryDerivationModeV1::EntryV1,
                baseline.mode(),
                ExactSourceWitnessRootV1::domain(EntryDerivationModeV1::EntryV1),
                baseline.canonical_bytes(),
                &mut meter
            ),
            Err(I2paErrorV1::SourceAuthority(
                I1Error::EntryDerivationModeMismatch
            ))
        );
        assert_eq!(
            meter.entry_root_cost,
            EntryRootCostV1 {
                source: 0,
                output: 0,
                reconstruction: 1
            }
        );
    }
}
