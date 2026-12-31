//! glTF files, each imported ([`crate::gltf_import`]) into meshes, materials and scenes, the default
//! scene by the file's own ID, and the textures of the images inside it; the image files beside it are
//! asked for in the roles that its materials read them in.

use std::collections::HashMap;
use std::path::PathBuf;

use slime_assets::{
    AssetId, AssetKind, CookedMaterial, CookedMesh, CookedScene, CookedTexture, Manifest,
    ManifestEntry,
};

use super::{Cooking, Importer, images, read_output, write};
use crate::cook::CookError;
use crate::gltf_import::GltfFile;
use crate::ids::texture_id;
use crate::image;
use crate::scan::Source;
use crate::texture::{TextureRole, cook_texture};

/// The version of what the cooker makes of a glTF file: raised whenever the same file would give
/// other meshes, materials or scenes, so that every glTF file is imported again.
const VERSION: u32 = 3;

/// The importer of glTF files.
pub(crate) struct GltfFiles;

impl Importer for GltfFiles {
    fn extensions(&self) -> &'static [&'static str] {
        &["gltf", "glb"]
    }

    fn cook(&self, sources: &[&Source], cooking: &mut Cooking<'_>) -> Result<(), CookError> {
        let image_ids = images::ids(cooking);
        for source in sources {
            let record = cook_file(source, &image_ids, cooking)?;
            for (id, entry) in record.entries.iter() {
                cooking.list(source, id, entry.clone())?;
            }
            for (image, role) in record.requests {
                let roles = cooking.requests.entry(image).or_default();
                if !roles.contains(&role) {
                    roles.push(role);
                }
            }
        }
        Ok(())
    }
}

/// Whether `bytes` are whole, as the reader of `kind`, one of those that a glTF file gives, reads
/// them. A kind that is missing here has its file imported again at every cook.
fn whole(kind: &AssetKind, bytes: &[u8]) -> bool {
    if *kind == AssetKind::MESH {
        CookedMesh::from_bytes(bytes).is_ok()
    } else if *kind == AssetKind::MATERIAL {
        CookedMaterial::from_bytes(bytes).is_ok()
    } else if *kind == AssetKind::SCENE {
        CookedScene::from_bytes(bytes).is_ok()
    } else {
        *kind == AssetKind::TEXTURE && CookedTexture::from_ktx2(bytes).is_ok()
    }
}

/// What importing a glTF file gave: the manifest's entries of its assets, and the image files it
/// asked for in each role.
struct Record {
    entries: Manifest,
    requests: Vec<(AssetId, TextureRole)>,
}

/// The four bytes a record starts with, then its version.
const RECORD_MAGIC: &[u8; 4] = b"SLIR";
const RECORD_VERSION: u32 = 1;

impl Record {
    /// The record's file: its magic and version, the count of requests and each, an image's ID (16
    /// bytes) and a role's tag (1 byte), then the manifest of its entries.
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = RECORD_MAGIC.to_vec();
        bytes.extend_from_slice(&RECORD_VERSION.to_le_bytes());
        bytes.extend_from_slice(&(self.requests.len() as u32).to_le_bytes());
        for (image, role) in &self.requests {
            bytes.extend_from_slice(&image.as_u128().to_le_bytes());
            bytes.push(role.tag());
        }
        bytes.extend_from_slice(&self.entries.to_bytes());
        bytes
    }

    /// The record of a file of [`Record::to_bytes`], or `None` if it is not one: the import is
    /// then made again.
    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let rest = bytes.strip_prefix(RECORD_MAGIC.as_slice())?;
        let (version, rest) = rest.split_first_chunk::<4>()?;
        if u32::from_le_bytes(*version) != RECORD_VERSION {
            return None;
        }
        let (count, mut rest) = rest.split_first_chunk::<4>()?;
        let mut requests = Vec::new();
        for _ in 0..u32::from_le_bytes(*count) {
            let (image, after) = rest.split_first_chunk::<16>()?;
            let (&role, after) = after.split_first()?;
            requests.push((
                AssetId::from_u128(u128::from_le_bytes(*image)),
                TextureRole::from_tag(role)?,
            ));
            rest = after;
        }
        Some(Self {
            entries: Manifest::from_bytes(rest).ok()?,
            requests,
        })
    }
}

