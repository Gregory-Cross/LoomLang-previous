//! PROPOSED: checked inputs for the future managed-group transaction (record V's
//! part 5). Nothing here is called by ordinary lowering or validation, issues
//! runtime custody, binds an engine, or admits a group boundary.

mod custody_abi;
pub use custody_abi::{
    CheckedCustodyAbi, CheckedCustodyGroup, CheckedCustodyOwnership, CheckedRoots, CustodyAbiCheck,
    CustodyAbiError, CustodyProfileVersion, CustodyRequirement, CustodyRoots, UnsupportedCustody,
    check_custody_abi,
};

// PROPOSED T3 first split: private test-only helper identity body shape.
#[cfg(test)]
pub(crate) mod source_boundary;
