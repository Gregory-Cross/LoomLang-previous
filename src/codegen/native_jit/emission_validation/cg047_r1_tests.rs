use super::*;
use crate::lir::backend_legal::NativeLocalSumCleanup;
use crate::lir::ids::{BackendValueId, MaterializedSumLayoutId, OwnershipAtomId, ValueBundleId};
use crate::lir::inst::SumVariant;
use cranelift_codegen::ir::{
    AbiParam, InstBuilder, MemFlagsData, StackSlotData, StackSlotKind, UserFuncName,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module};

fn probe(count: usize, mutation: &str) -> NativeJitResult<()> {
    let mut module =
        JITModule::new(JITBuilder::new(cranelift_module::default_libcall_names()).unwrap());
    let pointer = types::I64;
    let mut signature = module.make_signature();
    signature.params.extend(
        [
            pointer,
            types::I32,
            types::I32,
            types::I32,
            pointer,
            if mutation == "signature" {
                types::I32
            } else {
                pointer
            },
        ]
        .map(AbiParam::new),
    );
    let release = module
        .declare_function("cg047.release.test", Linkage::Import, &signature)
        .unwrap();
    let other = module
        .declare_function("cg047.other.test", Linkage::Import, &signature)
        .unwrap();
    let mut entry_signature = module.make_signature();
    entry_signature
        .params
        .extend([types::I32, types::I8].map(AbiParam::new));
    entry_signature
        .params
        .extend((0..count).map(|_| AbiParam::new(pointer)));
    let mut native = Function::with_name_signature(UserFuncName::user(0, 0), entry_signature);
    let release_ref = module.declare_func_in_func(release, &mut native);
    let other_ref = module.declare_func_in_func(other, &mut native);
    let mut builder_context = FunctionBuilderContext::new();
    let (instructions, parameters, context) = {
        let mut builder = FunctionBuilder::new(&mut native, &mut builder_context);
        let block = builder.create_block();
        builder.append_block_params_for_function_params(block);
        builder.switch_to_block(block);
        let parameters = builder.block_params(block).to_vec();
        let start = builder.func.dfg.num_insts();
        let context = builder.ins().iconst(pointer, 0x1100);
        let alternate = builder.ins().iconst(types::I8, 1);
        let bytes = (count.max(1) * 8) as u32 + if mutation == "slot_size" { 8 } else { 0 };
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            bytes,
            if mutation == "slot_align" { 0 } else { 3 },
        ));
        let address = builder.ins().stack_addr(
            pointer,
            slot,
            if mutation == "address_offset" { 8 } else { 0 },
        );
        for index in 0..count {
            if mutation == "late_store" && index == count - 1 {
                continue;
            }
            let source = if mutation == "store_order" {
                count - 1 - index
            } else {
                index
            };
            builder.ins().store(
                MemFlagsData::trusted(),
                parameters[source + 2],
                address,
                if mutation == "store_offset" {
                    0
                } else {
                    (index * 8) as i32
                },
            );
        }
        if mutation == "extra_load" {
            builder
                .ins()
                .load(pointer, MemFlagsData::trusted(), address, 0);
        }
        if mutation == "extra_store" {
            builder
                .ins()
                .store(MemFlagsData::trusted(), context, address, 0);
        }
        let tag = builder.ins().uextend(
            types::I32,
            if mutation == "tag_source" {
                alternate
            } else {
                parameters[1]
            },
        );
        let expected = builder
            .ins()
            .iconst(types::I32, if mutation == "tag_constant" { 1 } else { 0 });
        let layout = builder
            .ins()
            .iconst(types::I32, if mutation == "layout" { 8 } else { 7 });
        let length = builder
            .ins()
            .iconst(pointer, (count + usize::from(mutation == "count")) as i64);
        let args = [
            if mutation == "context" {
                address
            } else {
                context
            },
            tag,
            expected,
            layout,
            if mutation == "array_source" {
                context
            } else {
                address
            },
            length,
        ];
        let args = if mutation == "arity" {
            &args[..5]
        } else {
            &args[..]
        };
        builder.ins().call(
            if mutation == "callee" {
                other_ref
            } else {
                release_ref
            },
            args,
        );
        if mutation == "extra_call" {
            builder.ins().call(release_ref, args);
        }
        if mutation == "late_store" {
            builder.ins().store(
                MemFlagsData::trusted(),
                parameters[count + 1],
                address,
                ((count - 1) * 8) as i32,
            );
        }
        let end = builder.func.dfg.num_insts();
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();
        (
            (start..end).map(Inst::new).collect::<Vec<_>>(),
            parameters,
            context,
        )
    };
    let group = NativeLocalSumCleanup {
        atom: OwnershipAtomId::from_u32(0),
        tag: BackendValueId::from_u32(0),
        bundle: ValueBundleId::from_u32(0),
        layout: MaterializedSumLayoutId::from_u32(7),
        variant: SumVariant::Left,
        payload: (0..count)
            .map(|i| BackendValueId::from_u32(i as u32 + 1))
            .collect(),
    };
    validate_local_sum_realization(
        &native,
        &instructions,
        &parameters,
        1,
        &group,
        NativeLocalSumImports {
            release,
            observer: None,
        },
        context,
        pointer,
        &mut HashSet::new(),
    )
}

#[test]
fn cg047_r1_realization_accepts_zero_one_two_selected_fields() {
    for count in [0, 1, 2] {
        probe(count, "").unwrap();
        println!("CG047_R4 positive_selected={count}");
    }
}

#[test]
fn cg047_r1_realization_rejects_argument_store_and_effect_mutants() {
    let mutants = [
        "signature",
        "slot_size",
        "slot_align",
        "address_offset",
        "store_order",
        "store_offset",
        "extra_load",
        "extra_store",
        "tag_source",
        "tag_constant",
        "layout",
        "count",
        "context",
        "array_source",
        "arity",
        "callee",
        "extra_call",
        "late_store",
    ];
    for mutant in mutants {
        let error = probe(2, mutant).expect_err(mutant);
        assert!(
            matches!(error, NativeJitError::NativeEmissionValidation(_)),
            "{mutant}: {error}"
        );
        println!("CG047_R4 rejected={mutant} error={error}");
    }
}
