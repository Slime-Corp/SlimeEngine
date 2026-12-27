//! The device that a host lends, where its buffers lie, and what Metal's refusals are as the
//! crate's errors.

use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSError;
use objc2_metal::{
    MTLBuffer, MTLCommandBufferError, MTLCommandBufferErrorDomain, MTLDevice, MTLResourceOptions,
};

use crate::error::Error;

/// A lent device, and what the renderer asks of it once.
pub(super) struct Device {
    own: Retained<ProtocolObject<dyn MTLDevice>>,
    /// Where a buffer lies that the processor writes and the GPU reads.
    reached: MTLResourceOptions,
}

impl Device {
    /// The device `lent`, retained.
    pub(super) fn new(lent: &ProtocolObject<dyn MTLDevice>) -> Self {
        Self {
            own: lent.retain(),
            reached: if lent.hasUnifiedMemory() {
                MTLResourceOptions::StorageModeShared
            } else {
                MTLResourceOptions::StorageModeManaged
            },
        }
    }

    pub(super) fn own(&self) -> &ProtocolObject<dyn MTLDevice> {
        &self.own
    }

    /// A buffer `label` of `size` bytes, that the processor writes and the GPU reads.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold it.
    pub(super) fn buffer(
        &self,
        label: &str,
        size: u64,
    ) -> Result<Retained<ProtocolObject<dyn MTLBuffer>>, Error> {
        self.own
            .newBufferWithLength_options(size as usize, self.reached)
            .ok_or_else(|| out_of_memory(label))
    }
}

/// The error of the object `label`, for which Metal gave nil: what it answers when memory runs out,
/// and the one cause that is left where the call itself was right.
pub(super) fn out_of_memory(label: &str) -> Error {
    Error::OutOfMemory {
        label: label.to_owned(),
    }
}

/// The error of what was refused, `label`, for the reason `message`.
pub(super) fn refused(label: &str, message: &str) -> Error {
    Error::Refused {
        label: label.to_owned(),
        message: message.to_owned(),
    }
}

/// The error of what was to be recorded, `label`, in a command buffer that gave no encoder for it.
pub(super) fn no_encoder(label: &str) -> Error {
    refused(label, "the command buffer gives no encoder")
}

/// Why the GPU did not end a frame, by the `error` of its command buffer: the [module](super) says
/// which of them stand for a device lost.
pub(super) fn failure(error: &NSError) -> Error {
    let label = "frame";
    // SAFETY: a constant of Metal's, live as long as the program.
    let own = unsafe { MTLCommandBufferErrorDomain };
    let code = if &*error.domain() == own {
        MTLCommandBufferError(error.code() as usize)
    } else {
        MTLCommandBufferError::None
    };
    match code {
        MTLCommandBufferError::DeviceRemoved | MTLCommandBufferError::AccessRevoked => {
            Error::DeviceLost
        }
        MTLCommandBufferError::OutOfMemory => out_of_memory(label),
        _ => refused(label, &error.localizedDescription().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_foundation::ns_string;

    #[test]
    fn the_error_of_a_command_buffer_is_the_crate_s_error() {
        // SAFETY: a constant of Metal's, live as long as the program.
        let own = unsafe { MTLCommandBufferErrorDomain };
        let of = |code: MTLCommandBufferError| failure(&NSError::new(code.0 as isize, own));
        for lost in [
            MTLCommandBufferError::DeviceRemoved,
            MTLCommandBufferError::AccessRevoked,
        ] {
            assert_eq!(of(lost), Error::DeviceLost);
        }
        assert_eq!(
            of(MTLCommandBufferError::OutOfMemory),
            out_of_memory("frame")
        );
        for other in [
            MTLCommandBufferError::Timeout,
            MTLCommandBufferError::PageFault,
            MTLCommandBufferError::Internal,
        ] {
            let error = of(other);
            assert!(matches!(error, Error::Refused { .. }), "{error:?}");
        }
        // The same number, of another domain, is another error.
        let removed = MTLCommandBufferError::DeviceRemoved.0 as isize;
        let error = failure(&NSError::new(removed, ns_string!("another")));
        assert!(matches!(error, Error::Refused { .. }), "{error:?}");
    }
}
