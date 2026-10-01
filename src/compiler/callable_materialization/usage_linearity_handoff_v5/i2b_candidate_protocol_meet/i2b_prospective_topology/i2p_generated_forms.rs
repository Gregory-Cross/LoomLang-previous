//! Source-only C2 seals. Arena IDs never enter this exact-source component.
//! Behavioral owners continue to use the unchanged bound/executable identities.
use super::*;
use crate::pcg::source_identity::SourceExecutableDefinitionOriginV1;

const HEADER: &[u8] = b"LOOM\0GENERATED_FORM_SOURCE_PROJECTION\0V1";

fn add(a: usize, b: usize) -> Result<usize, I2paErrorV1> {
    a.checked_add(b)
        .ok_or(I2paErrorV1::ResourceCounterOverflow("C2 source projection"))
}
fn mul(a: usize, b: usize) -> Result<usize, I2paErrorV1> {
    a.checked_mul(b)
        .ok_or(I2paErrorV1::ResourceCounterOverflow("C2 source projection"))
}
fn read(m: &mut I2paMeterV1, n: usize) -> Result<(), I2paErrorV1> {
    m.charge(I2paMeteredResourceV1::SourceCanonicalBytes, n)
}
fn work(m: &mut I2paMeterV1, n: usize) -> Result<(), I2paErrorV1> {
    m.charge(I2paMeteredResourceV1::ReconstructionWork, n)
}

/// Called after the owning Exact/Independent stage reservation and SET's
/// independent census/graph checks. Even an all-zero census is present here.
pub(super) fn project(
    module: &MonoCatModule,
    meter: &mut I2paMeterV1,
) -> Result<Option<Box<[u8]>>, I2paErrorV1> {
    work(meter, 1)?;
    let mut count = 0usize;
    let mut width = 0usize;
    let mut keys = 0usize;
    for (_, value) in module.source_definition_origins.iter() {
        meter.charge(I2paMeteredResourceV1::SourceRecords, 1)?;
        if let Some(origin) = value {
            work(meter, 4)?;
            count = add(count, 1)?;
            let key = origin.executable().canonical_bytes();
            let census = origin.bound().generated_form_census().canonical_bytes();
            keys = add(keys, key.len())?;
            width = add(width, add(16, add(key.len(), census.len())?)?)?;
        }
    }
    if count == 0 {
        return Ok(None);
    }
    // Borrowed sorting slots have an explicit creation/disposal allowance.
    // They are nonowning views, excluded from the logical authority-record
    // peak under the production-shaped authority contract, section 15.2.
    meter.charge(I2paMeteredResourceV1::SourceRecords, mul(2, count)?)?;
    let mut origins: Vec<&SourceExecutableDefinitionOriginV1> = Vec::with_capacity(count);
    for (_, value) in module.source_definition_origins.iter() {
        meter.charge(I2paMeteredResourceV1::SourceRecords, 1)?;
        if let Some(origin) = value {
            origins.push(origin);
        }
    }
    meter.charge(
        I2paMeteredResourceV1::CanonicalOrderingWork,
        sort_work(count)?,
    )?;
    // Conservative full-byte comparison bound, authorized before std sort.
    read(meter, mul(mul(2, keys)?, count)?)?;
    origins.sort_unstable_by(|a, b| {
        a.executable()
            .canonical_bytes()
            .cmp(b.executable().canonical_bytes())
    });
    for pair in origins.windows(2) {
        work(meter, 1)?;
        let a = pair[0].executable().canonical_bytes();
        let b = pair[1].executable().canonical_bytes();
        read(meter, add(a.len(), b.len())?)?;
        if a >= b {
            return Err(I2paErrorV1::DuplicateRecord);
        }
    }
    let total = add(add(HEADER.len(), 8)?, width)?;
    // Exactly one requested byte allocation; include disposal, then content
    // reads/writes before constructing it. No growth/relocation allowance oracle.
    work(meter, mul(2, total)?)?;
    read(
        meter,
        width
            .checked_sub(mul(16, count)?)
            .ok_or(I2paErrorV1::CanonicalLengthOverflow)?,
    )?;
    meter.charge(I2paMeteredResourceV1::CanonicalOutputBytes, total)?;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(HEADER);
    append_len(&mut out, count)?;
    for origin in origins {
        append_bytes(&mut out, origin.executable().canonical_bytes())?;
        append_bytes(
            &mut out,
            origin.bound().generated_form_census().canonical_bytes(),
        )?;
    }
    if out.len() != total {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    Ok(Some(out.into_boxed_slice()))
}

fn take<'a>(
    cursor: &mut &'a [u8],
    n: usize,
    meter: &mut I2paMeterV1,
) -> Result<&'a [u8], I2paErrorV1> {
    work(meter, 1)?;
    if cursor.len() < n {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    let (head, tail) = cursor.split_at(n);
    *cursor = tail;
    Ok(head)
}
fn number(cursor: &mut &[u8], meter: &mut I2paMeterV1) -> Result<usize, I2paErrorV1> {
    read(meter, 8)?;
    let word: [u8; 8] = take(cursor, 8, meter)?
        .try_into()
        .map_err(|_| I2paErrorV1::ExactWitnessMismatch)?;
    usize::try_from(u64::from_le_bytes(word)).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)
}
fn frame<'a>(cursor: &mut &'a [u8], meter: &mut I2paMeterV1) -> Result<&'a [u8], I2paErrorV1> {
    let n = number(cursor, meter)?;
    take(cursor, n, meter)
}

