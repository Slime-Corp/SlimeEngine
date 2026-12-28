- uwui has a color of its own, `uwui::color::Color`, in place of `slime_color::LinearColor` in its
  API and of `uwui::theme::Color`, the kind of a token. Its fields are private: `Color::linear` and
  `Color::srgb8` make one, `with_alpha` gives its opacity, `to_linear` and `to_srgb8` read it.
  OKLCH moved there from `slime-color`. No image changes (ADR-0392).
