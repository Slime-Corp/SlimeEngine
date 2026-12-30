- **Breaking:** a presentation says that it goes on after a lost GPU device
  (`Presentation::restores_lost_device`), in the place of `AppConfig::restore_lost_device`.
- What a world hides is loaded again after a lost GPU device, where it loaded only once shown.
- `slime-gfx` logs an error when a clone of a lost `Gpu` is still held as a new device opens, which
  Direct3D 12 would refuse.
