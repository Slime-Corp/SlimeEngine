//! A command list that stands in for Direct3D's own, between a renderer and the driver, and keeps what
//! the renderer records: its barriers, its copies and its passes, in their order. The debug layer hears
//! a state that is not the right one, not what a barrier names for nothing, nor how much is copied: a
//! test reads here what each says.
//!
//! What it keeps is a thread's own: a test and its renderers run on one.

#![expect(
    unsafe_code,
    non_snake_case,
    reason = "the functions are Direct3D's, by its names, called through its tables"
)]

use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::ManuallyDrop;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{BOOL, Interface};

use crate::stand_in::{self, handed, own};

/// A command that a renderer recorded.
#[derive(Debug)]
pub enum Command {
    /// The barriers of one call.
    Barriers(Vec<Turn>),
    /// A copy of the start of a buffer into the start of another.
    Bytes { to: Resource, length: u64 },
    /// A copy of a buffer's texels into a texture.
    Texels(Region),
    /// A pass begun: a target set.
    Pass,
}

/// A resource, told from the others by where its interface is.
pub type Resource = *mut c_void;

/// A resource that a barrier turns from a state to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    pub resource: Resource,
    pub states: [D3D12_RESOURCE_STATES; 2],
}

/// What a copy into a texture reads, and writes.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub texture: Resource,
    /// The left and the top of what is written.
    pub to: [u32; 2],
    /// The rows of texels that the buffer holds.
    pub rows: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    /// The left and the top of what is read among them.
    pub from: [u32; 2],
    /// The width and the height of both.
    pub size: [u32; 2],
}

thread_local! {
    static COMMANDS: RefCell<Vec<Command>> = const { RefCell::new(Vec::new()) };
}

/// The commands recorded since the last time they were taken.
pub fn take() -> Vec<Command> {
    COMMANDS.take()
}

fn keep(command: Command) {
    COMMANDS.with_borrow_mut(|commands| commands.push(command));
}

/// The command list that stands in for `own`, whose references are its own.
pub fn stand_in(own: &ID3D12GraphicsCommandList) -> ID3D12GraphicsCommandList {
    // SAFETY: the table is a command list's, whose functions each take what stands in for one.
    unsafe {
        let mut table = stand_in::unforeseen_table::<ID3D12GraphicsCommandList_Vtbl>();
        table.base__.base__.base__.base__ = stand_in::references::<ID3D12GraphicsCommandList>();
        table.ResourceBarrier = ResourceBarrier;
        table.CopyBufferRegion = CopyBufferRegion;
        table.CopyTextureRegion = CopyTextureRegion;
        table.OMSetRenderTargets = OMSetRenderTargets;
        table.ClearRenderTargetView = ClearRenderTargetView;
        table.RSSetViewports = RSSetViewports;
        table.RSSetScissorRects = RSSetScissorRects;
        table.IASetPrimitiveTopology = IASetPrimitiveTopology;
        table.SetDescriptorHeaps = SetDescriptorHeaps;
        table.SetGraphicsRootSignature = SetGraphicsRootSignature;
        table.SetGraphicsRootConstantBufferView = SetGraphicsRootConstantBufferView;
        table.SetGraphicsRootDescriptorTable = SetGraphicsRootDescriptorTable;
        table.SetGraphicsRoot32BitConstants = SetGraphicsRoot32BitConstants;
        table.SetPipelineState = SetPipelineState;
        table.DrawInstanced = DrawInstanced;
        table.EndQuery = EndQuery;
        table.ResolveQueryData = ResolveQueryData;
        stand_in::stand_in(own, table)
    }
}

handed! {
    ID3D12GraphicsCommandList:
    ClearRenderTargetView(
        target: D3D12_CPU_DESCRIPTOR_HANDLE,
        color: *const f32,
        count: u32,
        areas: *const RECT
    );
    RSSetViewports(count: u32, viewports: *const D3D12_VIEWPORT);
    RSSetScissorRects(count: u32, areas: *const RECT);
    IASetPrimitiveTopology(topology: D3D_PRIMITIVE_TOPOLOGY);
    SetDescriptorHeaps(count: u32, heaps: *const *mut c_void);
    SetGraphicsRootSignature(signature: *mut c_void);
    SetGraphicsRootConstantBufferView(parameter: u32, address: u64);
    SetGraphicsRootDescriptorTable(parameter: u32, start: D3D12_GPU_DESCRIPTOR_HANDLE);
    SetGraphicsRoot32BitConstants(
        parameter: u32,
        count: u32,
        values: *const c_void,
        offset: u32
    );
    SetPipelineState(pipeline: *mut c_void);
    DrawInstanced(vertices: u32, instances: u32, first_vertex: u32, first_instance: u32);
    EndQuery(queries: *mut c_void, kind: D3D12_QUERY_TYPE, index: u32);
    ResolveQueryData(
        queries: *mut c_void,
        kind: D3D12_QUERY_TYPE,
        first: u32,
        count: u32,
        buffer: *mut c_void,
        offset: u64
    );
}

