// Included in ndjson_monoid.rs; all tests are new F author cases.
fn pb9_diag_limits() -> ndjson::DeclarationReferenceLimits {
    ndjson::DeclarationReferenceLimits {
        work: 100000,
        rows: 1000,
        storage_bytes: 100000,
    }
}

#[test]
fn pb9_group_reference_diagnostics_preserve_all() {
    let input = export_text(&[
        r#"{"in":1,"str":{"pre":0,"str":"owner"}}"#,
        r#"{"in":2,"str":{"pre":0,"str":"missing"}}"#,
        r#"{"ie":0,"sort":0}"#,
        r#"{"def":{"all":[2,2],"hints":"opaque","levelParams":[],"name":1,"safety":"safe","type":0,"value":0}}"#,
    ]);
    let export = ndjson::decode(&input).unwrap();
    let before = export.encode();
    assert!(export.unresolved_constants().is_empty());
    let audit = export
        .unresolved_declaration_references(pb9_diag_limits())
        .unwrap();
    assert_eq!(audit.rows.len(), 2);
    assert!(
        audit.rows.iter().all(|r| r.target == ndjson::NameIdx(2)
            && r.role == ndjson::DeclarationReferenceRole::AllGroup)
    );
    assert_eq!(
        audit.rows.iter().map(|r| r.position).collect::<Vec<_>>(),
        [0, 1]
    );
    let n = normalized::normalize_within(&export, NormalizeBudget { max_work: 1000 }).unwrap();
    assert!(n.declarations[0].direct_dependencies.is_empty());
    assert_eq!(
        n.declarations[0]
            .declaration_group
            .as_ref()
            .unwrap()
            .members
            .len(),
        2
    );
    assert_eq!(export.encode(), before);
}

#[test]
fn pb9_group_reference_identity_and_cycles() {
    let input = export_text(&[
        r#"{"in":1,"str":{"pre":0,"str":"a"}}"#,
        r#"{"in":2,"str":{"pre":0,"str":"b"}}"#,
        r#"{"in":3,"num":{"i":7,"pre":0}}"#,
        r#"{"in":4,"str":{"pre":0,"str":"7"}}"#,
        r#"{"in":5,"str":{"pre":0,"str":"_private.X.0.secret"}}"#,
        r#"{"ie":0,"sort":0}"#,
        r#"{"def":{"all":[1,2,3,4,5,3],"hints":"opaque","levelParams":[],"name":1,"safety":"safe","type":0,"value":0}}"#,
        r#"{"def":{"all":[1,2],"hints":"opaque","levelParams":[],"name":2,"safety":"safe","type":0,"value":0}}"#,
    ]);
    let export = ndjson::decode(&input).unwrap();
    let audit = export
        .unresolved_declaration_references(pb9_diag_limits())
        .unwrap();
    assert_eq!(
        audit.rows.iter().map(|r| r.target.0).collect::<Vec<_>>(),
        [3, 4, 5, 3]
    );
    assert_ne!(export.names[3], export.names[4]);
    let exact = ndjson::DeclarationReferenceLimits {
        work: audit.work,
        ..pb9_diag_limits()
    };
    assert_eq!(
        export
            .unresolved_declaration_references(exact)
            .unwrap()
            .rows,
        audit.rows
    );
    for limits in [
        ndjson::DeclarationReferenceLimits {
            work: exact.work - 1,
            ..exact
        },
        ndjson::DeclarationReferenceLimits { rows: 3, ..exact },
        ndjson::DeclarationReferenceLimits {
            storage_bytes: 0,
            ..exact
        },
    ] {
        assert!(export.unresolved_declaration_references(limits).is_err());
    }
}

#[test]
fn pb9_field_gap_projection_matches_normalizer() {
    let input = include_bytes!("../fixtures/pb9_t0.ndjson");
    let export = ndjson::decode(input).unwrap();
    let n = normalized::normalize_within(&export, NormalizeBudget { max_work: 1000000 }).unwrap();
    assert_eq!(n.declarations.len(), 34);
    let a = &n.source_artifact;
    assert_eq!(
        a.package_name,
        Provided::Absent(ExportGap::PackageNotExported)
    );
    assert_eq!(
        a.package_version,
        Provided::Absent(ExportGap::PackageNotExported)
    );
    assert_eq!(
        a.module_name,
        Provided::Absent(ExportGap::ModuleNotExported)
    );
    assert_eq!(
        a.source_content_hash,
        Provided::Absent(ExportGap::SourceContentNotExported)
    );
    assert_eq!(
        a.environment_fingerprint,
        Provided::Absent(ExportGap::EnvironmentFingerprintUndecided)
    );
    for d in &n.declarations {
        assert_eq!(
            d.binders,
            Provided::Absent(ExportGap::TelescopePolicyUndecided)
        );
        assert_eq!(
            d.attributes,
            Provided::Absent(ExportGap::AttributesNotExported)
        );
        assert_eq!(
            d.instance_metadata,
            Provided::Absent(ExportGap::InstanceMetadataNotExported)
        );
        assert_eq!(
            d.normalized_fingerprint,
            Provided::Absent(ExportGap::FingerprintContractUndecided)
        );
        assert_eq!(
            d.transparency,
            Provided::Absent(ExportGap::ReducibilityStatusNotExported)
        );
        assert_eq!(
            d.execution_status,
            Provided::Absent(ExportGap::ExecutionQualifiersNotExported)
        );
    }
    let mut absent = 0;
    for e in &n.exprs {
        match e {
            normalized::LeanExprV1::Lambda { binder, .. }
            | normalized::LeanExprV1::Pi { binder, .. } => {
                if binder.role == Provided::Absent(ExportGap::StructureAndClassInfoNotExported) {
                    absent += 1;
                }
            }
            _ => {}
        }
    }
    assert_eq!(absent, 199);
    // Preserve the two known exceptions: kernel opaque and unsafe/partial.
    let e = ndjson::decode(SYNTHETIC.as_bytes()).unwrap();
    let n = normalized::normalize(&e);
    assert_eq!(
        n.declarations[1].transparency,
        Provided::Present(LeanTransparencyV1::Opaque)
    );
    assert_eq!(
        n.declarations[1].execution_status,
        Provided::Present(LeanExecutionStatusV1::Unsafe)
    );
    assert_eq!(
        n.declaration(&name("d")).unwrap().execution_status,
        Provided::Present(LeanExecutionStatusV1::Partial)
    );
}

#[test]
fn pb9_unknown_sidecar_is_not_wire_admission() {
    for line in [
        r#"{"package":"Mathlib"}"#,
        r#"{"module":"Mathlib.Analysis"}"#,
        r#"{"attributes":[]}"#,
        r#"{"ie":0,"sort":0,"instance":true}"#,
    ] {
        assert!(ndjson::decode(&export_text(&[line])).is_err());
    }
    let version = std::str::from_utf8(SLICE)
        .unwrap()
        .replace("3.1.0", "4.0.0");
    assert!(ndjson::decode(version.as_bytes()).is_err());
}
