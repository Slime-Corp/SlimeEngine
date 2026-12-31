//! What the readers of sources are tried on, by the tests of damaged files and by the fuzz targets of
//! `fuzz/`, which include it with `#[path]`: for each reader, the valid files that it starts from,
//! and a function that gives it any bytes, checks what it read, and tells whether it accepted them.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

use slime_assets::{AssetId, CookedMaterial, CookedMesh, CookedScene, CookedTexture};
use slime_cook::gltf_import::GltfFile;
use slime_cook::image::{self, Image, ImageKind};
use slime_cook::metadata;
use slime_cook::texture::{TextureRole, cook_texture};

/// A PNG image of `width` × `height` texels of red, green, blue and alpha.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().expect("the PNG header is written");
    let texels: Vec<u8> = (0..width * height * 4).map(|index| index as u8).collect();
    writer
        .write_image_data(&texels)
        .expect("the PNG image is written");
    writer.finish().expect("the PNG image is finished");
    bytes
}

pub fn metadata_files() -> Vec<Vec<u8>> {
    let id = AssetId::from_u128(0x6f1c_2b3a_0d4e_4f5a_8b6c_7d8e_9f0a_1b2c);
    vec![metadata::write(id).into_bytes()]
}

/// A metadata file, whose ID is written and read again.
pub fn metadata_file(bytes: &[u8]) -> bool {
    let Ok(id) = metadata::read(&String::from_utf8_lossy(bytes)) else {
        return false;
    };
    assert_eq!(metadata::read(&metadata::write(id)).ok(), Some(id));
    true
}

pub fn pngs() -> Vec<Vec<u8>> {
    vec![png(6, 5)]
}

pub fn jpegs() -> Vec<Vec<u8>> {
    vec![
        include_bytes!("../fixtures/blue.jpg").to_vec(),
        include_bytes!("../fixtures/stripes-cmyk.jpg").to_vec(),
    ]
}

pub fn png_image(bytes: &[u8]) -> bool {
    decoded(ImageKind::Png, bytes)
}

pub fn jpeg_image(bytes: &[u8]) -> bool {
    decoded(ImageKind::Jpeg, bytes)
}

fn decoded(kind: ImageKind, bytes: &[u8]) -> bool {
    let Ok(image) = image::decode(kind, bytes) else {
        return false;
    };
    let texels = image.width as usize * image.height as usize;
    assert_eq!(image.rgba.len(), texels * 4);
    let roles = [TextureRole::Color, TextureRole::Data, TextureRole::Normal];
    cooked(&image, roles[bytes.len() % roles.len()]);
    true
}

/// Cooks `image` into a texture that a game reads, unless it is large: compressing it takes longer
/// than all the rest, and its texels change nothing to what its size does.
fn cooked(image: &Image, role: TextureRole) {
    if image.width.max(image.height) <= 64 {
        CookedTexture::from_ktx2(&cook_texture(image, role).to_ktx2()).expect("read by a game");
    }
}

/// A GLB file as Blender exports them, of all that the importer reads.
pub fn glbs() -> Vec<Vec<u8>> {
    // A textured triangle with normals, texture coordinates and indices, a material that reads an
    // embedded image, a node with a spot light and a typed property under another node, as Blender
    // exports them.
    let image = png(4, 4);
    let mut bin = Vec::new();
    let floats =
        |values: &[f32]| -> Vec<u8> { values.iter().flat_map(|v| v.to_le_bytes()).collect() };
    let mut views = Vec::new();
    for part in [
        floats(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
        floats(&[0.0, 0.0, 1.0].repeat(3)),
        floats(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0]),
        [0u16, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect(),
        image,
    ] {
        views.push((bin.len(), part.len()));
        bin.extend_from_slice(&part);
        bin.resize(bin.len().next_multiple_of(4), 0);
    }
    let view = |index: usize| {
        format!(
            r#"{{ "buffer": 0, "byteOffset": {}, "byteLength": {} }}"#,
            views[index].0, views[index].1
        )
    };
    let json = format!(
        r#"{{
            "asset": {{ "version": "2.0" }},
            "extensionsUsed": ["KHR_lights_punctual"],
            "extensions": {{ "KHR_lights_punctual": {{ "lights": [
                {{ "type": "spot", "intensity": 40, "range": 8,
                   "spot": {{ "innerConeAngle": 0.2, "outerConeAngle": 0.5 }} }}
            ] }} }},
            "buffers": [{{ "byteLength": {} }}],
            "bufferViews": [{}, {}, {}, {}, {}],
            "accessors": [
                {{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
                   "min": [0, 0, 0], "max": [1, 1, 0] }},
                {{ "bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC3" }},
                {{ "bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC2" }},
                {{ "bufferView": 3, "componentType": 5123, "count": 3, "type": "SCALAR" }}
            ],
            "images": [{{ "bufferView": 4, "mimeType": "image/png", "name": "bark" }}],
            "textures": [{{ "source": 0 }}],
            "materials": [{{ "name": "bark",
                "pbrMetallicRoughness": {{ "baseColorTexture": {{ "index": 0 }} }} }}],
            "meshes": [{{ "name": "leaf", "primitives": [{{
                "attributes": {{ "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 }},
                "indices": 3, "material": 0 }}] }}],
            "nodes": [
                {{ "name": "tree", "mesh": 0, "children": [1],
                   "extras": {{ "height": 2.5, "slime:Name": "\"tree\"" }} }},
                {{ "name": "lantern", "translation": [0, 2, 0],
                   "extensions": {{ "KHR_lights_punctual": {{ "light": 0 }} }} }}
            ],
            "scenes": [{{ "nodes": [0] }}],
            "scene": 0
        }}"#,
        bin.len(),
        view(0),
        view(1),
        view(2),
        view(3),
        view(4),
    );
    let glb = gltf::Glb {
        header: gltf::binary::Header {
            magic: *b"glTF",
            version: 2,
            // `to_vec` computes it.
            length: 0,
        },
        json: Cow::Owned(json.into_bytes()),
        bin: Some(Cow::Borrowed(&bin)),
    }
    .to_vec()
    .expect("the GLB file is written");
    vec![glb]
}

/// A glTF file, what the cooker makes of it: its import, its images decoded and cooked, and every
/// asset encoded, which a game reads.
pub fn glb(bytes: &[u8]) -> bool {
    // Beside no other file: none is there to read.
    let nowhere = Path::new("/nowhere");
    let Ok(file) = GltfFile::open(&nowhere.join("tree.glb"), bytes, nowhere) else {
        return false;
    };
    let Ok(imported) = file.import(AssetId::from_u128(9), &HashMap::new()) else {
        return false;
    };
    for embedded in &imported.embedded {
        if let Ok(image) = image::decode(embedded.kind, &embedded.bytes) {
            for &role in &embedded.roles {
                cooked(&image, role);
            }
        }
    }
    for (_, mesh) in &imported.meshes {
        CookedMesh::from_bytes(&mesh.to_bytes()).expect("a mesh cooked is read by a game");
    }
    for (_, material) in &imported.materials {
        CookedMaterial::from_bytes(&material.to_bytes()).expect("so is a material");
    }
    for (_, scene) in &imported.scenes {
        CookedScene::from_bytes(&scene.to_bytes()).expect("so is a scene");
    }
    true
}
