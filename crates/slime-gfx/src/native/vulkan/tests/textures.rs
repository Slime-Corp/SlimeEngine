//! Textures: what copies write in them, and the zeros before.

use std::time::Duration;

use super::*;
use crate::gpu::LARGEST_STAGING;
use crate::{Texture, UploadRank, Uploader};

/// Draws what `textureLoad` reads at each texel of a level.
struct Reader {
    layout: BindGroupLayout,
    levels: Vec<ShaderModule>,
}

impl Reader {
    /// What reads the first `levels` levels.
    fn new(gpu: &Gpu, levels: u32) -> Self {
        let wgsl = |level| {
            format!(
                "@group(0) @binding(0) var source: texture_2d<f32>;
                 @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
                     return vec4(vec2(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
                 }}
                 @fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
                     return textureLoad(source, vec2<i32>(at.xy), {level});
                 }}"
            )
        };
        Self {
            layout: layout(gpu, "source", ShaderStages::Fragment, BindingType::Texture),
            levels: (0..levels)
                .map(|level| shader(gpu, "read", &wgsl(level)))
                .collect(),
        }
    }

    /// The texels of the level `level` of `texture`, in a target of `format`.
    fn read(&self, gpu: &Gpu, texture: &Texture, level: u32, format: TextureFormat) -> Vec<u8> {
        let side = |size: u32| (size >> level).max(1);
        let size = (side(texture.width()), side(texture.height()));
        let into = target(gpu, "read", size, format);
        let pipeline = gpu
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: "read",
                shader: &self.levels[level as usize],
                vertex_entry_point: "vs",
                vertex_layout: None,
                fragment: Some(FragmentState {
                    entry_point: "fs",
                    target_format: Some(format),
                    blend: None,
                }),
                bind_group_layouts: &[&self.layout],
                depth: None,
                cull: CullMode::None,
                multisampled: false,
            })
            .expect("the pipeline is valid");
        let held = group(
            gpu,
            "source",
            &self.layout,
            BindingResource::Texture(texture),
        );
        let targets = [ColorTarget::cleared(&into, LinearColor::WHITE)];
        gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &held, &[]);
            pass.draw(0..3);
        });
        texels(gpu, &into)
    }
}

/// `count` bytes, none the same as those near it.
fn noise(count: usize) -> Vec<u8> {
    (0..count).map(|at| (at * 73 + at / 251) as u8).collect()
}

/// The bytes of the levels of `width` × `height` texels of `texel` bytes, down to one.
fn levels(width: u32, height: u32, texel: usize) -> Vec<Vec<u8>> {
    let count = u32::BITS - width.max(height).leading_zeros();
    (0..count)
        .map(|level| (width >> level).max(1) * (height >> level).max(1))
        .map(|texels| noise(texels as usize * texel))
        .collect()
}

/// Sides that halve to odd ones, rows whose bytes no copy takes without padding, a level of one texel, in
/// one channel, four, and four of 16 bits.
#[test]
fn every_level_holds_what_it_was_given() {
    let gpu = own();
    let (width, height) = (77, 10);
    let reader = Reader::new(&gpu, 7);
    let made = |format, levels: &[Vec<u8>]| {
        let levels: Vec<&[u8]> = levels.iter().map(Vec::as_slice).collect();
        gpu.create_texture_with_levels("levels", width, height, format, &levels)
            .expect("the GPU has memory for it")
    };
    let format = TextureFormat::Rgba8Unorm;
    let given = levels(width, height, 4);
    let texture = made(format, &given);
    for (level, given) in given.iter().enumerate() {
        let read = reader.read(&gpu, &texture, level as u32, format);
        assert!(read == *given, "level {level}");
    }

    let given = levels(width, height, 1);
    let texture = made(TextureFormat::R8Unorm, &given);
    for (level, given) in given.iter().enumerate() {
        let read = reader.read(&gpu, &texture, level as u32, format);
        let red: Vec<u8> = read.chunks(4).map(|texel| texel[0]).collect();
        assert!(red == *given, "level {level}");
        assert!(read.chunks(4).all(|texel| texel[1..] == [0, 0, 255]));
    }

    let halves = |bytes: Vec<u8>| {
        let numbers = bytes.into_iter().map(|byte| f32::from(byte) * 100.0 - 3.5);
        let halves = numbers.flat_map(|number| crate::f32_to_f16(number).to_le_bytes());
        halves.collect::<Vec<u8>>()
    };
    let given: Vec<_> = levels(width, height, 4).into_iter().map(halves).collect();
    let format = TextureFormat::Rgba16Float;
    let texture = made(format, &given);
    for (level, given) in given.iter().enumerate() {
        let read = reader.read(&gpu, &texture, level as u32, format);
        assert!(read == *given, "level {level}");
    }
}

