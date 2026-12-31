//! What the engine writes itself for its assets, beside the libraries whose place it took and what judges their formats: KTX2 files byte for
//! byte with the crate `ktx2`'s and through Khronos's validator, `ktx validate`, the IDs of assets with the crate `uuid`'s, and the
//! tangents of meshes with those of MikkTSpace's code in C and of the crate `bevy_mikktspace`.
//!
//! It takes the folder of MikkTSpace's code, then folders of cooked data, or files of textures, to judge too: a zone's.

#[path = "../../tests/drawn/mod.rs"]
mod drawn;
mod tangents;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ktx2::dfd;
use slime_assets::{AssetId, CookedTexture, TextureEncoding};
use slime_cook::ids::{SubAssetKind, default_material_id, sub_asset_ids, texture_id};
use slime_cook::texture::TextureRole;

/// How many files are validated at once: the validator is a program started for each.
const VALIDATORS: usize = 4;

fn main() -> Result<(), Box<dyn Error>> {
    let mut given = std::env::args_os().skip(1).map(PathBuf::from);
    let mikktspace = given.next().ok_or("give the folder of mikktspace.c")?;
    let given: Vec<PathBuf> = given.collect();

    let ids = compare_ids();
    println!("{ids} IDs are those of uuid");

    let folder = std::env::temp_dir().join(format!("slime-cook-reference-{}", std::process::id()));
    fs::create_dir(&folder)?;
    let judged = tangents::judge(&mikktspace, &folder, &given)
        .and_then(|tangents| Ok((tangents, judge_textures(&folder, given)?)));
    fs::remove_dir_all(&folder)?;
    let (tangents, (written, validated)) = judged?;
    println!(
        "{} drawn meshes and {} cooked ones, {} corners, have the tangents of mikktspace.c, and of bevy_mikktspace but where a triangle has no surface",
        tangents.drawn, tangents.cooked, tangents.corners
    );
    let [ours, theirs] = tangents.times;
    println!("the cooked ones take {ours:.1?}, and {theirs:.1?} by bevy_mikktspace");
    println!("{written} textures are written as ktx2 writes them");
    println!("{validated} files pass Khronos's validator, without a warning");
    Ok(())
}

/// Compares the textures' files with ktx2's, then has them and the `given` files validated. Gives how many of each.
fn judge_textures(folder: &Path, given: Vec<PathBuf>) -> Result<(usize, usize), Box<dyn Error>> {
    let mut files = Vec::new();
    for texture in textures() {
        let file = texture.to_ktx2();
        let (width, height, levels) = (texture.width, texture.height, texture.levels.len());
        let name = format!("{:?}-{width}x{height}-{levels}.ktx2", texture.encoding);
        if file != with_ktx2(&texture) {
            return Err(format!("{name} is not what ktx2 writes").into());
        }
        let path = folder.join(name);
        fs::write(&path, file)?;
        files.push(path);
    }
    let written = files.len();
    for path in given {
        let before = files.len();
        if path.is_dir() {
            for entry in fs::read_dir(&path)? {
                let file = entry?.path();
                if file
                    .extension()
                    .is_some_and(|extension| extension == "ktx2")
                {
                    files.push(file);
                }
            }
        } else if path.is_file() {
            files.push(path.clone());
        }
        if files.len() == before {
            return Err(format!("{} holds no KTX2 file", path.display()).into());
        }
    }
    std::thread::scope(|scope| {
        let validators: Vec<_> = files
            .chunks(files.len().div_ceil(VALIDATORS))
            .map(|files| scope.spawn(|| files.iter().try_for_each(|file| validate(file))))
            .collect();
        validators
            .into_iter()
            .try_for_each(|validator| validator.join().expect("a validator does not panic"))
    })?;
    Ok((written, files.len()))
}

