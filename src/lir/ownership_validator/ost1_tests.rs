//! D30-OST1 (card 0142): a locally constructed owned materialized sum's tag
//! lane carries its sum group's whole-sum atom, and every other value keeps
//! strict atom equality. The fixture is Claude P's CG047 R6 `chain(0)`
//! (`cg047_r3_tests.rs`), built from base APIs only, plus a second layout.
use super::OwnershipValidator;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::representation_classifier::{
    MaterializedSumLayout, SumOwnershipProfile, SumTagLayout, VariantOwnershipProfile,
    VariantRegionLayout,
};
use crate::compiler::target_layout::{align_up, fingerprint_layout};
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{
    LirFunctionId, MaterializedSumLayoutId, OwnershipAtomId, ValueBundleId, ValueId,
};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::{
    LirModule, OwnershipClass, Representation, RepresentationKind, RepresentationMemoryComponent,
    passing_mode_for_physical_arity,
};
use crate::lir::provenance::{BorrowRoot, OwnershipAtomSource};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiSignature, BorrowSource, ConcreteMorphismSignature, LirType,
    ParameterOwnership,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, StructureId};
use smallvec::smallvec;

const REFUSAL: &str = "owned value has inconsistent atom metadata";

struct Fixture {
    module: LirModule,
    function: LirFunctionId,
    /// The ConstructSum results: the tag, the active payload, the inactive lane.
    values: [ValueId; 3],
    layout: MaterializedSumLayoutId,
    sum: RepresentationId,
    parent: OwnershipAtomId,
    bundle: ValueBundleId,
    /// A second layout, equal in shape, with its own whole-sum representation.
    other_layout: MaterializedSumLayoutId,
}

