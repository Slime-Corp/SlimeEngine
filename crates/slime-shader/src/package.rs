//! The package of a compiled shader, and its bytes.
//!
//! The bytes are, in order, every number in little-endian and every list or text after its length
//! in 4 bytes: `SLIMESHD`, the version in 4 bytes, the source's hash, the WGSL, the entry points,
//! then the code's kind in a byte and each entry point's code. Nothing is fixed before 1.0: a
//! package of another version is refused, and compiled again.

use crate::interface::{
    EntryPoint, Interpolation, NumberKind, Resource, ResourceType, Stage, ValueType, Variable,
};

const MAGIC: &[u8; 8] = b"SLIMESHD";
const VERSION: u32 = 1;

/// A shader compiled ahead for one system: its code, and what it asks of a pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderPackage {
    /// The BLAKE3 hash of its source, which names the source once the package no longer carries it.
    pub source_hash: [u8; 32],
    /// Its source, which wgpu compiles as long as the engine draws through it.
    pub wgsl: String,
    /// Its entry points, by their order in the source.
    pub entry_points: Vec<EntryPoint>,
    /// Their code.
    pub code: Code,
}

/// The code of a package: that of each of its entry points, in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Code {
    /// None: a shader read while a program runs, which wgpu compiles from its source.
    None,
    /// SPIR-V, which Vulkan reads: a module of its own for each entry point, which keeps its name.
    SpirV(Vec<Vec<u32>>),
    /// DXIL, which Direct3D 12 reads: a signed container for each entry point.
    Dxil(Vec<Vec<u8>>),
}

/// Why bytes are not a package that this program reads.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PackageError {
    /// They do not begin as a package does.
    #[error("not a compiled shader")]
    NotAPackage,
    /// They are a package of another version of the format.
    #[error("a compiled shader of version {found}, where this program reads version {VERSION}")]
    Version {
        /// The version that they give.
        found: u32,
    },
    /// They are damaged.
    #[error("a damaged compiled shader: {what}, at byte {at}")]
    Damaged {
        /// What is wrong.
        what: &'static str,
        /// Where.
        at: usize,
    },
}

impl ShaderPackage {
    /// Its bytes, which [`ShaderPackage::read`] reads back.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(MAGIC);
        number(&mut bytes, VERSION);
        bytes.extend_from_slice(&self.source_hash);
        block(&mut bytes, self.wgsl.as_bytes());
        length(&mut bytes, self.entry_points.len());
        for entry_point in &self.entry_points {
            write_entry_point(&mut bytes, entry_point);
        }
        match &self.code {
            Code::None => bytes.push(0),
            Code::SpirV(modules) => {
                bytes.push(1);
                for module in modules {
                    length(&mut bytes, module.len());
                    for &word in module {
                        number(&mut bytes, word);
                    }
                }
            }
            Code::Dxil(containers) => {
                bytes.push(2);
                for container in containers {
                    block(&mut bytes, container);
                }
            }
        }
        bytes
    }

    /// Reads a package. It takes no more memory than a small multiple of `bytes`.
    ///
    /// # Errors
    ///
    /// Why `bytes` are not a package of this version, whole.
    pub fn read(bytes: &[u8]) -> Result<Self, PackageError> {
        let mut reader = Reader { bytes, at: 0 };
        if reader.take(MAGIC.len()).ok() != Some(MAGIC.as_slice()) {
            return Err(PackageError::NotAPackage);
        }
        let version = reader.number()?;
        if version != VERSION {
            return Err(PackageError::Version { found: version });
        }
        let source_hash = reader.array()?;
        let wgsl = reader.text()?;
        let entry_points = reader.list(Reader::entry_point)?;
        let code = match reader.byte()? {
            0 => Code::None,
            1 => Code::SpirV(
                entry_points
                    .iter()
                    .map(|_| reader.list(Reader::number))
                    .collect::<Result<_, _>>()?,
            ),
            2 => Code::Dxil(
                entry_points
                    .iter()
                    .map(|_| reader.block().map(<[u8]>::to_vec))
                    .collect::<Result<_, _>>()?,
            ),
            _ => return Err(reader.damaged("a kind of code that does not exist")),
        };
        if reader.at != bytes.len() {
            return Err(reader.damaged("bytes after its end"));
        }
        Ok(Self {
            source_hash,
            wgsl,
            entry_points,
            code,
        })
    }
}

