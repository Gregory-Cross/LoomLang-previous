//! SOURCE: Independent version1 six-section reader; does not call g3::receipt/check decoders.
use super::*;
use std::collections::BTreeSet;
pub(super) struct Output {
    pub declaration: Key,
    pub structure: Key,
    pub populations: [u64; 3],
    pub templates: Vec<Key>,
}
struct Evidence {
    class: u32,
    fields: u64,
    operations: Vec<(u32, u64, u32, u64, u32)>,
    laws: Vec<(u64, u32)>,
    binders: usize,
}
pub(super) struct Receipt<'a> {
    pub stable: &'a [u8],
    pub rows: usize,
    pub roles: usize,
    pub observations: [u64; 8],
    pub outputs: Vec<Output>,
    classes: [u32; 2],
    evidence: Vec<Evidence>,
    categories: [usize; 8],
    other_tags: [usize; 7],
    absent_roles: usize,
    outparam_roles: usize,
    semi_roles: usize,
    paths: Vec<(u32, u64, u8, u64, u32)>,
}
fn name(c: &mut Cursor<'_>) -> Result<Vec<Vec<u8>>> {
    let n = c.n32(5)?;
    need(n <= 16 && n <= c.depth as usize, "receipt name depth")?;
    let mut result = vec_for(n)?;
    for _ in 0..n {
        c.tick()?;
        let tag = c.byte()?;
        let text = match tag {
            1 => {
                let n = c.n32(1)?;
                let s = c.take(n)?;
                need(std::str::from_utf8(s).is_ok(), "receipt name utf8")?;
                s.to_vec()
            }
            2 => {
                c.u64()?;
                return Err(Error::Format("CORE-1 source class numeric segment"));
            }
            _ => return Err(Error::Format("receipt name tag")),
        };
        result.push(text)
    }
    Ok(result)
}
pub(super) fn read<'a>(bytes: &'a [u8], caps: Caps, context: &Context) -> Result<Receipt<'a>> {
    let mut c = Cursor::at(bytes, 0, caps);
    need(c.take(16)? == b"LOOM-G3-RECEIPT\0", "receipt magic")?;
    need(c.u32()? == 1, "receipt version")?;
    let n = c.u16()? as usize;
    need(c.take(n)? == PROFILE, "receipt profile")?;
    need(
        c.take(32)? == master_graph_types::composition::EVENT_REGISTRY_ID,
        "current receipt registry",
    )?;
    equal(
        c.take(32)? == context.digest && c.u64()? == context.length,
        "receipt source context",
    )?;
    need(c.n32(9)? == 2, "receipt selected count")?;
    let mut classes = [0; 2];
    for (i, expected) in [b"Semigroup".as_slice(), b"Monoid".as_slice()]
        .iter()
        .enumerate()
    {
        c.tick()?;
        classes[i] = c.u32()?;
        need(c.byte()? == (i + 1) as u8, "receipt source view")?;
        let actual = name(&mut c)?;
        need(
            actual.len() == 1 && actual[0] == *expected,
            "receipt structured class name",
        )?;
    }
    need(classes[0] != classes[1], "distinct source classes")?;
    // Census: read every field, validate tags/canonical unused words, preserve all order/bytes.
    let rows = c.n32(20)?;
    let mut keys = BTreeSet::new();
    let mut categories = [0; 8];
    let mut other_tags = [0; 7];
    let (mut roles, mut absent_roles, mut outparam_roles, mut semi_roles) = (0, 0, 0, 0);
    let mut class_rows = BTreeSet::new();
    for _ in 0..rows {
        c.tick()?;
        let start = c.at;
        let tag = c.byte()?;
        need((1..=6).contains(&tag), "census key tag")?;
        let mut words = [0; 4];
        for w in &mut words {
            *w = c.u32()?
        }
        need(
            keys.insert(c.bytes[start..c.at].to_vec()),
            "duplicate census key",
        )?;
        let disposition = c.byte()?;
        need((1..=8).contains(&disposition), "census disposition")?;
        let observation = c.byte()?;
        let value = c.byte()?;
        match observation {
            1 | 4 => need(value == 0, "census observation payload")?,
            2 => need((1..=11).contains(&value), "census gap")?,
            3 => need((1..=5).contains(&value), "census fact")?,
            _ => return Err(Error::Format("census observation tag")),
        }
        other_tags[tag as usize] += 1;
        match tag {
            1 => {
                need(
                    (1..=7).contains(&words[0]) && words[2..] == [0, 0],
                    "declaration census words",
                )?;
                categories[words[0] as usize] += 1;
                if words[0] == 1 {
                    class_rows.insert(words[1]);
                }
            }
            2 => need(words[2..] == [0, 0], "field census words")?,
            3 => need(
                (1..=5).contains(&words[0]) && words[1..] == [0, 0, 0],
                "artifact census words",
            )?,
            4 => need(
                (1..=6).contains(&words[1]) && words[2..] == [0, 0],
                "metadata census words",
            )?,
            5 => need(words == [0; 4] && observation == 4, "export header census")?,
            6 => {
                roles += 1;
                need(
                    (words[2] == u32::MAX) == (words[3] == u32::MAX),
                    "role absent marker pair",
                )?;
                if observation == 2 {
                    absent_roles += 1
                }
                if observation == 3 && value == 1 {
                    outparam_roles += 1
                }
                if observation == 3 && value == 2 {
                    semi_roles += 1
                }
            }
            _ => unreachable!(),
        }
    }
    need(
        classes.iter().all(|c| class_rows.contains(c)),
        "selected classes in census",
    )?;
    let dependency_edges = c.u64()?;
    let group_edges = c.u64()?;
    need(
        dependency_edges <= context.g3[17]
            && group_edges <= context.g3[5]
            && rows as u64 <= context.g3[18]
            && bytes.len() as u64 <= context.g3[19],
        "receipt declared limits",
    )?;
    // Evidence: all classes/fields, all ordered slots/law roles/binders including mode.
    need(c.n32(24)? == 2, "evidence count")?;
    let mut evidence = Vec::new();
    for &class in &classes {
        c.tick()?;
        let actual_class = c.u32()?;
        need(actual_class == class, "evidence/header class")?;
        let fields = c.u64()?;
        let n = c.n32(28)?;
        let mut operations = vec_for(n)?;
        for _ in 0..n {
            c.tick()?;
            let slot = (c.u32()?, c.u64()?, c.u32()?, c.u64()?, c.u32()?);
            need(slot.0 == class && slot.1 < fields, "operation source role")?;
            operations.push(slot)
        }
        let n = c.n32(12)?;
        let mut laws = vec_for(n)?;
        for _ in 0..n {
            c.tick()?;
            let field = c.u64()?;
            let variables = c.u32()?;
            need(field < fields, "law source role")?;
            laws.push((field, variables))
        }
        let n = c.n32(5)?;
        need(
            n as u64
                == fields
                    .checked_add(1)
                    .ok_or(Error::Bound("binder fields overflow"))?,
            "carrier and field binders",
        )?;
        for _ in 0..n {
            c.tick()?;
            c.u32()?;
            need(matches!(c.byte()?, 1..=4), "binder role/mode")?;
        }
        evidence.push(Evidence {
            class: actual_class,
            fields,
            operations,
            laws,
            binders: n,
        });
    }
    // Paths: every helper/destination/source field/slot, no skipped opaque row bytes.
    let n = c.n32(25)?;
    let mut paths = vec_for(n)?;
    for _ in 0..n {
        c.tick()?;
        let path = (c.u32()?, c.u64()?, c.byte()?, c.u64()?, c.u32()?);
        need(matches!(path.2, 1 | 2), "path destination")?;
        if path.2 == 1 {
            need(path.4 == 0, "dictionary path unused slot")?
        }
        paths.push(path)
    }
    // Outputs: exact declaration/structure keys and every occurrence's template reference.
    need(c.n32(96)? == 2, "receipt outputs count")?;
    let mut outputs = Vec::new();
    for _ in 0..2 {
        c.tick()?;
        let declaration = c.reference(Some(0x0106))?;
        let structure = c.reference(Some(0x0104))?;
        let mut populations = [0; 3];
        for p in &mut populations {
            *p = c.u64()?
        }
        let n = c.n32(34)?;
        let mut templates = vec_for(n)?;
        for _ in 0..n {
            let k = c.reference(None)?;
            need(matches!(k.domain, 0x0101..=0x0103), "output template type")?;
            templates.push(k)
        }
        outputs.push(Output {
            declaration,
            structure,
            populations,
            templates,
        });
    }
    let semantic_end = c.at;
    // Observations are interpreted, not compared across differing native prefixes.
    for expected in context.g3 {
        equal(c.u64()? == expected, "receipt all20 request limits")?
    }
    let mut observations = [0; 8];
    for n in &mut observations {
        *n = c.u64()?
    }
    need(observations[6] <= observations[7], "receipt live/peak")?;
    need(c.byte()? == 1, "receipt produced-for-replay disposition")?;
    c.done()?;
    Ok(Receipt {
        stable: &bytes[..semantic_end],
        rows,
        roles,
        observations,
        outputs,
        classes,
        evidence,
        categories,
        other_tags,
        absent_roles,
        outparam_roles,
        semi_roles,
        paths,
    })
}
pub(super) fn crosscheck(receipt: &Receipt<'_>, model: &content::Model<'_>) -> Result<()> {
    // Fixed CORE-1 populations from the installed source profile; source receipt binds all rows.
    equal(
        receipt.rows == 6801 && receipt.categories == [0, 6, 17, 2, 6, 6, 379, 28],
        "CORE-1 declaration census populations",
    )?;
    equal(
        receipt.other_tags[2] == 17
            && receipt.other_tags[3] == 5
            && receipt.other_tags[4] == 2664
            && receipt.other_tags[5] == 1
            && receipt.roles == 3670
            && receipt.absent_roles == 3651
            && receipt.outparam_roles == 19
            && receipt.semi_roles == 0,
        "complete metadata/role census",
    )?;
    for i in 0..2 {
        let output = &receipt.outputs[i];
        let evidence = &receipt.evidence[i];
        let structure = model.views[i];
        equal(
            output.structure == structure,
            "receipt/source output structure",
        )?;
        let declaration = model
            .declarations
            .get(&output.declaration)
            .ok_or(Error::Mismatch("receipt/source declaration"))?;
        equal(
            declaration.0 == structure
                && declaration.1
                    == if i == 0 {
                        b"Semigroup".as_slice()
                    } else {
                        b"Monoid".as_slice()
                    },
            "receipt/native declaration name binding",
        )?;
        let s = &model.structures[&structure];
        equal(
            s.populations == if i == 0 { [1, 1, 1] } else { [1, 2, 3] },
            "CORE-1 occurrence populations",
        )?;
        equal(
            output.populations == s.populations.map(|n| n as u64),
            "all receipt/native populations",
        )?;
        let templates = s.occurrences.iter().map(|o| o.template).collect::<Vec<_>>();
        equal(
            output.templates == templates,
            "every ordered template occurrence",
        )?;
        equal(
            evidence.class == receipt.classes[i] && evidence.fields == if i == 0 { 2 } else { 8 },
            "source constructor evidence",
        )?;
        equal(
            evidence.binders == evidence.fields as usize + 1
                && evidence.operations.len() == s.populations[1]
                && evidence.laws.len() == s.populations[2],
            "every field/binder/slot/law role",
        )?;
        for occurrence in &s.occurrences {
            let t = &model.templates[&occurrence.template];
            match occurrence.kind {
                0 => equal(t.domain == 0x0101, "sort role")?,
                1 => {
                    let role = &evidence.operations[occurrence.slot as usize];
                    equal(
                        t.signatures.len() == 1
                            && t.signatures[0].args.len() == role.4 as usize
                            && role.4 == if occurrence.slot == 0 { 2 } else { 0 },
                        "operation role arity",
                    )?;
                    let expected_field = if i == 0 {
                        0
                    } else {
                        if occurrence.slot == 0 { 1 } else { 0 }
                    };
                    equal(
                        role.1 == expected_field && role.3 == 0,
                        "fixed operation role path",
                    )?;
                }
                2 => {
                    let role = evidence.laws[occurrence.slot as usize];
                    equal(
                        t.variables == role.1 as usize
                            && role.1 == if occurrence.slot == 0 { 3 } else { 1 },
                        "law variable role",
                    )?;
                    equal(
                        role.0
                            == if i == 0 {
                                1
                            } else {
                                2 + u64::from(occurrence.slot)
                            },
                        "fixed law field order",
                    )?;
                }
                _ => return Err(Error::Format("occurrence kind")),
            }
        }
    }
    let used = model
        .views
        .iter()
        .flat_map(|k| model.structures[k].occurrences.iter().map(|o| o.template))
        .collect::<BTreeSet<_>>();
    equal(
        used == model.templates.keys().copied().collect(),
        "all six source templates are selected",
    )?;
    for path in &receipt.paths {
        if path.2 == 2 {
            need(path.4 < 3, "helper path law slot")?
        }
    }
    Ok(())
}
