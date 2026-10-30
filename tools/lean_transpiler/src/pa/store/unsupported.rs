//! SOURCE: Explicit fail-closed fallback; only the Windows transport is implemented in P3S.
use super::*;
pub(super) fn io(operation: u8, e: std::io::Error) -> Error {
    Error::Io {
        operation,
        code: e.raw_os_error().unwrap_or(-1),
    }
}
pub(super) fn workspace(_: &Path) -> Result<u64, Error> {
    Err(Error::UnsupportedPlatform)
}
pub(super) fn length(_: &File, _: &mut Account) -> Result<u64, Error> {
    Err(Error::UnsupportedPlatform)
}
pub(super) fn check_file(_: &File, _: &mut Account) -> Result<(), Error> {
    Err(Error::UnsupportedPlatform)
}
pub(super) fn sync(_: &File, _: &mut Account) -> Result<(), Error> {
    Err(Error::UnsupportedPlatform)
}
pub(super) struct Fs;
impl Fs {
    pub(super) fn new(_: &Path, _: bool, _: &mut Account) -> Result<Self, Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn root_inventory(&self, _: &mut Account) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn inventory(
        &self,
        _: Option<usize>,
        _: &[&str],
        _: &mut Account,
    ) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn writer(&self, _: &mut Account) -> Result<File, Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn exists(&self, _: Option<usize>, _: &str, _: &mut Account) -> Result<bool, Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn open(&self, _: Option<usize>, _: &str, _: &mut Account) -> Result<File, Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn create(&self, _: Option<usize>, _: &str, _: &mut Account) -> Result<File, Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn prepare(&self, _: usize, _: &mut Account) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn remove_next(&self, _: &mut Account) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
    pub(super) fn publish(&self, _: &mut Account) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
}
