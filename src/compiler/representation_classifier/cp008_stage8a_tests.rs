//! CP008-F01 stage 8a: structure classification on an explicit frame stack.
//! The reference below is the parent's recursive method from the stage-6 base,
//! only renamed, so equality is checked against the parent's own code on the
//! same inputs: results, errors, the state and memo maps, the structure
//! representations, the sums and every pushed representation.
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

fn table() -> RepresentationTable {
    RepresentationTableBuilder::bootstrap(&TargetDataLayout::bootstrap_64()).unwrap()
}

fn state(
    classifier: &RepresentationClassifier,
    structure_representations: &SecondaryMap<StructureId, Option<RepresentationId>>,
    sums: &SecondaryMap<StructureId, Option<SumRepresentation>>,
    representations: &RepresentationTable,
) -> String {
    let mut states = classifier
        .states
        .iter()
        .map(|(id, state)| {
            let code = match state {
                ClassificationState::Unseen => 0u8,
                ClassificationState::Visiting => 1,
                ClassificationState::Complete => 2,
            };
            (id.as_u32(), code)
        })
        .collect::<Vec<_>>();
    states.sort();
    format!(
        "{states:?}\n{:?}\n{:?}\n{:?}\n{:?}",
        classifier.components, structure_representations, sums, representations.entries,
    )
}

#[test]
fn cp008_s8a_deep_structure_product_classifies_and_freezes_on_a_512_kib_stack() {
    const DEPTH: usize = 100_000;
    let (components, entries) = on_stack(SMALL, || {
        let mut structures = StructureGraph::new();
        let leaf = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let mut top = leaf;
        for level in 0..DEPTH {
            let fields = if level % 7 == 0 {
                smallvec::smallvec![top, unit]
            } else {
                smallvec::smallvec![top]
            };
            top = structures.nodes.push(ConcreteStructure::Product { fields });
        }
        let mut representations = table();
        let mut classifier = RepresentationClassifier::new();
        let components = classifier
            .classify_structure(
                top,
                &structures,
                &mut SecondaryMap::new(),
                &mut representations,
                &TargetDataLayout::bootstrap_64(),
                &mut SecondaryMap::new(),
            )
            .unwrap();
        let entries = representations.entries.len();
        representations.freeze().unwrap();
        (components, entries)
    });
    assert_eq!(components.len(), 1);
    assert_eq!(components[0].0, LirType::I64);
    println!(
        "CP008_S8A structure_depth={DEPTH} components={} representations={entries}",
        components.len()
    );
}

