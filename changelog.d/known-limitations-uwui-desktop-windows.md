- On Windows, uwui's desktop host starts its frames on the display's signal rather than just in
  time, unless `UWUI_JUST_IN_TIME=1` asks it, which no graphics card has measured yet (ADR-0341).
- On Windows, a window of uwui's desktop host seen through a translucent window that Windows
  describes as opaque, or that another program captures while it is covered, stops drawing while
  covered; `UWUI_COVERED_DRAWS=1` keeps it drawing (ADR-0322).
- On Windows, a pen reaches an application on uwui's desktop host as the mouse, its pressure and
  tilt waiting for uwui's first stage (ADR-0318).
- On Windows, closing the console that runs an application on uwui's desktop host ends it at once,
  without a clean end; Ctrl+C and Ctrl+Break ask it.
- On Windows, an application on uwui's desktop host has Windows' short limit for its `stop` as the
  session ends, before the person or Windows may end it, which `App::stop` gives (ADR-0320).
