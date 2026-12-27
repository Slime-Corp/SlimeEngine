//! What the canvas draws with, made once for a renderer: the root signature, which names what its
//! shader reads, and its pipelines.

use std::ffi::c_void;
use std::mem::ManuallyDrop;

use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::{
    D3D_ROOT_SIGNATURE_VERSION_1, D3D12_BLEND_DESC, D3D12_BLEND_INV_SRC_ALPHA, D3D12_BLEND_ONE,
    D3D12_BLEND_OP_ADD, D3D12_COLOR_WRITE_ENABLE_ALL, D3D12_COMPARISON_FUNC_NEVER,
    D3D12_CULL_MODE_NONE, D3D12_DESCRIPTOR_RANGE, D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
    D3D12_FILL_MODE_SOLID, D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT,
    D3D12_GRAPHICS_PIPELINE_STATE_DESC, D3D12_LOGIC_OP_NOOP,
    D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE, D3D12_RASTERIZER_DESC, D3D12_RENDER_TARGET_BLEND_DESC,
    D3D12_ROOT_CONSTANTS, D3D12_ROOT_DESCRIPTOR, D3D12_ROOT_DESCRIPTOR_TABLE, D3D12_ROOT_PARAMETER,
    D3D12_ROOT_PARAMETER_0, D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
    D3D12_ROOT_PARAMETER_TYPE_CBV, D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
    D3D12_ROOT_SIGNATURE_DESC, D3D12_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS,
    D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS,
    D3D12_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS, D3D12_SHADER_BYTECODE,
    D3D12_SHADER_VISIBILITY, D3D12_SHADER_VISIBILITY_ALL, D3D12_SHADER_VISIBILITY_PIXEL,
    D3D12_SHADER_VISIBILITY_VERTEX, D3D12_STATIC_SAMPLER_DESC, D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
    D3D12SerializeRootSignature, ID3D12PipelineState, ID3D12RootSignature,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_SAMPLE_DESC};

use super::device::{Device, given, refused};
use crate::error::Error;

/// The stages of `canvas.wgsl` as Windows' compiler made them from naga's HLSL, kept beside it
/// (`tests/shaders_d3d12.rs` writes them and checks them).
const VERTEX: &[u8] = include_bytes!("canvas.vs.dxbc");
const PIXEL: &[u8] = include_bytes!("canvas.ps.dxbc");

/// The parameters of the root signature, by their index.
pub(super) mod parameter {
    /// The constants that naga's HLSL reads at `b0` (`NagaConstants`), three numbers: the first
    /// vertex of a draw, to which the shader adds a vertex's index, since Direct3D counts that from 0
    /// in every draw; then two that this shader does not read.
    pub(crate) const FIRST_VERTEX: u32 = 0;
    /// The frame's values, `b1`.
    pub(crate) const FRAME: u32 = 1;
    /// The store, `t0`.
    pub(crate) const STORE: u32 = 2;
    /// The image, `t1`.
    pub(crate) const IMAGE: u32 = 3;
}

/// The numbers of [`parameter::FIRST_VERTEX`].
pub(super) const CONSTANTS: u32 = 3;

