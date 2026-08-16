//! Backend-neutral status identities shared by storage legalization and every
//! executable backend. These values are an ABI contract, not JIT-local data.

pub const STATUS_OK: i32 = 0;
pub const STATUS_INTEGER_DIVISION_BY_ZERO: i32 = 1;
pub const STATUS_SIGNED_DIVISION_OVERFLOW: i32 = 2;
/// General checked-integer overflow identity. The migration compiler currently
/// emits it only for signed division overflow; W0-D extends its producers.
pub const STATUS_INTEGER_OVERFLOW: i32 = STATUS_SIGNED_DIVISION_OVERFLOW;
pub const STATUS_OUT_OF_MEMORY: i32 = 3;
pub const STATUS_RECURSION_LIMIT: i32 = 4;
/// Dedicated internal status. Historically this collided with user trap 1.
pub const STATUS_UNREACHABLE: i32 = 5;
pub const STATUS_INVALID_BOUNDS: i32 = 6;
pub const STATUS_INVALID_ENCODING_OR_CONVERSION: i32 = 7;
pub const STATUS_IO_FAILURE: i32 = 8;
pub const STATUS_EXTERNAL_INPUT_DECODING_FAILURE: i32 = 9;
pub const STATUS_USER_BASE: i32 = 0x100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BackendStatusIdentity {
    Success,
    IntegerDivisionByZero,
    SignedDivisionOverflow,
    OutOfMemory,
    RecursionLimit,
    Unreachable,
    InvalidBounds,
    InvalidEncodingOrConversion,
    IoFailure,
    ExternalInputDecodingFailure,
    UserTrap(u32),
    CallReturnedStatus,
}

#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq, Eq)]
pub(crate) enum BackendStatusEncodingError {
    #[error("user trap code {code} cannot be represented by the backend status ABI")]
    InvalidUserTrapCode { code: u32 },
    #[error("dynamic call-returned status has no single constant encoding")]
    DynamicStatusHasNoConstantEncoding,
    #[error("backend status {status} does not encode {identity:?}")]
    BackendStatusIdentityMismatch {
        identity: BackendStatusIdentity,
        status: i32,
    },
    #[error("distinct backend status identities encode the same value {status}")]
    DuplicateBackendStatusEncoding { status: i32 },
}

impl BackendStatusIdentity {
    pub(crate) fn encode(self) -> Result<i32, BackendStatusEncodingError> {
        match self {
            Self::Success => Ok(STATUS_OK),
            Self::IntegerDivisionByZero => Ok(STATUS_INTEGER_DIVISION_BY_ZERO),
            Self::SignedDivisionOverflow => Ok(STATUS_SIGNED_DIVISION_OVERFLOW),
            Self::OutOfMemory => Ok(STATUS_OUT_OF_MEMORY),
            Self::RecursionLimit => Ok(STATUS_RECURSION_LIMIT),
            Self::Unreachable => Ok(STATUS_UNREACHABLE),
            Self::InvalidBounds => Ok(STATUS_INVALID_BOUNDS),
            Self::InvalidEncodingOrConversion => Ok(STATUS_INVALID_ENCODING_OR_CONVERSION),
            Self::IoFailure => Ok(STATUS_IO_FAILURE),
            Self::ExternalInputDecodingFailure => Ok(STATUS_EXTERNAL_INPUT_DECODING_FAILURE),
            Self::UserTrap(code) => i32::try_from(code)
                .ok()
                .and_then(|code| STATUS_USER_BASE.checked_add(code))
                .ok_or(BackendStatusEncodingError::InvalidUserTrapCode { code }),
            Self::CallReturnedStatus => {
                Err(BackendStatusEncodingError::DynamicStatusHasNoConstantEncoding)
            }
        }
    }

    pub(crate) fn validate_encoding(self, status: i32) -> Result<(), BackendStatusEncodingError> {
        if self.encode()? == status {
            Ok(())
        } else {
            Err(BackendStatusEncodingError::BackendStatusIdentityMismatch {
                identity: self,
                status,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreachable_and_user_trap_one_are_injective() {
        let unreachable = BackendStatusIdentity::Unreachable.encode().unwrap();
        let user_one = BackendStatusIdentity::UserTrap(1).encode().unwrap();
        assert_ne!(unreachable, user_one);
        assert_eq!(unreachable, STATUS_UNREACHABLE);
        assert_eq!(user_one, STATUS_USER_BASE + 1);
    }

    #[test]
    fn user_trap_overflow_fails_closed() {
        assert_eq!(
            BackendStatusIdentity::UserTrap(u32::MAX).encode(),
            Err(BackendStatusEncodingError::InvalidUserTrapCode { code: u32::MAX })
        );
    }

    #[test]
    fn mismatched_status_identity_fails_closed() {
        assert_eq!(
            BackendStatusIdentity::Unreachable.validate_encoding(STATUS_USER_BASE + 1),
            Err(BackendStatusEncodingError::BackendStatusIdentityMismatch {
                identity: BackendStatusIdentity::Unreachable,
                status: STATUS_USER_BASE + 1,
            })
        );
    }

    #[test]
    fn baseline_recoverable_status_identities_are_injective() {
        let statuses = [
            BackendStatusIdentity::Success,
            BackendStatusIdentity::IntegerDivisionByZero,
            BackendStatusIdentity::SignedDivisionOverflow,
            BackendStatusIdentity::OutOfMemory,
            BackendStatusIdentity::RecursionLimit,
            BackendStatusIdentity::Unreachable,
            BackendStatusIdentity::InvalidBounds,
            BackendStatusIdentity::InvalidEncodingOrConversion,
            BackendStatusIdentity::IoFailure,
            BackendStatusIdentity::ExternalInputDecodingFailure,
            BackendStatusIdentity::UserTrap(0),
        ]
        .map(|identity| identity.encode().unwrap());
        let unique = statuses
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(unique.len(), statuses.len());
        assert_eq!(STATUS_INTEGER_OVERFLOW, STATUS_SIGNED_DIVISION_OVERFLOW);
    }
}
