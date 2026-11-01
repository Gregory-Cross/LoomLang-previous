//! SOURCE: actual classifier layout and lowerer-shaped ConstructSum controls.
//! Every unrelated owner survives; an empty alternative creates no RC owner.
use super::*;
use crate::lir::function::{EnvironmentOrigin, FunctionOrigin, LirCallingConvention, OwnedOrigin};
use crate::lir::ids::{InstId, OwnershipAtomId, ValueBundleId};
use crate::lir::provenance::{BorrowRoot, OwnershipAtomSource};
use crate::lir::types::{AbiParameter, AbiParameterRole, BorrowSource, ParameterOwnership};

pub(super) struct Built {
    pub g: Group,
    pub function: LirFunctionId,
    pub entry: BlockId,
    pub layout: MaterializedSumLayoutId,
    pub constructors: Vec<InstId>,
    pub values: Vec<Vec<ValueId>>,
    pub bundles: Vec<ValueBundleId>,
    pub input_atom: OwnershipAtomId,
    pub other_atom: OwnershipAtomId,
    pub retained_atom: OwnershipAtomId,
}

fn emit(
    b: &mut LirFunctionBuilder<'_>,
    entry: BlockId,
    schema: &MaterializedSumLayout,
    specs: &[(LirType, RepresentationId)],
    layout: MaterializedSumLayoutId,
    variant: SumVariant,
    payload: &[ValueId],
    input_bundle: ValueBundleId,
) -> (InstId, Vec<ValueId>, ValueBundleId) {
    let results = b.append_instruction(
        entry,
        Instruction::ConstructSum {
            layout,
            variant,
            payload: payload.iter().copied().collect(),
        },
        &specs.iter().map(|l| l.1).collect::<Vec<_>>(),
        &specs.iter().map(|l| l.0).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let inst = *b.function().blocks[entry].instructions.last().unwrap();
    let active = &schema.variant_regions[variant.ordinal()];
    let whole = (!active.owned_components.is_empty()).then(|| {
        b.function_mut().ownership_provenance.create_owned_atom(
            schema.representation,
            OwnershipAtomSource::SumConstruction { layout, variant },
        )
    });
    if let Some(atom) = whole {
        b.set_value_ownership(
            results[0],
            ValueOwnership::Owned {
                origin: OwnedOrigin::SumConstruction { layout, variant },
            },
        );
        b.function_mut().values[results[0]].ownership_atom = Some(atom).into();
    }
    for (index, &result) in results.iter().enumerate().skip(1) {
        if active.component_range.contains(&index) {
            let component = index - active.component_range.start;
            let source = payload[component];
            let environment = b.function().values[source].environment_origin;
            b.set_environment_origin(result, environment);
            if active.owned_components.contains(&(component as u16)) {
                let rep = b.function().values[source].representation;
                let atom = b
                    .function_mut()
                    .ownership_provenance
                    .create_projection_borrowed_atom(
                        rep,
                        BorrowRoot::OwnedAtom(whole.unwrap()),
                        None,
                        input_bundle,
                        component as u16,
                    );
                b.set_value_ownership(
                    result,
                    ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                );
                b.function_mut().values[result].ownership_atom = Some(atom).into();
            }
        } else {
            b.set_value_ownership(result, ValueOwnership::Consumed);
        }
    }
    let fields = results
        .iter()
        .map(|&v| b.function().values[v].ownership_atom)
        .collect();
    let bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            results.iter().copied().collect(),
            schema.representation,
            whole,
            fields,
        );
    (inst, results.to_vec(), bundle)
}

pub(super) fn build(empty_first: bool) -> Built {
    build_with_empty_layout(empty_first, false)
}

pub(super) fn build_with_empty_layout(empty_first: bool, managed_empty: bool) -> Built {
    build_config(empty_first, managed_empty, false)
}

pub(super) fn build_two_owned() -> Built {
    build_config(false, false, true)
}

