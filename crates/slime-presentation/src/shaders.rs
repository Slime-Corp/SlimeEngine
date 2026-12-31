//! The renderer's shaders that change while a program runs, compiled where the build holds the
//! compiler: with the feature `development`.

#[cfg(feature = "development")]
pub(crate) use following::ShaderFiles;
#[cfg(not(feature = "development"))]
pub(crate) use staying::ShaderFiles;

#[cfg(feature = "development")]
mod following {
    use std::time::Instant;

    use slime_render::{RenderError, ShaderSources, ShaderWatch};

    use crate::stage::Stage;

    /// The files of the renderer's shaders, watched.
    pub(crate) struct ShaderFiles(ShaderWatch);

    impl ShaderFiles {
        pub(crate) fn new(now: Instant) -> Self {
            Self(ShaderWatch::new(ShaderSources::DIRECTORY, now))
        }

        /// Starts again from the embedded shaders, which a renderer made on a new device draws with.
        pub(crate) fn start_again(&mut self) {
            self.0.start_again();
        }

        /// Has `stage` draw with the shaders of the files, if they changed.
        pub(crate) fn follow(&mut self, stage: &mut Stage, now: Instant) {
            let sources = match self.0.poll(now) {
                Ok(Some(sources)) => sources,
                Ok(None) => return,
                Err(error) => {
                    tracing::warn!(
                        "the shaders cannot be read from {}: {error}; the frames are drawn with \
                         those they have",
                        ShaderSources::DIRECTORY
                    );
                    return;
                }
            };
            let made = sources
                .compiled(slime_shader_compiler::package)
                .map_err(RenderError::from)
                .and_then(|shaders| stage.set_shaders(&shaders));
            match made {
                Ok(()) => tracing::info!(
                    time = ?now.elapsed(),
                    "the shaders changed: the frames are drawn with them"
                ),
                Err(error) => tracing::warn!(
                    "the shaders cannot be used: {}; the frames are drawn as before",
                    slime_app::error_chain(&error)
                ),
            }
        }
    }
}

#[cfg(not(feature = "development"))]
mod staying {
    use std::time::Instant;

    use crate::stage::Stage;

    /// The renderer's shaders, which stay as they were compiled.
    pub(crate) struct ShaderFiles;

    impl ShaderFiles {
        pub(crate) fn new(_now: Instant) -> Self {
            tracing::info!(
                "this build, without the feature `development`, does not follow the shaders' files: \
                 it follows the cooked data"
            );
            Self
        }

        pub(crate) fn start_again(&mut self) {}

        pub(crate) fn follow(&mut self, _stage: &mut Stage, _now: Instant) {}
    }
}
