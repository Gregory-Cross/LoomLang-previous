//! CP008-F01 stage 5: semantic-object classification on an explicit frame
//! stack. The reference below is the parent's recursive method from 8aed369,
//! only renamed, so equality is checked against the parent's own code on the
//! same inputs: results, errors, memo state and every pushed representation.
use super::*;
use crate::pcg::arena::MonoCatGraph;
use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention};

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

fn sorted<K: std::fmt::Debug, V: std::fmt::Debug>(map: &HashMap<K, V>) -> Vec<String> {
    let mut rows = map.iter().map(|row| format!("{row:?}")).collect::<Vec<_>>();
    rows.sort();
    rows
}

fn state(classifier: &RepresentationClassifier, representations: &RepresentationTable) -> String {
    format!(
        "{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}",
        classifier.semantic_components,
        classifier.semantic_representations,
        classifier.semantic_sums,
        sorted(&classifier.semantic_sum_by_variants),
        sorted(&classifier.representations_by_key),
        representations.entries,
    )
}

#[test]
fn cp008_s5_deep_semantic_product_classifies_on_a_512_kib_stack() {
    const DEPTH: usize = 100_000;
    let components = on_stack(SMALL, || {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let objects = &mut module.callable_signatures.objects;
        let leaf = objects.push(SemanticObject::I64);
        let unit = objects.push(SemanticObject::Unit);
        let mut top = leaf;
        for level in 0..DEPTH {
            let fields = if level % 7 == 0 {
                smallvec::smallvec![top, unit]
            } else {
                smallvec::smallvec![top]
            };
            top = objects.push(SemanticObject::Product(fields));
        }
        let mut representations = table();
        let mut classifier = RepresentationClassifier::new();
        classifier
            .classify_semantic_object(
                top,
                &module,
                &StructureGraph::new(),
                &mut representations,
                &TargetDataLayout::bootstrap_64(),
            )
            .unwrap()
    });
    assert_eq!(components.len(), 1);
    assert_eq!(components[0].0, LirType::I64);
    println!(
        "CP008_S5 semantic_depth={DEPTH} components={}",
        components.len()
    );
}

#[test]
fn cp008_s5_semantic_classification_matches_the_recursive_form() {
    on_stack(LARGE, || {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let target = TargetDataLayout::bootstrap_64();
        let (mut queries, mut errors) = (0, 0);
        for round in 0..200 {
            let mut module = MonoCatModule::new(MonoCatGraph::new());
            let mut structures = StructureGraph::new();
            if round % 5 != 0 {
                structures.nodes.push(ConcreteStructure::Closure);
            }
            let mut logical = Vec::new();
            for _ in 0..24 {
                let existing = module.callable_signatures.objects.len() as u64;
                let pick = |next: &mut dyn FnMut(u64) -> u64| {
                    SemanticObjectId::from_u32(next(existing.max(1)) as u32)
                };
                let object = match if existing == 0 { next(3) } else { next(9) } {
                    0 => SemanticObject::Unit,
                    1 => SemanticObject::I64,
                    2 => SemanticObject::Bool,
                    3 => {
                        let domain = pick(&mut next);
                        let codomain = pick(&mut next);
                        let effects = module.callable_signatures.pure_effects;
                        SemanticObject::Callable(module.callable_signatures.declare(
                            CallableEntrySignature {
                                domain,
                                codomain,
                                parameter_ownership: OwnershipConvention::Trivial,
                                result_ownership: OwnershipConvention::Trivial,
                                effects,
                            },
                        ))
                    }
                    4..=6 => {
                        let count = next(4);
                        SemanticObject::Product((0..count).map(|_| pick(&mut next)).collect())
                    }
                    _ => {
                        let count = if next(8) == 0 { 3 } else { 2 };
                        SemanticObject::Sum((0..count).map(|_| pick(&mut next)).collect())
                    }
                };
                let product = matches!(object, SemanticObject::Product(_));
                let id = module.callable_signatures.objects.push(object);
                if product && next(4) == 0 {
                    logical.push(id);
                }
            }
            let mut ours = RepresentationClassifier::new();
            let mut theirs = RepresentationClassifier::new();
            for id in &logical {
                ours.p0_logical_products.insert(*id);
                theirs.p0_logical_products.insert(*id);
            }
            let (mut our_table, mut their_table) = (table(), table());
            let count = module.callable_signatures.objects.len() as u64;
            for query in 0..30 {
                let object = SemanticObjectId::from_u32(next(count) as u32);
                let got = ours
                    .classify_semantic_object(object, &module, &structures, &mut our_table, &target)
                    .map_err(|error| format!("{error:?}"));
                let want = theirs
                    .reference_classify_semantic_object(
                        object,
                        &module,
                        &structures,
                        &mut their_table,
                        &target,
                    )
                    .map_err(|error| format!("{error:?}"));
                assert_eq!(got, want, "round {round} query {query}");
                assert_eq!(
                    state(&ours, &our_table),
                    state(&theirs, &their_table),
                    "round {round} query {query}: memo and representation state"
                );
                queries += 1;
                errors += usize::from(got.is_err());
            }
        }
        assert!(
            errors > 0 && errors < queries,
            "both outcomes must be reached"
        );
        println!("CP008_S5 semantic_classification queries={queries} errors={errors}");
    });
}

// ---- Reference: the parent's recursive form from 8aed369, only renamed. ----

