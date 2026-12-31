//! The queue that receives the GPU's work, and the one lock under which that work reaches it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// The device's queue, which its [`Gpu`](crate::Gpu) and its window's surface share.
///
/// wgpu's queue is private to it, so that no work is submitted, and no image of a window shown,
/// without the lock: Vulkan forbids two threads on one queue, and a surface cannot be configured
/// while another thread submits (ADR-0074).
#[derive(Clone, Debug)]
pub(crate) struct Queue {
    queue: wgpu::Queue,
    /// Held by the one thread that submits, shows a window's image or configures its surface.
    alone: Arc<Mutex<()>>,
}

impl Queue {
    pub(crate) fn new(queue: wgpu::Queue) -> Self {
        Self {
            queue,
            alone: Arc::default(),
        }
    }

    /// Runs `run` while no other thread submits. `run` must neither submit nor present: it would
    /// wait for itself.
    pub(crate) fn alone<T>(&self, run: impl FnOnce() -> T) -> T {
        // Nothing is guarded but the order of the calls: a lock poisoned is as good as whole.
        let _alone = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        run()
    }

    /// Submits `commands`, which draw into the render targets of `images` or copy them.
    ///
    /// # Panics
    ///
    /// If the window that lent one of them has taken it back ([`TargetState::expect_held`]).
    pub(crate) fn submit(
        &self,
        commands: impl IntoIterator<Item = wgpu::CommandBuffer>,
        images: &[Arc<TargetState>],
    ) {
        self.alone(|| {
            for image in images {
                image.expect_held();
            }
            self.queue.submit(commands);
            for image in images {
                image.submitted.store(true, Ordering::Relaxed);
            }
        });
    }

    /// Hands `texture`, a window's image whose state is `image`, to the window. It can wait for the
    /// display, and every submission of the other threads with it.
    pub(crate) fn present(&self, texture: wgpu::SurfaceTexture, image: &TargetState) {
        self.alone(|| {
            if !image.was_submitted() {
                // wgpu clears an image that nothing drew into when it is presented, and keeps that
                // work, with everything earlier frames used, until a submission lets it see what
                // the GPU has finished. A frame that draws nothing must give it one, or that work
                // piles up at every frame for as long as the run lasts.
                self.queue.submit([]);
            }
            image.release();
            self.queue.present(texture);
        });
    }

    /// Drops `texture`, a window's image whose state is `image`, which was not shown: no submission
    /// takes it from then on.
    pub(crate) fn discard(&self, texture: wgpu::SurfaceTexture, image: &TargetState) {
        self.alone(|| {
            image.release();
            drop(texture);
        });
    }

    /// Destroys `texture`, a window's image whose state is `image`, shown or not: no submission
    /// takes it from then on.
    pub(crate) fn release(&self, texture: &wgpu::Texture, image: &TargetState) {
        self.alone(|| {
            image.release();
            texture.destroy();
        });
    }

    /// Writes `contents` into `buffer` from byte `offset`, before the work submitted next.
    pub(crate) fn write_buffer(&self, buffer: &wgpu::Buffer, offset: u64, contents: &[u8]) {
        self.queue.write_buffer(buffer, offset, contents);
    }

    /// Calls `done` once the GPU has finished all that was submitted so far.
    pub(crate) fn on_submitted_work_done(&self, done: impl FnOnce() + Send + 'static) {
        self.queue.on_submitted_work_done(done);
    }

    /// The nanoseconds that a tick of the GPU's timestamps lasts.
    pub(crate) fn timestamp_period(&self) -> f32 {
        self.queue.get_timestamp_period()
    }

    /// wgpu's queue, for the guarded door, whose rules forbid submitting on it.
    #[cfg(feature = "wgpu")]
    pub(crate) fn lent(&self) -> &wgpu::Queue {
        &self.queue
    }
}

/// What the clones of a render target share, and each submission that uses it asks.
#[derive(Debug)]
pub(crate) struct TargetState {
    pub(crate) label: String,
    /// Whether work that draws into it or copies it was submitted: the image of a window then needs
    /// no empty submission as it is shown.
    submitted: AtomicBool,
    /// For the image of a window, whether the window has taken it back, shown or not.
    released: AtomicBool,
}

