//! What the driver says that the card was doing as it was lost, by `VK_EXT_device_fault`.

use std::ffi::{CStr, FromBytesUntilNulError};

use ash::{ext, vk};

/// The environment variable that asks for it, at `1`. Off otherwise: a driver may keep, for this, what it
/// would not.
pub(super) const FAULT_ENV_VAR: &str = "SLIME_GPU_FAULT_REPORT";

/// The function that tells it.
#[derive(Clone)]
pub(super) struct FaultReport(ext::device_fault::Device);

impl FaultReport {
    /// That of `device`, opened with the extension.
    pub(super) fn new(instance: &ash::Instance, device: &ash::Device) -> Self {
        Self(ext::device_fault::Device::new(instance, device))
    }

    /// What the driver says of the loss of the device, which it has told.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn read(&self) -> String {
        let (device, read) = (self.0.device(), self.0.fp().get_device_fault_info_ext);
        let mut counts = vk::DeviceFaultCountsEXT::default();
        // SAFETY: the device is lost, and has the extension; this asks how much there is to say.
        let counted = unsafe { read(device, &mut counts, std::ptr::null_mut()) };
        if counted != vk::Result::SUCCESS {
            return format!("the driver does not say why: {counted}");
        }
        // What only the driver's maker can read is left there.
        counts.vendor_binary_size = 0;
        let mut addresses =
            vec![vk::DeviceFaultAddressInfoEXT::default(); counts.address_info_count as usize];
        let mut codes =
            vec![vk::DeviceFaultVendorInfoEXT::default(); counts.vendor_info_count as usize];
        let mut info = vk::DeviceFaultInfoEXT {
            p_address_infos: addresses.as_mut_ptr(),
            p_vendor_infos: codes.as_mut_ptr(),
            ..vk::DeviceFaultInfoEXT::default()
        };
        // SAFETY: as above; there is room for as many addresses and codes as the counts say, and for no byte
        // of the maker's own.
        let told = unsafe { read(device, &mut counts, &mut info) };
        if !matches!(told, vk::Result::SUCCESS | vk::Result::INCOMPLETE) {
            return format!("the driver does not say why: {told}");
        }
        addresses.truncate(counts.address_info_count as usize);
        codes.truncate(counts.vendor_info_count as usize);
        report(&info, &addresses, &codes)
    }
}

/// What `info` says, with the addresses that the card reached and the codes of its maker's.
fn report(
    info: &vk::DeviceFaultInfoEXT<'_>,
    addresses: &[vk::DeviceFaultAddressInfoEXT],
    codes: &[vk::DeviceFaultVendorInfoEXT],
) -> String {
    // A driver ends each text by a zero.
    let text = |text: Result<&CStr, FromBytesUntilNulError>| {
        text.unwrap_or_default().to_string_lossy().into_owned()
    };
    let mut report = format!("the driver says: {}", text(info.description_as_c_str()));
    for address in addresses {
        use vk::DeviceFaultAddressTypeEXT as Type;
        let what = match address.address_type {
            Type::READ_INVALID => "a read of memory that is not there",
            Type::WRITE_INVALID => "a write into memory that is not there",
            Type::EXECUTE_INVALID => "a run of memory that is no code",
            Type::INSTRUCTION_POINTER_UNKNOWN => "an instruction, which may be the one",
            Type::INSTRUCTION_POINTER_INVALID => "an instruction that is wrong",
            Type::INSTRUCTION_POINTER_FAULT => "the instruction that failed",
            _ => "an address",
        };
        // The precision is a power of two: the true address shares the bits above it.
        let within = address.address_precision.max(1);
        let first = address.reported_address & !(within - 1);
        report.push_str(&format!("; {what}, within {within} bytes from {first:#x}"));
    }
    for code in codes {
        report.push_str(&format!(
            "; {} (code {:#x}, data {:#x})",
            text(code.description_as_c_str()),
            code.vendor_fault_code,
            code.vendor_fault_data
        ));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_names_each_address_and_each_code() {
        let info = vk::DeviceFaultInfoEXT::default()
            .description(c"page fault")
            .expect("it is short");
        let address = vk::DeviceFaultAddressInfoEXT::default()
            .address_type(vk::DeviceFaultAddressTypeEXT::READ_INVALID)
            .reported_address(0x1234_5678)
            .address_precision(4096);
        let code = vk::DeviceFaultVendorInfoEXT::default()
            .description(c"GCVM")
            .expect("it is short")
            .vendor_fault_code(0x2a)
            .vendor_fault_data(7);
        assert_eq!(
            report(&info, &[address], &[code]),
            "the driver says: page fault; a read of memory that is not there, within 4096 bytes from \
             0x12345000; GCVM (code 0x2a, data 0x7)"
        );
        assert_eq!(report(&info, &[], &[]), "the driver says: page fault");
    }
}
