- A screen reader could not press a button guarded for its first half second, as *Detach* in the agents'
  mark, in a window that drew nothing more: `ScreenReaderTree::act` now takes the host's time, and
  `Ui::set_now` gives it to the interface. The engine's windows had the same fault.
- On uwui's desktop host, a notification that a program gave after some seconds of rest ended before it
  showed: the host now gives the interface its time before the program's step.
- On Linux, a zero character in a title, a name or a field's text took the whole program away from screen
  readers: they are told a space in its place.
- The question about an agent could keep its buttons disabled past their half second, where the pointer
  moved at that moment, until something else changed: the interface now asks for that frame.
