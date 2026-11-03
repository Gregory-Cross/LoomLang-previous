// SOURCE MS10 integration: SAME ordinary after-shape/CFG/report functions.
// Constructible only for the checked original zero-instruction identity helper.
// No caller argument/call/Case exemption, runtime authority or normal default.
use super::*;
use crate::lir::ownership_validator::{
    CfgOwnershipFrame, FunctionOwnershipValidationReport, OwnershipValidator, PlanAuthority,
    consume,
};
use std::collections::HashSet;

pub(crate) struct DecidedFunctionReadings<'a> {
    entry: DecidedEntryFrame<'a>,
    returns: Vec<CheckedDecidedGroup<'a>>,
}
impl DecidedFunctionReadings<'_> {
    // SOURCE all unrelated policy remains the actual ordinary module default.
    pub(in crate::lir::ownership_validator) fn baseline_authority(&self) -> PlanAuthority<'_> {
        PlanAuthority::of(self.entry.module)
    }
    fn original(&self, module: &LirModule, id: LirFunctionId, f: &LirFunction) -> Result<()> {
        if !std::ptr::eq(module, self.entry.module)
            || id != self.entry.function
            || !std::ptr::eq(
                module
                    .functions
                    .get(id)
                    .ok_or_else(|| bad("original function absent"))?,
                f,
            )
        {
            return Err(bad(
                "after-shape readings belong to another actual function",
            ));
        }
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn contract(
        &self,
        module: &LirModule,
        id: LirFunctionId,
        f: &LirFunction,
    ) -> Result<()> {
        self.original(module, id, f)?;
        // SOURCE identity-body constructor already checked every actual entry,
        // alias/root/frame and all actual instruction/Return topology. Re-run
        // the exact Return contract; the ordinary pass continues afterward.
        let entry = decided_entry_frame(module, id, self.entry.protocol)?;
        if entry.frame != self.entry.frame {
            return Err(bad("after-shape entry frame differs"));
        }
        validate_decided_return_contract(
            module,
            f,
            f.entry_block.ok_or_else(|| bad("entry absent"))?,
            id,
            self.entry.protocol,
            &self.returns,
        )
    }
    pub(in crate::lir::ownership_validator) fn return_sinks(
        &self,
        module: &LirModule,
        id: LirFunctionId,
        f: &LirFunction,
        values: &[ValueId],
        consumed: &mut HashSet<ValueId>,
        sinks: &mut HashSet<ValueId>,
    ) -> Result<()> {
        self.original(module, id, f)?;
        for group in &self.returns {
            if values.get(group.descriptor.logical_range.clone()) != Some(group.tuple) {
                return Err(bad("actual whole Return tuple differs"));
            }
            consume(group.tuple[0], consumed, sinks)?;
        }
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn return_group_lane(&self, index: usize) -> bool {
        self.returns
            .iter()
            .any(|group| group.descriptor.logical_range.contains(&index))
    }
    pub(in crate::lir::ownership_validator) fn entry_frame(
        &self,
        module: &LirModule,
        id: LirFunctionId,
        f: &LirFunction,
    ) -> Result<CfgOwnershipFrame> {
        self.original(module, id, f)?;
        self.entry.frame.validate_invariant()?;
        Ok(self.entry.frame.clone())
    }
    pub(in crate::lir::ownership_validator) fn tag_at_return(
        &self,
        module: &LirModule,
        id: LirFunctionId,
        f: &LirFunction,
        value: ValueId,
        frame: &CfgOwnershipFrame,
    ) -> Result<bool> {
        self.original(module, id, f)?;
        let Some(group) = self
            .returns
            .iter()
            .find(|group| group.tuple.first() == Some(&value))
        else {
            return Ok(false);
        };
        let data = &f.values[value];
        if !group.tag_carrier(
            value,
            data.representation,
            data.ownership_atom
                .expand()
                .ok_or_else(|| bad("return tag atom absent"))?,
        ) || !frame.live_owned.contains(&group.owner)
        {
            return Err(bad("whole Return tag owner is unavailable"));
        }
        Ok(true)
    }
    pub(in crate::lir::ownership_validator) fn discharge(
        &self,
        module: &LirModule,
        id: LirFunctionId,
        f: &LirFunction,
        block: BlockId,
        frame: &CfgOwnershipFrame,
    ) -> Result<()> {
        self.original(module, id, f)?;
        discharge_identity_return_frame(module, id, self.entry.protocol, block, frame).map(|_| ())
    }
}
pub(crate) fn validate_decided_identity_after_shapes(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<FunctionOwnershipValidationReport> {
    let entry = check_decided_identity_body(module, id, protocol)?;
    let f = &module.functions[id];
    let block = f.entry_block.ok_or_else(|| bad("entry absent"))?;
    let returns = return_groups(module, id, protocol, block)?;
    let readings = DecidedFunctionReadings { entry, returns };
    // SOURCE this is the ORDINARY implementation, not a copied whitelist pass.
    OwnershipValidator::validate_function_after_bundle_shapes(
        module,
        id,
        f,
        PlanAuthority::Decided(&readings),
    )
}

// SOURCE diagnostic probe: exactly the ordinary default, no decided readings.
pub(crate) fn ordinary_after_shapes_probe(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<FunctionOwnershipValidationReport> {
    let f = module
        .functions
        .get(id)
        .ok_or_else(|| bad("function absent"))?;
    OwnershipValidator::validate_function_after_bundle_shapes(
        module,
        id,
        f,
        PlanAuthority::of(module),
    )
}
