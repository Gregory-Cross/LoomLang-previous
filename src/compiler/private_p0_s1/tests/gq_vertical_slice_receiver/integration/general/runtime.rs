//! General runtime account: R3 cost proof with the additional acyclic shape.
use super::*;
pub(super) fn quote(s: &Submission, r: &Request) -> Result<template::Quote> {
    if matches!(r.nodes[r.root], Node::Cat(..)) {
        return source_quote(s, r);
    }
    let tree = ast(&s.source).map_err(|_| Refusal::LinkedShape)?;
    require(
        tree.len() == 1 && tree[0].name == "fn" && tree[0].args.len() == 3 && tree[0].args[0].text() == "main",
        Refusal::LinkedShape,
    )?;
    let body = &tree[0].args[2];
    let mut quote = template::Quote::default();
    fn walk(t: &Ast, q: &mut template::Quote) -> Result<()> {
        if !t.args.is_empty() {
            if let Some(p) = template::source_primitive(&t.name) {
                *q.core.entry(p).or_default() += 1;
            } else {
                require(matches!(t.name.as_str(), "" | "if" | "p0_field"), Refusal::LinkedShape)?;
            }
        }
        if t.name == "if" {
            q.conditionals += 1;
        }
        for a in &t.args {
            walk(a, q)?;
        }
        Ok(())
    }
    walk(body, &mut quote)?;
    // Acyclic canonical leaf: no calls/tails, at most one condition per AST
    // conditional and at most eight transport operations per syntax node.
    // The source-owned analyzer also enforces all quoted actual counts.
    quote.exits = quote.conditionals + 1;
    quote.instructions = 64 + 8 * body.nodes();
    quote.blocks = 8 + 2 * quote.conditionals;
    quote.paths = 32 + 3 * quote.conditionals + quote.exits;
    quote.steps = quote.instructions + 8 * body.nodes() + quote.exits + 128;
    Ok(quote)
}
pub(super) fn bound(m: &crate::lir::module::LirModule, a: &Checked) -> Result<Bound> {
    // Semantic call authority remains the compiler's complete source replay.
    m.private_p0_s1
        .as_ref()
        .ok_or(Refusal::LinkedShape)?
        .validate_module_structure(m)?;
    let initializer = m.private_p0_s1.as_ref().ok_or(Refusal::LinkedShape)?.roots()[0];
    let entries = m
        .functions
        .iter()
        .filter(|(_, f)| f.abi_signature.params.len() == 3 && f.abi_signature.returns.len() == 3)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    require(entries.len() == 1, Refusal::LinkedShape)?;
    let entry = entries[0];
    let loops = m
        .functions
        .values()
        .filter(|f| f.abi_signature.params.len() == 6 && f.abi_signature.returns.len() == 3)
        .count();
    require(
        loops == usize::from(matches!(a.request.nodes[a.request.root], Node::Cat(..))),
        Refusal::LinkedShape,
    )?;
    for (id, f) in m.functions.iter() {
        if f.abi_signature.params.len() == 3 || f.abi_signature.params.len() == 6 {
            require(
                f.abi_signature
                    .params
                    .iter()
                    .skip(1)
                    .all(|p| p.ty == crate::lir::types::LirType::I64)
                    && f.abi_signature
                        .returns
                        .iter()
                        .all(|p| p.ty == crate::lir::types::LirType::I64),
                Refusal::LinkedShape,
            )?;
        }
        println!(
            "GQ_GENERAL_FUNCTION {}",
            json!({"function":format!("{id:?}"),"origin":format!("{:?}",f.origin),"params":f.abi_signature.params.len(),"returns":f.abi_signature.returns.len(),"blocks":f.blocks.len(),"instructions":f.instructions.len()})
        );
    }
    let fingerprint = json!({"compiler":COMPILER,"profile":PROFILE,"request":a.request.id,
        "roots":m.private_p0_s1.as_ref().unwrap().roots().iter().map(|id|format!("{id:?}")).collect::<Vec<_>>(),
        "functions":m.functions.iter().map(|(id,f)|json!({"id":format!("{id:?}"),"origin":format!("{:?}",f.origin),"abi":format!("{:?}",f.abi_signature),"entry":format!("{:?}",f.entry_block),
            "instructions":f.instructions.iter().map(|(id,i)|json!({"id":format!("{id:?}"),"operation":format!("{:?}",i.operation),"results":format!("{:?}",i.results)})).collect::<Vec<_>>(),
            "blocks":f.blocks.iter().map(|(id,b)|json!({"id":format!("{id:?}"),"params":format!("{:?}",b.params),"instructions":format!("{:?}",b.instructions),"terminator":format!("{:?}",b.terminator.as_ref().map(|t|&t.operation))})).collect::<Vec<_>>()
        })).collect::<Vec<_>>()});
    let raw = canonical(&fingerprint);
    let path = PathBuf::from(std::env::var("GQ_RECEIVER_DIR")?).join(format!("{}.lir-functions.json", a.request.id));
    std::fs::write(&path, &raw)?;
    println!(
        "GQ_GENERAL_LIR {}",
        json!({"request":a.request.id,"sha256":digest(&raw),"bytes":raw.len(),"scope":"actual executable function bodies, ABI, roots and origins; not a complete allocation/representation-metadata digest"})
    );
    fn cost(
        m: &crate::lir::module::LirModule,
        id: crate::lir::ids::LirFunctionId,
        h: u64,
        stack: &mut Vec<crate::lir::ids::LirFunctionId>,
    ) -> Result<u64> {
        require(!stack.contains(&id), Refusal::LinkedShape)?;
        stack.push(id);
        let f = &m.functions[id];
        let mut edges = vec![Vec::new(); f.blocks.len()];
        let mut lower_numbered = 0;
        for (i, b) in f.blocks.iter() {
            let t = &b.terminator.as_ref().ok_or(Refusal::LinkedShape)?.operation;
            edges[i.index()] = match t {
                Terminator::Jump { target, .. } => vec![*target],
                Terminator::Branch {
                    then_target,
                    else_target,
                    ..
                } => vec![*then_target, *else_target],
                Terminator::Return { .. } => vec![],
                _ => return Err(Refusal::LinkedShape.into()),
            };
            for target in &edges[i.index()] {
                require(target.index() < f.blocks.len(), Refusal::LinkedShape)?;
                lower_numbered += usize::from(target.index() <= i.index());
            }
        }
        fn walk(
            id: crate::lir::ids::BlockId,
            edges: &[Vec<crate::lir::ids::BlockId>],
            state: &mut [u8],
            back: &mut Vec<(crate::lir::ids::BlockId, crate::lir::ids::BlockId)>,
        ) {
            state[id.index()] = 1;
            for &target in &edges[id.index()] {
                if state[target.index()] == 0 {
                    walk(target, edges, state, back);
                } else if state[target.index()] == 1 {
                    back.push((id, target));
                }
            }
            state[id.index()] = 2;
        }
        let mut state = vec![0; f.blocks.len()];
        let mut backedges = Vec::new();
        walk(
            f.entry_block.ok_or(Refusal::LinkedShape)?,
            &edges,
            &mut state,
            &mut backedges,
        );
        for i in 0..state.len() {
            if state[i] == 0 {
                walk(crate::lir::ids::BlockId::new(i), &edges, &mut state, &mut backedges);
            }
        }
        let cyclic = !backedges.is_empty();
        let mut header = None;
        for &(origin, target) in &backedges {
            let t = &f.blocks[origin].terminator.as_ref().unwrap().operation;
            let params = &f.blocks[target].params;
            require(
                matches!(t,Terminator::Jump{args,..} if args.len()==params.len())
                    && f.abi_signature.params.len() == 6
                    && (params.len() == 5 || params.len() == 6)
                    && params
                        .iter()
                        .filter(|v| f.values[**v].lir_type == crate::lir::types::LirType::I64)
                        .count()
                        == 5
                    && params.iter().all(|v| {
                        matches!(
                            f.values[*v].lir_type,
                            crate::lir::types::LirType::I64 | crate::lir::types::LirType::EnvironmentRef
                        )
                    }),
                Refusal::LinkedShape,
            )?;
            if let Some(prior) = header {
                require(prior == target, Refusal::LinkedShape)?;
            } else {
                header = Some(target);
            }
        }
        if f.abi_signature.params.len() == 6 && f.abi_signature.returns.len() == 3 {
            require(cyclic, Refusal::LinkedShape)?;
        }
        println!(
            "GQ_GENERAL_CFG {}",
            json!({"function":format!("{id:?}"),"lower_numbered_edges":lower_numbered,"dfs_backedges":backedges.len(),"header":format!("{header:?}"),"sweeps":if cyclic{h+2}else{1}})
        );
        let mut n = f.blocks.values().map(|b| b.instructions.len() as u64 + 1).sum::<u64>();
        for i in f.instructions.values() {
            match &i.operation {
                Instruction::CallStatic { function, .. } => {
                    n = n
                        .checked_add(cost(m, *function, h, stack)?)
                        .ok_or(Refusal::LinkedShape)?
                }
                Instruction::CallIndirect { signature, .. } => {
                    // Account-only overapproximation: sum every module function
                    // with the actual physical signature. This selects/authorizes
                    // no callee; source replay and the interpreter own that gate.
                    let candidates = m
                        .functions
                        .iter()
                        .filter(|(_, candidate)| candidate.abi_signature == m.abi_signatures[*signature])
                        .map(|(id, _)| id)
                        .collect::<Vec<_>>();
                    require(!candidates.is_empty(), Refusal::LinkedShape)?;
                    println!(
                        "GQ_GENERAL_CALL {}",
                        json!({"owner":format!("{id:?}"),"signature":format!("{signature:?}"),"account_only_candidates":candidates.iter().map(|x|format!("{x:?}")).collect::<Vec<_>>()})
                    );
                    for candidate in candidates {
                        n = n
                            .checked_add(cost(m, candidate, h, stack)?)
                            .ok_or(Refusal::LinkedShape)?;
                    }
                }
                _ => {}
            }
        }
        stack.pop();
        Ok(n.checked_mul(if cyclic { h + 2 } else { 1 })
            .ok_or(Refusal::LinkedShape)?)
    }
    let h = a.request.summaries[a.request.root].h as u64;
    let init = cost(m, initializer, h, &mut vec![])?;
    let each = cost(m, entry, h, &mut vec![])?;
    let total = init
        .checked_add(
            each.checked_mul(a.invocations.len() as u64)
                .ok_or(Refusal::LinkedShape)?,
        )
        .ok_or(Refusal::LinkedShape)?;
    require(total <= 5_000_000, Refusal::LinkedShape)?;
    println!(
        "GQ_GENERAL_BOUND {}",
        json!({"init":init,"each":each,"count":a.invocations.len(),"total":total,"height":h,"basis":"actual linked blocks/instructions, DFS cycle cuts, conservative acyclic call-cost graph; each cyclic scalar function <= h+2 sweeps, certified initial fuel h+1 and checked full-frame decrements"})
    );
    Ok(Bound {
        init,
        each,
        total,
        entry,
        initializer,
    })
}
