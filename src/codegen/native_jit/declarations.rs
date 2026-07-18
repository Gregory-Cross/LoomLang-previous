use super::NativeJitResult;
use super::abi;
use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::function::FunctionOrigin;
use crate::lir::ids::{LirFunctionId, StaticEnvironmentId};
use cranelift_codegen::ir::{AbiParam, types};
use cranelift_entity::SecondaryMap;
use cranelift_module::{DataDescription, DataId, FuncId, Linkage, Module};

/// Pass N-A declarations. Every internal function and static data symbol is
/// registered before any body is emitted, so forward calls and recursion never
/// discover declarations during translation.
pub(crate) struct NativeDeclarations {
    pub(crate) functions: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) abis: SecondaryMap<LirFunctionId, Option<abi::NativeFunctionAbi>>,
    pub(crate) static_environments: SecondaryMap<StaticEnvironmentId, Option<DataId>>,
    pub(crate) exports: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) closure_invokers: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) rc_allocate: FuncId,
    pub(crate) rc_publish: FuncId,
    pub(crate) rc_retain: FuncId,
    pub(crate) rc_release: FuncId,
    pub(crate) rc_record_transfer_field: FuncId,
    pub(crate) rc_record_release_field: FuncId,
    pub(crate) rc_record_invoke: FuncId,
    pub(crate) abort_invalid_sum_tag: FuncId,
    pub(crate) recursion_enter: FuncId,
    pub(crate) recursion_leave: FuncId,
}

impl NativeDeclarations {
    pub(crate) fn declare(
        source: &BackendLegalLirModule,
        module: &mut impl Module,
    ) -> NativeJitResult<Self> {
        let pointer = module.target_config().pointer_type();
        let mut allocate_signature = module.make_signature();
        allocate_signature.params.push(AbiParam::new(pointer));
        allocate_signature.params.push(AbiParam::new(types::I32));
        allocate_signature.returns.push(AbiParam::new(pointer));
        let rc_allocate =
            module.declare_function("loom_rc_allocate", Linkage::Import, &allocate_signature)?;
        let mut environment_signature = module.make_signature();
        environment_signature.params.push(AbiParam::new(pointer));
        environment_signature.params.push(AbiParam::new(pointer));
        let rc_publish =
            module.declare_function("loom_rc_publish", Linkage::Import, &environment_signature)?;
        let rc_retain =
            module.declare_function("loom_rc_retain", Linkage::Import, &environment_signature)?;
        let rc_release =
            module.declare_function("loom_rc_release", Linkage::Import, &environment_signature)?;
        let mut release_field_signature = module.make_signature();
        release_field_signature.params.push(AbiParam::new(pointer));
        release_field_signature.params.push(AbiParam::new(pointer));
        release_field_signature
            .params
            .push(AbiParam::new(types::I32));
        release_field_signature.params.push(AbiParam::new(pointer));
        let rc_record_release_field = module.declare_function(
            "loom_rc_record_release_field",
            Linkage::Import,
            &release_field_signature,
        )?;
        let rc_record_transfer_field = module.declare_function(
            "loom_rc_record_transfer_field",
            Linkage::Import,
            &release_field_signature,
        )?;
        let rc_record_invoke = module.declare_function(
            "loom_rc_record_invoke",
            Linkage::Import,
            &environment_signature,
        )?;
        let mut invalid_sum_signature = module.make_signature();
        invalid_sum_signature.params.push(AbiParam::new(pointer));
        invalid_sum_signature.params.push(AbiParam::new(types::I32));
        invalid_sum_signature.params.push(AbiParam::new(types::I32));
        let abort_invalid_sum_tag = module.declare_function(
            "loom_abort_invalid_sum_tag",
            Linkage::Import,
            &invalid_sum_signature,
        )?;
        let mut recursion_enter_signature = module.make_signature();
        recursion_enter_signature
            .params
            .push(AbiParam::new(pointer));
        recursion_enter_signature
            .returns
            .push(AbiParam::new(types::I32));
        let recursion_enter = module.declare_function(
            "loom_recursion_enter",
            Linkage::Import,
            &recursion_enter_signature,
        )?;
        let mut recursion_leave_signature = module.make_signature();
        recursion_leave_signature
            .params
            .push(AbiParam::new(pointer));
        let recursion_leave = module.declare_function(
            "loom_recursion_leave",
            Linkage::Import,
            &recursion_leave_signature,
        )?;
        let mut declarations = Self {
            functions: SecondaryMap::new(),
            abis: SecondaryMap::new(),
            static_environments: SecondaryMap::new(),
            exports: SecondaryMap::new(),
            closure_invokers: SecondaryMap::new(),
            rc_allocate,
            rc_publish,
            rc_retain,
            rc_release,
            rc_record_transfer_field,
            rc_record_release_field,
            rc_record_invoke,
            abort_invalid_sum_tag,
            recursion_enter,
            recursion_leave,
        };

        for (function_id, function) in source.functions.iter() {
            let name = format!(
                "loom_internal_{}_{}",
                function_id.as_u32(),
                sanitize(&function.name)
            );
            if matches!(
                function.origin,
                FunctionOrigin::DropGlue { .. } | FunctionOrigin::SumDropGlue { .. }
            ) {
                declarations.functions[function_id] = Some(module.declare_function(
                    &name,
                    Linkage::Local,
                    &abi::drop_glue_signature(module),
                )?);
                continue;
            }
            if !exportable(function.origin) {
                continue;
            }
            let native_abi = abi::function_abi(module, function_id, &function.physical_abi)?;
            declarations.functions[function_id] =
                Some(module.declare_function(&name, Linkage::Local, &native_abi.signature)?);
            declarations.abis[function_id] = Some(native_abi);

            if exportable(function.origin) {
                let export_name = format!(
                    "loom_export_{}_{}",
                    function_id.as_u32(),
                    sanitize(&function.name)
                );
                declarations.exports[function_id] = Some(module.declare_function(
                    &export_name,
                    Linkage::Export,
                    &abi::export_signature(module),
                )?);
            }
            if matches!(function.origin, FunctionOrigin::ClosureHelper { .. }) {
                let invoke_name = format!(
                    "loom_invoke_closure_{}_{}",
                    function_id.as_u32(),
                    sanitize(&function.name)
                );
                declarations.closure_invokers[function_id] = Some(module.declare_function(
                    &invoke_name,
                    Linkage::Export,
                    &abi::export_signature(module),
                )?);
            }
        }

        for (environment, _) in source.static_environments.iter() {
            let name = format!("loom_static_environment_{}", environment.as_u32());
            declarations.static_environments[environment] =
                Some(module.declare_data(&name, Linkage::Local, false, false)?);
        }
        Ok(declarations)
    }

    pub(crate) fn define_static_data(&self, module: &mut impl Module) -> NativeJitResult<()> {
        for (_, data) in self.static_environments.iter() {
            let Some(data) = data else { continue };
            // A one-byte sentinel gives every zero-payload immortal environment
            // a stable, non-null, artifact-owned native address.
            let mut description = DataDescription::new();
            description.define(vec![0].into_boxed_slice());
            description.set_align(1);
            module.define_data(*data, &description)?;
        }
        Ok(())
    }
}

fn exportable(origin: FunctionOrigin) -> bool {
    matches!(
        origin,
        FunctionOrigin::Source(_) | FunctionOrigin::ClosureHelper { .. }
    )
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect()
}
