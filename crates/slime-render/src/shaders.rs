//! The renderer's shaders: packages compiled ahead and embedded in the program, which a game can
//! replace while it runs from the WGSL of their files (ADR-0077).

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use slime_gfx::{GfxError, ShaderPackage, compiled_shader};

/// Something for each file of the renderer's shaders: its source ([`ShaderSources`]) or its compiled
/// package ([`Shaders`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderSet<T> {
    /// `shader.wgsl`: the physically based kind of material's passes, shadow and scene, and the sky
    /// pass.
    pub scene: T,
    /// `tone_mapping.wgsl`: the tone-mapping pass.
    pub tone_mapping: T,
    /// `bloom.wgsl`: the bloom's passes, down and up.
    pub bloom: T,
    /// `resolve.wgsl`: the resolve passes, of the scene's light and of its depth (ADR-0159).
    pub resolve: T,
    /// `unlit.wgsl`: the scene pass's unlit materials (ADR-0129).
    pub unlit: T,
    /// `lines.wgsl`: the lines that a client draws into a view (ADR-0129).
    pub lines: T,
    /// `outline.wgsl`: the outline that a client draws around instances (ADR-0159).
    pub outline: T,
}

/// The WGSL sources of the renderer's shaders: those of the program ([`ShaderSources::embedded`]),
/// or read from their files ([`ShaderSources::read`]), as a game that hot-reloads does
/// ([`ShaderWatch`]).
pub type ShaderSources = ShaderSet<String>;

/// The renderer's shaders compiled, which [`Renderer::set_shaders`] draws with: those embedded in
/// the program by default ([`Shaders::embedded`]).
///
/// [`Renderer::set_shaders`]: crate::Renderer::set_shaders
pub type Shaders = ShaderSet<ShaderPackage>;

impl<T> ShaderSet<T> {
    /// What `make` gives for each of these, with its file's name, or its first error.
    fn try_map<U, E>(
        &self,
        mut make: impl FnMut(&'static str, &T) -> Result<U, E>,
    ) -> Result<ShaderSet<U>, E> {
        Ok(ShaderSet {
            scene: make("shader.wgsl", &self.scene)?,
            tone_mapping: make("tone_mapping.wgsl", &self.tone_mapping)?,
            bloom: make("bloom.wgsl", &self.bloom)?,
            resolve: make("resolve.wgsl", &self.resolve)?,
            unlit: make("unlit.wgsl", &self.unlit)?,
            lines: make("lines.wgsl", &self.lines)?,
            outline: make("outline.wgsl", &self.outline)?,
        })
    }
}

impl Shaders {
    /// The shaders embedded in the program, which [`Renderer::new`] uses: compiled ahead, by
    /// `scripts/shaders.sh`, for the system that it is built for.
    ///
    /// # Panics
    ///
    /// If a package that the program was built with is damaged, which the crate's tests would find.
    ///
    /// [`Renderer::new`]: crate::Renderer::new
    pub fn embedded() -> Self {
        let read = |bytes| {
            ShaderPackage::read(bytes).expect("a package of the repository, which the tests read")
        };
        Self {
            scene: read(compiled_shader!("shader")),
            tone_mapping: read(compiled_shader!("tone_mapping")),
            bloom: read(compiled_shader!("bloom")),
            resolve: read(compiled_shader!("resolve")),
            unlit: read(compiled_shader!("unlit")),
            lines: read(compiled_shader!("lines")),
            outline: read(compiled_shader!("outline")),
        }
    }
}

impl ShaderSources {
    /// The directory that holds the shaders' files: `crates/slime-render/src` in the workspace
    /// that compiled the program. A program run on another machine, such as those that CI ships,
    /// does not find it.
    pub const DIRECTORY: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/src");

    /// The sources of the shaders embedded in the program ([`Shaders::embedded`]).
    pub fn embedded() -> Self {
        let Ok(sources) = Shaders::embedded()
            .try_map(|_, package| Ok::<_, std::convert::Infallible>(package.wgsl.clone()));
        sources
    }

    /// The sources in the files of `directory`, named as in [`ShaderSources::DIRECTORY`].
    ///
    /// # Errors
    ///
    /// The operating system's error if a file cannot be read, or is not UTF-8, with the file's path.
    pub fn read(directory: &Path) -> io::Result<Self> {
        ShaderSet::NAMES.try_map(|name, ()| {
            let path = directory.join(name);
            fs::read_to_string(&path).map_err(|error| {
                io::Error::new(error.kind(), format!("{}: {error}", path.display()))
            })
        })
    }

