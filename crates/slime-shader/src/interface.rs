//! What an entry point of a shader asks of the pipeline that runs it.

use std::fmt;

/// An entry point of a shader, as far as a pipeline that runs it is concerned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryPoint {
    /// Its name, by which a pipeline asks for it.
    pub name: String,
    /// The stage that it runs in.
    pub stage: Stage,
    /// The resources that it or what it calls reads.
    pub resources: Vec<Resource>,
    /// Its `@location` inputs, by their numbers.
    pub inputs: Vec<Variable>,
    /// Its `@location` outputs, by their numbers.
    pub outputs: Vec<Variable>,
    /// How many of its inputs that the GPU gives, such as `@builtin(front_facing)`, take the place
    /// of a `@location` one.
    pub counted_builtins: u32,
    /// Whether it is a fragment shader that reads `@builtin(position)`.
    pub reads_position: bool,
    /// Whether it writes `@builtin(frag_depth)`.
    pub writes_depth: bool,
}

impl fmt::Display for EntryPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} shader `{}`", self.stage, self.name)
    }
}

/// The stage of a pipeline that an entry point runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// `@vertex`.
    Vertex,
    /// `@fragment`.
    Fragment,
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Vertex => "vertex",
            Self::Fragment => "fragment",
        })
    }
}

/// A resource that an entry point reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    /// Its `@group`.
    pub group: u32,
    /// Its `@binding`.
    pub binding: u32,
    /// Its name in the source.
    pub name: String,
    /// What it is.
    pub ty: ResourceType,
}

impl fmt::Display for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}`, at @group({}) @binding({})",
            self.name, self.group, self.binding
        )
    }
}

/// What a shader can read. The size of a buffer is the bytes that the shader reads of it, whatever
/// the length of an array that ends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceType {
    /// A uniform buffer.
    UniformBuffer {
        /// The bytes that the shader reads.
        size: u64,
    },
    /// A storage buffer, only read.
    StorageBuffer {
        /// The bytes that the shader reads, one element of an array that ends it included.
        size: u64,
    },
    /// A `texture_2d<f32>`.
    Texture,
    /// A `texture_multisampled_2d<f32>`.
    MultisampledTexture,
    /// A `texture_cube<f32>`.
    CubeTexture,
    /// A `texture_depth_2d`.
    DepthTexture,
    /// A `texture_depth_multisampled_2d`.
    MultisampledDepthTexture,
    /// A `sampler`.
    Sampler,
    /// A `sampler_comparison`.
    ComparisonSampler,
}

/// A value that an entry point takes or gives at a `@location`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Variable {
    /// Its `@location`.
    pub location: u32,
    /// Its type.
    pub ty: ValueType,
    /// How the GPU makes a fragment's value from the vertices'.
    pub interpolation: Interpolation,
}

/// The type of such a value: a number of 32 bits, or a vector of 2 to 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueType {
    /// The kind of its numbers.
    pub kind: NumberKind,
    /// How many there are, 1 to 4.
    pub components: u8,
}

impl ValueType {
    /// Whether what gives an `other` gives a value of this type: numbers of the same kind, as many
    /// at least.
    pub fn is_within(self, other: Self) -> bool {
        self.kind == other.kind && self.components <= other.components
    }
}

impl fmt::Display for ValueType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let number = match self.kind {
            NumberKind::Float => "f32",
            NumberKind::Signed => "i32",
            NumberKind::Unsigned => "u32",
        };
        match self.components {
            1 => f.write_str(number),
            components => write!(f, "vec{components}<{number}>"),
        }
    }
}

/// The kind of a number of 32 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberKind {
    /// `f32`.
    Float,
    /// `i32`.
    Signed,
    /// `u32`.
    Unsigned,
}

/// How the GPU makes a fragment's value from the vertices': WGSL's `@interpolate`, its defaults
/// written out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    /// `perspective, center`: the default of floats.
    Perspective,
    /// `perspective, centroid`.
    PerspectiveCentroid,
    /// `perspective, sample`.
    PerspectiveSample,
    /// `linear, center`.
    Linear,
    /// `linear, centroid`.
    LinearCentroid,
    /// `linear, sample`.
    LinearSample,
    /// `flat, first`: the first vertex's value, the only way of integers.
    Flat,
    /// `flat, either`: that of any vertex of the triangle.
    FlatEither,
    /// None: an input of a vertex shader, or an output of a fragment's.
    None,
}