/// The root signature, whose registers are those that `tests/shaders_d3d12.rs` gives naga. The store
/// is read through a table, not by its address alone: a table's view holds its length, past which the
/// shader reads zeros.
pub(super) fn root_signature(device: &Device) -> Result<ID3D12RootSignature, Error> {
    let label = "canvas layout";
    let range = |register| D3D12_DESCRIPTOR_RANGE {
        RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
        NumDescriptors: 1,
        BaseShaderRegister: register,
        RegisterSpace: 0,
        OffsetInDescriptorsFromTableStart: 0,
    };
    let (store, image) = (range(0), range(1));
    let table =
        |range: &D3D12_DESCRIPTOR_RANGE, stages: D3D12_SHADER_VISIBILITY| D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 {
                DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                    NumDescriptorRanges: 1,
                    pDescriptorRanges: range,
                },
            },
            ShaderVisibility: stages,
        };
    let mut parameters = [D3D12_ROOT_PARAMETER::default(); 4];
    parameters[parameter::FIRST_VERTEX as usize] = D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Constants: D3D12_ROOT_CONSTANTS {
                ShaderRegister: 0,
                RegisterSpace: 0,
                Num32BitValues: CONSTANTS,
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_VERTEX,
    };
    parameters[parameter::FRAME as usize] = D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_CBV,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Descriptor: D3D12_ROOT_DESCRIPTOR {
                ShaderRegister: 1,
                RegisterSpace: 0,
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    };
    parameters[parameter::STORE as usize] = table(&store, D3D12_SHADER_VISIBILITY_ALL);
    parameters[parameter::IMAGE as usize] = table(&image, D3D12_SHADER_VISIBILITY_PIXEL);
    // Level 0 alone: the shader reads an image's own texels, filtered between them.
    let sampler = D3D12_STATIC_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        MaxAnisotropy: 1,
        ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
        ShaderRegister: 0,
        ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
        ..D3D12_STATIC_SAMPLER_DESC::default()
    };
    let description = D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: parameters.len() as u32,
        pParameters: parameters.as_ptr(),
        NumStaticSamplers: 1,
        pStaticSamplers: &sampler,
        Flags: D3D12_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS
            | D3D12_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS
            | D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS,
    };
    let mut written: Option<ID3DBlob> = None;
    // SAFETY: the description points to the parameters, their ranges and the sampler, as many as it
    // says, which live for the call; each parameter's union holds what its type names.
    let done = unsafe {
        D3D12SerializeRootSignature(
            &description,
            D3D_ROOT_SIGNATURE_VERSION_1,
            &mut written,
            None,
        )
    };
    let written = given(label, done.map(|()| written))?;
    // SAFETY: a blob is a buffer of that size, which lives as long as it, and which nothing writes
    // once Direct3D gave it.
    let bytes = unsafe {
        std::slice::from_raw_parts(
            written.GetBufferPointer().cast_const().cast::<u8>(),
            written.GetBufferSize(),
        )
    };
    // SAFETY: the device is live, of one node, and the bytes are a root signature, just written.
    unsafe { device.own.CreateRootSignature(0, bytes) }.map_err(|error| refused(label, error))
}

/// A pipeline of the canvas over targets of `format`, whose items lie over the target, or replace
/// what it holds where `replacing`.
///
/// # Errors
///
/// [`Error::Pipeline`] if the driver refuses it, [`Error::OutOfMemory`] or [`Error::DeviceLost`] if
/// that is why.
pub(super) fn pipeline(
    device: &Device,
    signature: &ID3D12RootSignature,
    format: DXGI_FORMAT,
    replacing: bool,
) -> Result<ID3D12PipelineState, Error> {
    let label = if replacing {
        "canvas replacing"
    } else {
        "canvas"
    };
    let stage = |program: &'static [u8]| D3D12_SHADER_BYTECODE {
        pShaderBytecode: program.as_ptr().cast::<c_void>(),
        BytecodeLength: program.len(),
    };
    let mut blend = D3D12_BLEND_DESC::default();
    // Colors come multiplied by their alpha.
    blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
        BlendEnable: (!replacing).into(),
        SrcBlend: D3D12_BLEND_ONE,
        DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
        BlendOp: D3D12_BLEND_OP_ADD,
        SrcBlendAlpha: D3D12_BLEND_ONE,
        DestBlendAlpha: D3D12_BLEND_INV_SRC_ALPHA,
        BlendOpAlpha: D3D12_BLEND_OP_ADD,
        LogicOp: D3D12_LOGIC_OP_NOOP,
        RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8,
        ..D3D12_RENDER_TARGET_BLEND_DESC::default()
    };
    let mut description = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
        // The binding's structure does not drop its reference: taken back below.
        pRootSignature: ManuallyDrop::new(Some(signature.clone())),
        VS: stage(VERTEX),
        PS: stage(PIXEL),
        BlendState: blend,
        SampleMask: u32::MAX,
        RasterizerState: D3D12_RASTERIZER_DESC {
            FillMode: D3D12_FILL_MODE_SOLID,
            CullMode: D3D12_CULL_MODE_NONE,
            DepthClipEnable: true.into(),
            ..D3D12_RASTERIZER_DESC::default()
        },
        // No vertex is read, nor depth: the shader places its vertices from their index alone.
        PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
        NumRenderTargets: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        ..D3D12_GRAPHICS_PIPELINE_STATE_DESC::default()
    };
    description.RTVFormats[0] = format;
    // SAFETY: the device is live; the description and what it points to live for the call; the
    // programs are compiled by Windows' own compiler for these two stages, and read what the root
    // signature holds, by the same registers.
    let made = unsafe { device.own.CreateGraphicsPipelineState(&description) };
    drop(ManuallyDrop::into_inner(description.pRootSignature));
    made.map_err(|error| match refused(label, error) {
        Error::Refused { label, message } => Error::Pipeline { label, message },
        error => error,
    })
}
