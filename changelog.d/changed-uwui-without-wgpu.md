- uwui draws with each system's own graphics interface alone, and holds wgpu no more (ADR-0406):
  `uwui-render` by its features `vulkan`, `d3d12`, `metal` and `webgpu`, none on by default, on a
  device that its host lends. What it drew with wgpu leaves its interface: its features `wgpu` and
  `gles`, `UiRenderer`, `DrawContext`, `CanvasRenderer`, `ItemStore` and `SHADER` of its module
  `canvas`, and `Error::Shader`. The engine's programs change nothing: `slime_app::InterfaceRenderer`
  draws uwui on the engine's device, as before. Another program that lent a wgpu device lends one of
  the four interfaces above.