impl TargetState {
    pub(crate) fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            submitted: AtomicBool::new(false),
            released: AtomicBool::new(false),
        }
    }

    /// Whether work that draws into it or copies it was submitted.
    pub(crate) fn was_submitted(&self) -> bool {
        self.submitted.load(Ordering::Relaxed)
    }

    /// Notes that its window takes the image back, shown or not.
    pub(crate) fn release(&self) {
        self.released.store(true, Ordering::Relaxed);
    }

    /// Checks that no window has taken the image back. Outside the lock, that says which call is
    /// wrong; under it, [`Queue::submit`] is sure of it until the work is submitted.
    ///
    /// # Panics
    ///
    /// If one has: a bug of the caller, which kept a clone of the target.
    #[track_caller]
    pub(crate) fn expect_held(&self) {
        assert!(
            !self.released.load(Ordering::Relaxed),
            "`{}`, the image of a window, was used after the window took it back: a window's image \
             lasts until its `SurfaceFrame` is presented",
            self.label
        );
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use slime_color::LinearColor;

    use crate::surface::window_image;
    use crate::{ColorTarget, Gpu, GpuBackend, RenderPassDescriptor, RenderTarget};

    /// By wgpu, whose windows these are.
    fn gpu() -> Gpu {
        Gpu::new_by(GpuBackend::Wgpu)
            .expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers")
    }

    fn clear(gpu: &Gpu, target: &RenderTarget) {
        let targets = [ColorTarget::cleared(target, LinearColor::BLACK)];
        gpu.render(&RenderPassDescriptor::new(&targets), |_pass| {});
    }

    /// A window's image, whose window took it back.
    fn taken_back(gpu: &Gpu) -> RenderTarget {
        let image = window_image(gpu);
        gpu.queue()
            .release(&image.image.wgpu().texture, &image.state);
        image
    }

    #[test]
    fn a_submission_waits_while_another_thread_has_the_queue_alone() {
        let gpu = gpu();
        let image = window_image(&gpu);
        let (submitted, after) = mpsc::channel();
        std::thread::scope(|scope| {
            gpu.queue().alone(|| {
                scope.spawn(|| {
                    clear(&gpu, &image);
                    submitted.send(()).expect("the test listens");
                });
                // Long enough for the other thread to reach the lock: a test that a slow machine
                // can only make pass, never fail.
                let waited = after.recv_timeout(Duration::from_millis(200));
                assert!(waited.is_err(), "submitted beside the lock");
                assert!(!image.state.was_submitted());
            });
        });
        after.recv().expect("submitted once the queue is free");
        assert!(image.state.was_submitted());
    }

    /// A panic of one thread under the lock leaves the queue to the others.
    #[test]
    fn a_panic_under_the_lock_does_not_close_the_queue() {
        let gpu = gpu();
        let queue = gpu.queue().clone();
        let panicked = std::thread::spawn(move || queue.alone(|| panic!("under the lock"))).join();
        assert!(panicked.is_err());
        clear(&gpu, &window_image(&gpu));
    }

    #[test]
    #[should_panic(
        expected = "`window, frame 1`, the image of a window, was used after the window took it back"
    )]
    fn a_pass_does_not_draw_into_an_image_that_its_window_took_back() {
        let gpu = gpu();
        clear(&gpu, &taken_back(&gpu));
    }

    #[test]
    #[should_panic(expected = "was used after the window took it back")]
    fn an_image_that_its_window_took_back_is_not_read_back() {
        let gpu = gpu();
        let _ = gpu.read_render_target(&taken_back(&gpu));
    }

    #[test]
    #[should_panic(
        expected = "`window, frame 1`, the image of a window, is declared as sampled, but no shader"
    )]
    fn a_pass_does_not_sample_the_image_of_a_window() {
        let gpu = gpu();
        let target = gpu
            .create_render_target("color", 4, 4, crate::TextureFormat::Rgba8Unorm)
            .expect("the GPU has memory for it");
        let targets = [ColorTarget::kept(&target)];
        let image = window_image(&gpu);
        let uses = [crate::PassUse::SampledTarget(&image)];
        gpu.render(
            &RenderPassDescriptor::new(&targets).with_uses(&uses),
            |_pass| {},
        );
    }

    /// The window can take it back on another thread, once the pass is recorded.
    #[test]
    #[should_panic(expected = "was used after the window took it back")]
    fn an_image_taken_back_since_the_pass_was_recorded_is_not_submitted() {
        let gpu = gpu();
        gpu.queue().submit([], &[taken_back(&gpu).state]);
    }
}