fn build_config(empty_first: bool, managed_empty: bool, repeat_owned: bool) -> Built {
    let mut g = group(sum(Shape::Product(vec![Shape::I64, Shape::F]), Shape::I64));
    let d = descriptor(&g.abi, SumGroupBoundary::Result);
    let layout = layout_id(&g.module, &d);
    let left = &d.layout.variant_regions[0];
    // SOURCE: existing SSA-lowerer callable_sum_drop_glue fixture's exact ABI.
    // Resolve the ACTUAL inner protocol before full LirValidator checks.
    let leaf_position = left.component_range.start + usize::from(left.owned_components[0]);
    let callable = g.module.representations.entries[d.logical[leaf_position].representation]
        .kind
        .callable_signature()
        .unwrap();
    let semantic = g.module.callable_signatures.semantic(callable).unwrap();
    assert!(matches!(
        g.module.callable_signatures.objects[semantic.domain],
        crate::pcg::callable_signature::SemanticObject::I64
    ));
    assert!(matches!(
        g.module.callable_signatures.objects[semantic.codomain],
        crate::pcg::callable_signature::SemanticObject::I64
    ));
    let callable_abi = g.module.abi_signatures.push(AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: g.module.representations.builtins.borrowed_environment,
                role: AbiParameterRole::HiddenEnvironment,
                ownership: ParameterOwnership::Borrowed
            },
            AbiParameter {
                ty: LirType::I64,
                representation: g.module.representations.builtins.machine_i64,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial
            },
        ],
        returns: smallvec::smallvec![crate::lir::types::AbiResult {
            ty: LirType::I64,
            representation: g.module.representations.builtins.machine_i64,
            ownership: crate::lir::types::ResultOwnership::Trivial
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    });
    g.module
        .callable_signatures
        .resolve(callable, callable_abi)
        .unwrap();

    assert_eq!(left.component_range.len(), 2);
    assert_eq!(left.owned_components.as_ref(), &[1]);
    let env = g.module.representations.builtins.managed_environment;
    let int = g.module.representations.builtins.machine_i64;
    let target = g.module.selected_target.layout();
    let mut representations = g.module.representations.to_builder();
    // SOURCE: exact existing classifier factory, no forged descriptor/ABI issuer.
    let (empty_specs, _, empty_schema) = push_materialized_sum_layout(
        &mut representations,
        target,
        &[vec![(LirType::I64, int)], vec![(LirType::I64, int)]],
        &[int, int],
    )
    .unwrap();
    g.module.representations = representations.freeze().unwrap();
    let empty_layout = g.module.materialized_sum_layouts.push(empty_schema.clone());
    let managed_specs = d
        .logical
        .iter()
        .map(|l| (l.ty, l.representation))
        .collect::<Vec<_>>();

    let mut params = d.logical[left.component_range.clone()]
        .iter()
        .enumerate()
        .map(|(c, l)| AbiParameter {
            representation: l.representation,
            ty: l.ty,
            role: AbiParameterRole::User,
            ownership: if left.owned_components.contains(&(c as u16)) {
                ParameterOwnership::Consumed
            } else {
                ParameterOwnership::Trivial
            },
        })
        .collect::<smallvec::SmallVec<[_; 4]>>();
    params.push(AbiParameter {
        representation: env,
        ty: LirType::EnvironmentRef,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Consumed,
    });
    params.insert(
        0,
        AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: g.module.representations.builtins.borrowed_environment,
            role: AbiParameterRole::HiddenEnvironment,
            ownership: ParameterOwnership::Borrowed,
        },
    );
    let mut f = LirFunction::new_declared(
        g.definition,
        "p3.constructor.sources".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: params.clone(),
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    // Ordinary scalar ABI only: no managed sum crosses a frozen boundary.
    f.origin = FunctionOrigin::RuntimeShim;
    f.calling_convention = LirCallingConvention::ClosureEntry;
    f.semantic_signature = None;
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let mut inputs = Vec::new();
    let mut atoms = Vec::new();
    for (ordinal, p) in params.iter().enumerate() {
        let v = b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default());
        if p.ownership == ParameterOwnership::Borrowed {
            b.annotate_declared_borrowed_entry_parameter(entry, ordinal)
                .unwrap();
        }
        if p.ownership == ParameterOwnership::Consumed {
            b.set_value_ownership(
                v,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::Parameter(ordinal as u16),
                },
            );
            b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
            let atom = b.function_mut().ownership_provenance.create_owned_atom(
                p.representation,
                OwnershipAtomSource::Parameter(ordinal as u16),
            );
            b.function_mut().values[v].ownership_atom = Some(atom).into();
            atoms.push(atom);
        }
        inputs.push(v);
    }
    let fields = inputs[1..3]
        .iter()
        .map(|&v| b.function().values[v].ownership_atom)
        .collect();
    let input_bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            inputs[1..3].iter().copied().collect(),
            left.representation,
            Some(atoms[0]),
            fields,
        );
    let constant = b.append_instruction(
        entry,
        Instruction::IConst { value: 7 },
        &[int],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    // A real promotion before either constructor; second payload gets its own bundle.
    let repeated_source = if repeat_owned {
        let rep = b.function().values[inputs[2]].representation;
        let value = b.append_instruction(
            entry,
            Instruction::Retain { value: inputs[2] },
            &[rep],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        b.set_value_ownership(
            value,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            },
        );
        b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
        let atom = b
            .function_mut()
            .ownership_provenance
            .create_owned_atom(rep, OwnershipAtomSource::Retain);
        b.function_mut().values[value].ownership_atom = Some(atom).into();
        Some(value)
    } else {
        None
    };
    let order = if repeat_owned {
        [SumVariant::Left, SumVariant::Left]
    } else if empty_first {
        [SumVariant::Right, SumVariant::Left]
    } else {
        [SumVariant::Left, SumVariant::Right]
    };
    let mut constructors = Vec::new();
    let mut values = Vec::new();
    let mut bundles = Vec::new();
    let mut retained_atom = None;
    for (ordinal, variant) in order.into_iter().enumerate() {
        if ordinal == 1 {
            // A real ordinary Retain, including fresh token and scalar owner.
            let retained = b.append_instruction(
                entry,
                Instruction::Retain { value: inputs[3] },
                &[env],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            b.set_value_ownership(
                retained,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::Retain,
                },
            );
            b.set_environment_origin(retained, Some(EnvironmentOrigin::RcHeap));
            let atom = b
                .function_mut()
                .ownership_provenance
                .create_owned_atom(env, OwnershipAtomSource::Retain);
            b.function_mut().values[retained].ownership_atom = Some(atom).into();
            retained_atom = Some(atom);
        }
        let payload = if variant == SumVariant::Left {
            if ordinal == 1 && repeat_owned {
                vec![inputs[1], repeated_source.unwrap()]
            } else {
                inputs[1..3].to_vec()
            }
        } else {
            vec![constant]
        };
        let (schema, specs, id) = if variant == SumVariant::Right && !managed_empty {
            (&empty_schema, empty_specs.as_slice(), empty_layout)
        } else {
            (&d.layout, managed_specs.as_slice(), layout)
        };
        let source_bundle = if repeat_owned && ordinal == 1 {
            let fields = payload
                .iter()
                .map(|v| b.function().values[*v].ownership_atom)
                .collect();
            let owner = b.function().values[payload[1]].ownership_atom.expand();
            b.function_mut()
                .ownership_provenance
                .record_bundle_with_field_atoms(
                    payload.iter().copied().collect(),
                    left.representation,
                    owner,
                    fields,
                )
        } else {
            input_bundle
        };
        let (inst, out, bundle) = emit(
            &mut b,
            entry,
            schema,
            specs,
            id,
            variant,
            &payload,
            source_bundle,
        );
        constructors.push(inst);
        values.push(out);
        bundles.push(bundle);
    }
    b.terminate(entry, Terminator::Trap { code: 1 }, SourceAnchor::default())
        .unwrap();
    b.finish().unwrap();
    let function = g.module.functions.push(f);
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut g.module).unwrap();
    Built {
        g,
        function,
        entry,
        layout,
        constructors,
        values,
        bundles,
        input_atom: atoms[0],
        other_atom: atoms[1],
        retained_atom: retained_atom.unwrap(),
    }
}

