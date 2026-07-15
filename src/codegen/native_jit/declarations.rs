use super::abi;
use super::{NativeJitError, NativeJitResult};
use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::function::FunctionOrigin;
use crate::lir::ids::{LirFunctionId, RcAllocationDescriptorId, StaticEnvironmentId};
use cranelift_entity::SecondaryMap;
use cranelift_module::{DataDescription, DataId, FuncId, Linkage, Module};

/// Pass N-A declarations. Every internal function and static data symbol is
/// registered before any body is emitted, so forward calls and recursion never
/// discover declarations during translation.
pub(crate) struct NativeDeclarations {
    pub(crate) functions: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) abis: SecondaryMap<LirFunctionId, Option<abi::NativeFunctionAbi>>,
    #[allow(dead_code)] // Declared in 8A; populated with JIT data symbols in 8C.
    pub(crate) descriptors: SecondaryMap<RcAllocationDescriptorId, Option<DataId>>,
    pub(crate) static_environments: SecondaryMap<StaticEnvironmentId, Option<DataId>>,
    pub(crate) exports: SecondaryMap<LirFunctionId, Option<FuncId>>,
    pub(crate) closure_invokers: SecondaryMap<LirFunctionId, Option<FuncId>>,
}

impl NativeDeclarations {
    pub(crate) fn declare(
        source: &BackendLegalLirModule,
        module: &mut impl Module,
    ) -> NativeJitResult<Self> {
        if source.descriptors.iter().next().is_some() {
            return Err(NativeJitError::UnsupportedInstruction(
                "RC descriptors belong to Sprint 8C".into(),
            ));
        }
        let mut declarations = Self {
            functions: SecondaryMap::new(),
            abis: SecondaryMap::new(),
            descriptors: SecondaryMap::new(),
            static_environments: SecondaryMap::new(),
            exports: SecondaryMap::new(),
            closure_invokers: SecondaryMap::new(),
        };

        for (function_id, function) in source.functions.iter() {
            let native_abi = abi::function_abi(module, function_id, &function.physical_abi)?;
            let name = format!(
                "loom_internal_{}_{}",
                function_id.as_u32(),
                sanitize(&function.name)
            );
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
