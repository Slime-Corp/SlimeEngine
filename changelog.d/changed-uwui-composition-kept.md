- What an input method composes is kept as typed text when the focus leaves its field, or its window,
  in place of being dropped; the part being converted shows under a thicker line (ADR-0387).
  `InputMethod::On` now says whether the field is a secret and takes several lines, and `Outputs`
  who changed the text around the caret (`text_changed`).