pub(super) fn valid(b: &Built) {
    // SOURCE: fixture locators must bind the actual ordinary source IR.
    // They are not a replacement for the producer/normal-validator checks.
    let f = &b.g.module.functions[b.function];
    assert_eq!(f.entry_block, Some(b.entry));
    let entry = &f.blocks[b.entry];
    assert_eq!(b.constructors.len(), 2);
    assert_eq!(b.values.len(), b.constructors.len());
    assert_eq!(b.bundles.len(), b.constructors.len());
    assert_eq!(
        f.values[entry.params[2]].ownership_atom.expand(),
        Some(b.input_atom)
    );
    let other = entry.params[3];
    assert_eq!(f.values[other].ownership_atom.expand(), Some(b.other_atom));
    let retained = f
        .values
        .iter()
        .find_map(|(_, v)| (v.ownership_atom.expand() == Some(b.retained_atom)).then_some(v))
        .expect("actual retained owner locator");
    assert!(
        matches!(&retained.definition,crate::lir::function::ValueDefinition::OwnershipAlias {source,..} if *source==other)
    );
    for ((instruction, values), bundle) in b.constructors.iter().zip(&b.values).zip(&b.bundles) {
        assert!(entry.instructions.contains(instruction));
        let data = &f.instructions[*instruction];
        let Instruction::ConstructSum {
            layout, variant, ..
        } = &data.operation
        else {
            panic!("fixture instruction is not actual ConstructSum")
        };
        if *variant == SumVariant::Left {
            assert_eq!(*layout, b.layout);
        }
        assert_eq!(data.results.as_slice(), values.as_slice());
        let actual = &f.ownership_provenance.bundles[*bundle];
        assert_eq!(actual.values.as_slice(), data.results.as_slice());
        assert_eq!(actual.field_atoms.len(), values.len());
    }
    OwnershipValidator::validate(&b.g.module).unwrap();
    crate::lir::validator::LirValidator::validate(&b.g.module).unwrap();
}

#[test]
fn constructor_empty_then_owned_raw_control() {
    valid(&build(true));
}
#[test]
fn constructor_owned_then_empty_raw_control() {
    valid(&build(false));
}

#[test]
fn constructor_real_managed_layout_empty_keeps_upstream_gate() {
    let b = build_with_empty_layout(true, true);
    let error = OwnershipValidator::validate(&b.g.module).unwrap_err();
    assert!(
        matches!(
            error.downcast_ref::<crate::lir::provenance::ProvenanceError>(),
            Some(crate::lir::provenance::ProvenanceError::ManagedBundleHasNoAtom(_))
        ),
        "{error:#}"
    );
}

#[test]
fn constructor_two_owned_origins_raw_control() {
    valid(&build_two_owned());
}