/// An owned parameter moved into `Left(environment)` and kept live to a trap.
fn owned_sum() -> Fixture {
    let mut module = LirModule::new();
    let target = module.selected_target.layout();
    let mut reprs = module.representations.to_builder();
    let tag_rep = reprs.ensure_sum_tag(target).unwrap();
    let env_rep = reprs.builtins.managed_environment;
    let int_rep = reprs.builtins.machine_i64;
    let mut cursor = target.scalar(&LirType::I8).unwrap().size;
    let mut regions = smallvec![];
    let mut alignment = 1;
    for (ordinal, (rep, ty)) in [(env_rep, LirType::EnvironmentRef), (int_rep, LirType::I64)]
        .into_iter()
        .enumerate()
    {
        let metadata = &reprs.entries[rep];
        cursor = align_up(cursor, metadata.alignment).unwrap();
        let size = align_up(metadata.size, metadata.alignment).unwrap();
        regions.push(VariantRegionLayout {
            representation: rep,
            base_offset: cursor,
            size,
            alignment: metadata.alignment,
            memory: vec![RepresentationMemoryComponent {
                path: smallvec![ordinal as u16, 0],
                representation: rep,
                ty,
                offset: cursor,
                alignment: metadata.alignment,
            }],
            component_range: ordinal + 1..ordinal + 2,
            owned_components: if ordinal == 0 {
                vec![0].into_boxed_slice()
            } else {
                vec![].into_boxed_slice()
            },
        });
        cursor += size;
        alignment = alignment.max(metadata.alignment);
    }
    let size = align_up(cursor, alignment).unwrap();
    let sum_layout = |reprs: &mut crate::lir::module::RepresentationTableBuilder| {
        let representation = reprs.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: smallvec![LirType::I8, LirType::EnvironmentRef, LirType::I64],
            aggregate: None,
            size,
            alignment,
            passing: passing_mode_for_physical_arity(3),
            ownership: OwnershipClass::Managed,
        });
        let layout = MaterializedSumLayout {
            representation,
            tag: SumTagLayout {
                ty: LirType::I8,
                representation: tag_rep,
                offset: 0,
                left: 0,
                right: 1,
            },
            variant_regions: regions.clone(),
            ownership: SumOwnershipProfile {
                left: VariantOwnershipProfile {
                    managed_components: vec![0].into_boxed_slice(),
                },
                right: VariantOwnershipProfile {
                    managed_components: vec![].into_boxed_slice(),
                },
            },
            size,
            alignment,
            target: fingerprint_layout(target),
        };
        layout.validate(&reprs.entries, target).unwrap();
        layout
    };
    let layout = sum_layout(&mut reprs);
    let other = sum_layout(&mut reprs);
    let sum = layout.representation;
    module.representations = reprs.freeze().unwrap();
    let layout_id = module.materialized_sum_layouts.push(layout);
    let other_layout = module.materialized_sum_layouts.push(other);
    let mut f = LirFunction::new_declared(
        DefId::from_u32(0),
        "ost1.owned_sum".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: env_rep,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed
            }],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let input = b.append_block_parameter(
        entry,
        env_rep,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(
        input,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(0),
        },
    );
    b.set_environment_origin(input, Some(EnvironmentOrigin::RcHeap));
    let input_atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(env_rep, OwnershipAtomSource::Parameter(0));
    b.function_mut().values[input].ownership_atom = Some(input_atom).into();
    let input_bundle = b.function_mut().ownership_provenance.record_bundle(
        smallvec![input],
        env_rep,
        Some(input_atom),
    );
    let results = b.append_instruction(
        entry,
        Instruction::ConstructSum {
            layout: layout_id,
            variant: SumVariant::Left,
            payload: smallvec![input],
        },
        &[tag_rep, env_rep, int_rep],
        &[LirType::I8, LirType::EnvironmentRef, LirType::I64],
        SourceAnchor::default(),
    );
    let parent = b.function_mut().ownership_provenance.create_owned_atom(
        sum,
        OwnershipAtomSource::SumConstruction {
            layout: layout_id,
            variant: SumVariant::Left,
        },
    );
    let child = b
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(
            env_rep,
            BorrowRoot::OwnedAtom(parent),
            None,
            input_bundle,
            0,
        );
    b.set_value_ownership(
        results[0],
        ValueOwnership::Owned {
            origin: OwnedOrigin::SumConstruction {
                layout: layout_id,
                variant: SumVariant::Left,
            },
        },
    );
    b.set_value_ownership(
        results[1],
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    b.set_environment_origin(results[1], Some(EnvironmentOrigin::RcHeap));
    b.set_value_ownership(results[2], ValueOwnership::Consumed);
    b.function_mut().values[results[0]].ownership_atom = Some(parent).into();
    b.function_mut().values[results[1]].ownership_atom = Some(child).into();
    let bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            results.iter().copied().collect(),
            sum,
            Some(parent),
            smallvec![Some(parent).into(), Some(child).into(), None.into()],
        );
    b.terminate(entry, Terminator::Trap { code: 1 }, SourceAnchor::default())
        .unwrap();
    b.finish().unwrap();
    let function = module.functions.push(f);
    // A managed sum layout needs its generated drop glue (LirValidator).
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    Fixture {
        module,
        function,
        values: [results[0], results[1], results[2]],
        layout: layout_id,
        sum,
        parent,
        bundle,
        other_layout,
    }
}

impl Fixture {
    fn body_mut(&mut self) -> &mut LirFunction {
        &mut self.module.functions[self.function]
    }

    /// Puts `atom` on the tag and records it as the bundle's lane-0 atom.
    fn carry_on_tag(&mut self, atom: OwnershipAtomId) {
        let (tag, bundle) = (self.values[0], self.bundle);
        let function = self.body_mut();
        function.values[tag].ownership_atom = Some(atom).into();
        function.ownership_provenance.bundles[bundle].ownership_atom = Some(atom).into();
        function.ownership_provenance.bundles[bundle].field_atoms[0] = Some(atom).into();
    }