/// Refuses the file `file` if Khronos's validator finds an error or a warning in it.
fn validate(file: &Path) -> Result<(), String> {
    let output = Command::new("ktx")
        .args(["validate", "--warnings-as-errors"])
        .arg(file)
        .output()
        .map_err(|error| format!("`ktx`, of Khronos's KTX-Software, does not start: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let report = String::from_utf8_lossy(&output.stdout);
    let error = String::from_utf8_lossy(&output.stderr);
    Err(format!("{} is refused:\n{report}{error}", file.display()))
}

/// Textures of every encoding, of sizes that leave levels off the multiples of a block, with every count of levels that each may have.
fn textures() -> Vec<CookedTexture> {
    let mut textures = Vec::new();
    for (encoding, sides) in [
        (TextureEncoding::Bc7Srgb, [4, 8, 12, 100]),
        (TextureEncoding::Bc7, [4, 8, 12, 100]),
        (TextureEncoding::Bc5, [4, 8, 12, 100]),
        (TextureEncoding::Rgba8Srgb, [1, 2, 3, 17]),
        (TextureEncoding::Rgba8, [1, 2, 3, 17]),
    ] {
        for (width, height) in sides.iter().flat_map(|&w: &u32| sides.map(|h| (w, h))) {
            for levels in 1..=width.max(height).ilog2() + 1 {
                textures.push(CookedTexture {
                    width,
                    height,
                    encoding,
                    levels: (0..levels)
                        .map(|level| {
                            let size = encoding
                                .level_size((width >> level).max(1), (height >> level).max(1));
                            (0..size)
                                .map(|byte| (byte as u32 * 31 + level) as u8)
                                .collect()
                        })
                        .collect(),
                });
            }
        }
    }
    textures
}

/// The texture's file with the crate `ktx2`, as `CookedTexture::to_ktx2` made it until the engine wrote its own.
fn with_ktx2(texture: &CookedTexture) -> Vec<u8> {
    let format = match texture.encoding {
        TextureEncoding::Bc7Srgb => ktx2::Format::BC7_SRGB_BLOCK,
        TextureEncoding::Bc7 => ktx2::Format::BC7_UNORM_BLOCK,
        TextureEncoding::Bc5 => ktx2::Format::BC5_UNORM_BLOCK,
        TextureEncoding::Rgba8Srgb => ktx2::Format::R8G8B8A8_SRGB,
        TextureEncoding::Rgba8 => ktx2::Format::R8G8B8A8_UNORM,
    };
    let (basic, type_size) =
        dfd::Basic::from_format(format).expect("ktx2 describes every encoding");
    let block = dfd::Block::Basic(basic).to_vec();
    let level_count = texture.levels.len();
    let dfd_offset = ktx2::Header::LENGTH + level_count * ktx2::LevelIndex::LENGTH;
    let dfd_length = 4 + block.len();
    let alignment = if texture.encoding.is_block_compressed() {
        16
    } else {
        4
    };
    let mut offset = dfd_offset + dfd_length;
    let mut placed = vec![0; level_count];
    for index in (0..level_count).rev() {
        offset = offset.next_multiple_of(alignment);
        placed[index] = offset;
        offset += texture.levels[index].len();
    }
    let header = ktx2::Header {
        format: Some(format),
        type_size,
        pixel_width: texture.width,
        pixel_height: texture.height,
        pixel_depth: 0,
        layer_count: 0,
        face_count: 1,
        level_count: level_count as u32,
        supercompression_scheme: None,
        index: ktx2::Index {
            dfd_byte_offset: dfd_offset as u32,
            dfd_byte_length: dfd_length as u32,
            kvd_byte_offset: 0,
            kvd_byte_length: 0,
            sgd_byte_offset: 0,
            sgd_byte_length: 0,
        },
    };
    let mut file = header.as_bytes().to_vec();
    for (level, &start) in texture.levels.iter().zip(&placed) {
        let entry = ktx2::LevelIndex {
            byte_offset: start as u64,
            byte_length: level.len() as u64,
            uncompressed_byte_length: level.len() as u64,
        };
        file.extend_from_slice(&entry.as_bytes());
    }
    file.extend_from_slice(&(dfd_length as u32).to_le_bytes());
    file.extend_from_slice(&block);
    for index in (0..level_count).rev() {
        file.resize(placed[index], 0);
        file.extend_from_slice(&texture.levels[index]);
    }
    file
}

/// Compares the IDs derived for what files hold with those that the crate `uuid` makes of the same hash. Gives how many.
///
/// # Panics
///
/// If one differs: every reference to that asset would break.
fn compare_ids() -> usize {
    let mut compared = 0;
    let mut same = |id: AssetId, file: AssetId, kind: u8, tag: u8, payload: &[u8]| {
        assert_eq!(
            id,
            with_uuid(file, kind, tag, payload),
            "{file}, {kind}, {tag}, {payload:?}"
        );
        compared += 1;
    };
    let names: Vec<String> = (0..1000).map(|index| format!("name {index}")).collect();
    let names: Vec<Option<&str>> = names.iter().map(|name| Some(name.as_str())).collect();
    for file in [0, 1, 0x6f1c2b3a_0d4e_4f5a_8b6c_7d8e9f0a1b2c, u128::MAX].map(AssetId::from_u128) {
        for (kind, byte) in [
            (SubAssetKind::Mesh, 1),
            (SubAssetKind::Material, 2),
            (SubAssetKind::Scene, 3),
            (SubAssetKind::Image, 4),
        ] {
            for (name, id) in names.iter().zip(sub_asset_ids(file, kind, &names)) {
                same(id.id, file, byte, 0, name.expect("named").as_bytes());
            }
            for (index, id) in sub_asset_ids(file, kind, &[None; 100]).iter().enumerate() {
                same(id.id, file, byte, 1, &(index as u64).to_le_bytes());
            }
        }
        same(default_material_id(file), file, 2, 2, &[]);
        assert_eq!(texture_id(file, TextureRole::Color), file);
        same(texture_id(file, TextureRole::Data), file, 5, 2, &[]);
        same(texture_id(file, TextureRole::Normal), file, 5, 3, &[]);
    }
    compared
}

/// The ID that `slime_cook::ids` derives, with the crate `uuid`, as it was until the engine made its own.
fn with_uuid(base: AssetId, kind: u8, tag: u8, payload: &[u8]) -> AssetId {
    let mut material = base.as_u128().to_be_bytes().to_vec();
    material.extend_from_slice(&[kind, tag]);
    material.extend_from_slice(payload);
    let key = blake3::derive_key(
        "SlimeEngine 2026-10-15 the ID of an asset inside a source file",
        &material,
    );
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&key[..16]);
    AssetId::from_u128(uuid::Uuid::new_v8(bytes).as_u128())
}
