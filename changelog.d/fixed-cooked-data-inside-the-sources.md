- `slime-cook` refuses to write the cooked data inside the sources, where the next cook read it as sources, however
  the two directories are written.
- `Registry::register_dynamic` refuses a type of version 0, whose values were written and never read back.
- *Hunna Wood* logs a run that cannot be saved as an error, not as a warning.
