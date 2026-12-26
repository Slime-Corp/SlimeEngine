- uwui's display list no longer holds what a clip hides whole (`display::Primitive::hidden_by`), so that
  a panel that builds rows out of sight does not pay for drawing them; `uwui_render::UiStats` counts the
  glyphs looked up (`looked_up`).
