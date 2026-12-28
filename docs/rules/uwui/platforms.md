# uwui's platforms

Concerns: `crates/uwui-windowing`, `crates/uwui-desktop`, `.github/workflows`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

On which systems an application on uwui runs, what is the same on all of them, how each is checked, and which come later. It
concerns every crate of uwui's and every application on it. The engine and its games have
[a page of their own](../engine/platforms.md).

## Which systems

- **Linux, on Wayland and on X11, and Windows** run applications today, through Vulkan or Direct3D 12. An old computer without
  either will not run uwui at its 1.0.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md),
  [ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md))
- **macOS is not supported yet.** CI builds and tests uwui there, and an application opens its windows, but uwui reads no key.
  The rest waits for after the 1.0, whose documents will say so.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **uwui aims only at a platform that a project of the owner's asks.** iOS and tvOS are *within reach* meanwhile: nothing in
  uwui's foundations shuts them out, and no abstraction is built for them. ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md))
- **Out of scope:** consoles, and Android Auto and CarPlay, whose interfaces the system imposes.
  ([ADR-0181](../../adr/0181-uwuis-scope.md))

## The same on each

- **The look is the same everywhere; the behaviours are each platform's.** The look comes from [themes](themes.md). A small
  layer for each platform gives what its users expect: today, its main modifier of shortcuts, Ctrl or ⌘ (`Primary`).
  ([ADR-0181](../../adr/0181-uwuis-scope.md))
- **No line for one system.** An application that uses uwui's APIs alone runs on Linux and Windows with no line written for one
  of them. This is promised between these two alone. ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

## How each is checked

- **CI builds and tests uwui on Linux, Windows and [macOS](repository.md),** and builds its core for the web, so that nothing
  closes the way there.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md),
  [ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md))
- **One page says what works where:** [`platforms.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/platforms.md), in
  uwui's repository. It has a row for each function, and a column for each platform on which CI runs uwui's desktop host; a
  platform where nothing runs yet takes one sentence. Tools and packages take their rows when they exist. The page names the
  versions of the systems that CI tests.
  ([ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md),
  [ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md))
- **Four words fill its cells,** and a dash where a function has no meaning, or is left out, which a note then says.
  ([ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md))
  - *Available*: it works, and a test that CI runs there fails when it breaks. The page names the test, under the table.
  - *Experimental*: it works in part, or no test holds it. A note says what is missing.
  - *Planned*: it does not exist. The page says when it comes.
  - *Not checked*: it is written, and neither a test nor a person has tried it there.
- **A cell rises in the change that brings its test.** Whether CI runs that test, and whether it checks what the row says, is
  for the review to see. ([ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md))
- **By hand, macOS is checked on a Mac with Apple's chips,** never in a virtual machine on another computer. None is at hand:
  these checks are [known debt](../../debt.md), and the documentation says that Apple's chips are not checked. Once they are, it
  names the last check and its date. ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md))
- **A milestone that changes what uwui does on macOS adds its checks by hand to those that wait:** windows, the menu bar,
  scales, VoiceOver, text input, dialogs, Metal. ([ADR-0196](../../adr/0196-checks-by-hand-on-macos.md))

## Not built yet

### Android phones and the web, at the 1.0

- **Android phones** come at [uwui's Stage 5](stages.md).
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md),
  [ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **An Android application is written in one of two ways.** It stays a Kotlin program, which keeps its lifecycle, services,
  media sessions, notifications and protected content; uwui draws in a surface that Kotlin gives it, so that its screens move
  one at a time. Or it is written wholly in Rust, in an activity that uwui gives, with Kotlin where the system's services ask
  it. ([ADR-0181](../../adr/0181-uwuis-scope.md), [ADR-0190](../../adr/0190-uwuis-requirements.md))
- **What a platform's users expect of touch** is in its layer: the physics of a scroll and its bounce, Android's predictive
  back, a selection's handles, the long press, vibrations. ([ADR-0181](../../adr/0181-uwuis-scope.md))
- **The web** comes at Stage 5b, through the browser's WebGPU alone. Which browsers have it is read again as the stage begins:
  on Linux with an AMD GPU, a person must set three options until the browser needs none.
  ([ADR-0399](../../adr/0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md))
- **One interface's code serves the desktop, the phone and the web.** It adapts to the size and to the input, with screens of
  one platform where needed. ([ADR-0190](../../adr/0190-uwuis-requirements.md))
- **Asked too, in no stage yet:** tablets and foldables, their postures and rotations; on the web, an application that installs
  itself, works offline and notifies, its text selected and copied as a page's, its links opened in a tab, and uwui embedded in
  an existing page. ([ADR-0190](../../adr/0190-uwuis-requirements.md))

### After the 1.0

- **[The rest of macOS](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7d--macos):** the keyboard, a hidden window at rest, VoiceOver, uwui's own bar,
  then notifications, Now Playing, and the rest of the menu bar and of the Dock. Its package, an application bundle and a disk
  image, is signed and notarized by Apple, which asks for a paid developer account.
  ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Android TV, iOS and tvOS come with Aerith,** the owner's media client, which asks for them, each with a trial. CI builds for
  neither iOS nor tvOS until then.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Android TV** runs in the phone's Kotlin host: the remote's arrows, Back, and the media keys, which act wherever the focus
  is; the screen kept on while a video plays; TalkBack driven by the arrows; the density for a screen across the room; 32-bit
  builds; a window that is not transparent; a package with its leanback manifest and its banner.
  ([ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md))
- **iOS becomes a target once Apple's review accepts a minimal build of Aerith** for TestFlight, its channel of trial versions.
  iOS 17 is the oldest. The trial tries what [Android's](stages.md) does, in Xcode's simulator, on uwui's own UIKit host, with
  `accesskit_ios` for VoiceOver. It needs a Mac with Apple's chips, bought before. What an iPhone alone tells is debt until one
  is at hand. ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md))
- **tvOS is tried only if Aerith passes that review there,** on the owner's Apple TV; the trial's report decides whether it
  becomes a target. The system alone moves the focus there: uwui's elements that take it are mirrored as the system's, and uwui
  draws it. The report of iOS's trial says first, on paper, how.
  ([ADR-0233](../../adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md))

### At the move, [M6d.11b](../../plan/m6d.11b.md)

- **`scripts/check.sh` holds the page of platforms:** it refuses a fifth word, and an available cell whose test no longer
  exists. The rows of [the compositors' table](../../compositors.md) on uwui's host join the page, compared by a script as
  today. ([ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md))
- **CI builds uwui for Android too,** which nothing does yet.
  ([ADR-0393](../../adr/0393-uwuis-platforms-on-a-page-of-its-own-available-names-its-test.md))

## See also

- [Checking Windows by hand](../engine/platforms.md#windows-checked-by-hand), on a machine that GitHub hosts
- [How uwui reaches the GPU](gpu.md): no maker of GPUs is aimed at
- [Linux](linux.md), [macOS](macos.md), and [what uwui offers an application](offer.md)