impl RepresentationClassifier {
    fn reference_classify_semantic_object(
        &mut self,
        object: SemanticObjectId,
        module: &MonoCatModule,
        structures: &StructureGraph,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<Vec<(LirType, RepresentationId)>, ClassificationError> {
        if let Some(components) = self.semantic_components[object].clone() {
            return Ok(components);
        }
        let (components, representation, sum) = match &module.callable_signatures.objects[object] {
            SemanticObject::Unit => (Vec::new(), representations.builtins.zero_sized, None),
            SemanticObject::I64 => (
                vec![(LirType::I64, representations.builtins.machine_i64)],
                representations.builtins.machine_i64,
                None,
            ),

            SemanticObject::Bool => (
                vec![(LirType::Bool, representations.builtins.boolean)],
                representations.builtins.boolean,
                None,
            ),
            SemanticObject::Callable(signature) => {
                let closure_structure = structures
                    .nodes
                    .iter()
                    .find_map(|(id, structure)| {
                        matches!(structure, ConcreteStructure::Closure).then_some(id)
                    })
                    .ok_or(ClassificationError::MissingClosureCarrier)?;
                let key = RepresentationKey {
                    structure: closure_structure,
                    kind: RepresentationKind::callable(*signature)?,
                };
                let representation =
                    if let Some(representation) = self.representations_by_key.get(&key).copied() {
                        representation
                    } else {
                        let representation = representations.push_callable(*signature, target)?;
                        self.representations_by_key.insert(key, representation);
                        representation
                    };
                (
                    vec![(LirType::EnvironmentRef, representation)],
                    representation,
                    None,
                )
            }
            SemanticObject::Product(fields) => {
                let mut components = Vec::new();
                for field in fields {
                    components.extend(self.reference_classify_semantic_object(
                        *field,
                        module,
                        structures,
                        representations,
                        target,
                    )?);
                }
                let logical_fields = self.p0_logical_products.contains(&object);
                let component_representations = if logical_fields {
                    fields
                        .iter()
                        .map(|field| {
                            self.semantic_representations[*field]
                                .ok_or(ClassificationError::MissingSemanticObject(*field))
                        })
                        .collect::<Result<Vec<_>, _>>()?
                } else {
                    components
                        .iter()
                        .map(|(_, representation)| *representation)
                        .collect::<Vec<_>>()
                };
                let representation = if component_representations.is_empty() {
                    representations.builtins.zero_sized
                } else if let Some(existing) =
                    representations
                        .entries
                        .iter()
                        .find_map(|(id, representation)| {
                            representation
                                .aggregate
                                .as_ref()
                                .is_some_and(|aggregate| {
                                    aggregate.fields.as_slice()
                                        == component_representations.as_slice()
                                        && aggregate.logical_field_ranges.is_some()
                                            == logical_fields
                                })
                                .then_some(id)
                        })
                {
                    existing
                } else {
                    let ownership =
                        aggregate_ownership(&component_representations, representations);
                    if logical_fields {
                        representations.push_p0_logical_aggregate(
                            components.iter().map(|(ty, _)| *ty).collect(),
                            &component_representations,
                            ownership,
                            target,
                        )?
                    } else {
                        representations.push_aggregate(
                            components.iter().map(|(ty, _)| *ty).collect(),
                            &component_representations,
                            ownership,
                            target,
                        )?
                    }
                };
                (components, representation, None)
            }
            SemanticObject::Sum(variants) => {
                representations.ensure_sum_tag(target)?;
                if variants.len() != 2 {
                    return Err(ClassificationError::UnsupportedSumArity(variants.len()));
                }
                let mut variant_components =
                    SmallVec::<[Vec<(LirType, RepresentationId)>; 2]>::new();
                let mut variant_representations = SmallVec::<[RepresentationId; 2]>::new();
                for variant in variants {
                    variant_components.push(self.reference_classify_semantic_object(
                        *variant,
                        module,
                        structures,
                        representations,
                        target,
                    )?);
                    variant_representations.push(
                        self.semantic_representations[*variant]
                            .ok_or(ClassificationError::MissingSemanticObject(*variant))?,
                    );
                }
                let mut pending = variants.to_vec();
                let mut visited = std::collections::HashSet::new();
                while let Some(object) = pending.pop() {
                    if !visited.insert(object) {
                        continue;
                    }
                    match &module.callable_signatures.objects[object] {
                        SemanticObject::Sum(_) => {
                            let layout = self.semantic_sums[object]
                                .as_ref()
                                .ok_or(ClassificationError::MissingSemanticObject(object))?;
                            if !layout.ownership.left.managed_components.is_empty()
                                || !layout.ownership.right.managed_components.is_empty()
                            {
                                return Err(LayoutError::InvalidAggregateLayout(
                                    "P1UnsupportedNestedMaterializedSum".into(),
                                )
                                .into());
                            }
                        }
                        SemanticObject::Product(fields) => pending.extend(fields.iter().copied()),
                        _ => {}
                    }
                }
                let key = (variant_representations[0], variant_representations[1]);
                let (components, representation, layout) =
                    if let Some(layout) = self.semantic_sum_by_variants.get(&key).cloned() {
                        let mut components = vec![(LirType::I8, layout.tag.representation)];
                        for variant in &variant_components {
                            components.extend(variant.iter().copied());
                        }
                        (components, layout.representation, layout)
                    } else {
                        let result = push_materialized_sum_layout(
                            representations,
                            target,
                            &variant_components,
                            &variant_representations,
                        )?;
                        self.semantic_sum_by_variants.insert(key, result.2.clone());
                        result
                    };
                (components, representation, Some(layout))
            }
        };
        self.semantic_components[object] = Some(components.clone());
        self.semantic_representations[object] = Some(representation);
        self.semantic_sums[object] = sum;
        Ok(components)
    }
}