fn number(bytes: &mut Vec<u8>, number: u32) {
    bytes.extend_from_slice(&number.to_le_bytes());
}

fn length(bytes: &mut Vec<u8>, length: usize) {
    number(
        bytes,
        u32::try_from(length).expect("a shader is far smaller than 4 GiB"),
    );
}

fn block(bytes: &mut Vec<u8>, block: &[u8]) {
    length(bytes, block.len());
    bytes.extend_from_slice(block);
}

fn write_entry_point(bytes: &mut Vec<u8>, entry_point: &EntryPoint) {
    block(bytes, entry_point.name.as_bytes());
    bytes.push(match entry_point.stage {
        Stage::Vertex => 0,
        Stage::Fragment => 1,
    });
    length(bytes, entry_point.resources.len());
    for resource in &entry_point.resources {
        number(bytes, resource.group);
        number(bytes, resource.binding);
        block(bytes, resource.name.as_bytes());
        let (kind, size) = match resource.ty {
            ResourceType::UniformBuffer { size } => (0, size),
            ResourceType::StorageBuffer { size } => (1, size),
            ResourceType::Texture => (2, 0),
            ResourceType::MultisampledTexture => (3, 0),
            ResourceType::CubeTexture => (4, 0),
            ResourceType::DepthTexture => (5, 0),
            ResourceType::MultisampledDepthTexture => (6, 0),
            ResourceType::Sampler => (7, 0),
            ResourceType::ComparisonSampler => (8, 0),
        };
        bytes.push(kind);
        bytes.extend_from_slice(&size.to_le_bytes());
    }
    for variables in [&entry_point.inputs, &entry_point.outputs] {
        length(bytes, variables.len());
        for variable in variables {
            number(bytes, variable.location);
            bytes.push(match variable.ty.kind {
                NumberKind::Float => 0,
                NumberKind::Signed => 1,
                NumberKind::Unsigned => 2,
            });
            bytes.push(variable.ty.components);
            bytes.push(match variable.interpolation {
                Interpolation::Perspective => 0,
                Interpolation::PerspectiveCentroid => 1,
                Interpolation::PerspectiveSample => 2,
                Interpolation::Linear => 3,
                Interpolation::LinearCentroid => 4,
                Interpolation::LinearSample => 5,
                Interpolation::Flat => 6,
                Interpolation::FlatEither => 7,
                Interpolation::None => 8,
            });
        }
    }
    number(bytes, entry_point.counted_builtins);
    bytes.push(u8::from(entry_point.reads_position));
    bytes.push(u8::from(entry_point.writes_depth));
}

/// Reads the bytes of a package in order.
struct Reader<'b> {
    bytes: &'b [u8],
    at: usize,
}

impl<'b> Reader<'b> {
    fn damaged(&self, what: &'static str) -> PackageError {
        PackageError::Damaged { what, at: self.at }
    }

