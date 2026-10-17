use super::*;
// Public-API cases also included by the test-only Loom receiving adapter, so
// the same owning selections run in its source-bound lib-test binary.
fn expr(g: &NormalizedExportV1, r: LeanExprRef) -> Result<&LeanExprV1, Refusal> {
    g.exprs.get(r.0 as usize).ok_or(Refusal::Reference)
}
fn constant(g: &NormalizedExportV1, r: LeanExprRef) -> Result<usize, Refusal> {
    let LeanExprV1::Const { declaration, .. } = expr(g, r)? else {
        return Err(Refusal::Type);
    };
    let n = g.names.qualified(*declaration);
    g.declarations
        .iter()
        .position(|d| d.qualified_name == n)
        .ok_or(Refusal::UnknownConstant)
}

const CAPTURE: &[u8] = include_bytes!("../../tests/fixtures/m1_bump.ndjson");
const MODULE: &str = include_str!("../../tests/fixtures/m1_module.lean");
fn subject() -> (NormalizedExportV1, usize) {
    let raw = decode(CAPTURE).unwrap();
    assert!(raw.unresolved_constants().is_empty());
    let g = normalize_within(&raw, NormalizeBudget { max_work: 10_000 }).unwrap();
    let roots = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| d.declaration_kind == LeanDeclarationKind::Definition)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(roots.len(), 1);
    (g, roots[0])
}
fn context() -> Option<FreshModule<'static>> {
    Some(FreshModule { source: MODULE })
}
fn inner(g: &NormalizedExportV1, r: usize) -> LeanExprRef {
    match expr(g, g.declarations[r].body.unwrap()).unwrap() {
        LeanExprV1::Lambda { body, .. } => *body,
        _ => panic!("fixture lambda"),
    }
}

#[test]
fn m1_authentic_graph_derivation_and_variants() {
    let (g, r) = subject();
    let t = translate(&g, r, context()).unwrap();
    assert_eq!(check(&g, r, context(), &t).unwrap().successors, 1);
    println!(
        "M1_DERIVATION authentic source={:?} receipt={:?}",
        t.source, t.receipt
    );
    let mut two = g.clone();
    let old = inner(&two, r);
    let fun = match expr(&two, old).unwrap() {
        LeanExprV1::App { function, .. } => *function,
        _ => panic!(),
    };
    let added = LeanExprRef(two.exprs.len().try_into().unwrap());
    let mut expressions = two.exprs.to_vec();
    expressions.push(LeanExprV1::App {
        function: fun,
        argument: old,
    });
    two.exprs = expressions.into();
    let lambda = two.declarations[r].body.unwrap();
    if let LeanExprV1::Lambda { body, .. } = &mut two.exprs[lambda.0 as usize] {
        *body = added;
    }
    let ctx = Some(FreshModule {
        source: "def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ (Nat.succ n)",
    });
    let double = translate(&two, r, ctx).unwrap();
    assert_ne!(t.source, double.source);
    assert_eq!(check(&two, r, ctx, &double).unwrap().successors, 2);
    assert_eq!(check(&two, r, ctx, &t), Err(Refusal::SourceOutputMismatch));
    let mut identity = g.clone();
    let local = match expr(&identity, inner(&identity, r)).unwrap() {
        LeanExprV1::App { argument, .. } => *argument,
        _ => panic!(),
    };
    if let LeanExprV1::Lambda { body, .. } = &mut identity.exprs[lambda.0 as usize] {
        *body = local;
    }
    let ctx = Some(FreshModule {
        source: "def LeanLoomM1.bump (n : Nat) : Nat := n",
    });
    let id = translate(&identity, r, ctx).unwrap();
    assert_eq!(check(&identity, r, ctx, &id).unwrap().successors, 0);
    assert_ne!(id.source, t.source);
    assert!(id.source.contains("add{m1_arg0,0}"));
    let mut bad_identity = id.clone();
    bad_identity.source = bad_identity.source.replace(",0}", ",1}");
    assert_eq!(
        check(&identity, r, ctx, &bad_identity),
        Err(Refusal::SourceOutputMismatch)
    );
    let renamed = String::from_utf8(CAPTURE.to_vec())
        .unwrap()
        .replace("\"str\":\"bump\"", "\"str\":\"renamed\"");
    let renamed = normalize_within(
        &decode(renamed.as_bytes()).unwrap(),
        NormalizeBudget { max_work: 10_000 },
    )
    .unwrap();
    let ctx = Some(FreshModule {
        source: "def LeanLoomM1.renamed (n : Nat) : Nat := Nat.succ n",
    });
    let renamed_t = translate(&renamed, r, ctx).unwrap();
    assert_eq!(renamed_t.source, t.source);
    check(&renamed, r, ctx, &renamed_t).unwrap();
}

