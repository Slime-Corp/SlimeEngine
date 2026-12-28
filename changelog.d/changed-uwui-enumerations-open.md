- uwui's public enumerations, and those of its types of input, are `#[non_exhaustive]`
  but six closed by nature (`ButtonState`, `Close`, `InputMethod`, `Affinity`, `Edge`, `TokenOr`):
  a program that matches one gives a behaviour to the cases that it does not know (ADR-0282).
