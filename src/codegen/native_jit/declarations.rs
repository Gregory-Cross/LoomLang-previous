use super::abi;
use super::{NativeJitError, NativeJitResult};
use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::function::FunctionOrigin;
use crate::lir::ids::{LirFunctionId, StaticDictionaryId, StaticEnvironmentId};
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
    pub(crate) static_dictionaries: SecondaryMap<StaticDictionaryId, Option<DataId>>,
    pub(crate) exports: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) closure_invokers: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) rc_allocate: FuncId,
    pub(crate) rc_destroy_unpublished: FuncId,
    pub(crate) rc_publish: FuncId,
    pub(crate) rc_retain: FuncId,
    pub(crate) rc_release: FuncId,
    pub(crate) p0_s1_call: Option<FuncId>,
    pub(crate) p0_s1_drop: Option<FuncId>,
    pub(crate) p0_s2_call: Option<FuncId>,
    pub(crate) rc_record_transfer_field: FuncId,
    pub(crate) rc_record_release_field: FuncId,
    pub(crate) rc_record_invoke: FuncId,
    pub(crate) cleanup_observe: FuncId,
    pub(crate) abort_invalid_sum_tag: FuncId,
}

impl NativeDeclarations {
    pub(crate) fn declare(
        source: &BackendLegalLirModule,
        module: &mut impl Module,
    ) -> NativeJitResult<Self> {
        if !source
            .selected_target
            .runtime_abi_identity()
            .is_supported_native_jit()
        {
            return Err(NativeJitError::TargetMismatch(
                "unsupported runtime identity at declarations".into(),
            ));
        }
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
        let rc_destroy_unpublished = module.declare_function(
            "loom_rc_destroy_unpublished",
            Linkage::Import,
            &environment_signature,
        )?;
        let rc_publish =
            module.declare_function("loom_rc_publish", Linkage::Import, &environment_signature)?;
        let rc_retain =
            module.declare_function("loom_rc_retain", Linkage::Import, &environment_signature)?;
        let rc_release =
            module.declare_function("loom_rc_release", Linkage::Import, &environment_signature)?;
        let (p0_s1_call, p0_s1_drop) = if source
            .selected_target
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
        {
            let mut p0_signature = module.make_signature();
            p0_signature.params.extend([
                AbiParam::new(pointer),
                AbiParam::new(types::I32),
                AbiParam::new(types::I64),
                AbiParam::new(pointer),
            ]);
            p0_signature.returns.push(AbiParam::new(types::I32));
            (
                Some(module.declare_function(
                    "loom_p0_s1_v1_call",
                    Linkage::Import,
                    &p0_signature,
                )?),
                Some(module.declare_function(
                    "loom_p0_s1_v1_drop",
                    Linkage::Import,
                    &environment_signature,
                )?),
            )
        } else {
            (None, None)
        };
        let p0_s2_call = if source.has_native_s2_operations() {
            let mut signature=module.make_signature();
            signature.params.extend([AbiParam::new(pointer),AbiParam::new(types::I32),
                AbiParam::new(types::I64),AbiParam::new(types::I64),AbiParam::new(types::I64),AbiParam::new(pointer)]);
            signature.returns.push(AbiParam::new(types::I32));
            Some(module.declare_function("loom_p0_s2_v1_call",Linkage::Import,&signature)?)
        } else { None };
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
        let mut observe_signature = module.make_signature();
        observe_signature.params.push(AbiParam::new(pointer));
        for _ in 0..5 {
            observe_signature.params.push(AbiParam::new(types::I32));
        }
        let cleanup_observe =
            module.declare_function("loom_cleanup_observe", Linkage::Import, &observe_signature)?;
        let mut invalid_sum_signature = module.make_signature();
        invalid_sum_signature.params.push(AbiParam::new(pointer));
        invalid_sum_signature.params.push(AbiParam::new(types::I32));
        invalid_sum_signature.params.push(AbiParam::new(types::I32));
        let abort_invalid_sum_tag = module.declare_function(
            "loom_abort_invalid_sum_tag",
            Linkage::Import,
            &invalid_sum_signature,
        )?;
        let mut declarations = Self {
            functions: SecondaryMap::new(),
            abis: SecondaryMap::new(),
            static_environments: SecondaryMap::new(),
            static_dictionaries: SecondaryMap::new(),
            exports: SecondaryMap::new(),
            closure_invokers: SecondaryMap::new(),
            rc_allocate,
            rc_destroy_unpublished,
            rc_publish,
            rc_retain,
            rc_release,
            p0_s1_call,
            p0_s1_drop,
            p0_s2_call,
            rc_record_transfer_field,
            rc_record_release_field,
            rc_record_invoke,
            cleanup_observe,
            abort_invalid_sum_tag,
        };

        for (function_id, function) in source.functions.iter() {
            let name = format!(
                "loom_internal_{}_{}",
                function_id.as_u32(),
                sanitize(&function.name)
            );
            if matches!(
                function.origin,
                FunctionOrigin::DropGlue { .. }
                    | FunctionOrigin::SumDropGlue { .. }
                    | FunctionOrigin::DictionaryDropGlue { .. }
            ) {
                declarations.functions[function_id] = Some(module.declare_function(
                    &name,
                    Linkage::Local,
                    &abi::drop_glue_signature(module),
                )?);
                continue;
            }
            if !compilable(function.origin) && !source.private_p0_s1_function(function_id) {
                continue;
            }
            let native_abi = abi::function_abi(
                module,
                function_id,
                &function.physical_abi,
                &source.selected_target,
            )?;
            declarations.functions[function_id] =
                Some(module.declare_function(&name, Linkage::Local, &native_abi.signature)?);
            declarations.abis[function_id] = Some(native_abi);

            let p0_internal_boundary = function.abi_signature.params.iter().any(|p| {
                source.representations[p.representation]
                    .kind
                    .is_p0_i64_sequence()
            }) || function.abi_signature.returns.iter().any(|p| {
                source.representations[p.representation]
                    .kind
                    .is_p0_i64_sequence()
            });
            if (exportable(function.origin)
                || source.closure_helper_host_export(function_id)
                || source.private_p0_s1_scalar_export(function_id))
                && !p0_internal_boundary
            {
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
            if matches!(function.origin, FunctionOrigin::ClosureHelper { .. })
                && !p0_internal_boundary
            {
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
        for (dictionary, _) in source.static_dictionaries.iter() {
            let name = format!("loom_static_dictionary_{}", dictionary.as_u32());
            declarations.static_dictionaries[dictionary] =
                Some(module.declare_data(&name, Linkage::Local, false, false)?);
        }
        declarations.validate_runtime_abis(module)?;
        Ok(declarations)
    }

    fn validate_runtime_abis(&self, module: &impl Module) -> NativeJitResult<()> {
        let pointer = module.target_config().pointer_type();
        let mut allocate = module.make_signature();
        allocate.params.push(AbiParam::new(pointer));
        allocate.params.push(AbiParam::new(types::I32));
        allocate.returns.push(AbiParam::new(pointer));
        let mut environment = module.make_signature();
        environment.params.push(AbiParam::new(pointer));
        environment.params.push(AbiParam::new(pointer));
        let mut field = module.make_signature();
        field.params.push(AbiParam::new(pointer));
        field.params.push(AbiParam::new(pointer));
        field.params.push(AbiParam::new(types::I32));
        field.params.push(AbiParam::new(pointer));
        let mut abort = module.make_signature();
        abort.params.push(AbiParam::new(pointer));
        abort.params.push(AbiParam::new(types::I32));
        let mut observe = module.make_signature();
        observe.params.push(AbiParam::new(pointer));
        for _ in 0..5 {
            observe.params.push(AbiParam::new(types::I32));
        }
        abort.params.push(AbiParam::new(types::I32));

        let mut p0 = module.make_signature();
        p0.params.extend([
            AbiParam::new(pointer),
            AbiParam::new(types::I32),
            AbiParam::new(types::I64),
            AbiParam::new(pointer),
        ]);
        p0.returns.push(AbiParam::new(types::I32));
        let mut p0_s2=module.make_signature();
        p0_s2.params.extend([AbiParam::new(pointer),AbiParam::new(types::I32),
            AbiParam::new(types::I64),AbiParam::new(types::I64),AbiParam::new(types::I64),AbiParam::new(pointer)]);
        p0_s2.returns.push(AbiParam::new(types::I32));
        let private_expected = [
            (self.p0_s1_call, "loom_p0_s1_v1_call", &p0),
            (self.p0_s1_drop, "loom_p0_s1_v1_drop", &environment),
            (self.p0_s2_call, "loom_p0_s2_v1_call", &p0_s2),
        ];
        for (function, name, signature) in private_expected {
            if let Some(function) = function {
                let declaration = module.declarations().get_function_decl(function);
                if declaration.linkage != Linkage::Import
                    || declaration.name.as_deref() != Some(name)
                    || &declaration.signature != signature
                {
                    return Err(NativeJitError::NativeEmissionValidation(format!(
                        "private runtime import {name} has the wrong linkage or selected-target ABI"
                    )));
                }
            }
        }
        let expected = [
            (self.rc_allocate, "loom_rc_allocate", &allocate),
            (
                self.rc_destroy_unpublished,
                "loom_rc_destroy_unpublished",
                &environment,
            ),
            (self.rc_publish, "loom_rc_publish", &environment),
            (self.rc_retain, "loom_rc_retain", &environment),
            (self.rc_release, "loom_rc_release", &environment),
            (
                self.rc_record_transfer_field,
                "loom_rc_record_transfer_field",
                &field,
            ),
            (
                self.rc_record_release_field,
                "loom_rc_record_release_field",
                &field,
            ),
            (self.rc_record_invoke, "loom_rc_record_invoke", &environment),
            (self.cleanup_observe, "loom_cleanup_observe", &observe),
            (
                self.abort_invalid_sum_tag,
                "loom_abort_invalid_sum_tag",
                &abort,
            ),
        ];
        for (function, name, signature) in expected {
            let declaration = module.declarations().get_function_decl(function);
            if declaration.linkage != Linkage::Import
                || declaration.name.as_deref() != Some(name)
                || &declaration.signature != signature
            {
                return Err(NativeJitError::NativeEmissionValidation(format!(
                    "runtime import {name} has the wrong linkage or selected-target ABI"
                )));
            }
        }
        Ok(())
    }

    pub(crate) fn define_static_data(
        &self,
        source: &BackendLegalLirModule,
        module: &mut impl Module,
    ) -> NativeJitResult<()> {
        for (_, data) in self.static_environments.iter() {
            let Some(data) = data else { continue };
            // A one-byte sentinel gives every zero-payload immortal environment
            // a stable, non-null, artifact-owned native address.
            let mut description = DataDescription::new();
            description.define(vec![0].into_boxed_slice());
            description.set_align(1);
            module.define_data(*data, &description)?;
        }
        let canonical_environment = self.static_environments.values().flatten().next().copied();
        for (dictionary_id, dictionary) in source.static_dictionaries.iter() {
            let data = self.static_dictionaries[dictionary_id].ok_or_else(|| {
                crate::codegen::native_jit::NativeJitError::MissingDeclaration(format!(
                    "static dictionary {}",
                    dictionary_id.as_u32()
                ))
            })?;
            let mut bytes = vec![0_u8; dictionary.size as usize];
            for (offset, value) in dictionary.values_i64.iter().copied() {
                let value = match source.selected_target.layout().endianness {
                    crate::compiler::target_layout::Endianness::Little => value.to_le_bytes(),
                    crate::compiler::target_layout::Endianness::Big => value.to_be_bytes(),
                };
                let start = offset as usize;
                let end = start + value.len();
                bytes[start..end].copy_from_slice(&value);
            }
            let mut description = DataDescription::new();
            description.define(bytes.into_boxed_slice());
            description.set_align(u64::from(dictionary.alignment));
            for method in &dictionary.methods {
                let function = self.functions[method.function].ok_or_else(|| {
                    crate::codegen::native_jit::NativeJitError::MissingDeclaration(format!(
                        "dictionary method function {}",
                        method.function.as_u32()
                    ))
                })?;
                let function = module.declare_func_in_data(function, &mut description);
                description.write_function_addr(method.function_offset, function);
                let environment = canonical_environment.ok_or_else(|| {
                    crate::codegen::native_jit::NativeJitError::MissingDeclaration(
                        "canonical static environment".into(),
                    )
                })?;
                let environment = module.declare_data_in_data(environment, &mut description);
                description.write_data_addr(method.environment_offset, environment, 0);
            }
            module.define_data(data, &description)?;
        }
        Ok(())
    }
}

fn exportable(origin: FunctionOrigin) -> bool {
    // Helper exports additionally require retained empty-schema authority and
    // no use of the hidden environment; physical ABI shape is not that proof.
    matches!(origin, FunctionOrigin::Source(_))
}

fn compilable(origin: FunctionOrigin) -> bool {
    exportable(origin)
        || matches!(
            origin,
            FunctionOrigin::ClosureHelper { .. } | FunctionOrigin::RuntimeShim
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

#[cfg(test)]
#[path = "codex_i_cp001_f01_tests.rs"]
mod codex_i_cp001_f01_tests;