#[test]
fn m1_refuses_unsupported_terms_and_kernel_substitution() {
    let (g, r) = subject();
    let at = inner(&g, r);
    let (fun, local) = match expr(&g, at).unwrap() {
        LeanExprV1::App { function, argument } => (*function, *argument),
        _ => panic!(),
    };
    let mut wrong = g.clone();
    wrong.exprs[local.0 as usize] = LeanExprV1::Local { de_bruijn_index: 1 };
    assert_eq!(translate(&wrong, r, context()), Err(Refusal::WrongBinder));
    let mut rec = g.clone();
    let rec_name = LeanNameRef(5);
    rec.exprs[fun.0 as usize] = LeanExprV1::Const {
        declaration: rec_name,
        universe_arguments: Box::new([]),
    };
    assert_eq!(translate(&rec, r, context()), Err(Refusal::Recursor));
    let mut unknown = g.clone();
    let fresh = LeanNameRef(unknown.names.entries.len().try_into().unwrap());
    let mut names = unknown.names.entries.to_vec();
    names.push(LeanNameEntryV1::Child {
        parent: LeanNameRef(0),
        segment: LeanNameSegmentV1::String("Unresolved".into()),
    });
    unknown.names.entries = names.into();
    unknown.exprs[fun.0 as usize] = LeanExprV1::Const {
        declaration: fresh,
        universe_arguments: Box::new([]),
    };
    assert_eq!(
        translate(&unknown, r, context()),
        Err(Refusal::UnknownConstant)
    );
    let mut missing = g.clone();
    let succ = constant(&g, fun).unwrap();
    let mut declarations = missing.declarations.to_vec();
    declarations.remove(succ);
    missing.declarations = declarations.into();
    assert_eq!(
        translate(&missing, r.saturating_sub(1), context()),
        Err(Refusal::UnknownConstant)
    );
    let mut impostor = g.clone();
    if let LeanKernelFactsV1::Constructor { index, .. } = &mut impostor.declarations[succ].kernel {
        *index = 0;
    }
    assert_eq!(translate(&impostor, r, context()), Err(Refusal::NatRecord));
    let mut wrong_type = g.clone();
    wrong_type.declarations[r].declared_type = local;
    assert_eq!(translate(&wrong_type, r, context()), Err(Refusal::Type));
    let mut malformed = g.clone();
    if let LeanExprV1::App { argument, .. } = &mut malformed.exprs[at.0 as usize] {
        *argument = LeanExprRef(u32::MAX);
    }
    assert_eq!(translate(&malformed, r, context()), Err(Refusal::Reference));
}

#[test]
fn m1_refuses_unknown_override_context_and_output_substitution() {
    let (g, r) = subject();
    assert_eq!(
        translate(&g, r, None),
        Err(Refusal::UnknownExecutionContext)
    );
    let attribute = "@[implemented_by Other] def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ n";
    assert_eq!(
        translate(&g, r, Some(FreshModule { source: attribute })),
        Err(Refusal::FreshSource)
    );
    let mut overridden = g.clone();
    overridden.declarations[r].execution_status = Provided::Present(LeanExecutionStatusV1::Unsafe);
    assert_eq!(translate(&overridden, r, context()), Err(Refusal::Override));
    let t = translate(&g, r, context()).unwrap();
    for changed in [
        t.source.replace("add{", "sub{"),
        t.source.replace(",1}", ",2}"),
        format!("{}0", t.source),
    ] {
        let mut bad = t.clone();
        bad.source = changed;
        assert_eq!(
            check(&g, r, context(), &bad),
            Err(Refusal::SourceOutputMismatch)
        );
    }
    let mut receipt = t.clone();
    receipt.receipt.mappings[0].end += 1;
    assert_eq!(check(&g, r, context(), &receipt), Err(Refusal::Receipt));
    let mut receipt = t.clone();
    receipt.receipt.mappings.pop();
    assert_eq!(check(&g, r, context(), &receipt), Err(Refusal::Receipt));
    assert_eq!(
        check(
            &g,
            r,
            Some(FreshModule {
                source: "def LeanLoomM1.bump (n : Nat) : Nat := n"
            }),
            &t
        ),
        Err(Refusal::FreshSource)
    );
}

#[test]
fn m1_input_domain_refusals_and_boundaries() {
    for n in 0..=255i64 {
        assert_eq!(input(&n.to_string()), Ok(n));
        assert_eq!(input_i64(n), Ok(n));
    }
    for s in [
        "",
        "-1",
        "+1",
        "00",
        "1.0",
        " 1",
        "1 ",
        "256",
        "999999999999999999999999999999999999999",
    ] {
        assert!(input(s).is_err(), "{s}");
    }
    for n in [-1, 256, i64::MIN, i64::MAX] {
        assert_eq!(input_i64(n), Err(Refusal::OutOfDomain));
    }
}