    fn whole_sum_atom(&mut self, source: OwnershipAtomSource) -> OwnershipAtomId {
        let sum = self.sum;
        self.body_mut()
            .ownership_provenance
            .create_owned_atom(sum, source)
    }
}

fn refused(module: &LirModule, case: &str) {
    match OwnershipValidator::validate_with_report(module) {
        Ok(_) => panic!("{case}: must keep strict atom equality"),
        Err(error) => assert!(
            format!("{error:#}").contains(REFUSAL),
            "{case}: refused for another reason: {error:#}"
        ),
    }
}

#[test]
fn ost1_owned_sum_tag_carrier_validates() {
    let fixture = owned_sum();
    if let Err(error) = OwnershipValidator::validate_with_report(&fixture.module) {
        panic!("the tag lane's whole-sum atom is the sum group's carrier: {error:#}");
    }
    println!("OST1_POSITIVE ownership=validated");
}

/// Claude P's CG047 R6 G1 witness, with its expectation inverted.
#[test]
fn ost1_g1_witness_owned_sum_tag_atom_now_validates() {
    let fixture = owned_sum();
    if let Err(error) = crate::lir::validator::LirValidator::validate_with_report(&fixture.module) {
        panic!("G1 witness must validate under D30-OST1: {error:#}");
    }
    println!("OST1_G1_WITNESS lir=validated");
}

#[test]
fn ost1_whole_sum_atom_on_the_active_payload_lane_is_refused() {
    let mut fixture = owned_sum();
    let (payload, parent, layout) = (fixture.values[1], fixture.parent, fixture.layout);
    let bundle = fixture.bundle;
    let function = fixture.body_mut();
    function.values[payload].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::SumConstruction {
            layout,
            variant: SumVariant::Left,
        },
    };
    function.values[payload].ownership_atom = Some(parent).into();
    // Keep the bundle authorizing the lane, so only atom equality decides.
    function.ownership_provenance.bundles[bundle].field_atoms[1] = Some(parent).into();
    refused(&fixture.module, "whole-sum atom on the active payload lane");
}

#[test]
fn ost1_tag_with_another_layouts_construction_atom_is_refused() {
    let mut fixture = owned_sum();
    let other_layout = fixture.other_layout;
    let atom = fixture.whole_sum_atom(OwnershipAtomSource::SumConstruction {
        layout: other_layout,
        variant: SumVariant::Left,
    });
    fixture.carry_on_tag(atom);
    refused(
        &fixture.module,
        "tag with another layout's SumConstruction atom",
    );
}

#[test]
fn ost1_construction_atom_on_a_value_not_recorded_as_lane_zero_is_refused() {
    let mut fixture = owned_sum();
    let ([tag, payload, _], bundle) = (fixture.values, fixture.bundle);
    // The bundle still authorizes the tag with the whole-sum atom, but as
    // lane 1, not as the group's lane 0.
    let record = &mut fixture.body_mut().ownership_provenance.bundles[bundle];
    record.values.swap(0, 1);
    record.field_atoms.swap(0, 1);
    assert_eq!((record.values[0], record.values[1]), (payload, tag));
    refused(
        &fixture.module,
        "SumConstruction atom on a value that is not lane 0",
    );
}

#[test]
fn ost1_tag_with_a_boundary_sourced_whole_sum_atom_is_refused() {
    for (case, source) in [
        ("Parameter", OwnershipAtomSource::Parameter(0)),
        ("CallResult", OwnershipAtomSource::CallResult),
        (
            "SumCase",
            OwnershipAtomSource::SumCase {
                source: OwnershipAtomId::from_u32(0),
                variant: SumVariant::Left,
                field: 0,
            },
        ),
    ] {
        let mut fixture = owned_sum();
        let atom = fixture.whole_sum_atom(source);
        fixture.carry_on_tag(atom);
        refused(&fixture.module, case);
    }
}
