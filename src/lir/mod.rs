pub mod builder;
pub mod function;
pub mod ids;
pub mod inst;
pub mod interpreter;
pub mod module;
pub mod ownership_validator;
pub mod printer;
pub mod types;
pub mod validator;

pub use function::LirFunction;
pub use ids::{BlockId, ConstantId, ImportId, InstId, LirFunctionId, ValueId};
pub use module::LirModule;
