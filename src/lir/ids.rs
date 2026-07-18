use cranelift_entity::entity_impl;

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LirFunctionId(u32);
entity_impl!(LirFunctionId, "lir_func");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(u32);
entity_impl!(BlockId, "block");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueId(u32);
entity_impl!(ValueId, "val");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InstId(u32);
entity_impl!(InstId, "inst");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConstantId(u32);
entity_impl!(ConstantId, "const");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImportId(u32);
entity_impl!(ImportId, "import");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClosureLayoutId(u32);
entity_impl!(ClosureLayoutId, "closure_layout");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClosureSiteId(u32);
entity_impl!(ClosureSiteId, "closure_site");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClosurePlanId(u32);
entity_impl!(ClosurePlanId, "closure_plan");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CaptureFieldId(u32);
entity_impl!(CaptureFieldId, "capture_field");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StackEnvironmentSlot(u32);
entity_impl!(StackEnvironmentSlot, "stack_env_slot");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AbiSignatureId(u32);
entity_impl!(AbiSignatureId, "abi_sig");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DropPlanId(u32);
entity_impl!(DropPlanId, "drop_plan");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnvironmentSchemaId(u32);
entity_impl!(EnvironmentSchemaId, "environment_schema");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BackendBlockId(u32);
entity_impl!(BackendBlockId, "backend_block");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BackendInstId(u32);
entity_impl!(BackendInstId, "backend_inst");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BackendValueId(u32);
entity_impl!(BackendValueId, "backend_val");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RcAllocationDescriptorId(u32);
entity_impl!(RcAllocationDescriptorId, "rc_descriptor");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StaticEnvironmentId(u32);
entity_impl!(StaticEnvironmentId, "static_environment");

/// Stable identity for one logical SSA value bundle. A bundle may contain
/// several physical values, but ownership applies to the bundle as a whole.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueBundleId(u32);
entity_impl!(ValueBundleId, "value_bundle");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AggregateConsumeId(u32);
entity_impl!(AggregateConsumeId, "aggregate_consume");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SumConsumeId(u32);
entity_impl!(SumConsumeId, "sum_consume");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MaterializedSumLayoutId(u32);
entity_impl!(MaterializedSumLayoutId, "sum_layout");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StaticDictionaryId(u32);
entity_impl!(StaticDictionaryId, "static_dictionary");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StackDictionarySlot(u32);
entity_impl!(StackDictionarySlot, "stack_dictionary_slot");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DictionaryCleanupPlanId(u32);
entity_impl!(DictionaryCleanupPlanId, "dictionary_cleanup_plan");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OwnershipAtomId(u32);
entity_impl!(OwnershipAtomId, "ownership_atom");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OwnershipTokenId(u32);
entity_impl!(OwnershipTokenId, "ownership_token");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BorrowRegionId(u32);
entity_impl!(BorrowRegionId, "borrow_region");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OwnershipPhiId(u32);
entity_impl!(OwnershipPhiId, "ownership_phi");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CleanupPlanId(u32);
entity_impl!(CleanupPlanId, "cleanup_plan");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OwnershipFrameId(u32);
entity_impl!(OwnershipFrameId, "ownership_frame");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RawEnvironmentId(u32);
entity_impl!(RawEnvironmentId, "raw_environment");