    fn take(&mut self, length: usize) -> Result<&'b [u8], PackageError> {
        let taken = self
            .bytes
            .get(self.at..)
            .and_then(|rest| rest.get(..length))
            .ok_or_else(|| self.damaged("cut short"))?;
        self.at += length;
        Ok(taken)
    }

    fn array<const LENGTH: usize>(&mut self) -> Result<[u8; LENGTH], PackageError> {
        let taken = self.take(LENGTH)?;
        Ok(taken.try_into().expect("as many bytes as were asked for"))
    }

    fn byte(&mut self) -> Result<u8, PackageError> {
        let [byte] = self.array()?;
        Ok(byte)
    }

    fn number(&mut self) -> Result<u32, PackageError> {
        self.array().map(u32::from_le_bytes)
    }

    fn flag(&mut self) -> Result<bool, PackageError> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(self.damaged("neither true nor false")),
        }
    }

    fn block(&mut self) -> Result<&'b [u8], PackageError> {
        let length = self.number()?;
        self.take(length as usize)
    }

    fn text(&mut self) -> Result<String, PackageError> {
        let block = self.block()?;
        match str::from_utf8(block) {
            Ok(text) => Ok(text.to_owned()),
            Err(_) => Err(self.damaged("a text that is not UTF-8")),
        }
    }

    /// A list, whose items are read one after the other: the length that the bytes give reserves
    /// nothing, since each item takes a byte at least and the bytes end.
    fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, PackageError>,
    ) -> Result<Vec<T>, PackageError> {
        let length = self.number()?;
        let mut items = Vec::new();
        for _ in 0..length {
            items.push(item(self)?);
        }
        Ok(items)
    }

    fn entry_point(&mut self) -> Result<EntryPoint, PackageError> {
        Ok(EntryPoint {
            name: self.text()?,
            stage: match self.byte()? {
                0 => Stage::Vertex,
                1 => Stage::Fragment,
                _ => return Err(self.damaged("a stage that does not exist")),
            },
            resources: self.list(Self::resource)?,
            inputs: self.list(Self::variable)?,
            outputs: self.list(Self::variable)?,
            counted_builtins: self.number()?,
            reads_position: self.flag()?,
            writes_depth: self.flag()?,
        })
    }

    fn resource(&mut self) -> Result<Resource, PackageError> {
        let (group, binding, name) = (self.number()?, self.number()?, self.text()?);
        let kind = self.byte()?;
        let size = self.array().map(u64::from_le_bytes)?;
        let ty = match kind {
            0 => ResourceType::UniformBuffer { size },
            1 => ResourceType::StorageBuffer { size },
            2 => ResourceType::Texture,
            3 => ResourceType::MultisampledTexture,
            4 => ResourceType::CubeTexture,
            5 => ResourceType::DepthTexture,
            6 => ResourceType::MultisampledDepthTexture,
            7 => ResourceType::Sampler,
            8 => ResourceType::ComparisonSampler,
            _ => return Err(self.damaged("a resource of no kind")),
        };
        Ok(Resource {
            group,
            binding,
            name,
            ty,
        })
    }

    fn variable(&mut self) -> Result<Variable, PackageError> {
        let location = self.number()?;
        let kind = match self.byte()? {
            0 => NumberKind::Float,
            1 => NumberKind::Signed,
            2 => NumberKind::Unsigned,
            _ => return Err(self.damaged("numbers of no kind")),
        };
        let components = self.byte()?;
        if !(1..=4).contains(&components) {
            return Err(self.damaged("a vector of no number, or of more than 4"));
        }
        let interpolation = match self.byte()? {
            0 => Interpolation::Perspective,
            1 => Interpolation::PerspectiveCentroid,
            2 => Interpolation::PerspectiveSample,
            3 => Interpolation::Linear,
            4 => Interpolation::LinearCentroid,
            5 => Interpolation::LinearSample,
            6 => Interpolation::Flat,
            7 => Interpolation::FlatEither,
            8 => Interpolation::None,
            _ => return Err(self.damaged("an interpolation that does not exist")),
        };
        Ok(Variable {
            location,
            ty: ValueType { kind, components },
            interpolation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESOURCES: [ResourceType; 9] = [
        ResourceType::UniformBuffer { size: 208 },
        ResourceType::StorageBuffer { size: u64::MAX },
        ResourceType::Texture,
        ResourceType::MultisampledTexture,
        ResourceType::CubeTexture,
        ResourceType::DepthTexture,
        ResourceType::MultisampledDepthTexture,
        ResourceType::Sampler,
        ResourceType::ComparisonSampler,
    ];
    const INTERPOLATIONS: [Interpolation; 9] = [
        Interpolation::Perspective,
        Interpolation::PerspectiveCentroid,
        Interpolation::PerspectiveSample,
        Interpolation::Linear,
        Interpolation::LinearCentroid,
        Interpolation::LinearSample,
        Interpolation::Flat,
        Interpolation::FlatEither,
        Interpolation::None,
    ];

    /// A package that holds each value that the format can.
    fn package(code: Code) -> ShaderPackage {
        let kinds = [NumberKind::Float, NumberKind::Signed, NumberKind::Unsigned];
        let variables: Vec<Variable> = INTERPOLATIONS
            .iter()
            .zip(kinds.iter().cycle())
            .zip(0..)
            .map(|((&interpolation, &kind), location)| Variable {
                location,
                ty: ValueType {
                    kind,
                    components: location as u8 % 4 + 1,
                },
                interpolation,
            })
            .collect();
        let resources = RESOURCES
            .iter()
            .zip(0..)
            .map(|(&ty, binding)| Resource {
                group: binding % 4,
                binding,
                name: format!("resource é {binding}"),
                ty,
            })
            .collect();
        ShaderPackage {
            source_hash: std::array::from_fn(|index| index as u8),
            wgsl: "// The source.\n".to_owned(),
            entry_points: vec![
                EntryPoint {
                    name: "vs_main".to_owned(),
                    stage: Stage::Vertex,
                    resources,
                    inputs: Vec::new(),
                    outputs: variables.clone(),
                    counted_builtins: 0,
                    reads_position: false,
                    writes_depth: false,
                },
                EntryPoint {
                    name: "fs_main".to_owned(),
                    stage: Stage::Fragment,
                    resources: Vec::new(),
                    inputs: variables,
                    outputs: Vec::new(),
                    counted_builtins: 2,
                    reads_position: true,
                    writes_depth: true,
                },
            ],
            code,
        }
    }

    fn packages() -> [ShaderPackage; 3] {
        [
            package(Code::None),
            package(Code::SpirV(vec![vec![0x0723_0203, 1, 2], vec![7]])),
            package(Code::Dxil(vec![b"DXBC".to_vec(), Vec::new()])),
        ]
    }

    #[test]
    fn a_package_is_read_back_as_it_was_written() {
        for package in packages() {
            assert_eq!(ShaderPackage::read(&package.to_bytes()), Ok(package));
        }
    }

    #[test]
    fn a_package_cut_short_or_followed_by_more_is_refused() {
        for package in packages() {
            let mut bytes = package.to_bytes();
            for length in 0..bytes.len() {
                assert!(
                    ShaderPackage::read(&bytes[..length]).is_err(),
                    "cut to {length} bytes"
                );
            }
            bytes.push(0);
            assert_eq!(
                ShaderPackage::read(&bytes),
                Err(PackageError::Damaged {
                    what: "bytes after its end",
                    at: bytes.len() - 1
                })
            );
        }
    }

    #[test]
    fn a_damaged_package_gives_an_error_or_another_package_never_a_panic() {
        for package in packages() {
            let bytes = package.to_bytes();
            for at in 0..bytes.len() {
                for value in [0, 1, 3, 9, 0x7f, 0xff] {
                    let mut damaged = bytes.clone();
                    damaged[at] = value;
                    // What is read then is whole: it is written back in as many bytes.
                    if let Ok(read) = ShaderPackage::read(&damaged) {
                        let written = read.to_bytes();
                        assert_eq!(written.len(), damaged.len(), "byte {at} set to {value}");
                    }
                }
            }
        }
    }

    #[test]
    fn another_file_and_another_version_are_told_apart() {
        assert_eq!(
            ShaderPackage::read(b"@vertex fn vs_main()"),
            Err(PackageError::NotAPackage)
        );
        assert_eq!(ShaderPackage::read(b""), Err(PackageError::NotAPackage));
        let mut bytes = package(Code::None).to_bytes();
        bytes[MAGIC.len()] = 9;
        assert_eq!(
            ShaderPackage::read(&bytes),
            Err(PackageError::Version { found: 9 })
        );
    }
}
