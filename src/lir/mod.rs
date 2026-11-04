// G126-BEGIN optional attribution
#[cfg(test)]
pub(crate) mod attribution;
// G126-END optional attribution
pub mod backend_legal;
pub mod builder;
pub mod function;
pub mod ids;
pub mod inst;
pub mod interpreter;
pub mod managed_group_transaction;
pub mod module;
pub mod ownership_validator;
pub mod printer;
pub mod provenance;
pub mod status;
pub(crate) mod task_loop;
pub mod types;
pub mod validated;
pub mod validator;

pub use function::LirFunction;
pub use ids::{BlockId, ConstantId, ImportId, InstId, LirFunctionId, ValueId};
pub use module::LirModule;
pub use validated::OwnershipValidatedLirModule;