/// Independently parse and join every emitted row to source authority. This
/// uses neither the projection writer nor stored X to derive expected content.
pub(super) fn independently_validate(
    module: &MonoCatModule,
    encoded: Option<&[u8]>,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let mut expected = 0usize;
    for (_, origin) in module.source_definition_origins.iter().rev() {
        meter.charge(I2paMeteredResourceV1::SourceRecords, 1)?;
        if origin.is_some() {
            expected = add(expected, 1)?;
        }
    }
    let Some(mut cursor) = encoded else {
        return if expected == 0 {
            Ok(())
        } else {
            Err(I2paErrorV1::ExactWitnessMismatch)
        };
    };
    if expected == 0 {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    read(meter, mul(2, HEADER.len())?)?;
    if take(&mut cursor, HEADER.len(), meter)? != HEADER || number(&mut cursor, meter)? != expected
    {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    let mut previous: Option<&[u8]> = None;
    for _ in 0..expected {
        let key = frame(&mut cursor, meter)?;
        let census = frame(&mut cursor, meter)?;
        if let Some(prev) = previous {
            read(meter, add(prev.len(), key.len())?)?;
            if prev >= key {
                return Err(I2paErrorV1::NonCanonicalOrder);
            }
        }
        let mut found = false;
        for (_, value) in module.source_definition_origins.iter().rev() {
            meter.charge(I2paMeteredResourceV1::SourceRecords, 1)?;
            if let Some(origin) = value {
                let source_key = origin.executable().canonical_bytes();
                read(meter, add(source_key.len(), key.len())?)?;
                if source_key == key {
                    let source_census = origin.bound().generated_form_census().canonical_bytes();
                    read(meter, add(source_census.len(), census.len())?)?;
                    if found || source_census != census {
                        return Err(I2paErrorV1::ExactWitnessMismatch);
                    }
                    found = true;
                }
            }
        }
        if !found {
            return Err(I2paErrorV1::ExactWitnessMismatch);
        }
        previous = Some(key);
    }
    // Strict keys + unique source matches + equal cardinality establish the
    // complete bijection without a second freely deletable membership list.
    if !cursor.is_empty() {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::ids::DefId;
    use crate::pcg::source_identity::{
        BoundRootDeclarationAuthorityV1, SourceCompilationIdentityContextV1,
        SourceRootDeclarationOriginV1,
    };
    use cranelift_entity::EntityRef;

    // Raw source-component unit subject. These tests do not claim textual
    // admission, SET completeness, or an owning preparation transition.
    fn subject(lets: usize, lambdas: &[u16]) -> MonoCatModule {
        let context = SourceCompilationIdentityContextV1::new(
            vec!["C2".into()],
            vec!["Main".into()],
            Vec::new(),
        )
        .unwrap();
        let source = SourceRootDeclarationOriginV1::named_root(
            &context,
            context.entry_unit().clone(),
            "main".into(),
        )
        .unwrap();
        let bound = BoundRootDeclarationAuthorityV1::bind_with_generated_forms(
            &context, source, 0, lets, lambdas,
        )
        .unwrap();
        let origin = SourceExecutableDefinitionOriginV1::monomorphic(bound).unwrap();
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        module.source_identity_context = Some(context);
        module.source_definition_origins[DefId::new(0)] = Some(origin);
        module
    }

    fn extent(module: &MonoCatModule) -> usize {
        let origin = module.source_definition_origins[DefId::new(0)]
            .as_ref()
            .unwrap();
        HEADER.len()
            + 8
            + 8
            + origin.executable().canonical_bytes().len()
            + 8
            + origin
                .bound()
                .generated_form_census()
                .canonical_bytes()
                .len()
    }

    #[test]
    fn c2_exact_source_component_preserves_behavior_identity_and_binds_zero_census() {
        let base = subject(0, &[]);
        let changed = subject(1, &[0, 2]);
        let a = base.source_definition_origins[DefId::new(0)]
            .as_ref()
            .unwrap();
        let b = changed.source_definition_origins[DefId::new(0)]
            .as_ref()
            .unwrap();
        assert_eq!(
            a.bound().authority().canonical_bytes(),
            b.bound().authority().canonical_bytes()
        );
        assert_eq!(
            a.executable().canonical_bytes(),
            b.executable().canonical_bytes()
        );
        let first = project(&base, &mut I2paMeterV1::new(I2paLimitsV1::default()))
            .unwrap()
            .unwrap();
        let second = project(&changed, &mut I2paMeterV1::new(I2paLimitsV1::default()))
            .unwrap()
            .unwrap();
        assert_ne!(first, second);
        independently_validate(
            &base,
            Some(&first),
            &mut I2paMeterV1::new(I2paLimitsV1::default()),
        )
        .unwrap();
        independently_validate(
            &changed,
            Some(&second),
            &mut I2paMeterV1::new(I2paLimitsV1::default()),
        )
        .unwrap();
        for foreign in [Some(second.as_ref()), None] {
            assert_eq!(
                independently_validate(
                    &base,
                    foreign,
                    &mut I2paMeterV1::new(I2paLimitsV1::default())
                ),
                Err(I2paErrorV1::ExactWitnessMismatch)
            );
        }
        let mut trailing = first.to_vec();
        trailing.push(0);
        assert_eq!(
            independently_validate(
                &base,
                Some(&trailing),
                &mut I2paMeterV1::new(I2paLimitsV1::default())
            ),
            Err(I2paErrorV1::ExactWitnessMismatch)
        );
        assert!(
            project(
                &MonoCatModule::new(MonoCatGraph::new()),
                &mut I2paMeterV1::new(I2paLimitsV1::default())
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn c2_source_component_allocation_and_copy_have_independent_exact_allowances() {
        let module = subject(1, &[0, 2]);
        let original = module.source_definition_origins.clone();
        let output = extent(&module);
        // One preflight operation + four scalar operations for the one owner.
        // The next reconstruction debit reserves the whole output and cleanup.
        let prior_work = 1 + 4;
        let allocation = 2 * output;
        for shortage in [0, 1] {
            let mut limits = I2paLimitsV1::default();
            limits.reconstruction_work = prior_work + allocation - shortage;
            let mut meter = I2paMeterV1::new(limits);
            let result = project(&module, &mut meter);
            if shortage == 0 {
                assert_eq!(result.unwrap().unwrap().len(), output);
                assert_eq!(meter.counters.reconstruction_work, prior_work + allocation);
            } else {
                assert_eq!(
                    result,
                    Err(I2paErrorV1::ResourceLimitExceeded {
                        resource: "I2-P-A reconstruction work",
                        limit: limits.reconstruction_work
                    })
                );
                assert_eq!(meter.counters.reconstruction_work, prior_work);
                assert_eq!(meter.counters.canonical_output_bytes, 0);
                assert!(meter.counters.source_canonical_bytes > 0);
            }
            assert_eq!(module.source_definition_origins, original);
        }
        for shortage in [0, 1] {
            let mut limits = I2paLimitsV1::default();
            limits.canonical_output_bytes = output - shortage;
            let mut meter = I2paMeterV1::new(limits);
            let result = project(&module, &mut meter);
            if shortage == 0 {
                assert_eq!(result.unwrap().unwrap().len(), output);
            } else {
                assert_eq!(
                    result,
                    Err(I2paErrorV1::ResourceLimitExceeded {
                        resource: "I2-P-A canonical output bytes",
                        limit: output - 1
                    })
                );
                assert_eq!(meter.counters.canonical_output_bytes, 0);
                assert_eq!(meter.counters.reconstruction_work, prior_work + allocation);
            }
            assert_eq!(module.source_definition_origins, original);
        }
        assert_eq!(
            project(&module, &mut I2paMeterV1::new(I2paLimitsV1::default()))
                .unwrap()
                .unwrap()
                .len(),
            output
        );
    }

    #[test]
    fn c2_exact_envelope_has_its_own_allocation_allowance() {
        let root = EligibleTopologyRootV1::mint_session_selected(
            &mut i2pa_identity_session(),
            vec![4, 5],
            EntryDerivationModeV1::Baseline,
        )
        .unwrap();
        let transport = [6, 7];
        let forms = [8, 9, 10];
        // Two schema words + tag, then three u64-framed fields. These are
        // envelope operands, not the emitted events of a successful run.
        let size =
            4 + 4 + 1 + 8 + root.canonical_bytes().len() + 8 + transport.len() + 8 + forms.len();
        for shortage in [0, 1] {
            let mut limits = I2paLimitsV1::default();
            limits.reconstruction_work = 16 + 2 * size - shortage;
            let mut meter = I2paMeterV1::new(limits);
            let result =
                exact_source_payload_observed(&root, Some(&transport), Some(&forms), &mut meter);
            if shortage == 0 {
                let payload = result.unwrap();
                assert_eq!(payload.len(), size);
                assert_eq!(payload[8], 4);
                assert_eq!(&payload[payload.len() - forms.len()..], forms);
                assert_eq!(meter.counters.reconstruction_work, 16 + 2 * size);
            } else {
                assert_eq!(
                    result,
                    Err(I2paErrorV1::ResourceLimitExceeded {
                        resource: "I2-P-A reconstruction work",
                        limit: limits.reconstruction_work
                    })
                );
                assert_eq!(meter.counters.reconstruction_work, 16);
                assert_eq!(meter.counters.canonical_output_bytes, size);
                assert_eq!(meter.counters.source_canonical_bytes, forms.len());
            }
        }
        assert_eq!(
            exact_source_payload_observed(
                &root,
                Some(&transport),
                Some(&forms),
                &mut I2paMeterV1::new(I2paLimitsV1::default())
            )
            .unwrap()
            .len(),
            size
        );
    }
}