#[test]
fn cp008_s8a_structure_classification_matches_the_recursive_form() {
    on_stack(LARGE, || {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let target = TargetDataLayout::bootstrap_64();
        let (mut queries, mut errors) = (0, 0);
        let mut kinds = std::collections::BTreeSet::new();
        for round in 0..200 {
            // Even rounds name only earlier structures (acyclic); odd rounds may
            // name later, self or absent ones (cycles and missing structures).
            let acyclic = round % 2 == 0;
            let size = 24u64;
            let mut structures = StructureGraph::new();
            for _ in 0..size {
                let existing = structures.nodes.len() as u64;
                let pick = |next: &mut dyn FnMut(u64) -> u64| {
                    let bound = if acyclic { existing.max(1) } else { size + 2 };
                    StructureId::from_u32(next(bound) as u32)
                };
                // Scalar draws name a value space and, where the old node kind
                // was a machine scalar, the realization it now records: draw 1
                // is I64 realized as the machine integer, draw 3 an unmarked
                // carrier (the former raw Pointer) and draw 4 I64 bound to an
                // unsupported I8 (the former I8 node).
                let mut realization = None;
                let node = match if acyclic && existing == 0 {
                    next(3)
                } else {
                    next(10)
                } {
                    0 => ConcreteStructure::Unit,
                    1 => ConcreteStructure::Closure,
                    2 => match next(5) {
                        0 => ConcreteStructure::Scalar(ScalarStructure::I64),
                        1 => {
                            realization = Some(MachineScalar::MachineI64);
                            ConcreteStructure::Scalar(ScalarStructure::I64)
                        }
                        2 => ConcreteStructure::Scalar(ScalarStructure::Bool),
                        3 => ConcreteStructure::Carrier,
                        _ => {
                            realization = Some(MachineScalar::I8);
                            ConcreteStructure::Scalar(ScalarStructure::I64)
                        }
                    },
                    3..=6 => {
                        let count = next(4);
                        ConcreteStructure::Product {
                            fields: (0..count).map(|_| pick(&mut next)).collect(),
                        }
                    }
                    _ => {
                        let count = if next(8) == 0 { 3 } else { 2 };
                        ConcreteStructure::Sum {
                            variants: (0..count).map(|_| pick(&mut next)).collect(),
                        }
                    }
                };
                let id = structures.nodes.push(node);
                if let Some(realization) = realization {
                    structures.realize(id, realization);
                }
            }
            let mut ours = RepresentationClassifier::new();
            let mut theirs = RepresentationClassifier::new();
            let (mut our_table, mut their_table) = (table(), table());
            let (mut our_reprs, mut their_reprs) = (SecondaryMap::new(), SecondaryMap::new());
            let (mut our_sums, mut their_sums) = (SecondaryMap::new(), SecondaryMap::new());
            for query in 0..30 {
                let id = StructureId::from_u32(next(size + 1) as u32);
                let got = ours
                    .classify_structure(
                        id,
                        &structures,
                        &mut our_reprs,
                        &mut our_table,
                        &target,
                        &mut our_sums,
                    )
                    .map_err(|error| format!("{error:?}"));
                let want = theirs
                    .reference_classify_structure(
                        id,
                        &structures,
                        &mut their_reprs,
                        &mut their_table,
                        &target,
                        &mut their_sums,
                    )
                    .map_err(|error| format!("{error:?}"));
                assert_eq!(got, want, "round {round} query {query}");
                assert_eq!(
                    state(&ours, &our_reprs, &our_sums, &our_table),
                    state(&theirs, &their_reprs, &their_sums, &their_table),
                    "round {round} query {query}: state, memo and representation tables"
                );
                queries += 1;
                if let Err(error) = &got {
                    errors += 1;
                    kinds.insert(error.split('(').next().unwrap_or_default().to_string());
                }
            }
        }
        assert!(
            errors > 0 && errors < queries,
            "both outcomes must be reached"
        );
        for kind in [
            "RecursiveStructure",
            "MissingStructure",
            "UnsupportedScalar",
            "UnsupportedSumArity",
        ] {
            assert!(kinds.contains(kind), "{kind} must be reached: {kinds:?}");
        }
        println!(
            "CP008_S8A structure_classification queries={queries} errors={errors} kinds={kinds:?}"
        );
    });
}

// ---- Reference: the parent's recursive form from the stage-6 base, only renamed. ----

