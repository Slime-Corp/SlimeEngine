- **Breaking:** a pass of `slime-gfx` declares all that it uses. `RenderPassDescriptor::new` takes the
  targets that it draws into, each a `ColorTarget`, which holds the clear color and the target it is
  resolved into; `with_depth`, `with_uses` and `with_timer` add the rest, and `DepthPassDescriptor::new`
  has the last two. Binding a group that holds a render target or a depth target that the pass does not
  declare with `PassUse` panics. `Gpu::with_wgpu` takes the targets that it lends to be drawn into and
  the images that it lends to be sampled, and panics when asked for another.
