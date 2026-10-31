use super::*;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Signature {
    pub args: Vec<u32>,
    pub result: u32,
}
#[derive(Debug)]
pub(super) struct Template {
    pub domain: u16,
    pub parameters: u32,
    pub sorts: usize,
    pub signatures: Vec<Signature>,
    pub variables: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Occurrence {
    pub kind: u8,
    pub slot: u32,
    pub template: Key,
    pub universes: Vec<Vec<u8>>,
    pub sorts: Vec<u32>,
    pub operations: Vec<u32>,
    pub key: Key,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Structure {
    pub populations: [usize; 3],
    pub occurrences: Vec<Occurrence>,
}
pub(super) struct Model<'a> {
    pub bytes: BTreeMap<Key, &'a [u8]>,
    pub templates: BTreeMap<Key, Template>,
    pub structures: BTreeMap<Key, Structure>,
    pub declarations: BTreeMap<Key, (Key, Vec<u8>)>,
    pub views: [Key; 2],
}

fn universe(c: &mut Cursor<'_>, parameters: u32) -> Result<Vec<u8>> {
    let start = c.at;
    let mut todo = vec![1u32];
    while let Some(depth) = todo.pop() {
        c.tick()?;
        if depth > c.depth {
            return Err(Error::Bound("universe depth"));
        }
        match c.byte()? {
            0 => (),
            1 => todo.push(depth.checked_add(1).ok_or(Error::Bound("depth overflow"))?),
            2 => need(c.u32()? < parameters, "universe parameter")?,
            3 | 4 => {
                let d = depth.checked_add(1).ok_or(Error::Bound("depth overflow"))?;
                todo.push(d);
                todo.push(d)
            }
            _ => return Err(Error::Format("universe tag")),
        }
    }
    Ok(c.bytes[start..c.at].to_vec())
}
fn universes(c: &mut Cursor<'_>, parameters: u32) -> Result<Vec<Vec<u8>>> {
    let n = c.n64(1)?;
    let mut v = vec_for(n)?;
    for _ in 0..n {
        v.push(universe(c, parameters)?)
    }
    Ok(v)
}
fn indices(c: &mut Cursor<'_>, bound: usize) -> Result<Vec<u32>> {
    let n = c.n64(4)?;
    let mut v = vec_for(n)?;
    for _ in 0..n {
        c.tick()?;
        let i = c.u32()?;
        need((i as usize) < bound, "index range")?;
        v.push(i)
    }
    Ok(v)
}
fn signature(c: &mut Cursor<'_>, sorts: usize) -> Result<Signature> {
    c.tick()?;
    let args = indices(c, sorts)?;
    let result = c.u32()?;
    need((result as usize) < sorts, "result sort")?;
    need(matches!(c.byte()?, 1 | 2), "application convention")?;
    Ok(Signature { args, result })
}
fn term(c: &mut Cursor<'_>, variables: &[u32], operations: &[Signature]) -> Result<u32> {
    let mut todo = vec![(None, 1u32)];
    let mut root = None;
    while let Some((expected, depth)) = todo.pop() {
        c.tick()?;
        if depth > c.depth {
            return Err(Error::Bound("term depth"));
        }
        let sort = match c.byte()? {
            0 => *variables
                .get(c.u32()? as usize)
                .ok_or(Error::Format("term variable"))?,
            1 => {
                let op = operations
                    .get(c.u32()? as usize)
                    .ok_or(Error::Format("term operation"))?;
                let n = c.n64(5)?;
                need(n == op.args.len(), "term arity")?;
                let d = depth
                    .checked_add(1)
                    .ok_or(Error::Bound("term depth overflow"))?;
                for &arg in op.args.iter().rev() {
                    todo.push((Some(arg), d))
                }
                op.result
            }
            _ => return Err(Error::Format("term tag")),
        };
        if let Some(expected) = expected {
            need(sort == expected, "term sort")?
        }
        if root.is_none() {
            root = Some(sort)
        }
    }
    root.ok_or(Error::Format("empty term"))
}
pub(super) fn template(bytes: &[u8], caps: Caps) -> Result<Template> {
    let k = key(bytes)?;
    need(matches!(k.domain, 0x0101..=0x0103), "template kind")?;
    let mut c = object(bytes, k.domain, caps)?;
    c.tick()?;
    let parameters = c.u32()?;
    let mut signatures = Vec::new();
    let mut variables = 0;
    let sorts;
    if k.domain == 0x0101 {
        universe(&mut c, parameters)?;
        sorts = 0
    } else {
        sorts = universes(&mut c, parameters)?.len();
        if k.domain == 0x0102 {
            signatures.push(signature(&mut c, sorts)?)
        } else {
            let n = c.n64(13)?;
            signatures = vec_for(n)?;
            for _ in 0..n {
                signatures.push(signature(&mut c, sorts)?)
            }
            let vars = indices(&mut c, sorts)?;
            variables = vars.len();
            let left = term(&mut c, &vars, &signatures)?;
            let right = term(&mut c, &vars, &signatures)?;
            need(left == right, "equation sort")?
        }
    }
    c.done()?;
    Ok(Template {
        domain: k.domain,
        parameters,
        sorts,
        signatures,
        variables,
    })
}
pub(super) fn structure(
    bytes: &[u8],
    caps: Caps,
    templates: &BTreeMap<Key, Template>,
) -> Result<Structure> {
    let owner = key(bytes)?;
    let mut c = object(bytes, 0x0104, caps)?;
    c.tick()?;
    let parameters = c.u32()?;
    let mut populations = [0; 3];
    let mut occurrences = Vec::new();
    for kind in 0..3 {
        let n = c.n64(42 + 8 * kind)?;
        populations[kind] = n;
        for slot in 0..n {
            c.tick()?;
            let reference = c.reference(Some(0x0101 + kind as u16))?;
            let t = templates
                .get(&reference)
                .ok_or(Error::Mismatch("missing occurrence template"))?;
            let univ = universes(&mut c, parameters)?;
            need(
                univ.len() == t.parameters as usize,
                "universe substitution count",
            )?;
            let sorts = if kind > 0 {
                indices(&mut c, populations[0])?
            } else {
                Vec::new()
            };
            let operations = if kind > 1 {
                indices(&mut c, populations[1])?
            } else {
                Vec::new()
            };
            need(sorts.len() == t.sorts, "sort substitution count")?;
            if kind == 2 {
                need(
                    operations.len() == t.signatures.len(),
                    "operation substitution count",
                )?
            }
            let slot = u32::try_from(slot).map_err(|_| Error::Bound("occurrence slot"))?;
            let mut preimage = header(0x0105);
            owner.append(&mut preimage);
            preimage.push(kind as u8);
            preimage.extend(slot.to_le_bytes());
            occurrences.push(Occurrence {
                kind: kind as u8,
                slot,
                template: reference,
                universes: univ,
                sorts,
                operations,
                key: Key {
                    domain: 0x0105,
                    hash: digest(&preimage),
                },
            });
        }
    }
    c.done()?;
    Ok(Structure {
        populations,
        occurrences,
    })
}
fn declaration(bytes: &[u8], caps: Caps, context: &Context) -> Result<(Key, Vec<u8>)> {
    let mut c = object(bytes, 0x0106, caps)?;
    need(c.byte()? == 0, "foreign anchor kind")?;
    equal(
        c.take(32)? == context.digest && c.u64()? == context.length,
        "declaration source anchor",
    )?;
    need(c.n64(1)? == 1, "fixed structured name length")?;
    need(c.byte()? == 0, "native name text tag")?;
    let n = c.n64(1)?;
    let name = c.take(n)?.to_vec();
    need(
        name == b"Semigroup" || name == b"Monoid",
        "CORE-1 structured name",
    )?;
    let structure = c.reference(Some(0x0104))?;
    c.done()?;
    Ok((structure, name))
}
pub(super) fn model<'a>(source: &'a [Vec<u8>], caps: Caps, context: &Context) -> Result<Model<'a>> {
    need(source.len() == 10, "ten source members")?;
    let mut bytes = BTreeMap::new();
    let mut templates = BTreeMap::new();
    let mut structures = BTreeMap::new();
    let mut declarations = BTreeMap::new();
    for body in source {
        let k = key(body)?;
        need(
            matches!(k.domain, 0x0101..=0x0104 | 0x0106),
            "content-only location",
        )?;
        need(
            bytes.insert(k, body.as_slice()).is_none(),
            "duplicate content key",
        )?;
        if k.domain <= 0x0103 {
            templates.insert(k, template(body, caps)?);
        }
    }
    for (&k, &body) in &bytes {
        if k.domain == 0x0104 {
            structures.insert(k, structure(body, caps, &templates)?);
        }
        if k.domain == 0x0106 {
            declarations.insert(k, declaration(body, caps, context)?);
        }
    }
    need(
        templates.len() == 6 && structures.len() == 2 && declarations.len() == 2,
        "6/2/2 source inventory",
    )?;
    let views = [b"Semigroup".as_slice(), b"Monoid".as_slice()].map(|name| {
        declarations
            .values()
            .find_map(|(key, n)| (n == name).then_some(*key))
    });
    let views = [
        views[0].ok_or(Error::Mismatch("Semigroup declaration"))?,
        views[1].ok_or(Error::Mismatch("Monoid declaration"))?,
    ];
    need(
        views[0] != views[1] && views.iter().all(|k| structures.contains_key(k)),
        "two source structures",
    )?;
    Ok(Model {
        bytes,
        templates,
        structures,
        declarations,
        views,
    })
}
pub(super) fn pair<'a>(
    artifact: &'a [u8],
    publication: &[u8],
    source: &[Vec<u8>],
    caps: Caps,
    context: &Context,
) -> Result<&'a [u8]> {
    let mut c = object(artifact, 0x0305, caps)?;
    need(c.n64(63)? == 12, "artifact ten content plus two manifests")?;
    let mut objects = BTreeMap::new();
    let mut previous = None;
    for _ in 0..12 {
        c.tick()?;
        let n = c.n64(1)?;
        let body = c.take(n)?;
        let k = key(body)?;
        need(
            matches!(k.domain, 0x0101..=0x0104 | 0x0106 | 0x0301 | 0x0302),
            "artifact object location",
        )?;
        if let Some(old) = previous {
            need(old < k, "artifact strict typed-key order")?
        }
        previous = Some(k);
        objects.insert(k, body);
    }
    need(c.n64(50)? == 1, "one original blob")?;
    need(c.u16()? == 1, "source digest scheme")?;
    equal(c.take(32)? == context.digest, "source binding digest")?;
    equal(c.u64()? == context.length, "source binding length")?;
    let n = c.n64(1)?;
    equal(n as u64 == context.length, "source framed length")?;
    let original = c.take(n)?;
    equal(
        digest(original) == context.digest,
        "source complete bytes hash",
    )?;
    c.done()?;
    let mut templates = Vec::new();
    let mut structures = Vec::new();
    let mut declarations = Vec::new();
    for bytes in source {
        let k = key(bytes)?;
        equal(
            objects.get(&k).is_some_and(|b| *b == bytes.as_slice()),
            "complete source content bytes",
        )?;
        match k.domain {
            0x0101..=0x0103 => templates.push(k),
            0x0104 => structures.push(k),
            0x0106 => declarations.push(k),
            _ => return Err(Error::Format("source domain")),
        }
    }
    templates.sort();
    structures.sort();
    declarations.sort();
    need(
        (templates.len(), structures.len(), declarations.len()) == (6, 2, 2),
        "source inventory dimensions",
    )?;
    let mut core = Vec::new();
    for keys in [&templates, &structures] {
        put_count(&mut core, keys.len());
        for k in keys {
            k.append(&mut core)
        }
    }
    put_count(&mut core, 0);
    let core = frame(0x0301, &core);
    let ck = key(&core)?;
    let mut catalogue = Vec::new();
    put_count(&mut catalogue, declarations.len());
    for k in &declarations {
        k.append(&mut catalogue)
    }
    put_count(&mut catalogue, 0);
    put_count(&mut catalogue, 1);
    catalogue.extend(1u16.to_le_bytes());
    catalogue.extend(context.digest);
    catalogue.extend(context.length.to_le_bytes());
    let catalogue = frame(0x0302, &catalogue);
    let dk = key(&catalogue)?;
    equal(
        objects.get(&ck) == Some(&core.as_slice())
            && objects.get(&dk) == Some(&catalogue.as_slice()),
        "reconstructed full core/catalogue frames",
    )?;
    let mut rebuilt = Vec::new();
    put_count(&mut rebuilt, 12);
    for body in objects.values() {
        put_count(&mut rebuilt, body.len());
        rebuilt.extend(*body)
    }
    put_count(&mut rebuilt, 1);
    rebuilt.extend(1u16.to_le_bytes());
    rebuilt.extend(context.digest);
    rebuilt.extend(context.length.to_le_bytes());
    put_count(&mut rebuilt, original.len());
    rebuilt.extend(original);
    equal(
        frame(0x0305, &rebuilt) == artifact,
        "reconstructed full artifact frame",
    )?;
    let mut refs = Vec::new();
    for k in [ck, dk, key(artifact)?] {
        k.append(&mut refs)
    }
    equal(
        frame(0x0304, &refs) == publication,
        "complete publication/root bytes",
    )?;
    Ok(original)
}
pub(super) fn reconstruct(
    source: &[Vec<u8>],
    model: &Model<'_>,
    original: &[u8],
    context: &Context,
) -> Result<u64> {
    let mut a = native(Account::open(context.checker))?;
    let mut pool = native(ContentPool::with_capacity(&mut a, 10))?;
    let result: Result<()> = (|| {
        for b in source {
            let k = native(pool.admit(b, &mut a))?;
            let own = key(b)?;
            equal(
                k.domain.code() == own.domain && k.digest == own.hash,
                "primitive typed key crosscheck",
            )?;
        }
        for k in model.structures.keys() {
            native(reconstruct::reconstruct_content(
                &pool,
                master_graph_types::composition::Key {
                    domain: Domain::Structure,
                    digest: k.hash,
                },
                &mut a,
            ))?;
        }
        for k in model.declarations.keys() {
            native(reconstruct::reconstruct_declaration(
                &pool,
                master_graph_types::composition::Key {
                    domain: Domain::Declaration,
                    digest: k.hash,
                },
                original,
                &mut a,
            ))?;
        }
        Ok(())
    })();
    pool.release(&mut a);
    let cleanup = equal(a.live() == 27, "independent checker cleanup");
    result?;
    cleanup?;
    Ok(a.live_peak())
}