impl RepresentationClassifier {
    #[allow(clippy::too_many_arguments)]
    fn reference_classify_structure(
        &mut self,
        id: StructureId,
        structures: &StructureGraph,
        structure_representations: &mut SecondaryMap<StructureId, Option<RepresentationId>>,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
        sums: &mut SecondaryMap<StructureId, Option<SumRepresentation>>,
    ) -> Result<Vec<(LirType, RepresentationId)>, ClassificationError> {
        match self
            .states
            .get(&id)
            .copied()
            .unwrap_or(ClassificationState::Unseen)
        {
            ClassificationState::Visiting => {
                return Err(ClassificationError::RecursiveStructure(id));
            }
            ClassificationState::Complete => {
                return self.components[id]
                    .clone()
                    .ok_or(ClassificationError::MissingStructure(id));
            }
            ClassificationState::Unseen => {}
        }
        self.states.insert(id, ClassificationState::Visiting);

        let node = structures
            .nodes
            .get(id)
            .ok_or(ClassificationError::MissingStructure(id))?;
        let (components, representation) = match node {
            ConcreteStructure::Unit => (Vec::new(), representations.builtins.zero_sized),
            ConcreteStructure::Closure => (
                vec![(
                    LirType::EnvironmentRef,
                    representations.builtins.managed_environment,
                )],
                representations.builtins.managed_environment,
            ),
            // Updated with the production classifier for the meaning/
            // representation split: a scalar or carrier value space is
            // classified through its realization.
            ConcreteStructure::Scalar(_) | ConcreteStructure::Carrier => {
                let (ty, representation) = match (node, structures.realization(id)) {
                    (
                        ConcreteStructure::Scalar(ScalarStructure::I64),
                        Some(MachineScalar::I64 | MachineScalar::MachineI64),
                    ) => (LirType::I64, representations.builtins.machine_i64),
                    (
                        ConcreteStructure::Scalar(ScalarStructure::Bool),
                        Some(MachineScalar::Bool),
                    ) => (LirType::Bool, representations.builtins.boolean),
                    (ConcreteStructure::Carrier, Some(MachineScalar::Pointer))
                        if structures.is_p0_i64_sequence_materialization(id) =>
                    {
                        let scalar = target.scalar(&LirType::EnvironmentRef)?;
                        let existing = representations.entries.iter().find_map(|(id, r)| {
                            (r.kind.is_p0_i64_sequence() && r.ownership == OwnershipClass::Managed)
                                .then_some(id)
                        });
                        let representation = existing.unwrap_or_else(|| {
                            representations.entries.push(Representation {
                                kind: RepresentationKind::P0_I64_SEQUENCE,
                                components: smallvec::smallvec![LirType::EnvironmentRef],
                                aggregate: None,
                                size: scalar.size,
                                alignment: scalar.alignment,
                                passing: PassingMode::Direct,
                                ownership: OwnershipClass::Managed,
                            })
                        });
                        (LirType::EnvironmentRef, representation)
                    }
                    _ => return Err(ClassificationError::UnsupportedScalar),
                };
                (vec![(ty, representation)], representation)
            }
            ConcreteStructure::Product { fields } => {
                let mut components = Vec::new();
                for &field in fields {
                    components.extend(self.reference_classify_structure(
                        field,
                        structures,
                        structure_representations,
                        representations,
                        target,
                        sums,
                    )?);
                }
                let component_representations = components
                    .iter()
                    .map(|(_, representation)| *representation)
                    .collect::<Vec<_>>();
                let ownership = aggregate_ownership(&component_representations, representations);
                let representation = representations.push_aggregate(
                    components.iter().map(|(ty, _)| *ty).collect(),
                    &component_representations,
                    ownership,
                    target,
                )?;
                (components, representation)
            }
            ConcreteStructure::Sum { variants } => {
                representations.ensure_sum_tag(target)?;
                if variants.len() != 2 {
                    return Err(ClassificationError::UnsupportedSumArity(variants.len()));
                }
                let mut classified_variants =
                    SmallVec::<[Vec<(LirType, RepresentationId)>; 2]>::new();
                let mut variant_representations = SmallVec::<[RepresentationId; 2]>::new();
                for &variant in variants {
                    let variant_components = self.reference_classify_structure(
                        variant,
                        structures,
                        structure_representations,
                        representations,
                        target,
                        sums,
                    )?;
                    variant_representations.push(
                        structure_representations[variant]
                            .ok_or(ClassificationError::MissingStructure(variant))?,
                    );
                    classified_variants.push(variant_components);
                }
                let mut pending = variants.to_vec();
                let mut visited = std::collections::HashSet::new();
                while let Some(structure) = pending.pop() {
                    if !visited.insert(structure) {
                        continue;
                    }
                    match &structures.nodes[structure] {
                        ConcreteStructure::Sum { .. } => {
                            let layout = sums[structure]
                                .as_ref()
                                .ok_or(ClassificationError::MissingStructure(structure))?;
                            if !layout.ownership.left.managed_components.is_empty()
                                || !layout.ownership.right.managed_components.is_empty()
                            {
                                return Err(LayoutError::InvalidAggregateLayout(
                                    "P1UnsupportedNestedMaterializedSum".into(),
                                )
                                .into());
                            }
                        }
                        ConcreteStructure::Product { fields } => {
                            pending.extend(fields.iter().copied())
                        }
                        _ => {}
                    }
                }
                let mut components = vec![(LirType::I8, representations.builtins.sum_tag)];
                let mut component_ranges = SmallVec::<[std::ops::Range<usize>; 2]>::new();
                for variant in &classified_variants {
                    let start = components.len();
                    components.extend(variant.iter().copied());
                    component_ranges.push(start..components.len());
                }

                let tag = target.scalar(&LirType::I8)?;
                let mut cursor = tag.size;
                let mut sum_alignment = tag.alignment;
                let mut variant_regions = SmallVec::new();
                for (variant_ordinal, variant) in variant_representations.into_iter().enumerate() {
                    let variant_index = variant_ordinal;
                    let variant_layout = &representations.entries[variant];
                    cursor = align_up(cursor, variant_layout.alignment)?;
                    let base = cursor;
                    let size = align_up(variant_layout.size, variant_layout.alignment)?;
                    let mut memory = if let Some(aggregate) = &variant_layout.aggregate {
                        aggregate.memory.clone()
                    } else if variant_layout.kind.callable_signature().is_some() {
                        vec![
                            RepresentationMemoryComponent {
                                path: smallvec::smallvec![0],
                                representation: representations.builtins.function_ref,
                                ty: LirType::FunctionRef,
                                offset: 0,
                                alignment: target.pointer_alignment,
                            },
                            RepresentationMemoryComponent {
                                path: smallvec::smallvec![1],
                                representation: representations.builtins.managed_environment,
                                ty: LirType::EnvironmentRef,
                                offset: target.pointer_size,
                                alignment: target.pointer_alignment,
                            },
                        ]
                    } else if variant_layout.is_zero_sized() {
                        Vec::new()
                    } else {
                        vec![RepresentationMemoryComponent {
                            path: smallvec::smallvec![0],
                            representation: variant,
                            ty: variant_layout.components[0],
                            offset: 0,
                            alignment: variant_layout.alignment,
                        }]
                    };
                    let variant_ordinal = u16::try_from(variant_ordinal).map_err(|_| {
                        crate::compiler::target_layout::LayoutError::InvalidAggregateShape(
                            "too many sum variants",
                        )
                    })?;
                    for field in &mut memory {
                        field.path.insert(0, variant_ordinal);
                        field.offset = field
                            .offset
                            .checked_add(base)
                            .ok_or(crate::compiler::target_layout::LayoutError::SizeOverflow)?;
                    }
                    let owned_components = classified_variants[variant_index]
                        .iter()
                        .enumerate()
                        .filter_map(|(component, (_, representation))| {
                            (representations.entries[*representation].ownership
                                == OwnershipClass::Managed)
                                .then_some(component as u16)
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    variant_regions.push(VariantRegionLayout {
                        representation: variant,
                        base_offset: base,
                        size,
                        alignment: variant_layout.alignment,
                        memory,
                        component_range: component_ranges[variant_index].clone(),
                        owned_components,
                    });
                    cursor = cursor
                        .checked_add(size)
                        .ok_or(crate::compiler::target_layout::LayoutError::SizeOverflow)?;
                    sum_alignment = sum_alignment.max(variant_layout.alignment);
                }
                let size = align_up(cursor, sum_alignment)?;
                let ownership = aggregate_ownership(
                    &components
                        .iter()
                        .skip(1)
                        .map(|(_, representation)| *representation)
                        .collect::<Vec<_>>(),
                    representations,
                );
                let representation = representations.entries.push(Representation {
                    kind: RepresentationKind::PLAIN,
                    components: components.iter().map(|(ty, _)| *ty).collect(),
                    aggregate: None,
                    size,
                    alignment: sum_alignment,
                    passing: match components.len() {
                        0 => PassingMode::ZeroSized,
                        1 => PassingMode::Direct,
                        2 => PassingMode::DirectPair,
                        _ => PassingMode::Indirect,
                    },
                    ownership,
                });
                let sum_ownership = sum_ownership_profile(&variant_regions);
                let layout = MaterializedSumLayout {
                    representation,
                    tag: SumTagLayout {
                        ty: LirType::I8,
                        representation: representations.builtins.sum_tag,
                        offset: 0,
                        left: 0,
                        right: 1,
                    },
                    variant_regions,
                    ownership: sum_ownership,
                    size,
                    alignment: sum_alignment,
                    target: fingerprint_layout(target),
                };
                layout.validate(&representations.entries, target)?;
                sums[id] = Some(layout);
                (components, representation)
            }
        };

        structure_representations[id] = Some(representation);
        self.components[id] = Some(components.clone());
        self.states.insert(id, ClassificationState::Complete);
        Ok(components)
    }
}