    /// These sources compiled by `compile`, `slime_shader_compiler::package`, which the renderer does
    /// not hold itself, so that a game built for shipping does not either.
    ///
    /// # Errors
    ///
    /// [`GfxError::Shader`] for the first that does not compile, labelled with its file's name,
    /// with the message of `compile`, which gives the line and column of the error.
    pub fn compiled<E: fmt::Display>(
        &self,
        compile: impl Fn(&str) -> Result<ShaderPackage, E>,
    ) -> Result<Shaders, GfxError> {
        self.try_map(|name, source| {
            compile(source).map_err(|error| GfxError::Shader {
                label: name.to_owned(),
                message: error.to_string(),
            })
        })
    }
}

impl ShaderSet<()> {
    /// The files alone, for what is made from their names.
    const NAMES: Self = Self {
        scene: (),
        tone_mapping: (),
        bloom: (),
        resolve: (),
        unlit: (),
        lines: (),
        outline: (),
    };
}

/// Tells a game that hot-reloads when the renderer's shader files change (ADR-0077): it reads them
/// again at most every [`ShaderWatch::INTERVAL`], and compares them with the last sources it gave,
/// or with the embedded ones, which a new renderer uses.
#[derive(Debug)]
pub struct ShaderWatch {
    directory: PathBuf,
    /// The sources it gave last, or the embedded ones.
    seen: ShaderSources,
    /// When it reads the files next.
    next: Instant,
    /// Whether the last read failed, so that a failure is told once.
    failing: bool,
}

impl ShaderWatch {
    /// How often it reads the files: as often as a game reads its manifest
    /// (`slime_assets::ManifestWatch`).
    pub const INTERVAL: Duration = slime_assets::ManifestWatch::INTERVAL;

    /// A watch of the shader files of `directory`, usually [`ShaderSources::DIRECTORY`], which
    /// starts from the embedded sources; it reads the files first [`ShaderWatch::INTERVAL`] after
    /// `now`.
    pub fn new(directory: impl Into<PathBuf>, now: Instant) -> Self {
        Self {
            directory: directory.into(),
            seen: ShaderSources::embedded(),
            next: now + Self::INTERVAL,
            failing: false,
        }
    }

    /// Starts again from the embedded sources, as a renderer made again does: after a new GPU
    /// device, the files that differ from them are given again.
    pub fn start_again(&mut self) {
        self.seen = ShaderSources::embedded();
    }

    /// The sources in the files, if [`ShaderWatch::INTERVAL`] has passed since the last read, at
    /// `now`, and they differ from the last ones given; `None` otherwise.
    ///
    /// # Errors
    ///
    /// As [`ShaderSources::read`], the first time the files cannot be read after they could; the
    /// reads that fail after that give `None`, so that a game tells the failure once.
    pub fn poll(&mut self, now: Instant) -> io::Result<Option<ShaderSources>> {
        if now < self.next {
            return Ok(None);
        }
        self.next = now + Self::INTERVAL;
        match ShaderSources::read(&self.directory) {
            Ok(sources) => {
                self.failing = false;
                if sources == self.seen {
                    return Ok(None);
                }
                self.seen = sources.clone();
                Ok(Some(sources))
            }
            Err(_) if self.failing => Ok(None),
            Err(error) => {
                self.failing = true;
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_hold_the_sources_of_the_embedded_shaders() {
        let read = ShaderSources::read(Path::new(ShaderSources::DIRECTORY)).expect("read");
        assert!(
            read == ShaderSources::embedded(),
            "a shader changed since it was compiled: run scripts/shaders.sh in `nix develop`"
        );
    }

    #[test]
    fn a_watch_gives_the_sources_once_each_time_a_file_changes() {
        let directory =
            std::env::temp_dir().join(format!("slime-render-shaders-{}", std::process::id()));
        fs::create_dir_all(&directory).expect("created");
        let embedded = ShaderSources::embedded();
        let write = |sources: &ShaderSources| {
            sources
                .try_map(|name, text| fs::write(directory.join(name), text))
                .expect("written");
        };
        write(&embedded);
        let start = Instant::now();
        let later = |intervals: u32| start + ShaderWatch::INTERVAL * intervals;
        let mut watch = ShaderWatch::new(&directory, start);
        assert!(
            watch.poll(later(1)).expect("read").is_none(),
            "the embedded ones"
        );
        let changed = ShaderSources {
            bloom: format!("{}\n// changed\n", embedded.bloom),
            ..embedded.clone()
        };
        write(&changed);
        assert!(watch.poll(later(1)).expect("read").is_none(), "not yet");
        assert!(watch.poll(later(2)).expect("read") == Some(changed.clone()));
        assert!(watch.poll(later(3)).expect("read").is_none(), "given once");
        watch.start_again();
        assert!(watch.poll(later(4)).expect("read") == Some(changed));
        fs::remove_file(directory.join("bloom.wgsl")).expect("removed");
        assert!(watch.poll(later(5)).is_err());
        assert!(watch.poll(later(6)).expect("told once").is_none());
        fs::remove_dir_all(&directory).expect("removed");
    }
}
