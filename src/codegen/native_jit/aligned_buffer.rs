use super::{NativeJitError, NativeJitResult};
use std::alloc::{Layout, alloc, dealloc};
use std::ptr::NonNull;

/// Owned host memory with an explicit size and alignment contract.
///
/// The allocation is intentionally not zero-filled. Native pilots must
/// initialize every semantic component before it is read.
pub(crate) struct AlignedNativeBuffer {
    pointer: NonNull<u8>,
    layout: Layout,
    logical_size: usize,
}

impl AlignedNativeBuffer {
    pub(crate) fn new(size: u64, alignment: u32) -> NativeJitResult<Self> {
        let logical_size = usize::try_from(size).map_err(|_| {
            NativeJitError::InvalidInvocation(
                "native allocation size is not representable by host usize".into(),
            )
        })?;
        let allocation_size = logical_size.max(1);
        let alignment = usize::try_from(alignment).map_err(|_| {
            NativeJitError::InvalidInvocation(
                "native allocation alignment is not representable by host usize".into(),
            )
        })?;
        let layout = Layout::from_size_align(allocation_size, alignment).map_err(|_| {
            NativeJitError::InvalidInvocation(
                "native allocation size/alignment does not form a valid Layout".into(),
            )
        })?;
        // SAFETY: `layout` is nonzero-sized and valid. Ownership is captured
        // immediately by this value and released exactly once in Drop.
        let pointer = NonNull::new(unsafe { alloc(layout) }).ok_or_else(|| {
            NativeJitError::InvalidInvocation("native aligned allocation failed".into())
        })?;
        Ok(Self {
            pointer,
            layout,
            logical_size,
        })
    }

    pub(crate) fn as_mut_ptr(&mut self) -> *mut u8 {
        self.pointer.as_ptr()
    }

    pub(crate) fn logical_size(&self) -> usize {
        self.logical_size
    }

    #[cfg(test)]
    pub(crate) fn alignment(&self) -> usize {
        self.layout.align()
    }
}

impl Drop for AlignedNativeBuffer {
    fn drop(&mut self) {
        // SAFETY: this pointer was allocated with this exact Layout and this
        // owner is neither Clone nor Copy, so deallocation occurs once.
        unsafe { dealloc(self.pointer.as_ptr(), self.layout) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backing_satisfies_requested_alignment_without_zero_fill_contract() {
        for alignment in [1, 2, 4, 8, 16, 32, 64] {
            let mut buffer = AlignedNativeBuffer::new(17, alignment).unwrap();
            assert_eq!(buffer.as_mut_ptr() as usize % alignment as usize, 0);
            assert_eq!(buffer.logical_size(), 17);
            assert_eq!(buffer.alignment(), alignment as usize);
        }
    }

    #[test]
    fn invalid_or_unrepresentable_layouts_fail_closed() {
        assert!(AlignedNativeBuffer::new(8, 0).is_err());
        assert!(AlignedNativeBuffer::new(8, 3).is_err());
    }
}
