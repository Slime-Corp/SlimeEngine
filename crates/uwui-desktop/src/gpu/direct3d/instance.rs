//! DXGI, which outlives a lost device: it lists the GPUs, and makes the windows' swap chains.

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::{D3D12CreateDevice, ID3D12Device};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, DXGI_ADAPTER_FLAG, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_DEBUG,
    DXGI_CREATE_FACTORY_FLAGS, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
    DXGI_GPU_PREFERENCE_MINIMUM_POWER, IDXGIAdapter1, IDXGIDevice, IDXGIFactory6,
};
use windows::core::{Interface, Result};

use super::super::{GpuError, error, only_software};
use super::choice::{Gpu, Preference};
use super::debug_layer;

/// DXGI, opened.
#[derive(Clone)]
pub(in crate::gpu) struct Instance {
    pub(super) factory: IDXGIFactory6,
}

/// A GPU whose device is open.
pub(super) struct Opened {
    pub(super) device: ID3D12Device,
    /// Whether it is the processor.
    pub(super) software: bool,
    /// The GPU, its driver and Direct3D, as a crash report tells them.
    pub(super) described: String,
}

impl Instance {
    /// Opens DXGI, Direct3D's debug layer turned on before any device in a debug build.
    pub(super) fn new() -> std::result::Result<Self, GpuError> {
        let flags = match debug_layer::of_dxgi() {
            Some(_) => DXGI_CREATE_FACTORY_DEBUG,
            None => DXGI_CREATE_FACTORY_FLAGS::default(),
        };
        // SAFETY: the call gives an object to its one owner.
        let factory = unsafe { CreateDXGIFactory2(flags) }.map_err(|cause| {
            error(
                "DXGI 1.6 does not start, which Windows 10 has since its version 1803",
                cause,
            )
        })?;
        Ok(Self { factory })
    }

    /// This one, or another where the machine's GPUs changed since it was made: it would list those that
    /// it knew then.
    pub(super) fn up_to_date(self) -> std::result::Result<Self, GpuError> {
        // SAFETY: the factory is live.
        if unsafe { self.factory.IsCurrent() }.as_bool() {
            Ok(self)
        } else {
            Self::new()
        }
    }

    /// Opens the first GPU of `preference` that has Direct3D 12, by one device alone; Windows' renderer
    /// on the processor where none has, never where `hardware`.
    ///
    /// Any GPU draws into any window: where the window's display is another's, Windows copies the images
    /// there. The one that uses the least power is the one that a laptop's own display is wired to.
    pub(super) fn open(
        &self,
        preference: Preference,
        hardware: bool,
    ) -> std::result::Result<Opened, GpuError> {
        let preference = match preference {
            Preference::LowPower => DXGI_GPU_PREFERENCE_MINIMUM_POWER,
            Preference::HighPerformance => DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
        };
        for index in 0.. {
            // SAFETY: the factory is live.
            let listed = unsafe {
                self.factory
                    .EnumAdapterByGpuPreference::<IDXGIAdapter1>(index, preference)
            };
            // An error is the list's end.
            let Ok(adapter) = listed else { break };
            let gpu = match read(&adapter) {
                Ok(gpu) => gpu,
                Err(cause) => {
                    tracing::warn!(%cause, "a GPU does not say what it is");
                    continue;
                }
            };
            if gpu.software() {
                continue;
            }
            if gpu.lost_direct3d_12() {
                tracing::warn!(gpu = gpu.name, "Intel took Direct3D 12 away from this GPU");
                continue;
            }
            match opened(&adapter, &gpu) {
                Ok(opened) => return Ok(opened),
                Err(cause) => {
                    tracing::warn!(gpu = gpu.name, %cause, "a GPU does not open for Direct3D 12");
                }
            }
        }
        let none = |cause| {
            error(
                "no GPU draws with Direct3D 12, nor Windows' renderer",
                cause,
            )
        };
        // SAFETY: the factory is live.
        let processor: IDXGIAdapter1 = unsafe { self.factory.EnumWarpAdapter() }.map_err(none)?;
        let gpu = read(&processor).map_err(none)?;
        if hardware {
            return Err(only_software(&gpu.name));
        }
        opened(&processor, &gpu).map_err(none)
    }
}

/// What DXGI tells of `adapter`.
fn read(adapter: &IDXGIAdapter1) -> Result<Gpu> {
    // SAFETY: the adapter is live, and this call only reads what it is.
    let told = unsafe { adapter.GetDesc1() }?;
    let end = told.Description.iter().position(|&unit| unit == 0);
    let name = &told.Description[..end.unwrap_or(told.Description.len())];
    Ok(Gpu {
        name: String::from_utf16_lossy(name).trim_end().to_owned(),
        vendor: told.VendorId,
        device: told.DeviceId,
        said_software: DXGI_ADAPTER_FLAG(told.Flags as i32).contains(DXGI_ADAPTER_FLAG_SOFTWARE),
    })
}

/// Opens `adapter`, of which DXGI told `gpu`, at the lowest level of features of Direct3D 12's, all that
/// the renderer asks.
fn opened(adapter: &IDXGIAdapter1, gpu: &Gpu) -> Result<Opened> {
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: the adapter is live, and the result is written for the call alone. The driver's version is
    // asked through the only interface that DXGI answers for.
    let driver = unsafe {
        D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
        adapter.CheckInterfaceSupport(&IDXGIDevice::IID)
    };
    Ok(Opened {
        device: device.expect("a device opened is given"),
        software: gpu.software(),
        described: gpu.described(driver.ok()),
    })
}
