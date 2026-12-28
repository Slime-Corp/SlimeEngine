# 0341. Windows' images' times from DXGI's statistics, borrowed from wgpu; frames just in time there asked for until measured on a graphics card

- Status: Accepted; supersedes in part
  [0309](0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)
  (on Windows, what judges a frame that missed; everywhere, presentations that stop),
  [0317](0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)
  (the `windows` crate's types, used in one place) and
  [0320](0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)
  (M6d.7c3b's frames just in time, and where they are measured)
- Date: 2026-12-24

## Context

[ADR-0320](0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)
left to [M6d.7c3b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7c3b--the-images-times-on-windows) when uwui's images show on
Windows, from DXGI's statistics of the swap chain, and frames drawn just in time on them. Two
questions waited for the owner: whether the types of the `windows` crate, which wgpu-hal shows, may
be used, and where the gain is measured, now that Windows is checked on GitHub's hosted machines,
which have no graphics card.

The facts, tried on 2026-12-24 on the hosted machines, Direct3D 12 on WARP, Microsoft's driver on
the processor:

- `windows-2022` gives the statistics whole: the number of the last present shown, the refresh that
  showed it and that refresh's time. The refresh shown and the refresh timed are the same one there;
  Microsoft's documentation lets them part.
- `windows-2025`, CI's machine, gives the present's number alone, every refresh and time zero.
- Just after a swap chain is made, the first reading fails (`DXGI_ERROR_FRAME_STATISTICS_DISJOINT`).
- The statistics tell the last image shown alone, a few images behind the last present. After a rest
  they still tell the last image, and its own time.
- `DwmFlush` before a reading, which Microsoft advises for the systems of Hardware Flip Queue,
  waits for the compositor and changes nothing that matters there.
- wgpu lends its swap chain (`Surface::as_hal`, then `dx12::Surface::swap_chain`). Its methods are
  called, and the structure that they fill is made, without a type of the `windows` crate being
  named.
- Windows' signal of frames is the display's vertical blank, which comes whatever became of the
  image: ADR-0309's rule, a signal that comes late, never sees a miss there.

## Decision

The owner's decisions of 2026-12-24, one at a time.

**The swap chain is borrowed from wgpu.** `uwui-desktop` reads the statistics through the swap chain
that wgpu lends, in two functions of `gpu.rs`, its types inferred: no dependency is added, and the
version is always wgpu's own. The rest of the host sees numbers and times. `windows-sys` still
speaks Win32 everywhere else.

**Frames start on the signal on Windows until a graphics card says better.** `UWUI_JUST_IN_TIME`,
set neither empty nor `0`, has them drawn just in time. By default the statistics go to the trace
alone (`UWUI_TRACE`), and without a trace they are not read. The owner has no Windows PC with a
graphics card; a virtual machine given the owner's card may serve, which the owner alone starts.
`scripts/windows-host-times.ps1` makes the measure there, and its result decides the default.

Then the lead's, within them:

- **A present is tied to its image** by the number that `GetLastPresentCount` gives just after it.
  The numbers belong to the swap chain: one made again starts them anew, and its record with it.
- **An image's time** is that of the refresh that showed it: the refresh timed where it is the same,
  else its place on the line of the last two refreshes timed. A time of zero, a time before the end
  of the image's own present, and two refreshes whose gap is no display's period are not told. A
  reading that DXGI refuses, as at a change of the display's mode, starts the line anew.
- **The display's period** is read from the same two refreshes, never from the gaps between signals
  where the statistics pace the frames: Windows' signal is the first vertical blank after a present,
  so that a period believed too long starts the frames late, whose signals come late and confirm it.
- **They are read** at each signal, and as a frame starts, which finds the last image before a rest.
  Nothing wakes to read them.
- **A miss is judged by the refresh that showed the image**, where the statistics pace the frames. A
  *prompt* image, whose frame started at its signal and which was ready half a period or more before
  the refresh that its frame aimed at, is not helped by any margin: how many refreshes after that one
  the latest prompt images usually showed is what the compositor takes, or fewer, if an image shows
  sooner. A frame drawn just in time whose image took more missed, and widens the margin, by
  ADR-0309's steps. Four prompt images are known before the first frame is drawn just in time. Where
  the compositor takes longer from some moment on, every frame looks missed, the margin widens until
  frames start at their signals, and their images teach the new count.
- **Presentations that stop are forgotten,** on every platform: after eight images in a row that the
  platform tells nothing of, all that it told is, and frames start on the signal, until it has told
  enough anew: one image, or, where the images shown judge, four prompt ones.

## Alternatives considered

On reaching the swap chain:

- **The `windows` crate as a dependency of the host:** types named in plain sight, but a version to
  keep equal to wgpu's at each update, and the rule that the platform layer alone speaks to a
  platform loosened.
- **COM called by hand:** no type of `windows`, but its table of functions written by us, which no
  compiler checks.
- **No statistics,** as Chromium and Firefox for a window: nothing to maintain, and no way to know
  what a person sees on Windows, nor to draw just in time.

On the default:

- **Just in time at once:** the gain is likely, about a refresh less the frame's work, but the
  pacing of a real driver was never seen, and Microsoft calls the statistics unreliable on several
  displays.
- **The prediction of the time shown alone,** frames still on the signal: motion's time would change
  for everyone on the same unmeasured statistics.

On a miss:

- **The signal's lateness,** ADR-0309's rule: blind on Windows.
- **A frame that waited for its start counted among the prompt images,** when its image was ready half
  a period early: a graphics card that takes longer than that shows such an image a refresh late
  still, the lateness becomes the rule, and every image stays a refresh late with no miss told.
- **The soonest of the recent images as the reference:** where every frame misses from the start, it
  takes the miss for the rule, and stays a refresh late for good.

On an image's time:

- **The refresh timed plus whole periods of the display:** after a rest, an error of microseconds in
  the period grows with each refresh of the rest.

## Consequences

- An update of wgpu may change what it lends: the host then fails to compile for Windows, which
  `scripts/check.sh lint` shows on Linux.
- `uwui-windowing` gives its host the performance counter's time on the host's clock
  (`performance_count`), on Windows.
- `Pacing` holds what judges its frames, the signal or the image shown; `Pacing::presented` tells a
  miss too.
- CI runs one job more, `windows (times)`, on `windows-2022`, where the statistics are read; the job
  on `windows-2025` writes that they are not told.
- The default, and the measure that decides it, are debt ([`debt.md`](../debt.md)).

## Validation and reconsideration

Tested: the images' times read on `windows-2022`, across a surface made again; their arithmetic and
the pacing without a window, on a model of Windows' display. Not seen anywhere: a frame drawn just in
time on Windows, since WARP's frames last longer than half a period, which keeps them on the signal;
a graphics card's statistics; several displays, a variable refresh, a window on a plane of its own;
Hardware Flip Queue. The measure on a graphics card reopens the default. Statistics that often stop
there, or a margin that stays wide, would reopen the rule of the miss.
