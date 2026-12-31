//! What the readers of cooked data are tried on, by the tests of damaged files and by the fuzz
//! targets of `fuzz/`, which include it with `#[path]`: for each reader, the valid files that it
//! starts from, and a function that gives it any bytes, checks what it read, and tells whether it
//! accepted them.

use slime_assets::{
    AssetId, AssetKind, CookedMaterial, CookedMesh, CookedTexture, Manifest, ManifestEntry,
    MaterialTexture, TextureEncoding, TextureFilter, TextureSampler, TextureWrap,
};

/// Whether `read` accepts `bytes`. What it reads, `write` writes and `read` reads again, the same:
/// nothing that the reader let through is lost or refused later. They are compared as texts, in which
/// a number that is not one is equal to itself.
fn read_back<T: std::fmt::Debug, E: std::fmt::Display>(
    bytes: &[u8],
    read: impl Fn(&[u8]) -> Result<T, E>,
    write: impl Fn(&T) -> Vec<u8>,
) -> bool {
    let Ok(value) = read(bytes) else {
        return false;
    };
    let again =
        read(&write(&value)).unwrap_or_else(|error| panic!("refused once written: {error}"));
    assert_eq!(format!("{again:?}"), format!("{value:?}"), "once written");
    true
}

/// A texture of `encoding`, `width` × `height`, every level down to one texel filled with its
/// index.
pub fn a_texture(encoding: TextureEncoding, width: u32, height: u32) -> CookedTexture {
    let count = (u32::BITS - width.max(height).leading_zeros()) as usize;
    let levels = (0..count)
        .map(|index| {
            let (w, h) = ((width >> index).max(1), (height >> index).max(1));
            vec![index as u8 + 1; encoding.level_size(w, h)]
        })
        .collect();
    CookedTexture {
        width,
        height,
        encoding,
        levels,
    }
}

pub fn textures() -> Vec<Vec<u8>> {
    vec![
        a_texture(TextureEncoding::Rgba8Srgb, 5, 3).to_ktx2(),
        a_texture(TextureEncoding::Bc7, 8, 4).to_ktx2(),
    ]
}

pub fn texture(bytes: &[u8]) -> bool {
    read_back(bytes, CookedTexture::from_ktx2, CookedTexture::to_ktx2)
}

pub fn meshes() -> Vec<Vec<u8>> {
    let mesh = CookedMesh {
        name: "square".to_owned(),
        material: AssetId::from_u128(2),
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        tangents: vec![[1.0, 0.0, 0.0, 1.0]; 3],
        indices: vec![0, 1, 2],
        bounds: [[0.0; 3], [1.0, 1.0, 0.0]],
    };
    vec![mesh.to_bytes()]
}

pub fn mesh(bytes: &[u8]) -> bool {
    read_back(bytes, CookedMesh::from_bytes, CookedMesh::to_bytes)
}

pub fn materials() -> Vec<Vec<u8>> {
    let sampler = TextureSampler {
        mag_filter: TextureFilter::Linear,
        min_filter: TextureFilter::Nearest,
        wrap_u: TextureWrap::Repeat,
        wrap_v: TextureWrap::ClampToEdge,
    };
    let material = CookedMaterial {
        name: "bark".to_owned(),
        base_color_texture: Some(MaterialTexture {
            texture: AssetId::from_u128(3),
            sampler,
        }),
        alpha_cutoff: Some(0.5),
        ..CookedMaterial::default()
    };
    vec![material.to_bytes()]
}

pub fn material(bytes: &[u8]) -> bool {
    read_back(bytes, CookedMaterial::from_bytes, CookedMaterial::to_bytes)
}

pub fn manifests() -> Vec<Vec<u8>> {
    let mut manifest = Manifest::new();
    for (id, kind) in [(1, AssetKind::MESH), (2, AssetKind::named("a_game::sound"))] {
        manifest.insert(
            AssetId::from_u128(id),
            ManifestEntry {
                kind,
                file: format!("{id}.mesh"),
                size: 160,
                needs: vec![AssetId::from_u128(id + 1)],
                source: "ruin.gltf".to_owned(),
            },
        );
    }
    vec![manifest.to_bytes()]
}

pub fn manifest(bytes: &[u8]) -> bool {
    read_back(bytes, Manifest::from_bytes, Manifest::to_bytes)
}
