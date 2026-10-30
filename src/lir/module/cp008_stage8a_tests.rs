//! CP008-F01 stage 8a: the representation table's aggregate-graph check on an
//! explicit stack. The reference below is the parent's recursive check from
//! 8aed369, only renamed, so equality is checked against the parent's own code
//! on the same tables: success, or the same first error with the same text.
use super::*;

fn on_stack<T: Send + 'static>(bytes: usize, work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

const SMALL: usize = 512 * 1024;
const LARGE: usize = 64 * 1024 * 1024;

/// A node of the aggregate graph only: the check reads `aggregate.fields`.
fn node(fields: Option<SmallVec<[RepresentationId; 4]>>) -> Representation {
    Representation {
        kind: RepresentationKind::PLAIN,
        components: SmallVec::new(),
        aggregate: fields.map(|fields| AggregateRepresentation {
            fields,
            logical_field_ranges: None,
            memory: Vec::new(),
        }),
        size: 0,
        alignment: 1,
        passing: PassingMode::ZeroSized,
        ownership: OwnershipClass::Trivial,
    }
}

#[test]
fn cp008_s8a_deep_aggregate_chain_is_checked_on_a_512_kib_stack() {
    const DEPTH: usize = 100_000;
    let (acyclic, cyclic) = on_stack(SMALL, || {
        let mut table = RepresentationTable::bootstrap(&TargetDataLayout::bootstrap_64()).unwrap();
        let first = table.entries.len();
        // Each link names the next one, so entering the first walks the chain.
        for level in 0..DEPTH {
            let field = if level + 1 == DEPTH {
                table.builtins.machine_i64
            } else {
                RepresentationId::new(first + level + 1)
            };
            table.entries.push(node(Some(smallvec::smallvec![field])));
        }
        let acyclic = table
            .validate_aggregate_graph_is_acyclic()
            .map_err(|error| format!("{error:?}"));
        let last = RepresentationId::new(first + DEPTH - 1);
        table.entries[last].aggregate.as_mut().unwrap().fields[0] = RepresentationId::new(first);
        let cyclic = table
            .validate_aggregate_graph_is_acyclic()
            .map_err(|error| format!("{error:?}"));
        (acyclic, cyclic)
    });
    assert_eq!(acyclic, Ok(()));
    let error = cyclic.unwrap_err();
    assert!(
        error.contains("aggregate representation cycle includes"),
        "{error}"
    );
    println!("CP008_S8A aggregate_depth={DEPTH} cyclic_error={error}");
}

#[test]
fn cp008_s8a_aggregate_graph_check_matches_the_recursive_form() {
    on_stack(LARGE, || {
        let mut seed = 0xd1b5_4a32_d192_ed03u64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let (mut checks, mut errors) = (0, 0);
        let (mut cycles, mut missing) = (0, 0);
        for round in 0..2_000 {
            // Even rounds name only earlier representations (acyclic); odd
            // rounds may name later, self or absent ones.
            let acyclic = round % 2 == 0;
            let mut table =
                RepresentationTable::bootstrap(&TargetDataLayout::bootstrap_64()).unwrap();
            let base = table.entries.len() as u64;
            let count = 1 + next(12);
            for _ in 0..count {
                let existing = table.entries.len() as u64;
                let fields = if next(4) == 0 {
                    None
                } else {
                    let width = next(4);
                    let bound = if acyclic { existing } else { base + count + 2 };
                    Some(
                        (0..width)
                            .map(|_| RepresentationId::from_u32(next(bound) as u32))
                            .collect(),
                    )
                };
                table.entries.push(node(fields));
            }
            let got = table
                .validate_aggregate_graph_is_acyclic()
                .map_err(|error| format!("{error:?}"));
            let want = reference_validate_aggregate_graph_is_acyclic(&table)
                .map_err(|error| format!("{error:?}"));
            assert_eq!(got, want, "round {round}");
            checks += 1;
            if let Err(error) = &got {
                errors += 1;
                cycles += usize::from(error.contains("cycle includes"));
                missing += usize::from(error.contains("references missing field"));
            }
        }
        assert!(
            errors > 0 && errors < checks,
            "both outcomes must be reached"
        );
        assert!(cycles > 0 && missing > 0, "both refusals must be reached");
        println!(
            "CP008_S8A aggregate_graph checks={checks} errors={errors} cycles={cycles} missing={missing}"
        );
    });
}

// ---- Reference: the parent's recursive check from 8aed369, only renamed. ----

fn reference_validate_aggregate_graph_is_acyclic(
    table: &RepresentationTable,
) -> Result<(), LayoutError> {
    fn visit(
        table: &RepresentationTable,
        id: RepresentationId,
        state: &mut [u8],
    ) -> Result<(), LayoutError> {
        match state[id.index()] {
            1 => {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "aggregate representation cycle includes {id:?}"
                )));
            }
            2 => return Ok(()),
            _ => {}
        }
        state[id.index()] = 1;
        let representation = table.entries.get(id).ok_or_else(|| {
            LayoutError::InvalidAggregateLayout(format!("missing representation {id:?}"))
        })?;
        if let Some(aggregate) = &representation.aggregate {
            for field in &aggregate.fields {
                if table.entries.get(*field).is_none() {
                    return Err(LayoutError::InvalidAggregateLayout(format!(
                        "aggregate {id:?} references missing field {field:?}"
                    )));
                }
                visit(table, *field, state)?;
            }
        }
        state[id.index()] = 2;
        Ok(())
    }

    let mut state = vec![0; table.entries.len()];
    for (id, _) in table.entries.iter() {
        visit(table, id, &mut state)?;
    }
    Ok(())
}