/// The resource that a structure of Direct3D's names.
fn named(resource: &ManuallyDrop<Option<ID3D12Resource>>) -> Resource {
    let resource = resource.as_ref().expect("a resource is named");
    resource.as_raw()
}

/// # Safety
///
/// As Direct3D's.
unsafe extern "system" fn ResourceBarrier(
    this: *mut c_void,
    count: u32,
    barriers: *const D3D12_RESOURCE_BARRIER,
) {
    // SAFETY: the caller's word, which is the same: as many barriers are live there.
    let barriers = unsafe {
        let own: &ID3D12GraphicsCommandList = own(this);
        (Interface::vtable(own).ResourceBarrier)(own.as_raw(), count, barriers);
        std::slice::from_raw_parts(barriers, count as usize)
    };
    let turns = barriers.iter().map(|barrier| {
        assert_eq!(barrier.Type, D3D12_RESOURCE_BARRIER_TYPE_TRANSITION);
        // SAFETY: the barrier holds what its type says.
        let turned = unsafe { &barrier.Anonymous.Transition };
        Turn {
            resource: named(&turned.pResource),
            states: [turned.StateBefore, turned.StateAfter],
        }
    });
    keep(Command::Barriers(turns.collect()));
}

/// # Safety
///
/// As Direct3D's.
unsafe extern "system" fn CopyBufferRegion(
    this: *mut c_void,
    to: *mut c_void,
    to_offset: u64,
    from: *mut c_void,
    from_offset: u64,
    length: u64,
) {
    // SAFETY: the caller's word, which is the same.
    unsafe {
        let own: &ID3D12GraphicsCommandList = own(this);
        let copy = Interface::vtable(own).CopyBufferRegion;
        copy(own.as_raw(), to, to_offset, from, from_offset, length);
    }
    assert_eq!([to_offset, from_offset], [0; 2]);
    keep(Command::Bytes { to, length });
}

/// # Safety
///
/// As Direct3D's.
unsafe extern "system" fn CopyTextureRegion(
    this: *mut c_void,
    to: *const D3D12_TEXTURE_COPY_LOCATION,
    x: u32,
    y: u32,
    z: u32,
    from: *const D3D12_TEXTURE_COPY_LOCATION,
    area: *const D3D12_BOX,
) {
    // SAFETY: the caller's word, which is the same: both ends and the area are live, and an end that is
    // a buffer says where its rows are.
    let (texture, rows, area) = unsafe {
        let own: &ID3D12GraphicsCommandList = own(this);
        let copy = Interface::vtable(own).CopyTextureRegion;
        copy(own.as_raw(), to, x, y, z, from, area);
        let (to, from) = (&*to, &*from);
        assert_eq!(from.Type, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT);
        (
            named(&to.pResource),
            from.Anonymous.PlacedFootprint,
            area.as_ref().expect("an area"),
        )
    };
    assert_eq!((z, area.front, area.back), (0, 0, 1));
    keep(Command::Texels(Region {
        texture,
        to: [x, y],
        rows,
        from: [area.left, area.top],
        size: [area.right - area.left, area.bottom - area.top],
    }));
}

/// # Safety
///
/// As Direct3D's.
unsafe extern "system" fn OMSetRenderTargets(
    this: *mut c_void,
    count: u32,
    targets: *const D3D12_CPU_DESCRIPTOR_HANDLE,
    in_a_row: BOOL,
    depth: *const D3D12_CPU_DESCRIPTOR_HANDLE,
) {
    // SAFETY: the caller's word, which is the same.
    unsafe {
        let own: &ID3D12GraphicsCommandList = own(this);
        let set = Interface::vtable(own).OMSetRenderTargets;
        set(own.as_raw(), count, targets, in_a_row, depth);
    }
    keep(Command::Pass);
}
