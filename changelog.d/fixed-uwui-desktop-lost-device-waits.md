- An application on uwui's desktop host no longer ends where its GPU's device is lost and no other
  opens at once, as while a graphics driver is updated: it draws nothing, and asks again after waits
  that double, for about a minute, answering and closing meanwhile (ADR-0409). Only then does it end,
  with `EXIT_HOST_FAILED`. Nor does it end where the device is lost while no window of its own is
  sized yet. `Window::lose_device` takes how many attempts fail, for the tests.
