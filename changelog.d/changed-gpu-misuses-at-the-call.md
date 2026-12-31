- `slime-gfx` finds by itself each misuse that would reach the GPU's driver, and panics at the call that is
  wrong, with the names of the pass and of the objects, rather than at the end of the submission with
  wgpu's message. The message of `GfxError::Pipeline` says in the engine's words what does not fit.