/// Imports the glTF file `source`, or reads the record of an import of the same file, buffers and
/// image IDs made before.
fn cook_file(
    source: &Source,
    image_ids: &HashMap<PathBuf, AssetId>,
    cooking: &mut Cooking<'_>,
) -> Result<Record, CookError> {
    let bytes = source.read()?;
    let import_error = |error| CookError::Import {
        path: source.path.clone(),
        source: error,
    };
    let file = GltfFile::open(&source.path, &bytes, cooking.root).map_err(import_error)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"gltf");
    hasher.update(&VERSION.to_le_bytes());
    hasher.update(&images::VERSION.to_le_bytes());
    hasher.update(&source.id.as_u128().to_le_bytes());
    for part in std::iter::once(bytes.as_slice()).chain(file.buffers().iter().map(Vec::as_slice)) {
        hasher.update(&(part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    for image in file.image_files() {
        let id = image_ids.get(&image).map_or(0, |id| id.as_u128());
        hasher.update(&id.to_le_bytes());
    }
    let key = hasher.finalize();
    let record_path = cooking.output.join(format!("{}.import", key.to_hex()));
    if let Some(record) = read_output(&record_path, None)
        .and_then(|bytes| Record::from_bytes(&bytes))
        .filter(|record| {
            record.entries.iter().all(|(_, entry)| {
                read_output(&cooking.output.join(&entry.file), Some(entry.size))
                    .is_some_and(|bytes| whole(&entry.kind, &bytes))
            })
        })
    {
        cooking
            .result
            .reused
            .extend(record.entries.iter().map(|(id, _)| id));
        return Ok(record);
    }

    let imported = file.import(source.id, image_ids).map_err(import_error)?;
    for warning in &imported.warnings {
        cooking.warn(source, None, warning);
    }
    let path = cooking.relative(&source.path);
    let mut record = Record {
        entries: Manifest::new(),
        requests: imported.external.clone(),
    };
    // Each asset's file is named by the import's hash and the asset's ID.
    let mut add = |id: AssetId,
                   kind: AssetKind,
                   extension: &str,
                   bytes: &[u8],
                   needs: Vec<AssetId>|
     -> Result<(), CookError> {
        let mut hasher = blake3::Hasher::new();
        hasher.update(key.as_bytes());
        hasher.update(&id.as_u128().to_le_bytes());
        let name = format!("{}.{extension}", hasher.finalize().to_hex());
        write(&cooking.output.join(&name), bytes)?;
        cooking.result.cooked.push(id);
        record.entries.insert(
            id,
            ManifestEntry {
                kind,
                file: name,
                size: bytes.len() as u64,
                needs,
                source: path.clone(),
            },
        );
        Ok(())
    };
    for image in &imported.embedded {
        let decoded =
            image::decode(image.kind, &image.bytes).map_err(|error| CookError::Image {
                path: source.path.join(&image.name),
                source: error,
            })?;
        for &role in &image.roles {
            let texture = cook_texture(&decoded, role).to_ktx2();
            add(
                texture_id(image.id, role),
                AssetKind::TEXTURE,
                images::COOKED_EXTENSION,
                &texture,
                Vec::new(),
            )?;
        }
    }
    for (id, material) in &imported.materials {
        add(
            *id,
            AssetKind::MATERIAL,
            "material",
            &material.to_bytes(),
            material.needs(),
        )?;
    }
    for (id, mesh) in &imported.meshes {
        add(
            *id,
            AssetKind::MESH,
            "mesh",
            &mesh.to_bytes(),
            vec![mesh.material],
        )?;
    }
    for (id, scene) in &imported.scenes {
        add(
            *id,
            AssetKind::SCENE,
            "scene",
            &scene.to_bytes(),
            scene.needs(),
        )?;
    }
    // Written last: its presence means that every file it lists was written.
    write(&record_path, &record.to_bytes())?;
    Ok(record)
}