/// The levels that the engine makes, and what a shader reads of the colors that are decoded.
#[test]
fn a_texture_reads_as_by_wgpu() {
    let [theirs, ours] = [by_wgpu(), own()].map(|gpu| {
        let reader = Reader::new(&gpu, 4);
        let format = TextureFormat::Rgba8UnormSrgb;
        let texture = gpu
            .create_texture("computed", 9, 7, format, &noise(9 * 7 * 4))
            .expect("the GPU has memory for it");
        let read = |level| reader.read(&gpu, &texture, level, TextureFormat::Rgba16Float);
        [0, 1, 2, 3].map(read)
    });
    assert_eq!(ours, theirs);
}

/// Memory that held something else, since a new block is all zeros by itself.
fn dirty_memory(gpu: &Gpu, size: u32) {
    let format = TextureFormat::Rgba8Unorm;
    let white = vec![255; (size * size * 4) as usize];
    let textures = [(); 4].map(|()| {
        gpu.create_texture_with_levels("dirty", size, size, format, &[&white])
            .expect("the GPU has memory for it")
    });
    gpu.wait_idle().expect("the GPU finishes");
    drop(textures);
    gpu.wait_idle().expect("the GPU finishes");
}

/// What an uploader makes is drawn before its copies come: zeros, in each level, of texels and of blocks;
/// then what it was given, once they are run.
#[test]
fn a_texture_whose_copies_are_on_their_way_is_zeros() {
    let gpu = own();
    let (width, height) = (300, 260);
    let reader = Reader::new(&gpu, 9);
    let format = TextureFormat::Rgba8Unorm;
    dirty_memory(&gpu, 512);
    let blocks = |level: u32| {
        let count = |side: u32| (side >> level).max(1).div_ceil(4);
        // The first bits say how a block is coded: one color for all of it, whatever follows.
        [0x20, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
            .repeat(2 * (count(width) * count(height)) as usize)
    };
    let kinds = [
        (format, levels(width, height, 4)),
        (TextureFormat::Bc7RgbaUnorm, (0..9).map(blocks).collect()),
    ];
    for (kind, given) in kinds {
        let levels: Vec<&[u8]> = given.iter().map(Vec::as_slice).collect();
        let size = (width, height, 1);
        // Small buffers: the rows of a level come by several copies.
        let staging = |size| gpu.create_staging("late", size);
        let (texture, staged) = gpu
            .stage_texture("late", size, kind, &levels, 64 << 10, staging)
            .expect("the GPU has memory for it");
        gpu.zero_texture("late", &texture)
            .expect("the GPU has memory for it");
        for level in 0..9 {
            let read = reader.read(&gpu, &texture, level, format);
            assert!(read.iter().all(|&byte| byte == 0), "{kind:?}, {level}");
        }
        assert!(staged.len() > 1);
        gpu.run_copies("late", staged)
            .expect("the device is not lost");
        for (level, given) in given.iter().enumerate() {
            let read = reader.read(&gpu, &texture, level as u32, format);
            if kind == format {
                assert!(read == *given, "level {level}");
            } else {
                assert!(read.iter().all(|&byte| byte != 0), "blocks of {level}");
            }
        }
    }
}

/// The zeros of the textures of blocks are copied from memory that held something else before.
#[test]
fn blocks_are_zeroed_whatever_the_memory_held() {
    let gpu = own();
    let used = vec![9; 1 << 20];
    let staging = device(&gpu).create_staging("used", used.len() as u64);
    let mut staging = staging.expect("the GPU has memory for it");
    staging.put(0, &used);
    let format = TextureFormat::Bc7RgbaUnorm;
    let (texture, staged) = gpu
        .stage_texture("late", (8, 8, 1), format, &[&[255; 64]], 512, |size| {
            gpu.create_staging("late", size)
        })
        .expect("the GPU has memory for it");
    drop((staging, staged));
    gpu.wait_idle().expect("the GPU finishes");
    gpu.zero_texture("late", &texture)
        .expect("the GPU has memory for it");
    let read = Reader::new(&gpu, 1).read(&gpu, &texture, 0, TextureFormat::Rgba8Unorm);
    assert_eq!(read, [0; 8 * 8 * 4]);
}

/// No shader reads a cube without a sampler: the layers of validation judge how it is made and copied,
/// and the tests of `images.rs` where each face goes.
#[test]
fn cubes_are_made_and_filled() {
    let gpu = own();
    let format = TextureFormat::Rgba8Unorm;
    let given = [noise(8 * 8 * 4 * 6), noise(4 * 4 * 4 * 6)];
    let levels: Vec<&[u8]> = given.iter().map(Vec::as_slice).collect();
    let cube = gpu.create_cube_texture("sky", 8, format, &levels);
    let layout = gpu.create_bind_group_layout(
        "sky",
        &[BindGroupLayoutEntry {
            binding: 0,
            visible_to: ShaderStages::Fragment,
            ty: BindingType::CubeTexture,
        }],
    );
    let (cube, layout) = (
        cube.expect("the GPU has memory for it"),
        layout.expect("the layout is made"),
    );
    group(&gpu, "sky", &layout, BindingResource::Texture(&cube));
    gpu.wait_idle().expect("the GPU finishes");
}

/// Dropped before its copies are submitted, by a program that gives a load up: they hold it until then.
#[test]
fn a_texture_dropped_while_its_copies_wait_lives_until_they_ran() {
    let gpu = own();
    let uploader = Uploader::new(&gpu, 64 << 10);
    let before = device(&gpu).submissions.followed();
    // A frame, after which the copies wait for their budget.
    uploader.frame();
    let level = noise(256 * 256 * 4);
    let (done, uploaded) = std::sync::mpsc::channel();
    let texture = uploader.texture(
        "given up",
        &UploadRank::default(),
        (256, 256),
        TextureFormat::Rgba8Unorm,
        &[&level],
        move |result| done.send(result.is_ok()).expect("the test waits"),
    );
    drop(texture.expect("the GPU has memory for it"));
    gpu.wait_idle().expect("the GPU finishes");
    assert_eq!(uploaded.recv(), Ok(true));
    drop(uploader);
    gpu.wait_idle().expect("the GPU finishes");
    assert_eq!(device(&gpu).submissions.followed(), before);
}

/// A program that loads before it draws, or that rests: nothing else submits the copies.
#[test]
fn an_upload_is_submitted_without_a_frame() {
    let gpu = own();
    let before = device(&gpu).memory_in_use();
    let uploader = Uploader::new(&gpu, 64 << 10);
    let level = noise(256 * 256 * 4);
    let (done, uploaded) = std::sync::mpsc::channel();
    let texture = uploader
        .texture(
            "loaded",
            &UploadRank::default(),
            (256, 256),
            TextureFormat::Rgba8Unorm,
            &[&level],
            move |result| done.send(result.is_ok()).expect("the test waits"),
        )
        .expect("the GPU has memory for it");
    assert_eq!(uploaded.recv(), Ok(true));
    // What carried the texels is given back once the GPU has copied them.
    let most = before + texture.bytes() + level.len() as u64 / 2;
    let is_back = || {
        device(&gpu).collect();
        device(&gpu).memory_in_use() < most
    };
    let mut tries = (0..5_000).inspect(|_| std::thread::sleep(Duration::from_millis(1)));
    assert!(tries.any(|_| is_back()), "the copies never ran");
}

/// Threads that load beside one that draws.
#[test]
fn threads_load_textures_beside_a_frame() {
    let gpu = own();
    let format = TextureFormat::Rgba8Unorm;
    std::thread::scope(|scope| {
        for thread in 0..3_u8 {
            let gpu = gpu.clone();
            scope.spawn(move || {
                let reader = Reader::new(&gpu, 1);
                for round in 0..8_u8 {
                    let side = 8 << (round % 6);
                    let color = [thread, round, 9, 255];
                    let level = color.repeat((side * side) as usize);
                    let texture =
                        gpu.create_texture_with_levels("loaded", side, side, format, &[&level]);
                    let texture = texture.expect("the GPU has memory for it");
                    assert!(reader.read(&gpu, &texture, 0, format) == level);
                }
            });
        }
        let frame = target(&gpu, "frame", (64, 64), format);
        for _ in 0..50 {
            let targets = [ColorTarget::cleared(&frame, LinearColor::WHITE)];
            gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
        }
    });
}

/// More bytes than the largest buffer that carries them.
#[test]
fn a_texture_larger_than_its_buffers_arrives_whole() {
    let gpu = own();
    let side = 8192_usize;
    // Each row its own color.
    let level: Vec<u8> = (0..side)
        .flat_map(|row| [row as u8, (row >> 8) as u8, 7, 255].repeat(side))
        .collect();
    let small = [1, 2, 3, 4].repeat(side * side / 4);
    assert!((level.len() + small.len()) as u64 > LARGEST_STAGING);
    let format = TextureFormat::Rgba8Unorm;
    let size = side as u32;
    let texture = gpu
        .create_texture_with_levels("large", size, size, format, &[&level, &small])
        .expect("the GPU has memory for it");
    let reader = Reader::new(&gpu, 2);
    assert!(reader.read(&gpu, &texture, 0, format) == level);
    assert!(reader.read(&gpu, &texture, 1, format) == small);
}

/// What the engine counts of its memory rises with what is made, and falls once it is destroyed.
#[test]
fn the_memory_in_use_is_counted() {
    let gpu = own();
    let in_use = || {
        gpu.wait_idle().expect("the GPU finishes");
        gpu.memory_in_use().expect("counted")
    };
    let before = in_use();
    let format = TextureFormat::Rgba8Unorm;
    let level = vec![1; 256 * 256 * 4];
    let made = (
        gpu.create_texture_with_levels("counted", 256, 256, format, &[&level]),
        target(&gpu, "counted", (512, 512), format),
        storage(&gpu, "counted", &[0.0; 1 << 10]),
    );
    let texture = made.0.as_ref().expect("the GPU has memory for it");
    let least = texture.bytes() + 512 * 512 * 4 + (4 << 10);
    let held = in_use() - before;
    // What the writes carried stays for the next ones.
    assert!((least..least + (2 << 20)).contains(&held), "{held}");
    drop(made);
    assert!(in_use() - before <= 2 << 20);
}
