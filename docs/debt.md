# Known debt

This file holds the engine's known debt that is still open.
Each item says what is missing or wrong, why it stayed, and where it is followed, when it is: a milestone, a stage, an issue or an ADR.
The milestones to come, a file each in [`plan/`](plan), name the items that they settle by their bold titles; an item leaves this file once settled.
What the code does by choice, and its documentation says, is not debt.
Items that a contributor could take on alone are also GitHub issues, linked from the item; this file stays the reference.

## Decisions left open

Where two decisions of the past contradict each other, or leave a case out. Each waits for the owner, and is put when a milestone needs its answer: read the code and the decisions it
names again first, since one of them may have settled it. Once answered, it goes on its topic's [page of rules](rules/README.md), and leaves this list.

- **A save that holds a newer version of a type that the program knows:** the whole save refused, or that value alone left out ([ADR-0080](adr/0080-reflection-and-serialization.md), [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)).
- **A save in parts of which one is refused:** the whole save refused, or the others loaded ([ADR-0096](adr/0096-the-files-the-engine-reads.md), [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md)).
- **The cells of a large world:** computed from a level when it is cooked, or a file each ([ADR-0112](adr/0112-levels-saves-and-worlds-for-open-worlds.md), [ADR-0208](adr/0208-the-engines-promises-and-systems.md)).
- **The engine's frames drawn just in time:** on winit, today's windowing library, or once the engine stands on uwui's layer ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md), [ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)); [M6c.Q2f](plan/m6c.q2f.md) needs it.
- **Escape, and a press outside, on a floating panel:** whether they close it ([ADR-0404](adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md)).
- **Screen readers in *Hunna Wood*'s editor:** given as in the examples' editor, or left out as in the game ([ADR-0146](adr/0146-screen-readers.md)).
- **The budget of power on the owner's present graphics card,** which was set on the former one ([ADR-0193](adr/0193-first-measures-of-resources.md), [ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).
- **The shaders of the engine's own backends:** compiled ahead and shipped, or compiled as a program starts ([ADR-0066](adr/0066-shipping-dxc-beside-the-programs.md), [ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
- **The editor's texts:** through tables of translation from now on, or once uwui reads messages ([ADR-0207](adr/0207-what-slimeengine-is-to-become.md), [ADR-0284](adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)).
- **The royalty of a game that uses the services sold around the engine:** from the first sale, or above the threshold of the others ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).
- **uwui's, before its 1.0:** a stylus that acts as a mouse where a program does not read it ([ADR-0318](adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md), [ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)); an application's warm start within 100 ms or 150 ms ([ADR-0190](adr/0190-uwuis-requirements.md), [ADR-0192](adr/0192-the-budget-of-a-cold-start.md)); what a
  component shows without a look ([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md), [ADR-0356](adr/0356-one-base-look-in-uwui-every-other-look-its-programs.md)); whether an application may refuse the system's power saving ([ADR-0190](adr/0190-uwuis-requirements.md)); one seat whose pointer and keys are in two windows ([ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md), [ADR-0404](adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md)).
- **What passes from the engine to uwui:** the licence of engine code written again there at the port ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md), [ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)); under which terms `slime-color`, which stays here under MIT OR
  Apache-2.0, takes contributions ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)).

## What is missing or wrong

- **The engine's device reserves large blocks of video memory** ([measured at M6d.0a](measurements.md#m6d0a-the-renderer-against-the-canvas-and-a-program-on-uwui)).
  `slime-gfx`'s `Gpu::new` keeps wgpu's default hint, `MemoryHints::Performance`, whose allocator reserves its blocks at their largest.
  A game fills them; a small program that draws only an interface never does, and pays for them in video memory.
  uwui's desktop host opens its own device, by Vulkan, Direct3D 12 or Metal itself, and takes only the memory that its renderer asks for ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)): an application on uwui no longer pays, and `scripts/host-cost.py` measures its video memory.
  Smaller blocks may cost a game allocations in more pieces: not measured; followed at Stage 7's planning, with one memory budget for every load and renderer, [M7.6](plan/m7.6.md)'s, part 2.
- **What a load reads waits in staging memory until its copies are submitted** ([ADR-0118](adr/0118-the-task-pool-and-the-copies-to-the-gpu.md)).
  The renderer's uploader sends at most a budget of bytes per frame; nothing holds back loads that read faster.
  A load of many hundreds of megabytes keeps them in the CPU's memory while it lasts.
  The asset requests rank loads and stop those that nothing holds, but hold none back ([ADR-0128](adr/0128-asset-requests.md)).
  Each renderer has its own uploader: two renderers send twice the budget.
  The budget, and how many loads' tasks run at once, were measured on the owner's RX 6900 XT alone.
- **The development channel's bounds of memory are its carrier's, estimated, and leave room** ([ADR-0252](adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md)).
  The bytes unwritten and the connections welcomed are kept by `uwui-channel`'s listener, not by the core, until a second carrier; their figures are estimates.
  The game stops taking a connection's requests once its writer is behind, but what it took already is answered still: a connection's requests in flight may each bring an answer as large as a capture, which no bound counts until it is made.
  A reader blocked on its socket when the bound is passed holds the one request it read until it is not.
  A tool that sends a line that is not a message, then stays connected without reading, holds its place among those welcomed until it goes.
  A request's line costs many times its size while it is read ([`measurements.md`](measurements.md#m6d9a1b1-requests-in-flight)), and the game then holds the value and its request a moment, which no test measures.
  A tool that uses again a number that it has in flight gets the refusal under that number, which its own session reads as that request's answer; the core's tool never does.
  The values of events waiting to be written are not counted in the bytes unwritten: one of each event subscribed to, on each connection ([ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)).
  An event waits behind the message being written on its connection, which may be an image of 1 GiB.
  Followed at uwui's first stage, whose carrier of `uwui dev` is the second to keep the bounds, and which moves them into the core.
- **An agent's tool does not find an application in Apple's sandbox** ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)).
  Such an application, as every one of the Mac App Store, gets from macOS a folder of caches of its own, where it listens and no tool looks; with a long identifier, the path leaves no room for a socket's name, and it does not listen.
  Read in Apple's sources of OS X 10.9, the last published, and not tried.
  Followed at uwui's packaging for macOS.
- **An application on uwui alone gives agents no capture, and no tool starts one** ([ADR-0336](adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)).
  `uwui-desktop` answers the interface's family but `interface/capture_element`, which it refuses: it has no path that reads its window's image back from the GPU.
  An agent reaches such an application once the person started it and turned listening on; no tool starts one with a token, as `slime-mcp` starts a game.
  Followed at uwui's first stage, whose MCP library starts what it drives.
- **No test reads the pixels of the prompt and the mark on uwui's desktop host** ([ADR-0336](adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)).
  `uwui-desktop`'s tests click the prompt and the mark in a headless Yuna and on Windows' CI, where they find them in the interface's layout; that they show was seen by eye, on images of Yuna's screen, on 2026-12-24.
  `slime-app`'s test reads the engine's own pixels, `the_frame_rendered_holds_the_mark`.
  Nor does a test see that a host calls its channel where it must as a window closes, takes the focus, loses its device or its surface, holds its frames hidden while a request waits, or fails to draw the prompt: the parts are tested without a window, their calls in `host.rs` and `windowed.rs` read alone.
  Followed at uwui's first stage.
- **A cancelled `attach_program` leaves its prompt up** ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).
  `slime-mcp` gives the call up at once, but the thread that attaches waits on until the person answers or the client's ten minutes pass, its hello still asking; an agent that tries again meanwhile is asked about behind it.
  `uwui_channel::Client::attach` cannot be cancelled yet; followed at uwui's first stage, whose MCP library carries a cancel to its carrier.
- **`uwui-channel` writes its files and reads their version itself** ([ADR-0333](adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)).
  Its grants' documents are written whole by a writer of its own, the third beside `slime-files`' and `uwui-desktop`'s crash directory's, and their `version` node read by a reader of its own, the second beside `uwui`'s: it may depend on no crate of the engine's nor on `uwui`.
  Its writer syncs the file and, on Unix, its folder, and locks the document while it reads it again and writes it; it keeps no backup, which `slime-files` does not either for such small state.
  Followed at uwui's Stage 1, where one small crate of uwui's writes and reads such files for the others.
- **One measure still runs in a headless sway, three others have no baseline in Yuna** ([ADR-0337](adr/0337-yuna-in-westons-place.md)).
  `scripts/host-cost.py` starts sway, and moves to Yuna at its next measure, against a new baseline.
  `scripts/start-times.sh`, `scripts/resources.sh` and `slime-mcp`'s `answer` test, run by hand, run in Yuna; the figures in [`measurements.md`](measurements.md) were taken in Weston, and none compares across compositors: their new baselines on the measuring machine are not taken yet ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).
- **No compositor of the series lacks the protocols that Weston lacked** ([ADR-0337](adr/0337-yuna-in-westons-place.md)).
  Weston gave integer scales alone, `CLOCK_MONOTONIC_RAW` as its presentation's clock, and neither `wp_cursor_shape_v1` nor `xdg_activation_v1`.
  An image drawn at an integer scale, and a time of that clock placed on the host's, are tested in `uwui-windowing` without a compositor.
  Nothing tests the scale read from the outputs that a window lies on, where the compositor prefers none for its surface, nor the desktop host's start where either protocol is missing.
  Followed when a compositor of the series lacks one of them, or a person's report names one that does.
- **`uwui-windowing`'s X11 test is linted by no one**.
  It is declared `test = false`, which `--all-targets` leaves out, and `scripts/check.sh` names the others of its kind but not this one: clippy finds 66 faults there, nearly all an `unwrap`, which the workspace's lints refuse.
  Found at M6d.7c3a; it compiles and runs in the series' column of X11. Followed by its own change: the faults fixed, then the test named in `scripts/check.sh`.
- **A test of the channel's subscriptions fails on Windows now and then** ([ADR-0254](adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md)).
  `a_subscription_cancelled_before_its_answer_is_answered_so_and_starts_nothing`, `slime-channel`'s until M6d.9a3a2b and `uwui-channel`'s since, failed twice in a row on `feeb792`, then passed on `e3ba654`, the same binary passing on `b1bd343`: the cancel of a subscription was not seen in ten seconds.
  The test sees the cancel only while the connection's writer, blocked by an answer of 32 MiB that the tool does not read, has not taken the subscription; if the system lets the writer write it whole, the writer takes the subscription at once, and the cancel is gone before the test looks. Not confirmed.
  Its failure now says the bytes unwritten, the items to write and the cancels: 0 bytes unwritten confirms it, and the test then needs a writer held otherwise than by the system's buffers.
  It failed so on 2026-12-14, on M6d.7e2b1's run of `d91d25a8`: "0 bytes unwritten, 0 items to write, cancels {}, the connection open", which confirms it.
  Followed at the next failure, by track A, whose milestone in progress takes it.
- **`slime-mcp`'s connections to a program cannot be cancelled while they wait for its welcome** ([ADR-0274](adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md)).
  `slime_channel::Client::connect` waits up to 600 s for the program's welcome, its answers' time, and nothing cancels it; three of the server's connects take it: `start_game`'s, `drive_played_game`'s, and the one that replaces a connection broken.
  A start given up while it connects kills its program only once the welcome came: a program that said where it listens and then never welcomes runs on that long once `stop_game`, or the call's cancel, gave its start up; the server's other calls answer meanwhile, and a new start runs.
  The server's end waits for these threads too, as its runtime ends.
  No test gives a start up after its program said where it listens: that needs a program that welcomes late, which the channel's listener cannot be.
  Followed at [M6d.12](plan/m6d.12.md), the stage's audit, which weighs a welcome bounded by a shorter time, for every tool of the channel.
- **`slime-mcp` writes a capture's answer on its one thread**.
  `uwui_mcp::image` encodes a capture as PNG, and in base64, on a thread that may block; rmcp then writes the answer, the base64 text with it, on the server's runtime, which has one thread: some tens of MB for an image of 4K, which hold the agent's other calls meanwhile. Not measured.
  Followed at [M6d.12](plan/m6d.12.md), the stage's audit, which measures it before weighing a fix.
- **`deny.toml` ignores the advisory that chrono is unmaintained** (RUSTSEC-2026-0543, [ADR-0006](adr/0006-dependency-policy.md)).
  rmcp 3.9.0, on which `slime-mcp` and `uwui-mcp` stand, depends on chrono with no feature to leave it out, and so does the schemars that it turns on; no release of chrono replaces it.
  The MCP servers alone link them, never a game; the advisory names no vulnerability.
  Followed at each update of rmcp: the ignore goes once a release no longer depends on chrono; [M6d.12](plan/m6d.12.md), the stage's audit, checks it.
- **The budget of a frame for the tools' requests is not measured from input to present** ([ADR-0252](adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md)).
  It is measured by a headless run's frames with agents at the channel's bounds; `scripts/input-to-present.sh` starts its programs without a channel, and gives no agent.
  A frame takes one request of each connection whatever the budget; a page of a list takes its share of it past a floor of visits, so that seven agents listing make frames of about 1.7 ms, 1 ms of it the measure's rest ([`measurements.md`](measurements.md#m6d9a1b3b1-lists)), where they made frames of about 4 ms before; a request of another kind that costs much, as a capture, still takes what it costs.
  Followed at uwui's first stage, whose measures of input to present run on uwui's own host, with its agents.
- **A key that the interface keeps from the person's own action says nothing on the screen** ([ADR-0382](adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)).
  Enter on what an agent focused, or in a palette that an agent had a hand in, runs nothing that asks the person: the log alone says why, and a person who does not read it presses again. The reason that an action cannot run now (`Ui::unavailable`) is not shown on what it greys either.
  uwui writes no words of its own to a person but those that the program gives it; followed at uwui's first stage, with its own texts.
- **Nothing checks that an action's name never comes back for another** ([ADR-0382](adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)).
  `Actions::new` sees one version's set alone; a record of the names that a program gave, held by a test, would.
  Followed at [M6d.12](plan/m6d.12.md): no name is promised before a first stable version.
- **Two helpers write an error and its causes on one line** ([ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md)).
  `slime_app::error_chain`, for a program's log, and `slime_channel::why`, for a tool, which `slime-mcp` takes, write the same, the first leaving out a cause whose text the chain holds already.
  The build for shipping links no `slime-channel`, and `slime-channel` lies below `slime-app` and links no logging: neither can take the other's.
  Followed at [M6d.12](plan/m6d.12.md), the stage's audit, which triages every item and weighs here a crate below both that the build for shipping links.
- **The core for agents writes a float that is not finite as `null`** ([ADR-0246](adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)).
  JSON holds no other; a family's float reads `null` as a fault, so such a float is refused where it is read, not where it is written, and a family holds no optional float, which would read it as none (`uwui_agent::write`).
  Followed at uwui's first stage, whose carrier of the core writes its messages.
- **Some answers that may grow are not paged** ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).
  `editing/history` gives its steps and its selection whole, `world/entity` an entity's components whole, `play/report` a report whole, `play/pick` and `world/entity` an entity's identity and name whole: past the tool's line, each is `TOO_LARGE` for good.
  A cursor of elements grows with the depth of the tree: past the depth that `uwui_agent::page::MARGIN` gives, a page for a tool whose line is short may pass that line, and the list stops there.
  Followed at uwui's first stage, whose families page what can grow.
- **A page of a list costs more than what it gives** ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).
  A page counts its items' JSON as it makes them, and the listener counts the answer again (`Outgoing::answer`), outside the page's share of time: for a page of the editor's journal, the whole text again ([`measurements.md`](measurements.md#m6d9a1b3b2-the-editors-journal)).
  An element visited is made into its whole meaning, its value and its description copied, before the filter reads its role and name; an entity visited has its identity and name copied and lowercased.
  Followed at uwui's first stage, whose carrier of the core counts once, and which benchmarks its walks.
- **A page of the editor's journal is read on the editor's thread** ([ADR-0265](adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md)).
  Its work stops once its share of the frame has passed, past a floor of 4 KiB of text, the first of its reads, but a read from a slow or remote disk, a NAS, may still take a frame; a file out of the system's cache costs more ([`measurements.md`](measurements.md#m6d9a1b3b2-the-editors-journal)).
  Pages that wait at the journal's end read nothing until it grows; then each page that they ask, those of the same cursor and bytes once, reads its floor in that frame ([ADR-0310](adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md)).
  Reading it on another thread needs a `Editing::edit` that answers later.
  Followed at [M6c.Q2f](plan/m6c.q2f.md), which holds the editor's frames to the display's rate.
- **A host lets the waits on elements go itself** ([ADR-0312](adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md)).
  `uwui::agents::Waits` checks a target's waits only after its frames, and `Ui::remove_target`, which removes a target's roots, leaves the waits that a `Waits` holds on it, and the readers of meaning made on it, each one of the interface's 64 slots: a host of several windows cancels the waits of one that closes, and drops its readers, itself.
  A `Waits` dropped while it holds waits leaves their readers of meaning in the interface: `slime-app` clears its own as its run stops, but not after a panic, which calls no `stop`; a host that keeps its interface past a panicked run keeps those readers ([ADR-0316](adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md)).
  Followed at uwui's first stage, whose hosts hold several windows.
- **Two of `slime-app`'s calls for the interface's waits are untested** ([ADR-0316](adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md)).
  The windowed driver's call that clears the waits as the run stops (`Frames::stop` in `stop_both`) shows nothing outside the process; the check after `extract` answers the editor's waits before the drawing, which only `slime-mcp`'s measure `answer` shows, about 6 ms sooner at rest, and the only one when a frame draws no image.
  The channel's tests call `DevChannel::stop` and `check_interface` themselves; no `slime-app` test runs a windowed run with a development channel.
  Followed at uwui's first stage, whose host and its tests take these calls over.
- **No test tells when the editor's window acts** ([ADR-0364](adr/0364-the-world-changes-in-its-steps-and-by-commands-between-two-of-them.md)).
  It acts on what the user asked in its `update`, so that it shows in the image of that frame; were it done in `extract`, an image later, no test would fail: `slime-app`'s check the order for a presentation of their own.
  Followed at [M6c.Q2f](plan/m6c.q2f.md), which measures the editor's frames.
- **`slime-app`'s tests of the channel fail now and then under a heavy load**.
  Run four at a time while another project's builds held the machine's load near 40, a test's game ended its connection early (`UnexpectedEof`), on the commit before M6d.9a2c2 as after it, and once a cancelled edit's answer came past its 30 s; at rest they pass. Not diagnosed; a guess, not checked: the listener's threads that write the answers are not joined before the process ends, so that an answer given as a run ends may be lost. Reproduced in seconds by three runs of the integration test `channel` at once under a load near 20: on the commit before M6d.9a2c4b as after it.
  It failed so once in CI's `check (headless)` on 2026-12-14, `a_page_that_waits_holds_its_place_at_rest_until_the_step_after_it` on M6d.9a3a2c1's `3c39d649`, and passed when run again and 25 times on the Steam Deck.
  Followed at [M6d.12](plan/m6d.12.md), the stage's audit.
- **Part of the core's messages is described by hand** ([ADR-0308](adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).
  The envelope, written by two private types, and the replies to `subscribe` and `unsubscribe` are lines that the core's test writes by hand; the parameters of `subscribe`, typed for their description, are still read by hand, to say what is wrong with each name.
  A change of them escapes the test, which a review catches; so does a field read or written by a function of its own, which `schemars` describes as its type says.
  Followed at the milestone of `uwui dev`'s carrier, which adds the minor to the descriptions ([ADR-0278](adr/0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md)).
- **The process's number that binds the cursors has no randomness on the web** ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).
  `slime-channel` draws it with `getrandom`, falling back on `std`'s hashing keys, which are not random on `wasm32-unknown-unknown`.
  Followed at the web's carrier, which draws it from its host.
- **The development channel scripts keys only, and captures windowed runs only** ([ADR-0122](adr/0122-the-development-channel.md)).
  A tool presses and releases keys, not the mouse nor text; an agent reaches an interface through its elements' actions ([ADR-0143](adr/0143-what-agents-see-of-the-interface.md)).
  A run without a window has no image to capture.
  The channel measures frame times and the reports that a game gives, its views' statistics among them.
  A component's reference to an entity without a persistent identity is read as no entity, `""`, and written back so.
  A window's image carries the copy-source usage wherever the system offers it, at every frame, captured or not; its cost to a driver is not measured.
  Each later milestone exposes its system to the channel ([ADR-0116](adr/0116-stage-6-in-two-halves.md)).
- **The first frame that draws shadows costs more, and more still while a scene loads** ([ADR-0074](adr/0074-uploading-textures-without-holding-up-frames.md)).
  It makes the renderer create its shadow atlas and its frame again.
  During a load, the GPU, busy with the load's copies, presents that frame late: past 33 ms in some runs, measured before M6a.2.
  M6a.2 budgets the copies once a frame is drawn, not those before the first frame, which it waits for; not measured since.
  *Hunna Wood* draws shadows from its first frame.
  Creating the atlases with the renderer would remove it, at a cost in memory for every program, shadows or not.
- **The zone costs up to 8 s per frame on lavapipe**, the checks' CPU driver; the RX 6900 XT takes under 2 ms.
  Most of it goes to the sun's four 2048 × 2048 shadow cascades, through which thousands of overlapping leaf cards are drawn with a shader that discards.
  The checks run the game for one frame by day, one at night, two around a lost device and one resumed from the save fixture.
  Smaller oak cards, four times as many (M4b.8), changed it little: the day's shadow pass took 6.0 s instead of 6.2 s, in a release build.
  Leaves that cast no shadow in the farther cascades would lower it; to measure with views of the zone.
- **`cargo test` leaves out the tests of the cooked zone**: they need the zone fetched and cooked, so they are ignored (`#[ignore]`).
  `scripts/check.sh` and CI's `windows (game)` job fetch and cook the zone, then run them (`cargo test -p hunnawood -p hunnawood-editor -- --ignored`).
  `slime-mcp`'s session tests, agents' sessions through the MCP server, are tests apart (`test = false`) that `scripts/check.sh` runs on Linux alone.
- **The editor draws at most 60 frames a second** ([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).
  No program changes `AppConfig::max_frame_rate`, 60 by default: on a display at 240 Hz, an input during motion waits for the next frame of that schedule.
  Its input to present in motion passes its budget of one frame ([`measurements.md`](measurements.md#m6cq2d-ryzen-7-5800x-and-rx-6900-xt)).
  The editor and applications are to draw at the display's rate: uwui's desktop host from Stage 6d, the editor at M6c.Q2f.
- **The rest of an application on uwui is measured on Wayland alone** ([measured at M6d.0b](measurements.md#m6d0b-a-program-on-uwuis-start-and-rest-measured-from-outside)).
  The `widgets` example, which [ADR-0180](adr/0180-one-canvas-and-the-frameworks-foundations.md) names, moves two progress bars without end and draws 60 frames a second.
  Since M6d.7a1, `uwui-desktop`'s `application` example is checked at rest in Yuna, sway, KWin and Mutter, none of its threads waking in 10 s ([`compositors.md`](compositors.md)).
  Its rest is measured on Wayland since M6d.7a2c1: no frame, no wake-up, no time on the processor ([`measurements.md`](measurements.md#m6d7a2c1-uwuis-desktop-host-measured)); on X11, it is checked under Xvfb since M6d.7b1, not measured, and Xwayland is checked by hand alone; on Windows, it is checked on CI's runner since M6d.7c1, each thread's cycles unchanged in 10 s, not measured.
- **uwui's desktop host shows the compositor's cursor where `wp_cursor_shape_v1` is missing** ([ADR-0273](adr/0273-m6d7a2-cut-in-three-waylands-keyboard-cursor-scale-and-activation.md)).
  The interface's shapes, the I-beam over a field and the arrows over a splitter, show only through that protocol, which every compositor of the series on Wayland gives; elsewhere the cursor is whatever the compositor last showed.
  Drawing a theme's images needs `wayland-cursor`, a dependency put to the owner once a compositor of the field lacks the protocol.
- **On X11, uwui's desktop host's touch and layouts reach no test against a server, its scale is one for the screen, and a pointer grabbed elsewhere can leave it told focused** ([ADR-0313](adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md)).
  Xvfb has no touch device and XTest makes none: XInput 2.2's touches are translated by tests without a server (`crates/uwui-windowing/src/x11/touch.rs`), and reach a window nowhere in CI.
  A layout switched, and XKB's `NewKeyboardNotify` of a new keymap, reach no test against a server: the core protocol's keymap that the tests change gives one layout, and loading a keymap of two through XKB's `GetKbdByName` was not tried; XKB's state is translated by tests without a server.
  The scale is the X resources' `Xft.dpi`, one for the whole screen: a window moved to a display of another density keeps its scale.
  Where the server's focus follows the pointer, another client's grab of the pointer through XInput2 that ends over another window tells the window nothing: it stays told focused, and a modifier typed into the other window is told to it, until the pointer crosses its border again; no key reaches it meanwhile. Recorded rather than followed by asking the server where the pointer is, the owner's choice of 2026-11-20.
  Followed by the owner's check by hand under Xwayland ([`PLAN.md`](checks-by-hand.md)); a scale per display with uwui's first stage, if a person asks for it.
- **uwui's desktop host on Windows draws on the signal rather than just in time, unmeasured on a graphics card, may hold a covered window wrongly or late, reads its keys and pointers through calls not seen in CI, and runs in CI on one display without a GPU** ([ADR-0317](adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md), [ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md), [ADR-0322](adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md)).
  The keys and the focus come from Windows' messages, touch and the pen from its pointer messages, since M6d.7c2 ([ADR-0318](adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md)): their translation is unit-tested, on every platform for the keys; Windows' order of a press's character messages, the time that AltGr's Control shares with the right Alt, `GetKeyState` at `WM_SETFOCUS` and after a modal loop, and that answering the pointer messages stops Windows' mouse messages of them are read in Microsoft's documents, not seen. CI types plain keys into the example and presses its F11; French's and the international layout's dead keys, AltGr, both Shift keys, Alt+Space, Alt+F4, F10 and the media keys were seen once on hosted machines ([H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)), and no test keeps them; a touch screen, a pen, and Win+V, which Windows Server lacks, are checked by hand.
  Of two Shift keys held, the first let go is told released at the second's release, which Windows tells alone, or sooner at a turn where `GetKeyState` already finds it up.
  A key held across Win32's modal loop of a move, a resize or the system's menu is forgotten: its release afterwards is told alone, as a key held as the focus comes; a modifier's release whose press the layer did not tell is not told, the modifiers telling its state. A release told alone is not paired, which the Linux layers do not promise either.
  A `WM_POINTERCAPTURECHANGED` that names the window itself, which Microsoft says internal processing can send, keeps the pointer: whether Windows then tells its lift is not seen; a finger that it would leave held is checked by hand with the touch screen.
  A dead key that Windows keeps across a change of the focus or of the layout gives the next key's press its character, and Space after it the dead key's, which Windows types: it keeps it from one window of the program to another, and spends it in another program's (seen on 2026-12-25). While AltGr is held, Windows' state does not tell the person's own left Control from the one that AltGr adds: it is told released.
  The layout's table, 2,048 calls of `ToUnicodeEx`, is built as the window opens and again at each change of layout; its cost at the start is not measured.
  A pen that Windows cancels, or whose capture another window takes, lets the mouse leave without its release: uwui gives up a mouse's press only at its next press, so that a drag that the pen began follows the mouse until then. A move of the mouse that Windows makes of touch without its signature, which another framework's report describes, reaches the host as the mouse's. Each point's time is the performance counter's, the host's own clock, but given as anchored: `uwui-time` has no source yet for a clock that the host knows.
  Its frames start on the signal, not just in time, unless `UWUI_JUST_IN_TIME=1` asks it, since M6d.7c3b ([ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)): the gain, input to shown and the frames missed, was measured on no graphics card, as the hosted machines have none, so that the default waits. `scripts/windows-host-times.ps1` makes the measure in about two minutes, in the virtual machine that the owner may give the graphics card, or on any Windows PC that has one ([checks by hand](checks-by-hand.md)); its result decides the default, in an ADR.
  No frame drawn just in time was seen on Windows: WARP's last longer than half a period, which keeps them on the signal, so that the rule of the miss runs on a model alone (`pacing`'s tests), and nothing tests that the variable, and the period that DXGI's refreshes tell, reach the pacing: without either, frames would stay on the signal. When an image showed is read on `windows-2022` in CI, whose GitHub image will one day go, where DXGI tells it: `windows-2025` gives no time. What a real driver tells is not seen: several displays, which Microsoft calls unreliable, a variable refresh, a window on a plane of its own, and Hardware Flip Queue, which may need a `DwmFlush` that the host does not make. The last image shown alone is told: one followed by another before a reading is left out of the trace.
  A window covered whole by others holds its frames since M6d.7c4, computed from Windows' events and the windows' rectangles by a rule that cannot see everything. A window seen through a translucent window that Windows describes as opaque, drawn through DirectComposition with alpha or with a redirection bitmap's alpha, is held while seen, as through Windows Terminal at an opacity (seen on 2026-12-25), which ADR-0322 names as a reason to reconsider its rule; so is one that another program captures (a screen's sharing, a recording) while it is covered, which no API tells. `UWUI_COVERED_DRAWS=1` keeps such a window drawing; the application's own choice, with a game that must go on while hidden, waits for uwui's first stage. A borderless window that fills its display, in the foreground, covers: a surface of the shell's or an overlay of that shape whose class the rule does not know would hold a window seen through it; the classes of Alt+Tab, the tasks' view, the taskbar's previews and Snap Assist were read on Windows Server 2025, whose shell is Windows 11's; those of Windows 10's shell come from Chromium's source, and Game Bar, which the server lacks, was not seen. An event that Windows does not tell, as a cover made translucent, is found by the walks made while the window is held, seconds later; a window that comes over the one followed without an event that the hooks hear keeps it drawing. Windows' moves are heard for a bounded number of processes. Windows gives a layered window a region of many rectangles, as CI's runner shows: an opaque layered window covers nothing, as in Chromium. The watch, and its hooks, end as the host waits without a frame asked and without a deadline soon: an application whose frames come further apart than that, on a timer, is never held, and each of its frames walks the windows anew. A click's end anywhere, which ends a capture, walks the windows while the host draws, as Chromium does for the taskbar's list of buttons, which ends one. The walk's cost among many windows is not measured; CI's runner has few. CI covers the example with a window of the test's own, opaque, partly, translucent, hidden, shown and closed, and previews it by Alt+Tab, on one display; the taskbar's previews, the tasks' view, a window at a scale of 150 %, and a window and a browser that fill the display without borders were seen once on a hosted machine; several displays are checked by hand. One cover's thread follows every window of the run since M6d.7e1b, the program's own among those that cover, their events told by their procedures ([ADR-0325](adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md)): a window that the program makes outside the layer, as a system's dialog, is walked but its events, which the hooks skip as the program's own, are not heard, so that its move is found by the walks made while a window is held. A window minimized, cloaked, its session locked or its display off holds its frames since M6d.7c3a; CI posts the lock's message and has the example cloak its own window; a cloak by the shell, on another virtual desktop, a session really locked or disconnected and a display off were seen once on hosted machines, the frames stopping and coming back each time. One cloak's hook serves every window of the run. A registration that Windows refuses leaves its reason unheard, with a warning: the session's lock, which may fail early in a log-on, is not tried again. A window that opens in a session already locked is held where another window of the run was told the lock; else it is not held until the session changes: Windows tells the lock's changes alone. The cloak's hook follows the program's own windows, so that other programs' cloaks wake nothing.
  Windows' notice of a resume turns the loop at once since M6d.7c3a; CI posts the suspend's and the resume's notices. Whether the clocks part on Modern Standby, and whether Windows tells the suspend there before it freezes the program, are not known: the time since the suspend's notice may then be short of the time frozen. A real sleep and hibernation are checked by hand.
  A deadline armed before a suspend is a relative waitable timer, assumed to count the sleep as the performance counter does; not checked.
  The application's identity is not used: Windows groups the windows by their program.
  Filling the display is tested as the window opens, and through the example's F11 on CI's runner, there and back at one scale; a refused activation turned into a flash is not: seen once on a hosted machine, through the example's F8 and F9.
  A window that fills its display follows a change of its display's scale, not of its size alone, which `WM_DISPLAYCHANGE` tells the signal only: after a change of the display's resolution it keeps its size until it leaves the display. Leaving it, it comes back at its place, at the size in logical pixels that it had there, at the scale of the display that then holds it; the arithmetic is unit-tested, its way back seen in CI at one scale, and once across a change of scale on a hosted machine. A window that Windows had snapped to a side comes back at its place before the snap (seen on CI's runner), Windows' placement holding that one.
  A window may keep a wrong size after two changes of its display's scale close to each other: Windows, not done with the first, sizes the window once more by itself, by the ratio of both scales, without a word of it (a `WM_WINDOWPOSCHANGING` alone, no `WM_DPICHANGED`). A free window loses or gains a pixel or two; a snapped one may fall to two thirds of its size, or lose its place. Traced on a hosted machine on 2026-12-25: it resized after 19 of 59 changes 0.3 s apart, never after 120 changes 1 to 3 s apart; in CI, on a busier machine, once after a second; on 2026-12-26, a second apart, on two hosted machines of eight, and 4 times in 15 on one, never in 30 on two others; on 2026-12-27, once 3 s apart, in CI, a snapped window: CI's test of it fails so at times. The pixels missed by a snapped window earlier that day probably have this cause. Nothing corrects it: no documented sign tells this resize from one that is wanted. Whether a dock that changes the scale twice shows it, and whether other programs' windows suffer it, are not known: to be looked at on a Windows PC.
  Windows gives the mouse's moves coalesced, one a message; the points between, which `GetMouseMovePointsEx` keeps, are not read, nor the points of touch and the pen that Windows coalesces into one pointer message, which `GetPointerInfoHistory` keeps.
  The vertical blank followed is the one of the display that holds most of the window; a window across two displays draws at that one's rate.
  A Windows session's end gives the application its `stop` within `WM_ENDSESSION`, never held back, since M6d.7c3a; CI sends the messages; a real log-off was seen once on a hosted machine, the application stopping in it; a restart is checked by hand. A `stop` longer than Windows' limit, which `App::stop`'s rustdoc gives, may be cut short when the person or Windows ends the program. An end told while the host's own turn runs, which pumps no message today, is left to Windows without `stop`. After `stop`, the process ends at once through `TerminateProcess`, as Chromium ends it: no library's handler of a process's exit runs, as one could wait for a thread that Windows already stopped. An end that comes after the window closed, while `stop` runs, ends the process within five seconds, as Windows ends a program without a visible window. The application is not registered for a restart after an update (`RegisterApplicationRestart`, its command line its own), nor does the host read the battery saver's state (`GUID_POWER_SAVING_STATUS`): both followed at uwui's first stage. The engine's host still leaves the end to Windows ([ADR-0012](adr/0012-clean-shutdown-on-termination-signals.md)).
  Closing the console that the program runs in ends it at once, with no clean end (the application may begin its `close_requested`, but its `stop` is not assured): Windows ends the process as soon as `ctrlc`'s handler returns (`crates/slime-app/src/signal.rs`, [ADR-0012](adr/0012-clean-shutdown-on-termination-signals.md)), and the handler does not tell that event from Ctrl+C. Ctrl+C and Ctrl+Break ask. Asking for the close needs a handler of Windows' own, or a dependency: the owner's to decide.
  Not checked on Windows: whether the driver's wait for a vertical blank blocks or returns while the display is off, which ADR-0317 assumes it returns, so that a display's signal's thread ends within a period as the run ends or its display goes; and the resolution of `GetMessageTime`, which the mouse's times are anchored from: the system's tick, 15.6 ms by default, would give them in steps.
  The layer turns the host from Win32's loops of a move or a resize, which `WM_ENTERSIZEMOVE` starts. Windows' own wait after a press on the window's title, before its move begins, takes no message of the layer's: its frames and a termination signal wait for the move to begin, about half a second by winit's account; on a hosted machine, on 2026-12-25, no frame came from 0.3 to 0.6 s after the press, then they went on. Windows' loops while a button of the title (close, minimize, maximize) or the right button on the title is held take none either: they wait for the button's release. Since M6d.7e1b, every window of the program waits so, not the pressed one alone. With uwui's own bar, whose buttons answer the press themselves, the frames went on there while the close button or the right button was held; Windows' own caption was not tried.
  CI's runner has one display at 96 dots an inch, and no GPU; a test changes the display's scale there, by a call that Windows does not document (`DisplayConfigSetDeviceInfo`, of the kind -4), which an update of Windows may take away: two displays and a real driver's vertical blank run by hand alone.
  Followed by the owner's [checks by hand](checks-by-hand.md) on a Windows PC.
- **uwui's desktop host's notice of a resume on Linux is tested through a clock set, not a suspend** ([ADR-0315](adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md)).
  The kernel cancels the layer's timer on `CLOCK_REALTIME` as the system resumes or its clock is set: CI's headless job sets its runner's clock through `sudo`, and no test suspends a machine, so the kernel's call at a resume, `timerfd_resume`, is checked by hand alone.
  A suspend to idle whose timekeeping keeps running, as without a driver of the processor's idle states, is not told: the kernel measures no sleep.
  A step of a runner's wall clock while `uwui-desktop`'s rest test watches wakes the loop once and fails that test, which has no retry; its message names the step.
  The host's call of `Session::resumed` in its turn, before the turn's inputs, is checked by review alone: no test drives the host on a fake platform (the item on `Handler::closing` below).
  Followed by the owner's check by hand of a real suspend, deep and to idle, on Wayland and under Xwayland ([`PLAN.md`](checks-by-hand.md)).
- **uwui's desktop host's X11 layer runs under Xvfb alone, with a software driver** ([ADR-0311](adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md)).
  Xvfb has no window manager and no display: the window's requests to a window manager, RandR's period and a GPU's driver presenting through Present run nowhere in CI.
  The images shown are matched to the images asked by their order, which holds only if the driver presents each image asked once, through Present (`crates/uwui-windowing/src/x11/frames.rs`); lavapipe copies its images without Present, and tells none.
  A present that never reaches the server, as one the driver refuses or drops as it makes its swap chain again, a resize being the likeliest moment, would shift every later image's time onto the image before its own, a refresh late, for the rest of the run; the host cannot tell such a present, since wgpu's present returns nothing. Forgetting the images asked at a resize was tried and dropped: a present still waiting in the server at a resize is told after it.
  Where a window manager names itself, the layer's own hint of filling the screen, written before the map, is told as the window's state until the manager writes its own; one that never does leaves it for good.
  The loop's read of libxcb's queue before it waits is checked by review alone: no test makes events arrive while a reply is awaited.
  Followed by the owner's check by hand under Xwayland ([`PLAN.md`](checks-by-hand.md)).
- **uwui's desktop host's frames drawn just in time are measured in a headless sway alone** ([ADR-0309](adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)).
  Its margin, its prediction and the frames that miss are measured where wlroots' headless output composes on a timer, and composes a late image when it comes rather than at the next refresh as a display does.
  How a real compositor shows images composed while frames run and from idle, the lags that the host learns apart, is reasoned, not observed.
  A real display, under a variable refresh too, is checked by hand on the owner's machine, the frames that missed counted in a trace ([`PLAN.md`](checks-by-hand.md)).
- **uwui's desktop host measures the display's period where the compositor tells none** ([ADR-0227](adr/0227-the-time-that-motion-reads.md)).
  Where `wp_presentation` tells a period of zero, the Wayland layer gives the current mode's period of the output that the image was in step with, since M6d.7e1a; where that output gives none either, as a virtual one may, the period is the median of the frame callbacks' gaps while frames follow each other, as before M6d.7a2c2 ([`compositors.md`](compositors.md)).
  Which headless compositor's output tells a mode is not recorded: the series' row tells the presentation's period alone.
  The grid is anchored on every presentation, also those without the `vsync` flag, whose times the compositor takes in software.
  Followed by the series, whose row of the period told reads the host's own from M6d.7e2's work on Wayland.
- **uwui's bar is uwui's on Linux and Windows, its shadow unmeasured on a compositor** ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md), [ADR-0328](adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md), [ADR-0332](adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md)).
  The frame shows its margins, shadow and rounded corners on Wayland since M6d.7e2b2; a solid frame's edges are a band of four logical pixels of the window's own, which the content's border loses to the resize.
  Yuna takes the server's side of xdg-decoration and draws no bar: `scripts/check.sh` never shows uwui's frame, which CI's series alone tests, under Mutter.
  No test reads the shadow's pixels on a compositor's screen since Weston left the series ([ADR-0337](adr/0337-yuna-in-westons-place.md)): Mutter's headless output keeps no image to read, and Yuna leaves no window its own frame: it answers xdg-decoration with the server's side always, tells every window that it is tiled on its four edges, and cuts a window to its geometry as it draws it.
  What uwui draws is tested without a compositor (`uwui-render`'s `drawing` test). Followed by Yuna, asked for an option of tests that leaves the frame to the program.
  A tiled side has no margin, so no edge: a tiled window is resized from its shared side by the compositor's own means alone, where libadwaita keeps a transparent margin there.
  A floating panel's place is kept in the target's pixels, its margins included: it moves by the margins against the content as the window is maximized or restored.
  The minimal tier's machine keeps the shadow, unmeasured; what the compositor pays to blend the margins, and the power, are unmeasured: they need a compositor on a real display, the owner's machine, out of service since 2026-12-12, then GNOME's by hand ([`PLAN.md`](checks-by-hand.md)).
  The opaque region spares the compositor the window's inside.
  On Windows, uwui's bar lies within Windows' own frame ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)). A finger held on the button of maximizing is told to uwui alone: whether Windows would show Snap Layouts to it is not looked into, and the pen's and a finger's contact there are checked through injected ones alone. Snap Layouts are seen on CI's Windows Server 2025 alone, whose shell is Windows 11's: Windows 11 itself is unchecked. macOS's bar comes in uwui's layout at M6d.7d4.
  Windows 10's top, without DWM's visible border, is unchecked: CI's runner is Windows Server 2025, whose shell is Windows 11's.
  A maximized window's buttons stop short of the display's corner, by the bar's padding: a press in the corner itself falls on the caption, where Windows' own buttons reach it.
  CI does not check an auto-hidden taskbar under a maximized window, a scale changed while maximized, the pen on the bar's caption, a menu closed by a press on the caption through the layer, or Narrator reading one bar: by hand ([`PLAN.md`](checks-by-hand.md)).
  The buttons are fixed, minimize, maximize and close: the desktop's own layout, GNOME's `button-layout` read through the portal, waits for the desktop's settings, at uwui's first stage ([ADR-0380](adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md)).
  Weston gives no window's menu, which a secondary click on the bar then does not show, and no cursor's shape over the edges.
  The bar's height is a constant of uwui's, `BAR_HEIGHT`, not a token of its themes: the host adds it to a window's size before the interface is styled.
  The bar's direction is the window's root's as the frame is first given; a root that changes its direction later leaves the buttons where they were.
  A finger that moves a window is tested on the layer's records alone, not in the series, which gives no touch: by hand on the Deck ([`PLAN.md`](checks-by-hand.md)).
- **uwui's desktop host gives Windows' input methods one place to compose and one box, and some of them were not tried** ([ADR-0389](adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md)).
  A method that moves the caret alone, without an edit, moves nothing: no edit says it, and TSF is told the caret's place back.
  Whatever part of the text a method asks the place of, it is given the caret's box, or that of the clause being converted; it is told no character under a point of the screen, so that a method cannot be pointed at a word.
  The clause being converted shows under a thicker line, as on Wayland; the other looks that a method gives its clauses, their colours and their dotted lines, do not show.
  TSF reads the text that the host tells, 4,000 bytes on each side of the selection: a method that would read further finds the text's end.
  What the program writes in a field while a method composes reaches the method once it ends: a completion that it offers meanwhile rests on the text before.
  A secret takes neither the emoji panel nor dictation, as in Windows' own fields.
  Dictation, which needs a microphone, Microsoft's Bopomofo, which composes nothing on the hosted machine, in its Notepad either, a second screen and scales above 100 % were not tried: by hand ([`PLAN.md`](checks-by-hand.md)). Windows Terminal's contributors saw Bopomofo stop composing once another program had taken the keyboard in the middle of a composition: tried first.
  Until TSF hears that the keyboard is the program's, a moment after the first field that takes text, no method has the keys: a word typed in another field within that time stays in Latin letters.
  Where a program put its thread in COM's apartment of several threads, no method writes, and the log alone says it.
  No test reads a clause that a method marks by its look, which TSF refuses to a method that a test plays: seen with Microsoft's Japanese one, by the log and by the thicker line.
  Two edits taken in one turn are told back to TSF as the second undone, then done again: the text ends right, a place that a method keeps in it collapses. TSF told once a turn, as Wayland's compositors are, would settle it.
  A method that kept a composition alive once it is empty would hold the host's word back, and edit at the wrong place once the person moved the caret; none of Microsoft's does.
- **uwui's desktop host has no clipboard on macOS, no input method on X11, and loses a copy where the desktop keeps none** ([ADR-0379](adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md), [ADR-0384](adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md), [ADR-0380](adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md)).
  On macOS, fields copy and paste nothing until M6d.7d3.
  On X11, a person who composes, Chinese, Japanese or Korean, on Xfce, MATE, i3 or KDE's X11 session, composes nothing there; dead keys and Compose work. Left out, the owner's choice; reopened if a person asks for it.
  On Wayland ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)), an on-screen keyboard is asked and never seen, and niri and COSMIC, whose numbers a test plays, are not run.
  sway drops, without a word, an edit that a method sends as the field tells a change.
  Each change of the field copies up to 8,000 bytes of its text to the layer, and a selection whole, however long; only what differs is sent.
  Of version 2's hints of what is composed, the clause alone is read: a `prediction`, a text that the person did not type, shows as composed, and is kept as typed when the focus leaves.
  The on-screen keyboard is asked as an input starts alone: once the person closed it, a tap in the same field does not bring it back.
  On Linux, a copy goes as its program ends, unless the desktop has a manager of the clipboard; one made before a press of the person's does nothing, on Wayland before a window of the program had the keyboard or a press, nor what `App::stop` copies. A copy asked without a press, as an assistive technology does, names the last press: it does nothing once another program copied since.
  A text past 16 MiB, or as many units of Windows' UTF-16, is not pasted, and nothing but the log tells the person.
  On Wayland, a paste asked within some 50 ms of its holder's end may give nothing; an old X11 program that offers `STRING` alone, in Latin-1, has its accents replaced.
  The middle button pastes nothing: with the desktop's settings, at uwui's first stage.
  On Wayland, a program that was stopped while others gave up reading it counts those readers among its sixteen until its next wait: a paste asked as it goes on may give nothing. Found by M6d.8a2's test, left to the next milestone that touches Wayland's pipes.
  A seat without a keyboard is tested by no test: seen by hand in a compositor.
  On X11, a program on Tk does not paste a text of 400,001 to 524,289 bytes, given on one property for GTK 4's sake ([ADR-0384](adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md)).
  X11's hand-over is tested with a clipboard manager that the test plays, not with a desktop's own.
- **uwui's desktop host reads one Wayland seat** ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).
  The outputs and the seats that come or go during the run are followed since M6d.7e1a, but the layer reads one seat at a time, the first that the compositor names, another once it goes: a second seat's pointer and keyboard, as sway's several seats give, reach no window.
  An output that comes or goes, a seat replaced, and the period read from the output that an image was in step with are not tested: their objects are a compositor's, which no unit test makes, and the series adds no output during a run; Yuna can, through `yuna msg request`.
  Followed at uwui's first stage, should a program read several seats.
- **That uwui's desktop host lets go of a window's surface in `Handler::closing` is checked by the runs alone** ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md), [ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).
  The host's surface stands on the layer's raw handles. The layer's side is tested: every layer runs through `crates/uwui-windowing/src/running.rs`, whose tests on a fake platform find each window told closing before it is destroyed, those that the host closes during the run and those left as it ends, and the handler dropped before the windows, a panic's unwinding included.
  The host's side, a window's surface dropped in `closing` and the device with the last (`crates/uwui-desktop/src/host.rs`), fails no unit test if it changes: no test drives the host on a fake platform, whose windows the layer keeps private. The `rest` test that closes a window while another goes on runs it in each compositor of the series and under Xvfb, without telling the order apart.
  Followed at uwui's first stage, if a host on a fake layer is wanted.
- **The cursor over a button was twice not the arrow on CI's Windows runner** ([ADR-0329](adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md)).
  On 2026-12-14, on a slow runner, `the_application_rests_wakes_for_the_mouse_and_closes_when_asked`
  (`crates/uwui-desktop/tests/windows.rs`) found another cursor than the arrow over *Add* for 2 s,
  after the hover drew, outside any modal loop; its cause is not known.
  On M6d.7e1a's run of `3491c40a`, `the_application_draws_while_the_person_resizes_its_window_down_to_its_smallest`
  found the cursor still Windows' own after the border: a resize's modal loop starved of the
  button's release, as the drag's was of the mouse's moves, would leave it so, which W1's fix
  would cover; not confirmed.
  Both tests now name the cursor shown and the window under it.
  On 2026-12-25, on M6d.9a3b2's run of `94bd0d68`, the second test failed so again, and named
  Windows' cursor of a program that starts (`IDC_APPSTARTING`), not an arrow of resizing, over the
  example's own window: the feedback that Windows gives as a process starts. M6d.8a1
  looked for it on a hosted machine: in six starts, the example showed the cursor of waiting, then the
  arrow within 0.7 s, never that one. Another program that starts on the runner may show it, over any
  window; not confirmed. If it comes again, the test may wait for that cursor to end, the owner's
  choice, as it waits longer.
- **A test of a covered window fails where another program's window lies above its own**
  (`crates/uwui-windowing/src/windows/cover.rs`).
  `a_window_under_a_topmost_one_of_its_size_is_covered` expects its window seen once its own cover
  moved away: run after the `windows` tests of `uwui-desktop`, on a hosted machine on 2026-12-25, a
  window of the runner's covered it. CI runs it before them. To fix with the next change there: the
  test's walk kept to the test's windows.
- **uwui's desktop host's several windows share one thread and their costs are not measured** ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).
  One turn runs the application's step once, then draws each window whose frame is due, one after the other: under Fifo, which the host takes where a surface offers no Mailbox, a window whose image waits blocks the others' frames, and a hidden window whose interface moves draws once its signal is late after a wake, up to three times if a screen reader reads it, which on a driver without `wp_fifo_v1` may wait for a frame callback that a hidden surface never gets. Mesa's Vulkan driver offers Mailbox on Wayland.
  Each window's swap chain holds its images: the memory of several windows at 4K, and the turns and wakes of ten windows that move, are not measured; the quality bar sets no figure for them.
  A window whose surface cannot be made, as one on a display that the device's GPU does not draw, ends the run, as a surface lost past its budget does.
  On Windows, the windows share the host's one deadline: a window at rest stays watched by the cover's thread, its hooks alive, while another window's timer comes within a second. A later window opens beside the window in use, on its display; several displays, of different rates and scales, are checked by hand ([ADR-0325](adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md)).
  Followed at uwui's first stage, whose hosts hold many windows, and at the audit of Stage 6d for the figures.
- **Frames are not synchronized with the display's refresh** (ADR-0021; issue [#1](https://github.com/Slime-Corp/SlimeEngine/issues/1)).
  With Mailbox, the default, the schedule paces frames.
  On Wayland, a frame also waits for the compositor's frame callback: a display slower than the schedule paces them, every image shown ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).
  At 60 Hz, an image is now and then shown twice and the next one dropped.
  At 144 or 165 Hz, the default 60 frames a second last 2 or 3 refreshes in turn: judder in motion.
  A game can raise `AppConfig::max_frame_rate` to the display's rate, which the engine does not report, or choose `PresentMode::Fifo`, one image per refresh, which can stall (next item).
  Frames wait for the frame callbacks, but are not aligned on them; to reconsider when a renderer draws real scenes.
  Decided by [ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md): frames on each platform's signal, drawn just in time; built for the engine at M6c.Q2f, for uwui's desktop host platform by platform: on Wayland's frame callbacks since M6d.7a1, just in time since M6d.7a2c2.
- **Without Mailbox, presenting can still stall the loop.**
  Windows that do not offer it, and applications that choose `PresentMode::Fifo`, wait for the display: one frame per second for a hidden window on niri.
  In a headless Weston with lavapipe, `acquire` waits for Weston's frame callbacks as long as the machine's load makes it.
  120 frames of the `window` example took 9 to 25 s on 2026-10-12 (release build; 15 s with waits of 130 ms on average), against 2 s with Mailbox.
- **A hidden window keeps drawing on X11, and in the engine's host on Windows when it is covered**, at the scheduled rate (2 to 3 % of one CPU core on the development machine).
  A program run on demand, as the editor (`AppConfig::on_demand`), draws only when woken.
  On Wayland, a hidden window draws when the compositor sends it a frame callback: never in Weston, once a second in niri ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).
  On X11 and macOS, a window covered whole holds its frames once the system says so ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)); under a compositing manager, Xwayland included, the X server reports every window visible, and the window keeps drawing. Windows tells no covered window through winit, and DXGI's `DXGI_STATUS_OCCLUDED` never comes under the flip model that wgpu uses; uwui's desktop host holds a hidden window's frames since M6d.7c3a ([ADR-0320](adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)) and a covered one's since M6d.7c4 ([ADR-0322](adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md)), which CI checks; the engine's host, on winit, does not: *Hunna Wood* running, covered whole, drew on (seen on 2026-12-25). Paused, it still draws the images that its window's events ask, as the focus that the cover takes, then rests, covered still.
  On Windows, a minimized window, of size zero, draws nothing and wakes not at all (ADR-0187): seen once on a hosted machine, on 2026-12-24 ([H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)), once the frames already submitted were drawn; no test keeps it.
- **The engine's bound on the images that a GPU has not finished was not tried on a graphics card on Windows** ([ADR-0344](adr/0344-images-that-never-queue-up.md)).
  CI checks it on WARP, which the processor imitates; on Linux, it held on 2026-12-24 on the small graphics of a Ryzen 7 7800X3D ([`measurements.md`](measurements.md#f1-images-that-never-queue-up)), which no test keeps: Lavapipe finishes each image as it is presented. CI's test resizes the window from the program; a border dragged with the button held was tried by hand once, on WARP.
- **The main thread still waits for the GPU, for two images at most, in three rare places** ([ADR-0344](adr/0344-images-that-never-queue-up.md)).
  They are the end of a run whose device was given up while it works, for lack of memory or by `Gpu::lose`; a surface made again after its loss (`Surface::make_again`); and a device replaced (`Surface::restore`): wgpu waits as it drops the old one. With images of 3 s, simulated, each held the events and a stop for 5 to 6 s. A driver's own loss returns at once.
- **A surface's configuration that the graphics API refuses may leave another thread waiting for ever** (`Gpu::wait_idle`).
  wgpu 30 then drops, without calling them, the closures of the work that it found finished; the engine's count of images no longer depends on them. Read in `wgpu-core`, not seen; not reported to wgpu yet.
- **A window that holds its frames** ([ADR-0187](adr/0187-a-hidden-window-at-rest.md), [ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)), hidden on Wayland, minimized on Windows, covered on X11 and macOS, or while its surface is given up, runs a frame only for what asks from outside.
  A run with a frame limit (`--frames`) does not reach it while hidden.
  A game that must go on while hidden, a server's or a multiplayer game's, cannot.
  A capture asked of a minimized window on Windows, or of a covered one, is never answered, and runs a frame every 100 ms until the window shows; one asked while the surface is given up waits until it is made again.
  A hidden window wakes once at the start of each hold, for a frame that finds a device lost before the run knew it, whose last image never reached the compositor.
- **wgpu's errors panic, in release builds too** (ADR-0016): a use of wgpu that it rejects is treated as a bug.
  Logging the error and dropping the frame is to consider before games ship.
  Running out of GPU memory is not such a use: creations return `GfxError::OutOfMemory`; memory that runs out where no caller hears of it gives the device up, which stops the run (ADR-0044).
  The engine avoids the rejections that the environment can cause.
  A window larger than the device's largest image is drawn at that size (`Surface::resize`).
  A shader or pipeline that the driver rejects is an error: `GfxError::Shader` or `GfxError::Pipeline` on Direct3D 12; `GfxError::DeviceLost` on Vulkan, where wgpu takes the driver's failure for a lost device.
  A surface that the graphics API refuses to configure counts as lost (ADR-0025); not tested, as nothing the tests control makes a conformant driver refuse one.
- **On Linux, a game goes on after a real reset of the GPU only if the compositor does** (ADR-0075).
  A reset reaches every program that uses the GPU; Mesa ends those that did not ask to be told of it, as niri, Hyprland and COSMIC do not.
  On 2026-10-15, two resets of the owner's RX 6900 XT ended niri each time, and the session with it.
  KDE Plasma's KWin recovers: on 2026-10-16, after a forced reset, *Hunna Wood* had a new device 70 ms after it found the loss and drew its zone again 2 s later, its run kept.
  The terminal it was started from and Plasma's panel ended.
  On Windows, the desktop's compositor survives resets: the game went on after a forced timeout detection and recovery (TDR) in the owner's virtual machine.
- **A lost GPU device is replaced only for the applications that ask for it** (ADR-0075; issue [#2](https://github.com/Slime-Corp/SlimeEngine/issues/2)).
  The others stop with an error; winit allows one event loop per process, so carrying on means starting the process again.
  An application that asks drops and creates its GPU objects again itself, as *Hunna Wood* does.
  A real driver reset is checked by hand only (previous item).
  A restore that fails in a windowed run is not tested, nothing making one fail there; so nothing tests that `run` then returns the application's error first (ADR-0103).
- **Three behaviours of wgpu 30 are worked around, and not reported to its authors** ([ADR-0103](adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md)).
  wgpu holds a device invalid before it reports the loss, without a way to ask, and reports the use of objects created in between as a misuse: the engine asks with a buffer of 4 bytes after each creation, and once after each draw of uwui through its door (ADR-0244).
  `slime-app`'s bridge, which draws uwui through that door and cannot ask, fills the buffer of a canvas's items that it grows through its mapping, which a buffer made on a lost device refuses: wgpu would refuse to write it through the queue, a misuse that no loss excuses.
  `Device::poll` panics on a lost device: the engine waits for the GPU by submitting empty work, which wakes later than a poll would (`Gpu::wait_idle` says how much).
  On Vulkan, wgpu panics when it destroys a swap chain whose image work in flight still holds: the engine releases a surface's last image before its swap chain.
  Reporting them waits for the owner's agreement, which P3 asked.
- **In capture tools, the sky pass shows as a second `scene`.**
  A pass is named after its target; the sky pass draws into the scene's high-dynamic-range target, after the scene pass (`declare_frame` in `crates/slime-render/src/renderer.rs`).
  Only its pipeline is named `sky`.
  Seen in RenderDoc on Direct3D 12 (M3b.9).
- **Frames pause on Windows while the user moves the window, holds its title bar or a border, or opens the system menu**.
  The system then runs its own loop, where no redraw arrives and the engine's loop does not wake.
  Frames and the check for termination signals pause until it ends (ADR-0020; measured in M2.4).
  Keeping frames going would mean asking for redraws from inside each frame and waiting there for the schedule.
- **wgpu-hal logs an error when an adapter cannot present to the window**, even though the engine then uses another one.
  Seen with RADV in a headless Weston, where only lavapipe can present.
- **No title text in client-side decorations.**
  On compositors that do not draw decorations (GNOME), the title bar has no text: winit's text renderer depends on an unmaintained crate (ADR-0011).
- **Input not reported yet** (issue [#3](https://github.com/Slime-Corp/SlimeEngine/issues/3)): touch, touchpad gestures, gamepads, dropped files.
  The window cannot go fullscreen.
  On Windows, winit 0.30 reports as raw motion the positions that a virtual machine's tablet or a remote desktop gives ([ADR-0157](adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md)).
  M6c.7 brings files dropped on Windows and X11.
  Fullscreen comes with uwui's desktop host at Stage 6d, gamepads with uwui's first stage ([ADR-0194](adr/0194-stage-6d-uwui-leaving-the-engine.md)).
  Files dropped on Wayland wait for winit 0.31 ([ADR-0155](adr/0155-the-editors-design.md)).
- **A compositor that stops answering blocks the engine.**
  Before the first frame, winit waits for the window's first configuration without a timeout: only a second termination signal ends the process.
  After the `stop` methods, releasing the window or the surface can block too (seen with a Weston stopped by SIGSTOP).
- **Logging off or shutting down Windows ends a game without its `stop` methods.**
  Windows tells a window with end-session messages, which winit does not report.
  It sends no console event to a process that loaded `user32.dll`, as every engine process has (`crates/slime-app/src/signal.rs`).
  What a game saves in its simulation's `stop` is then lost: for *Hunna Wood*, the run since the last F5 (ADR-0088).
  A fix needs a new dependency, which ADR-0081 leaves to a later decision.
- **WARP's shader compiler crashes the process, now and then, when several threads compile shaders at once**, even on separate devices.
  It is an access violation (`STATUS_ACCESS_VIOLATION`) that other projects trace to `d3d10warp.dll`; no test can catch it, and the engine's code is not involved.
  Seen once in the Windows CI job, on 2026-10-13, in `slime-gfx`'s texture tests, after about ten green runs.
  Other projects that test on WARP report it, and that running the tests one at a time avoids it.
  The Windows job does so, and `CONTRIBUTING.md` asks it of contributors on WARP.
- **Client-side decorations run `dbus-send` twice when the window is created** (winit's sctk-adwaita, on compositors that do not draw decorations).
  Each waits up to 100 ms when the settings portal does not answer.
  The error they log when no session bus or portal answers is hidden by the default log filter (ADR-0282).
- **Mipmaps of textures made in code are computed on the CPU when they are created** (`Gpu::create_texture`, whose documentation gives the cost).
  The work runs on the calling thread, in proportion to the texture's pixels (ADR-0032): a level of tens of large textures waits seconds.
  A caller with its own levels gives them to `Gpu::create_texture_with_levels` (ADR-0039), as cooked textures do, whose levels the cooker computed (ADR-0071).
- **Cooked bytes are the same from one cook to the next on one platform, not across platforms** (ADR-0071).
  The cooker computes the sRGB curve with the platform's mathematical functions, which may round differently on Linux and Windows.
  Tests compare decoded values across platforms.
  A table of the curve's values would make the bytes the same everywhere.
- **A cook reads and hashes every source file at every run, and reads every cooked file it reuses**, and cooked files that no source makes any more stay in the output directory (ADR-0071, ADR-0102).
  Nothing records a source's size and time to skip unchanged ones; to measure on *Hunna Wood*'s zone.
  Nothing cleans the output: each change that `slime-cook watch` cooks leaves the files it replaced (ADR-0076).
  The rustdoc of `slime_cook::cook` measures what reading the cooked files costs.
- **A cooked file damaged within its ranges is not found** (ADR-0102).
  The cooker cooks again a file deleted, emptied, cut short or refused by its reader, and a game refuses such a file with an error.
  Texels or numbers changed within their ranges draw wrong, silently.
  Checksums may come with archives (ADR-0096).
- **Two watches repeat the same polling** (ADR-0077).
  `slime_assets::ManifestWatch` and `slime_render::ShaderWatch` each read their files every half second and tell a failure once, with the same dozen lines.
  No crate that both reach suits a type for both yet.
- **Every offscreen render target and depth target can be sampled** (ADR-0033): they all carry the usage that allows it, which may cost some compression on some GPUs.
  Measured at M3b.5 on an RX 6900 XT (RADV), two builds differing only by it: no cost, the scene pass taking 43.9 µs with it and 44.0 µs without at 1920 × 1080 (ADR-0033's correction).
  Other GPUs are not measured.
- **A pipeline that does not fit its pass, or a target sampled by the pass that draws into it, panics only when the commands of its submission are finished** inside `Gpu::submit` (or `Gpu::render`, `Gpu::render_depth`).
  wgpu's message names the pass, not the faulty call (ADR-0033, ADR-0041).
  For the renderer's frame, the render graph refuses a pass that samples what it draws into before wgpu sees it.
- **On X11, losing the connection to the X server ends the process** with exit status 1, inside the X11 library (Xlib).
  `EventHandler::exiting`, the `stop` methods and the return of `run` do not happen, although ADR-0010 promises them once the `start` methods have run.
  winit installs no IO error handler; installing one (`XSetIOErrorExitHandler`, libX11 1.7 or later) would need a new direct dependency such as `x11-dl`.
  On Wayland, a compositor that dies ends the loop cleanly.
- **Without libxkbcommon, the windowing library panics** rather than returning `PlatformError::Connect`.
  On X11 it panics at once, also without libxkbcommon-x11 or the X server's XKB extension.
  On Wayland it panics when the compositor first reports a keyboard, which can be in the middle of a run.
  Turning it into an error would mean probing the libraries before winit does.
- **A termination signal received after `run` has returned no longer ends the process by itself** (ADR-0012).
  `ctrlc` cannot remove the handler that `run` installs.
  A first signal then only stops later runs, and logs that the run stops after the current frame; a second ends the process, with exit code 130.
  A program that keeps working after `run`, under a service manager for example, waits out its stop timeout.
  Ending the process at once when no run is active would amend ADR-0012.
- **A window frame dropped without being presented keeps one of the window's images on Vulkan.**
  wgpu 30 discards such a frame with wgpu-hal's `discard_texture`, which does nothing on Vulkan.
  The image stays acquired until the surface is configured again; once none is left, `Surface::acquire` waits one second and returns `None`.
  `SurfaceFrame` documents this as a misuse; nothing reports it.
  The engine presents every frame it acquires, but for a panic in `Presentation::render`.
  The surface releases that frame when it is dropped, as it releases an image that a lost device refused to present ([ADR-0103](adr/0103-a-lost-device-is-recovered-wherever-the-loss-is-found.md)).
  A `Drop` that presents was rejected: it would show a black or half-drawn frame instead of skipping it, and present during unwinding.
- **An oversize window's surface is configured again at every frame on X11.**
  A window wider or taller than the device's largest image (the adapter's since M6a.4: 16 384 pixels on lavapipe and the RX 6900 XT) gets images of that size.
  On X11, Mesa's Vulkan drivers mark such a swapchain, and each of its images, suboptimal.
  `Surface::acquire` configures the surface again for each suboptimal image, at the same clamped size: every frame waits for the GPU and rebuilds the window's images.
  The frames are correct and only `debug` logs show it; Wayland and Direct3D 12 are not affected.
  Not setting `stale` in the `Suboptimal` arm of `Surface::next_image` while `oversize` is set is not enough: measured, the `Outdated` branch then configures the surface again.
  Such windows are rare since the device asks for the adapter's largest image; not measured again.
  To measure, before and after a fix: start Xvfb with a screen wider than 16 384 pixels.
  With `WAYLAND_DISPLAY` unset, `DISPLAY` set to it and lavapipe, run the child of the `oversize` scenario of `crates/slime-app/tests/windowed_lifecycle.rs`, its window widened past the largest image, with `SLIME_LOG=wgpu_core=debug`.
  Count wgpu-core's `configuring surface with` records (about one per frame without a fix, one with it) and note the frame times.
- **Termination signals are ignored for the rest of the process when `ctrlc` cannot start its thread.**
  `ctrlc` installs its handlers, then starts the thread that waits for what they catch.
  When that thread cannot start (a limit on threads reached when `run` installs the handler), the handlers stay and SIGINT, SIGTERM and SIGHUP (Ctrl+C and Ctrl+Break on Windows) are ignored.
  Only SIGKILL, or closing the console on Windows, ends the process.
  The engine logs a warning that says so, with the system's error.
  Restoring the default dispositions would need a direct dependency on libc or nix.
- **Any `trace` directive in `SLIME_LOG` makes wgpu build its per-command trace records.**
  tracing-subscriber sets the `log` crate's maximum level from the most verbose directive.
  With `slime_app=trace`, wgpu-core then formats and filters out about five records per draw while it encodes a pass, counted in the caller's span (`render` in a windowed run).
  `RenderStats::cpu_time` measured 0.38 ms more per frame, 35 %, for a scene of 1000 instances, than with `SLIME_LOG` unset.
  In `perf record -g`, it shows as `tracing_log::LogTracer::log`, `EnvFilter::enabled` and `wgpu_core::resource::Labeled::error_ident`.
  Capping the `log` level needs `log` or `tracing-log` as a direct dependency (ADR-0006).
  Span close lines are written while the enclosing span is entered, so `frame`, `render` and, with `slime_gfx=trace`, `RenderStats::cpu_time` include them.
  Take timing baselines with `SLIME_LOG` unset.
- **On Windows with Vulkan (`WGPU_BACKEND=vulkan`), an acquire that waits more than one second loses the device.**
  wgpu-hal 30.0.1, on Windows only, waits on a fence after `vkAcquireNextImageKHR` hands out an image, and maps that wait's timeout to `DeviceError::Unexpected`, which wgpu-core treats as a lost device.
  A GPU frame over about one second, or a compositor holding the window's images that long (a covered window, a locked session), then stops the run with `GfxError::DeviceLost`, with a reason that blames the driver.
  On Linux the frame is skipped instead.
  Not reproduced: in the owner's Windows 11 virtual machine with an AMD driver, the `scene` example kept running with its window covered for six seconds and with the session locked (2026-10-13).
  To report to wgpu: that wait's timeout should give `SurfaceError::Timeout`, as its other waits do.
- **Seen from below, the sample scene's walls and crates flicker where they touch the floor.**
  Their bottom faces lie in the floor's plane, and the floor is double-sided: from below both are drawn at the same depth (z-fighting).
  The `scene` example keeps its camera above the floor; another viewer of the asset sees it.
  Lifting them by a few millimetres in `examples/assets/make_scene.py` fixes it, at the cost of rendering the glTF references again.
- **A mouse button can stay down on Wayland when the compositor takes the pointer away during a press without taking the keyboard focus.**
  winit 0.30 then reports only `CursorLeft`, and `Translator` (`crates/slime-platform/src/event.rs`) releases held buttons only when the focus is lost.
  Releasing them on `CursorLeft` would be right on Wayland only: on X11 and Windows the cursor leaves the window during an ordinary drag.
- **On Windows, the first of two held Shift keys let go of is released late.**
  Windows sends a single key-up for both Shift keys, so the engine releases the first one only when the second goes up.
  Windows 11 marks the second Shift's press as a repeat, so neither its press nor its release is reported (seen in the owner's virtual machine on 2026-10-13).
  Polling `GetKeyState`, as GLFW and SDL do, would remove the delay and report both keys, but needs `windows-sys` as a direct dependency.
- **After a dead key, a press and its release report different logical keys.**
  On Wayland and X11, a character key that does not combine with a pending dead key is reported as `Key::Unidentified` with no text.
  When the keys combine, the press is the composed character and the release the plain one.
  winit exposes no better value; rebuilding one would need libxkbcommon called directly.
  Documented in `KeyEvent::logical`.
- **A key pressed just after the window gains the focus can be swallowed on X11 and Windows.**
  winit reads which keys are down when it handles the focus event, not when the focus changed.
  A key pressed in between counts as held before the focus, and is not reported until it is pressed again.
  On X11 the gap covers the `start` methods when the window manager focuses the window while they run.
  The translator cannot tell such a press from X11's unmarked first auto-repeat.
  On Windows, trusting `KeyEvent::repeat` would close the gap, at the cost of a rule that differs between platforms; left as documented.
- **No test covers the empty submission of frames without a window image.**
  When `Surface::acquire` gives no image, it submits an empty batch, so that wgpu releases the writes a game makes outside `Presentation::render`.
  Without it, 2000 frames of a surface resized to zero, each writing 64 KiB to a uniform buffer, grew the process by about 120 MiB (lavapipe in a headless Weston, 2026-10-13), measured by a program kept out of the repository.
  The `draws-nothing` scenario of `crates/slime-app/tests/windowed_lifecycle.rs` checks frames whose image nothing draws, not frames without an image.
- **A GPU time can read 0 once when the timestamp counter wraps.**
  On adapters whose timestamps have 36 valid bits (Intel's Vulkan driver, about once every one to one and a half hours), a timed pass that runs across the wrap ends before it starts.
  `GpuTimer::latest` then gives 0 for that pass until the next time replaces it.
  wgpu does not tell how many bits are valid, so the wrapped difference cannot be recovered.
  Dropping such a sample (`end.checked_sub(start)` in `crates/slime-gfx/src/timer.rs`) is a one-line change if it ever matters.
- **Exposed light beyond 64 × 65 504 is clamped** (ADR-0035, ADR-0037, ADR-0039, ADR-0040).
  The scene and sky shaders write exposed light divided by 64 into the `Rgba16Float` target.
  They write light above 64 × 65 504 as 65 504, the largest half, rather than leave it to the driver, which may store an infinity that the tone curve turns into NaN.
  lavapipe and RADV clamp it themselves, so no test can show either clamp.
  The sun's disc, 1.47 × 10⁹ nits for the sample's sun, is clamped from an exposure of 2.85 × 10⁻³, six and a half stops above the sample's.
  Emission above 64 × 65 504 / exposure, and any light once the exposure is about 13.5 stops above the sample's, are clamped too; the bloom spreads them with the energy they keep.
  A sky's radiance is at most 65 504 nits before the exposure: a brighter zenith, horizon or ground is refused, and a brighter glow kept within it.
  Divided by 64, exposed light below 64 × 2⁻¹⁴, about 0.004, is stored in half precision's subnormals, in steps of 64 × 2⁻²⁴.
  That is black on an 8-bit display, whose darkest step is about 0.007 exposed; an output of higher precision would show its steps.
- **Every fragment evaluates every light of the scene** (ADR-0037).
  The scene pass has no light culling: its cost grows with the number of lights, and a light's range saves no work.
  About 20 µs per light for 1920 × 1080 fragments on an RX 6900 XT (2026-10-13), 338 µs for 16, the most a scene holds, and 10 to 20 times more on an integrated GPU.
  More lights would need clustered or tiled culling and a storage buffer, a measured decision of Stage 9a (ADR-0052).
- **Point lights cast no shadows, and light what objects hide** (ADR-0037).
  Only the first directional light that casts shadows (ADR-0038) and spot lights (ADR-0058) cast them.
  The sample's ring light, a point light, reaches 4 m, and gives little beyond a metre.
  The shadows of point lights come with Stage 9a (ADR-0052).
- **Every instance of a scene costs CPU time at each frame** (`Renderer`, [ADR-0117](adr/0117-frustum-culling-and-instancing.md)).
  Frustum culling and instancing make a frame's draws and GPU work follow what each pass sees, but the renderer keeps nothing from one frame to the next.
  At each frame, on one thread, it places and tests every instance's box against the camera's view and every cascade and spot light, ranks every instance's material and mesh, sorts those drawn, and packs and sends their values.
  That is about 0.2 µs per instance of 100 000 cubes on the owner's machine (`render.instances.100k`, [`measurements.md`](measurements.md)).
  A render scene kept from frame to frame, with stable keys, and culling and draws decided by the GPU come with Stage 9a (ADR-0097).
- **The tests that run out of GPU memory under a budget depend on the machine's memory in use** (`slime_gfx::MEMORY_BUDGET_ENV_VAR`).
  On lavapipe, the budget is a share of the memory that the whole machine uses.
  Such a test runs out of memory as it means to only within a window a few shares wide, which what else runs moves by a share or two between runs.
  These tests run halfway through the window, which probes find first (`slime-gfx`'s `tests/common/memory_budget.rs`).
  Memory that moves by a third of the window while one runs still fails it.
  On 2026-10-22, `a_view_whose_new_size_does_not_fit_keeps_no_targets` failed twice locally and once in CI, run at the window's lower end; it now runs alone in its binary, `slime-render`'s `tests/oversize.rs`.
  On 2026-12-25, beside other sessions that built, it failed 5 times in 26, on `main` as on a branch, the memory available moving by gigabytes while it ran.
  Each of its probes makes a renderer: about 15 s on lavapipe, a minute or more on WARP.
- **A test of the uploads' ranks races the clock** (`crates/slime-gfx/tests/uploads.rs`).
  `the_copies_of_the_lowest_rank_go_first_and_a_rank_changes_while_they_wait` raises a rank within the time that a budget lasts: a machine so busy that the thread stops there meanwhile sees another order.
  Failed once, on 2026-12-24, with thirty tasks at once waiting for the processor. Followed by whoever changes the uploader next: the test should hold the budget itself.
- **A picking draws all that its view sees, and picking by the CPU ignores masks** ([ADR-0130](adr/0130-picking.md)).
  A picking's pass draws every instance that the view's scene pass draws, not only those of its area, in the frame that it is drawn.
  A view draws one picking per frame.
  Picking by the CPU passes through nothing that a mask cuts out.
  It reads each mesh whole at its first cast in a world that names it, to know its box; a read of the bounds alone would spare it.
  It reads the cooked data that its `Picker` was made with, not again when that changes.
  Lines are not picked.
  *Hunna Wood* does not pick yet: a tool's picking in it is refused.
  Scripted input has no mouse: an agent picks through the MCP server's `pick` tool.
- **What a client draws into a view is lines and instances, in the scene and over the image** ([ADR-0129](adr/0129-drawing-for-the-editor.md), [ADR-0161](adr/0161-the-open-step-and-the-handles.md)), and **an outline around instances** ([ADR-0159](adr/0159-picking-and-the-selection.md)), for which a frame resolves the scene's depth.
  Over the image, only the unlit kind's instances are drawn; the others are left out without a warning.
  They are drawn with a depth target as large as the view's output, whichever rectangle the view draws into.
  The outline's cost is not measured at 3840 × 2160 with many entities selected: at its widest, each pixel of the view reads its mask 289 times.
  A line that lies on a surface may be hidden by it in places.
  Blended surfaces are drawn in no particular order until Stage 9a sorts them.
  The `world` example selects with Tab from the keyboard alone: scripted keys reach a game's input, which its simulation reads, not its presentation's events.
  `Renderer::set_shaders`'s time was measured before the unlit kind's pipelines and the lines'.
- **A page of meshes keeps the ranges of dropped meshes until new ones fill them or it empties** ([ADR-0117](adr/0117-frustum-culling-and-instancing.md)).
  Nothing moves a mesh to pack its page, and dropping a mesh frees no GPU memory until its page empties.
  A game that drops half its meshes keeps their pages' memory while one mesh stays in each.
  The asset cache counts its pages, and a held mesh keeps the releasable meshes of its page ([ADR-0128](adr/0128-asset-requests.md)).
  Capture tools name a page's buffers, not its meshes.
- **The asset cache's requests leave work and memory behind** ([ADR-0128](adr/0128-asset-requests.md)).
  Two batches loading at once that both read a texture the cache does not hold yet upload it each; the cache keeps the first.
  The copies that a stopped load handed to the uploader still go to the GPU, at its rank.
  A texture is dropped whole, finest and coarsest levels together, until textures stream by their levels at Stage 10a ([ADR-0113](adr/0113-asset-requests-residency-and-priorities.md)).
  *Hunna Wood* has a frame builder for each time of day, each with its sky's environment; the one that does not draw keeps the handles of its last frame until it draws again.
  The tests drop meshes from one page only, which the squares they load share: no test drops the least recently held of several.
- **Cascades are fitted to spheres around slices of the view** (ADR-0064).
  Each covers its slice whichever way the camera looks, which keeps its texels steady, but a wide view makes the spheres large.
  By ADR-0064's study, against the single 30 m shadow map of the first game, *Nightwatch* (deleted at M4a.7), the texels near the player would be about half as wide, not a quarter.
  Fitting the cascades to what the camera sees at each frame, or virtual shadow maps, is left to Stage 9a.
- **Shadows shift, and thin objects close to a surface lose theirs (peter-panning)** (ADR-0050).
  The normal offset that keeps surfaces from shadowing themselves looks a point up 4.5 texels × the sine of the light's incidence off its triangle (ADR-0063, ADR-0065).
  At the default distance, under a light 45° from the normal, that is 1.2 cm in the first cascade and 18 cm in the last, and 26 cm there at grazing.
  A shadow shifts by up to that much, and a sheet lying closer than that above a floor casts nothing on it.
- **Every draw of the scene pass runs a shader that can discard fragments** (ADR-0035).
  The `MASK` alpha mode discards in the one fragment shader that every material uses, opaque materials with a cutoff of 0.
  Some GPUs then test depth after the shader rather than before, for opaque draws too, which costs overdraw.
  On lavapipe, opaque materials drawn without `discard` did not make the scene pass faster ([ADR-0106](adr/0106-the-measured-quick-wins.md)); on a GPU, not measured.
  To measure: compare the scene pass's GPU time on a scene with much overdraw against a build whose opaque materials use a fragment entry point without `discard` (six pipelines instead of three).
- **Edges that a masked material cuts inside a triangle stay aliased** (ADR-0059).
  Multisampling smooths the edges of triangles, but the scene shader runs once per pixel, and the `MASK` alpha mode keeps or discards all of a pixel's samples at once.
  Alpha to coverage would smooth those edges, but behaves differently from one driver to the next, which image tests would see.
  The leaf cards of *Hunna Wood*'s trees and its ferns are masked.
- **The sky's light is neither shadowed nor occluded** (ADR-0039).
  A surface under an object, or inside a box, receives the whole sky, but for its material's occlusion texture.
  No ambient occlusion, no reflection probes: mirrors reflect the sky, never the objects around them.
  An interior is lit by the whole sky through its walls: Khronos's Sponza (M3b.9) lights its arcades as its open courtyard, in the same blue.
  Meanwhile, draw an interior without an environment, or with a sky of lower radiances, and light it with point and spot lights.
- **Glass is drawn opaque.**
  The importer leaves out glTF's `KHR_materials_transmission` and `KHR_materials_volume`, with a warning.
  The renderer neither lets light through a surface nor blends one (Khronos's FlightHelmet and ABeautifulGame, M3b.9).
  Transparency is left to Stage 9a (ADR-0052).
- **Two AMD GPUs and two CPU drivers have run the engine.**
  The image tests' tolerances (ADR-0030), the measurements up to 2026-12-14 and the samples' looks come from an RX 6900 XT (RADV on Linux, AMD's driver on Windows), lavapipe and WARP; the owner's machine is an RX 9070 XT since 2026-12-18.
  NVIDIA's and Intel's GPUs are untried, and stay so for now, the owner having no other machine (ADR-0097).
  A GPU rented in the cloud, a Steam Deck, or contributors would end it.
  The ratios that scale the hardware tiers' budgets to the RX 6900 XT are estimates from public benchmarks until the tiers' machines are measured ([ADR-0114](adr/0114-hardware-tiers-and-the-gpus-limits.md)).
  The handheld's ratio, a tenth, may be generous for the interface's canvas, whose cost lies more in writing pixels than in computing them: the Steam Deck writes them about twenty times slower than the RX 6900 XT ([ADR-0137](adr/0137-the-canvas.md)).
  The owner's GPU also draws the owner's desktop, whose work moves its figures ([`benches/README.md`](../benches/README.md#reading-the-figures)).
- **The scenes' passes take an RX 9070 XT 1.4 to 2.7 times what they took the RX 6900 XT, multisampling most of it** ([its measure](measurements.md#calibration-rx-9070-xt-and-ryzen-7-7800x3d), [ADR-0060](adr/0060-resolving-the-samples-weighed-by-their-brightness.md)).
  At 3840 × 2160, resolving four samples of 8 bytes a pixel takes 0.46 ms, bound by the GPU's memory; the passes of 10 000 cubes sum to 1.73 ms, and to 0.61 ms without multisampling. Every GPU of RDNA 3 and RDNA 4 is probably concerned, the RX 7800 XT of the high tier among them: only the RX 9070 XT was measured, and NVIDIA's and Intel's are not known.
  A colour of 4 bytes a pixel would halve what is read; temporal anti-aliasing, at Stage 9a, would replace the samples. Neither was tried.
- **The calibration of the measuring machine is partial** ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md), [ADR-0358](adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md)).
  A change of `slime-world` built for the game's editor came out slower than on the Ryzen 7 5800X in a disturbed run, and counts as 1 until it is taken again. `world.deep`, `ui.tree.look`, `render.frame`, `loading.batch` and Play's times have no ratio of their own. Why bloom, tone mapping and the interface gain nothing on the RX 9070 XT is not known.
- **The environment is computed on the CPU, in every process that draws a sky** (ADR-0039).
  It takes 23 ms in a release build on the owner's 16 threads, 162 ms on one core, and the BRDF table once (15 ms).
  It takes about eight times longer in a debug build, which every test that draws a sky with a gradient or a sun pays.
  Most of that goes to `slime-render`'s `tests/environment.rs` and the examples' `tests/gltf.rs`, whose every load of a file computes the sample's sky.
  They took 9 s and 13 s, timed by hand at P5, of the workspace's 79 s of tests on lavapipe, on a machine of 4 logical CPUs ([measurements](measurements.md) holds the total).
  A sky that changes needs a new environment: no time of day.
  To measure: `cargo test --release -p slime-render --lib -- --ignored --nocapture`, against the budget of M3b.6.
  Not yet scheduled: moving it to the cooker, or to compute passes if skies change at run time.
  If the tests' time matters first, building `slime-render` optimized in debug builds would shorten it, at the cost of stepping through it in a debugger.
- **The sky's sun is described twice in the renderer's own API** (ADR-0039).
  A game that draws with it gives the same `DirectionalLight` to `Sky::sun`, for the disc and the glow, and to `Scene::lights`, for its light and its shadows.
  Two different lights show a disc where no light comes from.
  The `scene` example takes both from the file's first directional light.
  A world gives it once ([ADR-0084](adr/0084-what-the-world-draws.md)), as *Hunna Wood*'s does.
- **A node renamed in Blender loses what saves held of it** (ADR-0079, ADR-0087).
  A scene's entity is known by its node's name: loading a save made before the rename sets aside what it held of the node, and reports it.
  *Hunna Wood*'s zone script names every node and fails when Blender numbers one, so only a change of the script renames a node.
  Saves made before such a change set aside what they held of the node, or are saves of another layout.
  Identities that a scene file keeps for a former name wait for a game that has players (ADR-0089).
- **Some meshes of *Hunna Wood*'s zone are named with Blender's numbers** (`wooden_lantern_01.001` in the lantern, `capital.004` in the land).
  The script checks the names of its objects, not of their meshes.
  The cooker derives a mesh's ID from its name: a later change of the script that numbers a mesh otherwise changes the mesh's ID.
  Naming the meshes changes the export, and waits for the next release of the mirror.
- **Blender's exports differ from one run to the next** (G55, low): the hero's, the four textures that Blender renders, and the sample scene's sphere.
  Blender computes the tangents of a mesh of more than 10 000 faces in parallel, in an order that changes.
  Its renders write their date and duration in the PNG files' text.
  Its UV sphere orders its faces otherwise in each process.
  The hero kept on the mirror is the one the game reads.
  Running the scripts on one thread, with `--factory-startup` and a pinned version of Blender, and removing the PNG files' text, would make them reproducible.
- **A file written during play or editing stops the frame while it is written** ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)).
  `slime_files::write` syncs the file, then its directory, on the caller's thread: *Hunna Wood*'s save on F5, a command of its own between two steps, and the editor's level, its speeds at the end of each flight and its layout, on the editor's main thread.
  The directory's sync more than doubles a small write ([`measurements.md`](measurements.md#s1a-safe-files), measured under load), against ADR-0297's assumption that it is cheap beside the write; whether it costs a game's main thread or the editor's frame of 4.17 ms is to be measured again at rest, then put to the owner, as ADR-0297 says.
  Followed by that measure; a save is written in the background by [M7.6](plan/m7.6.md), part 4.
- **A save cut short may load in part** (ADR-0087).
  A save is a document of sections: one cut at a section's boundary is still a document, and loads what it holds without an error.
  *Hunna Wood* writes its saves whole or not at all (ADR-0088), as every game that writes saves must.
  A layout of saves that ends with a marker would refuse it; left out of S1 by the owner ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)), for the next layout of saves,
  that of [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md), which [M7.6](plan/m7.6.md) builds, part 4.
- **A load that warned drops what it did not know, if the game then saves** ([ADR-0297](adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md)).
  `World::load` leaves out a component or a field it does not know with a warning (`crates/slime-world/src/document.rs`); scene files refuse them.
  *Hunna Wood* refuses to resume such a save and sets it aside; a game that saves after a load that warned loses that data without a word.
  Refusing by default was left out of S1 by the owner. [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) keeps what is unknown and writes it back: followed at [M7.6](plan/m7.6.md), part 4.
- **A save is text, of limited size** (ADR-0087, ADR-0102).
  Saving refuses a save larger, or of more values, than what `slime-serialize` reads: about 22 000 entities that have a name and a transform.
  A value is counted for each `=`, `,`, `[`, `{` and `.` of the text, a float's point included.
  Loading costs more than saving, much of it parsing the text; the rustdoc of `World::save` and `World::load` has the figures.
  *Hunna Wood*'s saves are far below the limit.
  A larger world needs saves that are compact and read in parts, which [ADR-0368](adr/0368-going-back-saves-in-parts-and-what-an-update-never-breaks.md) decides: followed at [M7.6](plan/m7.6.md), part 4.
- **An entity that a run created, wrote into its level and destroyed since comes back when the run is carried into the file cooked again** ([ADR-0124](adr/0124-driven-components-keys-and-created-entities-in-levels.md)).
  The save no longer names it, and the file holds it.
  A save that names the written identities of what the run destroyed would settle it.
  "Keep this value", a value of the running game that the editor keeps, settles it with the inspector, M6c.5f ([ADR-0155](adr/0155-the-editors-design.md)).
- **A game's preparation of a scene that a save spawns may change only the scene's entities** ([ADR-0125](adr/0125-saves-per-scene.md)).
  What it creates, under a key or as a placement, is the run's: a save holds it, and loading the save creates it before it prepares the scene.
  So a preparation that creates an entity under a key fails, and one that places a prefab places it twice.
  *Hunna Wood* and the examples prepare without creating.
- **What a run created under a scene's entities outlives the scene when it is unloaded** ([ADR-0125](adr/0125-saves-per-scene.md)).
  It is moved to the world's root, rather than kept with what the world keeps of the scene, as an item dropped in a level would be.
- **What cannot be applied of what the world kept of a scene unloaded is logged, not reported** (`World::settle`).
  For example when the scene changed since it was unloaded: it is logged at the `warn` level, where a save's load reports it to the game (`Loaded::set_aside`).
- **`Range::contains` stays public beside `Range::holds`**: two ways to check a number against a range.
  The first works in `f64`, and only tests' helpers use it.
  Every check of a field's range uses `Range::holds` (ADR-0101); the helpers can move to it, and `contains` go.
- **Files stay beside *Hunna Wood*'s save**: `save.toml.lock`, which locks the save while a copy of the game runs, and `save.toml.<process id>.new`, when the game is killed while it writes.
  Neither is read again, nor removed.
- ***Hunna Wood*'s lock holds a save by its path** (ADR-0101).
  Two copies that reach one save by two paths, one through a symbolic link, take two lock files and do not exclude each other.
  On a file system without locks, the game neither resumes nor saves, and says so.
  A copy of 0.4, which takes no lock, still writes a save that a later copy holds.
- **A save that removes a component of a type that the program does not know sets it aside** (ADR-0101).
  `removed.components` names it; loading reports that the entity holds no such component, where a value of an unknown type is a warning.
  Writing the save back loses the removal, which a later version that knows the type would have applied.
  *Hunna Wood* sets aside the saves of later versions by the version that they say, which covers it for the game.
- **Children and queries in another order after loading** (ADR-0087).
  A world loaded from a save holds its entities in other slots, and an entity's children in the order the save set them.
  What must go the same way after loading cannot depend on either order.
- **Spawning a large scene makes each component from its value** (ADR-0091 holds the figures).
  On the game's zone, at M5b.6, reading and resolving its scenes took 1.24 to 1.75 ms in a release build, twice what 0.3's one scene took.
  A scene resolves and spawns far slower than as many entities spawned with `World::spawn` (ADR-0083): each component is made from its value, and each entity's identity is a list of texts, held twice.
  ADR-0089 orders the remedies, inside the world: typed components copied rather than made from values, identities that share their parts, scenes prepared on another thread.
- **A world written back writes what it holds of what spawning set aside** (ADR-0092).
  A reference, or a parent, that a scene file wrote into a placement whose prefab no longer had its entity is written as the world holds it, no entity or the root: what it named is lost, as a save loses it.
  M6c.6a3 keeps the text ([`stage-6c.md`](plan/m6c.6a2b.md)).
- **The place of an entity inside its prefab cannot be changed by the file that places it** (ADR-0092, [ADR-0362](adr/0362-levels-of-several-files.md)).
  An entity of a placement moved, or put in another order, while a world runs is written at its prefab's place, and reported.
  What the level put under it may so come in another order once read again, or under the root if its place is removed, without a report of its own.
- **A node renamed in a glTF file has nowhere to say its former identity** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  Overrides, links and saves that name it lose it, unless each placement says it under `former`.
  Its metadata file could hold it; followed at M6c.7, which cooks from the editor.
- **An error in a scene file of layout 1 names no line** ([ADR-0362](adr/0362-levels-of-several-files.md)): it is read as the layout now, whose places are not the text's.
  `slime-cook upgrade` converts the file.
- **The conversion of a scene file of layout 1 writes a type's version in each record that holds it, and loses some comments** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  A file of thousands of entities whose types have versions grows, and one that comes to hold more values than a reader reads is refused, left as it was.
  Comments inside an array of tables, or inside a value written on several lines or after its end, are lost, and those of the list of removed entities go before the first entity; the copy beside keeps them all.
- **A journal of the editor's kept on a level of scene layout 1, written since it started, is refused once the level is converted** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  The writer now gives other bytes than the one of then. The journal and the copy of the old file stay, which the editor before opens.
- **The editor's palette offers the parts of other levels as prefabs** ([ADR-0362](adr/0362-levels-of-several-files.md)), which the cook then refuses.
  The cooked data does not say which scene files are parts. M6c.6a2b.
- **A level of several files opens whole or not at all, and a part is refused alone** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  Two people change one level by its files; neither can keep the other's from changing under their hand. M6c.6a2b opens some files, the others locked.
- **A step not saved in a file that a merge changed stops the save** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor writes no file over another's changes, and merges none: the steps stay in its journal, and the file is put back by hand first, then merged after the save. M6c.M merges the two.
  A merge that moves such a file, or takes it out of the level, stops the save the same way: the level's own file is put back too.
- **A merge that adds a file placing a prefab not cooked yet stops every save** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor reads the level with that file before it saves the others, and reads prefabs from the cooked data alone. Cook, then start the editor again: the steps come back from its journal. M6c.7 cooks from the editor.
- **A save given up may leave an entity in two files, or in none** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor says it, and where the record is kept, but not which entities: they are found by comparing the texts of the record by hand. M6c.M, which merges, can name them.
- **A power cut just after a save may bring back the old text of one file, where the system refuses to sync its directory** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The file counts as written, with a line in the log, and the record goes: a level of several files may then be of two saves. File systems that say they cannot sync a directory do the same without a word.
- **A part whose level is neither in the sources, nor beside or above it, opens alone** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  A scene file does not say that it is a part, and `Editor::level_of_part` looks nowhere else: an entity deleted there that another file names leaves a level that opens no more.
- **A file of a cut save that the system never lets be written stops the opening** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  The editor names it: read-only, or held by a program. It opens the level once the file can be written, and `--discard` changes nothing to it.
- **No operation takes a file out of a level but the undo of the step that added it** ([ADR-0383](adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md)).
  One emptied stays, an empty scene file. By hand: its table `[parts.<ID>]` and its asset taken out of the level's file, once the editor is closed.
- **Moving entities to another file costs their number times that of the root's children** ([measured at M6c.6a2a](measurements.md#m6c6a2a-a-level-of-several-files-saved-ryzen-7-7800x3d)).
  Each command puts one entity at its rank among the children, which stay in the order of the files. A command that moves several would do it in one pass; none is asked for yet.
- **Two costs grow as the square of what one file holds** ([ADR-0362](adr/0362-levels-of-several-files.md)).
  Loading a save of 8 000 adopted placements takes 16 s in a release build; writing back 20 000 overrides that a file gives one placement, 0.6 s.
  Both are older than scene layout 2, and far past what a level or a run holds today.
- **`World::write_scene` drops a scene file's comments** (ADR-0089): it writes the canonical form.
  The editor puts them back (`slime_serialize::keep_comments`, [ADR-0134](adr/0134-the-editors-core.md)), within the limit of "A comment within a value written on several lines is lost", below.
- **The cooked glTF scene is a format apart from the binary encoding** (ADR-0089, ADR-0095).
  A glTF file's scenes are cooked into a format of their own, `slime_assets::CookedScene`, and only the typed properties of their nodes into the binary encoding: cooked scenes have two formats, and two readers.
  The renderer's scene loader, the `scene` example and the image tests read the format.
  Moving it onto the binary encoding would make `slime-render` depend on serialization, and waits for a reason.
- **After a lost device, what is hidden loads only once shown** (ADR-0084): the cache loads what is drawn.
  In *Hunna Wood*, a key taken or a door opened before the loss shows a few frames after R shows them again.
- **Any change of *Hunna Wood*'s cooked data makes a new game of its scenes.**
  With `--watch`, the game does so before it knows whether a scene changed, even for a texture saved in an image editor (`take_assets` in `games/hunnawood/src/main.rs`).
  It costs about 2 ms, in a development tool.
- **A zone loaded again with `--watch` changes in parts.**
  Its entities change at once; the meshes, materials and textures that the cache holds, when its reload ends; new meshes, once their batch is loaded.
- **The tests that edit every leaf of every component are written twice** (ADR-0085): once in `slime-world` for its components, once in *Hunna Wood* for the game's.
  They are about fifty lines that choose another value for a leaf.
  One copy would need a test-support crate, or a feature of `slime-world` that only tests enable; neither is worth it yet.
- **An edit through reflection reads the whole component again** (ADR-0085).
  A field that its type skips takes its `Default` value.
  A rotation is edited whole, as `Transform`'s check refuses a coordinate edited alone.
  The dev overlay's editors edit a rotation, a vector and a color whole.
- **Rough metals reflect the sky with multiple scattering compensated, the lights without** (ADR-0039, as the Khronos glTF Sample Viewer).
  A white metal of roughness 1 reflects all of a uniform sky.
  Its lights keep glTF's single-scattering BRDF, under which it would reflect 31 % of that sky.
  Rough metals are darker in the sun than in the shade, relatively.
- **A roughness between two prefiltered levels reads a blend of their lobes** (ADR-0039).
  The four levels are 0.25 apart; a lobe in between is approximated by mixing the nearest two, the split sum's usual approximation.
  Each level is within 2.2 % of its own lobe's average.
- **The image tests use up to 75 of the 131 pixels that RADV may have off by more than 8** (ADR-0030, ADR-0054).
  The glTF scene's front view uses 75, on the wall's mortar joints seen at a grazing angle.
  `shapes` uses 28, on edges and the metal spheres' reflections of the sky.
  A change that adds fine or reflective detail may exceed it; measure it again then.
- **Sixteen passes per submission is a number measured on one machine** ([ADR-0158](adr/0158-the-viewport.md)).
  On the owner's RX 6900 XT (RADV), the memory that the CPU can map is a 256 MiB window, which the desktop's programs filled whole.
  There, a whole bloomed frame in one submission cost the CPU least, without the occasional stall in the kernel that ADR-0041 measured at M3b.8 and kept four passes against ([`docs/measurements.md`](measurements.md)).
  The owner chose sixteen on 2026-10-28.
  Other GPUs are not measured; Direct3D 12 waits for a [check by hand](checks-by-hand.md) on a Windows PC with a graphics card.
  A stall that came back would show as spikes in `render.instances.10k`'s 90th percentile.
- **The render graph trusts what a pass says it samples from imported targets** (ADR-0041).
  The groups that sample transient targets are built from the declarations, but the scene pass's group holding the shadow atlases is built by the renderer.
  A pass that binds an imported target must declare it, or the graph orders it without knowing.
  The views after a frame's first read the spot lights' atlas, which the first drew, without declaring it: they rely on the order of the submissions, one view after the other ([ADR-0126](adr/0126-views-apart-from-the-renderer.md)).
- **An orthographic camera's shadows reach the sun's shadow distance from its eye** ([ADR-0126](adr/0126-views-apart-from-the-renderer.md)).
  A map drawn from higher above the ground than that distance shows none.
  Its four cascades are nearly as large, the image's width and height setting them more than their depths (`slime_render::Projection`).
  Fitting an orthographic camera's cascades to what it sees is to decide when a game draws such maps with shadows.
- **The views of a frame draw the same lights** ([ADR-0126](adr/0126-views-apart-from-the-renderer.md)).
  Beyond the 16 that the renderer draws, `slime-world-render` keeps those nearest one point that the game gives.
  Views far apart, as two players' halves of a split screen in two places, share the lamps of one of them.
  Stage 9a's method for many lights decides how a view gets its own.
- **A view whose frame changes shape at every call reports no tone-mapping or bloom time** (ADR-0041, ADR-0126, ADR-0127).
  Each change of shape (the size of its targets, its anti-aliasing, a pass starting or stopping, by the scene or by its settings) builds the view's frame again with new timers.
  The last submission's times come back during the next call, by then read from newer timers.
  A window's edge dragged no longer does it: its size is held until it is let go.
  Nor does a view drawn into rectangles of two sizes in turn, which draws one of them stretched: use one view per size.
- **A render scale reads the scene's light bilinearly** ([ADR-0127](adr/0127-the-settings-of-a-view.md)).
  Below 1 the image is blurred; between 1 and 2 each pixel averages the four texels nearest its centre, missing others.
  Stage 9a's temporal upscaling is the sharper way; a pass of a sharper filter was rejected.
- **Four modes of debugging** ([ADR-0127](adr/0127-the-settings-of-a-view.md), [ADR-0159](adr/0159-picking-and-the-selection.md)): the normals, the shadows, the base color and the light alone.
  The editor draws the wireframe of what is selected as lines over the image, a line per edge of its meshes, which a large mesh makes many.
  A wireframe of the whole scene waits until `PolygonMode::Line` is measured against lines along a mesh's edges ([ADR-0155](adr/0155-the-editors-design.md)).
- **Tiny, very bright sources blink in the bloom** (ADR-0040).
  Without a firefly filter, a highlight smaller than a pixel blooms as its coverage of the pixel changes from frame to frame.
  Karis's average, a firefly filter, dims the sun's halo and makes it flicker, measured.
  Temporal anti-aliasing, or a cap on the light a pixel brings to the chain, belong to Stage 9a (ADR-0052).
- **A pixel whose light is not a number spreads through the bloom** (ADR-0040).
  The renderer refuses values that are not finite in meshes and materials, and the skies' radiances.
  It leaves out a light that it cannot draw, as the frame builder does a sun, and bounds the light that each light and the sun's disc give a point (ADR-0102).
  Not all that reaches the shaders is checked: a normal of zero length, which `MeshData` asks callers not to give, can make its pixels NaN in the high-dynamic-range target.
  So can, at an exposure of 0, an emission so strong that, added to the scene's light, it is not finite.
  The bloom averages them into its levels, and from there into every pixel within reach of their halo: a blot where one surface was wrong.
  Dropping such light before the bloom would keep it to its pixels.
- **The bloom has one shape** (ADR-0040): every level the same weight, down to a side of 8 texels.
  No radius, threshold or tint for a game to set.
  A window resized across a power of two adds or removes a level: the glow's reach changes a little while the edge is dragged.
- **Light near the right and bottom edges blooms a little more or less** (ADR-0040).
  Where an output's side is not a multiple of 2^levels, the coarse levels' last texels straddle the edge.
  A pixel's halo there holds 0.83 to 1.37 of its light at ten sizes measured, up to 1.9 at the far corner (1023 × 1023, 2047 × 1151).
  It holds within 1.011 at 1280 × 720 and about 1.1 at 1920 × 1080.
  Inside the image and at the top and left edges, it holds its light exactly.
  To measure: the CPU model of `tests/bloom.rs` at the size in question.
  A fix would pad the chain beyond those edges.
- **glTF minification filters are approximated.**
  `slime-gfx` ties mip blending to the minification filter and gives every texture mipmaps, so only `NEAREST_MIPMAP_NEAREST` and `LINEAR_MIPMAP_LINEAR` are exact (documented in the importer, `crates/slime-cook`).
  Revisit when an engine-side user needs a separate mipmap filter or a base-level-only read.
- **A restored entity that had a base takes its values as its base** ([ADR-0134](adr/0134-the-editors-core.md)), as every entity that a scene spawned has.
  What a run changed of it before it was deleted is no longer told apart from what its scene gave it, and a later save does not hold it.
  The editor never saves its world; a game that deletes and restores such an entity through the world's commands loses that difference.
- **The editor's journal is handed to the system at each step, not forced to the disk** ([ADR-0134](adr/0134-the-editors-core.md)).
  A crash of the editor loses no step; a crash of the system may lose the last ones.
  `Journal::add` flushes each entry and syncs none (`crates/slime-editor/src/journal.rs`).
  It misses [ADR-0215](adr/0215-the-engine-measured-against-the-market.md)'s rule that no work is lost after a crash; followed at [M6c.Q4](plan/m6c.q4.md) ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).
- **Undoing a deletion in the editor copies what it recorded** ([ADR-0134](adr/0134-the-editors-core.md)).
  Recording it reads every component, of every entity of the world, of a type that may refer to an entity.
  `world.undo.1k` measures the world's commands on a subtree of 1 000 entities, of types that refer to none, not the editor's step.
- **The editor does not follow the prefabs that change on disk while it edits** ([ADR-0134](adr/0134-the-editors-core.md)).
  Its library holds the cooked scenes as it opened them.
  M6c.6a3 follows them.
- **The editor's viewport shows every light that a level places** ([ADR-0158](adr/0158-the-viewport.md)).
  Which lights shine is a game's rules', which the editor runs none of.
  *Hunna Wood*'s zone shows its night's lanterns lit by day, and its moon, the one light in its sky, as the sky's sun.
  Its meshes come from the cooked data as the core read it when the level opened: a mesh cooked again while the level is open is read only by a level opened later.
  The world's cameras, which the world does not have yet, have no icons.
- **Picking in the editor's viewport** ([ADR-0159](adr/0159-picking-and-the-selection.md)).
  A click and a marquee draw the whole view again for their picking, which a frame answers a frame or two later.
  Alt and a click cast a ray against meshes alone: it goes through a light's icon, which a click selects.
  What the window marks of the selection is worked out again at each frame that draws the viewport, walking up from each instance drawn.
  The wireframe's lines, one per edge of the meshes selected, are rebuilt at each such frame, which makes flying with a terrain selected dear.
  The wireframe and a ray read the meshes that they first meet from the cooked data on the window's thread, which waits for them.
  Alt and a click are told from an orbit by the mouse moving less than 4 units of its raw motion, which a mouse of a fine resolution may pass.
- **Two viewports build their frames apart** ([ADR-0160](adr/0160-two-viewports-and-blenders-way.md)).
  They share the level's meshes, but each that draws builds the world's frame for itself: twice one's CPU work when both draw at a frame, as when an agent changes the world.
  Blender's way gives Blender's buttons and a few of its keys, not its modal keys, its pie menus or its numeric pad's views.
- **The editor's handles** ([ADR-0161](adr/0161-the-open-step-and-the-handles.md)).
  A drag sends a command per entity moved at each move of the pointer, which the core undoes and applies again, and the viewport draws the level again for each.
  No drag of a large selection, nor of a placement of many entities, is measured.
  Snapping is ticked in the Edit menu, not held under a key.
  In the world's axes, snapping moves the pivot onto the world's grid, never by steps from where the drag started.
  Scaling along an axis stretches along the entity's own axis nearest it, which is not the handle's axis when the entity is turned in the world's axes.
  The pivot is the middle of the origins, not of the bounds.
  A drop meets meshes only, not colliders nor the ground's grid, and refuses when nothing lies below.
  A drop moves each entity on its own: two selected one above the other land as if the other did not move.
  While a person drags, an agent's requests that change the level wait, and its reads are answered meanwhile ([ADR-0250](adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md)).
  Escape during a drag is tested through the model, not through a key of the window; it waits for a [check by hand](checks-by-hand.md).
- **Creating and arranging in the editor** ([ADR-0162](adr/0162-creating-copying-and-arranging.md)).
  What is duplicated and pasted goes last among its parent's children, in place.
  A copy's root that its original named after its ID is named after its new ID, `lamp 2-r39l`.
  Nudging moves along the world's axes, whichever way the viewer looks.
  Repeating runs the last operation that made a step, not a drag of the handles.
  Grouping refuses an entity that a placement holds but for its root.
  A copy carries every component of what it creates but placements, of which it carries what differs from their prefabs, and the entities that saves leave out too.
  Pasting reads any text in the system's clipboard, and refuses what is not a copy or changes what it does not create.
  A copy keeps an ID's last word of four or six letters, and drops one that holds a digit, as the editor's IDs end.
  So an ID of six letters that the editor made stays, `torch-abcdef`, and grows a suffix at each copy.
  A shortcut that a field of one line does not take reaches the editor while the field holds the focus: Ctrl and the up arrow in a number of the world panel nudge what is selected, and Ctrl+D duplicates it.
- **What an agent proposes** ([ADR-0377](adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)).
  It is kept or refused whole; ticking some of its changes waits for the agent's tile ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)).
  While the person looks at one, a level that changes is copied again on the editor's thread, a tenth of its time at most: a few frames lost at each at 100,000 entities ([`measurements.md`](measurements.md#m6d9a3b3-what-a-proposal-costs)).
  The two sides show one after the other, not across a border dragged over the view as in the editor's [mock-ups](mockups/editor/README.md).
  An entity counts as in view by the point where it stands, not by its meshes, and one behind another counts as in view.
  A button that waits its half second looks as one that takes a press: a click made too early seems lost, where the agents' prompt greys its buttons.
  No reference image holds the bar nor the pink boxes: tests read the elements, the marks and the lines.
  `read_proposal` with `wait` answers at once while the level refuses the proposal, so an agent that asks in a loop never waits.
  No test holds the figures of its limits of time, nor that the window asks its viewports whether they drew: the tests give their own limits, and `slime-mcp`'s `attach` test sees *Keep* come, not wait for the meshes.
  The bar shows in the viewport's panel alone: with that panel closed or behind its tab, only the status bar says that a step is proposed.
- **Placing prefabs and the history panel** ([ADR-0163](adr/0163-placing-prefabs-and-the-history-panel.md)).
  A prefab placed takes a transform of its own at its root, which replaces the turn and the scale that its prefab gives its root.
  The palette names the prefabs by their source files, without thumbnails, which wait for the asset browser.
  A prefab placed again by Repeat goes where the last one stands, on it.
  The history panel builds a row for each step that the history keeps, again as the steps change: many in a long session, three elements for a step that names its author ([ADR-0340](adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)).
  With 10,000 steps of an agent, one more makes the next frame take some 210,000 allocations, against 31,000 for the person's (counted on a debug build, 2026-12-24); no time was measured.
  A list that builds only the rows in view, as the hierarchy's, waits for a label of uwui cut to one line: its rows have one height, and a long name wraps.
  Going to a step journals each undo or redo between.
- **The hierarchy** ([ADR-0167](adr/0167-the-hierarchy.md)).
  What is folded is lost when the level closes.
  A change of the world's structure makes the rows of the whole tree again, on the editor's thread.
  The search runs over the whole world at once, on the editor's thread: some 5 ms at 100 000 entities, which `editor.hierarchy.100k` measures with the rows; M6c.Q3 spreads it over frames.
  The arrows move the selection only while a row holds the focus.
  A press of a row reads Ctrl and Shift as the frame finds them held, not as the press found them: a button's press carries no modifiers.
  No double click renames; F2 does.
  An agent's session through the MCP server drops one of its rows and picks one, no more; the window's tests read and use its elements as agents do.
- **Rearranging the hierarchy** ([ADR-0168](adr/0168-rearranging-the-hierarchy.md)).
  A drag shows where it drops, not what it carries.
  It drops on a row only, not below the last.
  It does not scroll the list as it nears its edges; the wheel does meanwhile.
  Alt and the arrows run only while a row holds the focus, as the arrows do.
  Between two steps of a game, after a change of parent or a teleport, a frame's interpolation walks each entity's ancestors again until the next step ends.
- **Layouts kept, floating panels and closed panels** ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).
  A floating panel holds one panel.
  Whether a floating panel is folded to its bar, and which one stands above the others once the pointer raised one, are not kept.
  With every panel closed or floating, the regions show nothing, and nothing says that *View* > *Panels* opens one.
  *View* > *Panels* does not mark which panels are closed.
  Two editors of one program running at once, or two checkouts whose programs share a name, share a layout file: the last to write wins, and different defaults set aside each other's layout at each start.
  A layout set aside, `.replaced` or `.unreadable`, is never read again: the user brings it back by hand.
  An editor from before 0.7 keeps its layout in TOML, `<program's name>.layout`, and a later one in KDL, `<program's name>.layout.kdl`, migrated once from the first: what one changes afterwards the other never sees ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  The editor reads the file of TOML a last time through copies of the layout's types, reflected, in `slime-editor`; they stay until a release drops the migration, which no milestone plans yet.
  A layout of a later format is left as it is: the editor that cannot read it shows the default and keeps none of its changes for the run; and one that started before a later editor wrote the file writes over it, as two editors of one program running at once do.
  The layout file is written on the frame's thread, in the frame that wakes half a second after the layout's last change; a slow disk shows as that frame late, which no one measured on Windows.
  A program that a tool drives through a server without a state directory of its own writes the user's layout.
- **Regions of tabs** ([ADR-0172](adr/0172-regions-of-tabs.md)).
  Tabs are neither dragged nor reordered, which M6c.8 does.
  What a panel shows is built anew, its scroll at its top, when its tab is chosen again after another's.
  It is built anew too when a move changes the key of its stack or of a split around it, which the stack's first panel gives.
  So a move may build again panels that it did not move, the viewport's surfaces among them, whose gestures end.
  F6 gives the focus to a stack's first tab, not to the element that last held it there.
  From an element outside every stack, a splitter among them, F6 goes to the first stack.
  Two presses of an arrow on a splitter before the dock is built again move it once.
  A window smaller than its regions' least sizes cuts them off.
  `uwui` splits a box two ways: two panels and their handle, the share the interface's; and splitters, the shares the program's; the first is to be built on the second.
- **The eye and the lock** ([ADR-0169](adr/0169-the-eye-and-the-lock.md)).
  What is hidden or locked is lost when the editor stops or another level opens.
  A click on what is locked selects nothing, rather than what lies behind it, which Alt and a click reach.
  No shortcut hides or locks what is selected; only the rows' buttons do.
  A row below a locked entity shows its own lock open, nothing marking that an ancestor locks it; a row below a hidden one reads dimmed.
  An entity selected, then hidden, stays selected, its handles drawn where it stands.
  An agent presses the buttons of a row that shows, its ancestors unfolded.
  Each change of the world's structure copies the set of what is hidden four times, for the hierarchy, the level, its frame builder and its picker: a large subtree hidden, a terrain's, makes that a cost of each step.
  A drop onto what is hidden or locked is tested through its casts alone, not end to end; it waits for a [check by hand](checks-by-hand.md).
- **Play** ([ADR-0164](adr/0164-play.md)).
  A game that makes its library of scenes before `slime_app::run` starts its log, as the `world` example does, logs neither the scenes that Play gave nor a file of Play's directory that it left out.
  The console builds a label for each line that it keeps, 500 at most, again as lines come.
  It scrolls to the last line whenever lines come, even while the user reads older ones.
  *Hunna Wood* has no run without a window: an agent's editor without one plays it in a window all the same.
  Play sees the game's end as its connection closes, and checks the game's process each second besides: a game that runs on without its connection is seen to end a second late at most.
  Three paths of Play are checked by reading and review alone, no test reaching them: a control that the game refuses, told the last time received again; a connection closed while its game runs on; a game whose welcome lists no `play/time`, which Play ends.
- **Building the game again** ([ADR-0166](adr/0166-building-the-game-again.md)).
  A change of the game's sources is seen by polling the files that cargo lists, and cargo's manifests and locks above them, until notify comes with M6c.7.
  A source that the last build did not list, a new file, is seen only with a change of one that it did.
  A new build that builds but does not start, or crashes as it starts, ends Play, and the run's save goes with Play's directory.
  Cargo stopped during a build leaves its compilers to finish the crate under way.
  A process that cargo started and that holds its output open after cargo ends delays the build's end until it lets go of it.
  On Windows, the copy that runs left the build free to replace the program, and no console window opened, on a hosted machine on 2026-12-24 ([H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines)); no test keeps it.
- **Play's time to control** ([`docs/measurements.md`](measurements.md), M6c.4d).
  A level of 100 000 entities gives control far over ADR-0110's budget in a debug build: the editor writes the level, and the game reads and spawns it, without optimizations.
  Such a level fits one scene file only with entities that hold little (`slime_serialize::MAX_VALUES`), which a level cut in several files does not have to.
  The owner chose, on 2026-10-29, to leave it until M6c.6b measures it again.
- **Compiling** ([ADR-0221](adr/0221-compiling-within-its-budgets.md), [`measurements.md`](measurements.md#c1-after-ryzen-7-5800x)).
  A change of a game's code runs again in a debug build within [ADR-0215](adr/0215-the-engine-measured-against-the-market.md)'s budget by a tenth of it, and only with mold, in the Nix shell on Linux: rustc's own lld, outside it, misses the budget, and Windows is not measured.
  The figure is a sum of the build's time and Play's time to control, not one interval timed end to end.
  `cargo build --workspace`, a game with its editor, and the examples with the tests each resolve a set of features of their own: the first build of one after another compiles the engine again, once.
  Followed by cargo's `resolver.feature-unification`, [rust-lang/cargo#14774](https://github.com/rust-lang/cargo/issues/14774), once it is stable.
  A game's Rust code reloaded hot, its state kept, does not exist yet: Stage 8.
  CI builds the profile for shipping on Linux only; it built and drew the zone on a hosted Windows on 2026-12-24.
  Unreal's, Unity's and Godot's compiling is not measured: Stage 6e.
- **Editing while playing** ([ADR-0165](adr/0165-editing-while-playing.md)).
  An undone deletion does not reach the game, which plays on without what it restored until Play starts it again.
  A step that the game refuses stays applied in the game up to the command refused.
  A step that sets what the game's run changed overrides the run without a word.
  A gesture reaches the game once it ends, not as it drags.
- **Every multisampled depth target can be read by a shader** ([ADR-0159](adr/0159-picking-and-the-selection.md)), so that the outline's frames resolve the scene's depth.
  Every view of four samples makes its depth so, whether it outlines or not, which some GPUs may compress less; nothing has measured it.
- **A comment within a value written on several lines is lost** when the editor writes the level again, but for the end of the value's first line (`slime_serialize::keep_comments`).
- **The canvas draws nothing turned or scaled** ([ADR-0137](adr/0137-the-canvas.md)).
  The items name a transform, which the store holds after them, the identity alone; transforms of their own come with uwui's first stage, which builds what turns and scales items ([ADR-0194](adr/0194-stage-6d-uwui-leaving-the-engine.md), [ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)).
  Drawn turned on radeonsi's OpenGL ES, an image of colours differs from Vulkan's by up to 10/255 on a few pixels, in M6d.4a's prototype; Mesa's GL on the CPU does not show it; its cause is not known; followed at uwui's first stage, which turns items ([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)).
  An image is read at its first level: one drawn much smaller than it is shows steps.
  An image's edges are neither rounded nor smoothed between two pixels.
  An image of colors darkens where an opaque texel meets a transparent one of another color, its texels filtered before they are multiplied by their alpha.
  A shadow is an approximation, a few hundredths of its alpha from the box blurred exactly.
  A canvas holds at most as many items as its store, a storage buffer or a texture, fewer in a texture on a device whose textures are small, as WebGL2's (`CanvasRenderer::max_items`).
  The interface's budget is checked on the RX 6900 XT alone, through ADR-0114's ratios.
  Writing a canvas's items into its buffer costs the CPU in proportion to their number, item by item ([`docs/measurements.md`](measurements.md), M6b.3a): 100,000 items made in 3.1 ms and written in 2.9 ms, one written alone in 1.2 µs ([M6d.4a](measurements.md#m6d4a-the-canvass-prototype)); followed at uwui's first stage, whose drawing keeps the items across frames and writes what changed ([ADR-0243](adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md)).
- **uwui drawn with Direct3D 12 itself has run on Windows' renderer on the processor alone** ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
  CI's Windows machine has no graphics card: no driver of one has drawn the canvas, the display lists nor the desktop host's windows, and their speed and their memory are not measured there.
  Not seen for the same reason: the choice among several GPUs, a window shown on a display wired to another GPU than the one that draws, how a window looks while a person resizes it, and a GPU really reset by Windows. CI has Direct3D take the device away (`RemoveDevice`), has the queue wait in place of a GPU that never answers, and tries the choice's rules on plain values (`crates/uwui-desktop/src/gpu/direct3d`).
  A window shows nothing behind it: DXGI refuses alpha to the swap chain of a window. A translucent window needs one made for DirectComposition, which nothing asks yet, as Windows draws the shadow and the corners around uwui's bar.
  Each draw sets a heap of descriptors of its own, which Microsoft says may cost a wait on some cards: to be measured on one, with several canvases in a frame; if it shows, one heap for the renderer, a range of it for each draw.
  Each draw copies its items into the card's own memory, since a pixel reads them several times: the gain and the copy's cost are not measured either.
  The shader's programs come from FXC, which runs on Windows alone: who changes the shader elsewhere takes them from what CI publishes when its test fails.
  No test refuses the mapping of a buffer that was made: the device that stands in refuses the device's own calls.
  Followed by the owner's [checks by hand](checks-by-hand.md) on a Windows PC, which draw with it since the host does.
- **A window that grows on an older Windows is black past its image until the next one** ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
  uwui's desktop host asks DXGI for the window's color there; Windows Server 2025 shows it, Windows Server 2022 shows black, seen on GitHub's machines, whose GPU is the processor.
  The host draws the new size at once, so a person sees it for a frame, on a light look above all.
  Its test, `a_window_that_grew_shows_its_image_as_it_was`, fails there; CI runs it on Windows Server 2025 alone.
  Followed by the owner's [checks by hand](checks-by-hand.md) on a Windows PC.
- **uwui drawn with Metal itself gives no time of the GPU's** ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
  Apple's GPUs time a pass at the ends of its stages and others between its draws, each to be written apart; CI's Macs, whose device lists no counter, can check neither.
  Until then a host reads the time of its whole command buffer, `GPUStartTime` and `GPUEndTime`; `tests/canvas_times.rs`, which measures by hand on Linux, does not run on a Mac.
  Followed by [uwui's plan](https://github.com/Slime-Corp/uwui/blob/main/docs/PLAN.md#beside-it-before-stage-1).
- **uwui drawn with Metal itself has run on GitHub's virtual Macs alone** ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
  No real card has drawn it, and its speed and its memory are not measured there.
  macOS 15 also runs on Macs with Intel's processors, some with an AMD card whose memory is its own: CI has one with Intel's processor, whose virtual GPU says so of its memory, but which is neither Intel's nor AMD's.
  GitHub said in 2025 that it keeps this machine, `macos-15-intel`, until August 2027.
  No GPU has failed a frame in a test: an object stands in for the encoder of the copies, and loses them; in the desktop host's tests, one stands in for the frame's commands, and says that they failed.
  That host hears of such a frame at its next turn, mostly the display's next refresh: where the GPU fails it later, a window that came to rest shows what the GPU left until its next event. A block of Metal's (`addCompletedHandler:`) would wake it, by the crate named in the next item.
  uwui's desktop host draws its windows on macOS with it; its checks by hand, on a Mac with two GPUs and one with a GPU outside it, wait for such a machine.
- **uwui's desktop host is not told that a GPU outside the Mac is about to go** ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
  Metal tells it through a block that the program gives it as it lists the GPUs (`MTLCopyAllDevicesWithObserver`): the crate of blocks, `block2`, which ctrlc brings already, would become a dependency of the host's own.
  The host learns that the GPU is gone from the first frame that fails there, or the first image that the window's layer does not give, and draws the next one on another: the frame between shows late, and a window at rest keeps its last image. No machine has shown it. By default the host draws on such a GPU only where it is the last one; with `UWUI_POWER_PREFERENCE=high`, also where it drives the main display, or where the Mac's own are all integrated.
  Followed by [uwui's plan](https://github.com/Slime-Corp/uwui/blob/main/docs/PLAN.md#beside-it-before-stage-1).
- **CI turns off one check of Metal's validation of shaders, how textures are used** (`MTL_SHADER_VALIDATION_TEXTURE_USAGE`, `.github/workflows/ci.yml`): in a virtual Mac on macOS 26, it finds fault with every texture that a shader reads, a right program's included (seen on macOS 26.7.3, not on macOS 15), until Apple mends it.
  On the Mac with Intel's processor, that validation is off whole: its virtual GPU gives no argument encoder, with which the validation begins each pass, and the program stops there without a word (macOS 15.7.9).
  The crate's shader is the same on every Mac, and validated on the two others.
- **A window that goes to full screen on macOS showed white once** (`the_program_fills_the_display_with_its_window_zooms_and_minimizes_it`, `crates/uwui-desktop/tests/macos.rs`).
  On GitHub's macOS 26, a capture begun 505 ms after the change found a white point 4 pixels from the display's right edge, as the host still drew with wgpu there. Not diagnosed.
  A guess: AppKit gives the window its last size while it says that the window is hidden, for which the host draws nothing until the change ends, half a second later. Watched on a loaded Mac, it did so in 5 changes of 104, each a return asked as the window had just filled the display: in each, AppKit then said that the window showed, for some 15 ms, in which the host now draws. The change that showed white was a first way to full screen.
  The test now says each white point, and CI publishes what it captured when it fails.
  Followed in uwui's repository after the move, by CI until then.
- **No blank window is free of uwui** since `uwui-blank-winit` left with wgpu ([ADR-0406](adr/0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)).
  uwui's lead is judged on what each program costs above a window that only clears and presents ([ADR-0213](adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md)); `uwui-desktop`'s example `blank` holds uwui's device and renderer, whose cost would not count.
  To write, by the system's own calls, in uwui's repository, before its programs are next measured beside their rivals.
- **The engine draws uwui through wgpu, whose error scopes it reads at once** ([ADR-0244](adr/0244-the-engine-lends-its-device-through-a-guarded-door.md)).
  On every backend of wgpu's own, Vulkan, Direct3D 12, Metal, GL and WebGL2, wgpu answers a scope before the call returns; through a browser's WebGPU it answers later, and `slime-app`'s bridge (`crates/slime-app/src/drawing.rs`) panics there: the engine runs in no browser.
  uwui itself, which calls the browser's WebGPU by `uwui_render::webgpu`, has no such fault: it gives the refusal at a later draw.
  Ends with that bridge's half, when the engine leaves wgpu ([ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)).
- **The canvas's choice of a texture on a device that refuses storage buffers to the vertex stage is not tested** ([ADR-0247](adr/0247-the-canvas-tested-on-opengl-es-through-uwui-renders-feature.md)).
  Such a device, of OpenGL ES 3.1, counts storage buffers in the fragment stage alone; the canvas tries a layout with one in both stages in an error scope, and takes a texture when it is refused.
  No device of CI or of the owner's machine refuses it: Vulkan, Direct3D 12 and Mesa's desktop GL accept it, and OpenGL ES 3.0 counts none.
  Nor do GL's own storage buffers run, which desktop GL and OpenGL ES 3.1 give: the tests on GL take WebGL2's limits.
  wgpu's GL backend on Windows is type-checked by clippy, neither built nor run; on a GPU's GL driver, it ran in M6d.4a's prototype alone.
  Ends with the path of WebGL2 and OpenGL ES, removed before uwui's Stage 2 ([ADR-0353](adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).
- **The interface's budget is not measured where the device gives no timestamps** ([ADR-0245](adr/0245-the-interfaces-gpu-budget-counts-what-it-adds-to-the-frame.md)).
  ADR-0245 takes the difference there on the wall time of a loop that the GPU bounds; `render.canvas` and `ui.draw.menu` give what the interface adds only from timestamps, and on OpenGL ES nothing but its passes' count.
  Their frames with and without the interface alternate in blocks of three, the times of a block's second frame kept, rather than frame by frame as ADR-0245 writes: a frame's times come back at the next frame, so that a block reports a frame of its own kind.
  Followed at the web's trial, which measures on devices without timestamps ([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#stage-6d--uwui-leaves-the-engine)).
- **uwui writes five of its errors by hand** ([ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md)), where `uwui-render` and uwui's others derive them with `thiserror`.
  They are `DocumentError` and `DocumentErrors` in `document.rs`, `ReadError` and `WriteError` in `dock/document.rs`, and `TokenError` in `theme/token.rs`.
  Four could be derived; `DocumentErrors` could not, its message walking a list.
  A document of a later version is told two ways: a dock's layout by `ReadError::Later`, a theme, a style sheet or a table of shortcuts by `DocumentError::later`, a field of a struct not `#[non_exhaustive]` ([ADR-0286](adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md)).
  uwui's desktop host and its platform layer write theirs by hand too, each over a `String`: `HostError` and `GpuError` in `uwui-desktop`, `Error` in `uwui-windowing`.
  `uwui-kdl` writes its own by hand on purpose: it depends on nothing ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  Followed at [M6d.10b](plan/m6d.10b.md), which sets uwui's rule for errors.
- **The interface's images are textures that the program gives** for the keys of its display list ([ADR-0139](adr/0139-text-drawn-and-the-display-list.md)).
  Cooked images that the asset cache holds come with their first user, M6c.7's asset browser.
  A draw that asks for more glyphs than the atlas's budget holds leaves some out; a glyph larger than a page is never drawn.
  A draw that meets glyphs no draw has asked for rasterizes them on the thread that draws: a few milliseconds for a menu's first draw ([`docs/measurements.md`](measurements.md), M6b.3b).
- **The interface's text has one style per text** ([ADR-0136](adr/0136-the-interfaces-text.md)): spans of several styles in one text come with their first user.
  An italic or a weight that a family lacks is drawn with its closest face, its slant or boldness not made up.
  A face whose colors are only of `COLR`'s second version, as some emoji fonts of systems, draws no color: swash draws the first version alone.
  A word wider than its box, on a line before the last one shown, overflows the box rather than being cut.
  The cache's memory is an estimate fitted once to a measurement, of texts not cut.
  Fonts registered are never let go.
- **The editor's window reads the system's list of fonts as it starts** (`Fonts::with_system_fonts`, [ADR-0133](adr/0133-font-files-under-the-open-font-license.md)).
  It falls back on them for the writing systems that the editor's look does not ship.
  fontconfig's list took some 55 to 75 ms on a Ryzen 7 5800X, measured once in a release build; the first text in a writing system found that way, some 4 ms more.
  Reading the list in the background, or at the first character that no font registered has, would take it off the start.
  M6c.Q2d measures the editor's start against its budget, and follows it.
- **CI's jobs and their limit of 20 minutes** ([ADR-0123](adr/0123-the-linux-checks-in-two-jobs.md), [ADR-0144](adr/0144-the-cooked-zones-key-in-ci.md), [ADR-0155](adr/0155-the-editors-design.md), [ADR-0175](adr/0175-the-quality-bar.md), [ADR-0228](adr/0228-ci-split-again-each-job-within-20-minutes.md)).
  Each job of CI must end within 20 minutes, and every milestone adds to the checks.
  Since ADR-0228, Linux jobs run `scripts/check.sh`'s parts side by side, six since ADR-0400, and the Windows tests run in three jobs beside `windows-release`; each builds the workspace from nothing, which no cache keeps.
  `check (headless)` has the least room: the runners' speed varies by about 40 % from one day to the next, the same code included, which would take it near its limit on the slowest day seen ([ADR-0228](adr/0228-ci-split-again-each-job-within-20-minutes.md)).
  The cooked zone is cached, keyed on the packages that the cooker is built from: a change of the cooker's sources or packages cooks it again, which adds about 3 minutes to `check (game)`, `windows (game)` and `windows-release`.
  `check (game)` also runs the benchmarks' counters, about 2 minutes ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)).
  `compositors (yuna)` passed it twice on 2026-12-24, by less than a minute, on a slow runner or with the zone to cook again ([`measurements.md`](measurements.md#m6d9a3a2d-the-author-kept)).
  The series' jobs, `mutter`'s apart, passed it in three runs of the ten read on 2026-12-25, by up to 3 minutes, on `main` and on two branches; the same steps take 13 minutes on a quicker runner ([`measurements.md`](measurements.md#m6d7d2b-macoss-sizes-and-several-windows)).
  Each milestone records its jobs' times in [`measurements.md`](measurements.md); a job that nears its limit again brings back the choice of ADR-0228: split again, or a cache of the compiled dependencies, rejected there.
  Run over the workspace, `--ignored` would also run the measurements that other crates ignore, meant for release builds.
  How the jobs grew and were split: [`history.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/history.md#ci-and-its-limit-of-20-minutes).
- **The quality bar's budgets are checked by hand, or not measured yet** ([ADR-0175](adr/0175-the-quality-bar.md)).
  CI keeps the benchmarks' counters and the ratio of the editor's interface ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)), on Linux only; every time is measured by hand.
  A game hidden is checked at rest in a headless Yuna in CI, minimized ([ADR-0321](adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)), and was on the owner's compositor by hand; minimized on Windows, seen once on a hosted machine ([ADR-0187](adr/0187-a-hidden-window-at-rest.md)).
  Starts and input to present are measured on the owner's machine only, their times absolute, in a headless Yuna and a headless sway: a person's path through the desktop's compositor and display is not measured ([ADR-0189](adr/0189-first-measures-of-time.md)).
  The editor's start passes its budget, its steps run one after the other: the GPU opened, the system's fonts read, the renderer's pipelines made ([`measurements.md`](measurements.md#m6cq2d-ryzen-7-5800x-and-rx-6900-xt)).
  The zone opened in the editor passes its budget too ([ADR-0191](adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).
  Cold starts need root: a person measures them ([ADR-0192](adr/0192-the-budget-of-a-cold-start.md)).
  Memory, video memory and power are measured on the owner's machine alone, by hand, the GPU's power by amdgpu's sensor; no other tier's machine, nor another GPU's driver, is measured ([ADR-0193](adr/0193-first-measures-of-resources.md)).
  The editor's interface passes its budget on the owner's machine once other programs fill the memory that its GPU, without resizable BAR, lets the CPU map: the canvas's draw then meets [ADR-0041](adr/0041-render-graph.md)'s stall, whose fix is out of Stage 6c ([`measurements.md`](measurements.md#m6cq2b-ryzen-7-5800x-and-rx-6900-xt)).
  That was the RX 6900 XT; the RX 9070 XT lets the CPU map all of its memory, so the stall does not show there, and stays to check with resizable BAR off ([ADR-0335](adr/0335-budgets-kept-on-the-rx-6900-xt-checked-on-the-measuring-machine-through-ratios-measured-on-the-engines-own-benchmarks.md)).
  A frame of the interface standing still allocates, which `benches/counters.txt` counts without a budget, with its bytes.
  The editor's window does too, and its bytes follow the length of the repository's path: a text that holds a path is made again at each frame, not found yet; `editor.window` counts its allocations alone.
  The benchmarks' allocator does not run under Miri ([ADR-0186](adr/0186-counters-and-ratios-in-ci.md)); nor do `slime-app`'s three calls that read Windows' clocks, of which Miri gives the performance counter and its frequency, not the unbiased interrupt time ([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)): no job of CI runs Miri.
  The benchmarks that load in the background report their longest frame, judged against no figure.
  The hierarchy's search passes the editor's interface's budget; M6c.Q3.
  The readers of files are not fuzzed, and a crash leaves no report; M6c.Q4 ([ADR-0176](adr/0176-fuzzing-and-crash-reports.md)).
  `slime-app`'s diagnostics log a panic through a hook (`crates/slime-app/src/diagnostics.rs`), and ADR-0176 plans the report as that hook's alone: it would miss crashes that are not panics, and nothing counts the hours of use without a crash that [ADR-0215](adr/0215-the-engine-measured-against-the-market.md) asks; M6c.Q4 takes both ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).
  Packages are neither signed nor built reproducibly, until Stage 11 ([ADR-0177](adr/0177-audits-and-releases.md)).
- **The lock file holds `blocking` at 1.6.2** ([ADR-0185](adr/0185-rest-checked-in-ci.md)).
  1.7.0, the latest release, keeps an idle thread of its pool waking forever, which would wake the editor at rest through AccessKit's adapter.
  `deny.toml` bans 1.7.0 and later.
  It goes once a release of `blocking` ends its idle threads again.
- **The interface's tree** ([ADR-0140](adr/0140-the-tree-of-elements.md)).
  A frame walks every element of its roots, to find what to draw again and to gather the display list, even when nothing changed.
  A list shows the rows of a new range one frame late, when it first shows or when it scrolls after its builder ran.
  A text in a root laid out from right to left keeps its own direction: a Latin paragraph starts at its box's left.
  No element is placed out of its parent's flow but in a layer of its own ([ADR-0150](adr/0150-layers.md)).
  The marks of what changed hold an element's style, layout, paint and meaning ([ADR-0146](adr/0146-screen-readers.md)).
- **Input and focus** ([ADR-0142](adr/0142-input-and-focus.md)).
  Only buttons, fields and widgets hold the focus; only buttons and widgets are pressed; boxes that scroll and lists scroll with the wheel.
  A press on what the interface draws is taken whether or not it does anything, from what its last frame drew: a game's interface that lets presses through draws nothing where they fall, and the wheel with it.
  The shadow that a box casts takes presses over the box, not over the blur that spreads past it.
  A root is modal from when it is added.
  The interface's actions reach no command of the editor or of a game but through the program.
  The hover follows what a layout moved under a still pointer a frame late; the focus leaves an element disabled or hidden at the next frame.
  A layout of another script than the Latin one matches a chord of a letter by the key's place, and a chord of a digit or a sign by its meaning alone.
  The example `interface` scrolls its list with time, which the wheel does not move.
- **Text edited** ([ADR-0145](adr/0145-text-edited.md)).
  A double or triple click selects no word or line, and the caret does not blink.
  A field of one line leaves the up and down arrows to the focus, and shows no bar of its own as its text scrolls.
  It lays its text out one caret's width within its content box, so that the caret shows at either end.
  It does not scroll up and down: a text taller than its box is cut above and below.
  Escape in a field leaves the focus, which commits what the user typed rather than giving back what it held.
  Each edit lays the field's whole text out again, at a cost that grows with its length: about 1.1 ms for 4,000 bytes on the high tier, so about a quarter of a second for each keystroke in a field of 1 MB.
  A field undoes up to 100 edits, each a whole copy of its text, and forgets them when the program gives it another text.
  A field has no length that it holds at most, so that a huge text pasted is taken whole, the owner's choice ([ADR-0255](adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md)). Past about 0.5 MB, one field's layout outweighs the cache of laid-out texts, 32 MiB at some 50 bytes for each byte of text, which then lays the other texts out again; not measured.
  Followed by a milestone of its own, among the [ideas waiting for their milestone](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/PLAN.md#ideas-waiting-for-their-milestone): undo by edits, the layout by paragraph, a large layout outside the cache's budget, and a maximum length that the program sets, counted in graphemes, the cut told to the person.
  A field of numbers has no bounds, and reads a full stop alone as its decimal mark, whatever the user's language.
  A field of numbers without a prefix is dragged only while it does not hold the focus.
  A line break followed by a combining mark, which an input method or a paste may write, stops a debug build in a field: parley 0.12 asserts, as it moves the caret there, that a line's end is a cluster's; a release build does not check it.
  An edit that leaves the caret inside a joined emoji, between two of its parts, is told to input methods there until the next key moves it to the emoji's edge.
  The input method's window is placed beside the caret as the last frame drew it.
  In the engine's host, winit turns it off and on again as each field's input starts, and applies an edit whatever input it was for: on GNOME, a syllable left by the focus, kept in its field, may be written in the next one too. uwui's desktop host waits instead ([ADR-0387](adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)); followed as the engine moves onto its platform layer ([ADR-0279](adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)).
  A key that an input method passes on while it composes edits nothing and runs no shortcut, since [ADR-0145](adr/0145-text-edited.md): Ctrl+S then does nothing.
  A text that the program gives while an input method composes, which the field reads without the composition, is left aside: a field clears itself once the composition ends.
  The clipboard holds text alone.
  A cut deletes what it wrote whether or not the host has a clipboard: uwui does not know; the undo gives it back.
  A paste of the platform's, with no field that holds the focus, is not given to the program: the web's and macOS's hosts, which give it, read it ([ADR-0255](adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md)).
  On Wayland, the clipboard needs a compositor that gives the protocol of the clipboard's managers, wlroots', niri's and Hyprland's among them, and falls back on X11 through XWayland elsewhere: in Mutter without XWayland, and on an agent's seat of Yuna, fields copy and paste nothing ([`compositors.md`](compositors.md)).
  An agent sets a field's value whole, and does not type in it key by key.
- **Widgets** ([ADR-0148](adr/0148-widgets.md)).
  A check box has no third state, mixed; M6c.5f gives it one.
  A slider lies across alone, and shows neither ticks nor its value.
  Tabs have no button that closes them, are not dragged, nor scrolled when the bar is too narrow for them; M6c.8 drags them and gives them one; the dock's panels close by the program ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)).
  Two panels are two, of no least size, and a third child is folded; M6c.8 gives panels a least size.
  Scroll bars show over the content as long as it does not fit, and have no arrows.
  Whether a section is open, which tab is chosen and where a handle stands are the interface's alone: they tell the program nothing, and an element that a builder removes forgets them.
  The editor's look has no italic faces, and its fonts hold no Greek.
  The look is built into the program, not cooked: the dev overlay carries it into a game's development build, and the game's build for shipping leaves it out.
- **The look's foundations** ([ADR-0149](adr/0149-the-looks-foundations.md)).
  The color functions are four, and work on whole colors, not on their lightness, chroma or hue alone.
  Transitions move colors, opacity and a section's height, not sizes, places nor what a layout gives.
  They go on only while the host gives the interface its frames' times (`Ui::set_frame_shown`); a section that opens is laid out twice in the frame that starts it.
  An opacity multiplies each primitive's alpha, rather than drawing the element apart and blending it whole: overlapping parts of a translucent element show through each other, until groups are drawn apart ([ADR-0171](adr/0171-effects-of-the-interface.md)).
  A shadow is not placed on whole pixels.
  On Linux, the system's dark or light preference is not read: winit reads no desktop's settings, and the portal of the desktop's settings would need a new dependency; Windows reports it.
  No host of the engine gives the system's size of text or less motion: the editor follows neither, and gives no setting of its own; `Ui::set_preferences` waits for the reader of uwui's first stage ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)).
  Followed by uwui's reader of the system's preferences, which the engine's platform layer calls once the editor is ported to it ([ADR-0226](adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)); the reader's dependencies are put to the owner when it is built.
- **The user's size of text is checked on the `widgets` example alone, and the look has one set of high contrast** ([ADR-0237](adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md)).
  At 200 %, a test finds no text of the `widgets` example cut, with the statistics, the sheet of shortcuts and a notification open; it reads labels, buttons, toggles, segments, tabs without a count and check boxes, not a field's text, a menu item's, a section's or a floating panel's title, a tab's count nor a list to choose from: menus, the palette of commands and the colour picker are not checked.
  The editor at 200 % is not checked: its boxes of fixed size that hold a text may cut it.
  The look's high contrast is dark alone: a user who asks for light and more contrast gets dark.
  Light or dark and more contrast choose the look's themes by hand (`look::themes`), not from `Preferences`.
  Followed at uwui's first stage, where the look becomes a value whose sets the interface chooses from `Preferences`, and the themes' test kit renders every look at 200 %; the editor, once ported to it.
- **The engine gives uwui the frame's start and each event's reception, and nothing tells it of a resume** ([ADR-0227](adr/0227-the-time-that-motion-reads.md), [ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)).
  `slime-app`'s windowed loop gives uwui each frame's start (`FrameSource::Started`), not when the frame shows, and stamps each event as winit hands it over (`EventSource::Received`): winit gives neither time.
  Motion therefore steps with the loop's wakes and lags by the frames in flight, and a fling's speed would be read from stamps that cluster behind a busy frame.
  The loop's own waits end late by the length of a suspend, though what they wait for was due on the host's clock: on Linux, winit's `WaitUntil` waits on `std::time::Instant`, which stops during one; on Windows, winit waits by a relative time, which since Windows 8 does not count one. The loop measures the time suspended and logs it, but only once something wakes it.
  On macOS, the engine's host clock is `std::time::Instant` itself, which stops during a suspend; uwui's desktop host reads there the clock that goes on.
  An event carries its time ([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md)), of which uwui keeps the time, not its source.
  The engine gives no root a clock of its own: no game's root runs on uwui yet, and the dev overlay and the editor follow the host's clock.
  A motion asks for every frame while it moves.
  Followed for uwui's desktop host at [M6d.7](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7--the-desktop-host-its-window-and-its-frames)'s parts, which read each platform's times and events' times (Wayland's pointer since M6d.7a1, its keyboard at M6d.7a2a and its frames since M6d.7a2c2, X11's pointer and frames since M6d.7b1, its keyboard at M6d.7b2, Windows at M6d.7c, macOS's mouse and frames since M6d.7d2a, its keyboard at M6d.7d3), the system's notice that it resumed with the time suspended (Linux since M6d.7b3, Windows at M6d.7c, macOS at M6d.7d3), and macOS's clock since M6d.7d2a ([ADR-0270](adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)); for the engine, its frame's time at M6c.Q2f ([ADR-0271](adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)); the layer of games' interfaces, which feeds a game's clock to its roots ([`uwui-needs.md`](uwui-needs.md#slimeengines-own)); uwui's first stage builds the caps of motion.
- **Of the window's lifecycle, uwui hears the focus, and a resume from its desktop host alone** ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md), [ADR-0315](adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md)).
  The engine gives no resume, nor any host a suspend or low memory: winit 0.30 gives them on phones and the web alone, nowhere the engine runs; uwui's desktop host gives a resume through `Ui::resumed` since M6d.7b3.
  A target lost or made again is not given: nothing in uwui reads them yet. A target removed is, by `Ui::remove_target`, from uwui's desktop host since M6d.7e1a; the engine's target goes only as the run ends.
  Whether a target is covered is not given: nothing in uwui draws it otherwise; the engine holds a covered window's frames itself.
  The focus's loss ends a drag and Alt alone; a press of a button held as the focus left still presses it at the release that the platform makes.
  Followed for the engine when it moves onto uwui's desktop host; by a host on a phone for the rest.
- **A modal root reaches its own target alone, and the engine gives the pointer's moves of a frame as one** ([ADR-0253](adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md), [ADR-0256](adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md), [ADR-0258](adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md)).
  A modal root blocks its own target alone: a dialog in a window of its own, or panels torn off into windows, would need one that blocks a parent window or every window, which nothing reads yet.
  A target's record of its frames, its time and whether it holds a change, is kept until the target is removed (`Ui::remove_target`), which forgets it, its number refused from then on ([ADR-0324](adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).
  The active target is the one of the last key, button or system's focus given; a write of the program's own, without a person's gesture, goes to that window.
  The engine has one window: it holds one move of the pointer, without a target, the owner's choice; a host of several windows holds one for each.
  The engine holds the pointer's last move until another event or the frame: what the editor's viewport measures along the path, a drag's threshold and an orbit's length, sees one move for each frame, so a move out and back within a frame counts for nothing.
  A host that gives every move pays a hit test for each.
  The outputs tell the window only what changed since the run last read them: a presentation must give the same interface at every call once it gave one (`Presentation::ui`), or the window keeps the cursor and the input method that the interface asked before; no presentation gives another, and the contract stays until one does ([ADR-0264](adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md)).
  The cost of a move on the lowest machine that the quality bar names is not measured: that machine is not set up yet ([`PLAN.md`](checks-by-hand.md)).
  The moves between two frames, the wheel's phase, a field's purpose but a secret's, the pointer's entering and whether the cursor shows are not built: no code reads them.
  The kinds of a point came at M6d.7e2a ([ADR-0326](adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md)).
  A question over a field of 4,000 bytes whose long word follows text of two directions costs about 0.2 ms, ten times as much as over one direction, the character at a point included; the cause, found neither in uwui nor yet in parley, is not known ([`measurements.md`](measurements.md#m6d5c2-the-clipboard-and-the-hosts-questions)).
  Followed by a layer's own target with its reader; the pen, inertial scrolling and the hosts of Android and the web, which read the rest.
- **Starting many transitions at once looks each one up in the list of those under way** ([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)).
  `Ui`'s styling and a section's reveal search the list of transitions under way before adding an element to it: a change of look that starts a transition on each of the editor's 12,487 elements makes about 78 million comparisons, inside the frame of the change that `ui.tree.look` times.
  Its share of that frame is not measured; found by M6d.5c3b's closing review, outside its change.
  Followed at uwui's first stage, which builds the caps of motion.
- **A wake that runs uwui's tasks without drawing waits for its executor** ([ADR-0251](adr/0251-the-engines-host-clock-and-its-times.md)).
  uwui asks only for its next frame due (`Ui::next_frame_due`), no wake: it has no tasks yet, and its timers, tooltips, submenus and notifications, all change the drawing, which waits for a frame.
  Each wake of the host's waker asks the engine for a frame; a hidden window holds it as [ADR-0187](adr/0187-a-hidden-window-at-rest.md) says.
  Followed at uwui's first stage, which builds the executor of [ADR-0211](adr/0211-the-executor-and-other-threads-through-channels.md), the next wake and a wake that draws nothing.
- **Layers** ([ADR-0150](adr/0150-layers.md)).
  A menu's separators are boxes of the class `separator` that the look styles, not a kind of their own.
  A menu has no letters that jump to an item.
  A menu has no way to cross its siblings towards an open submenu: resting on another item on the way closes it.
  A list to choose from does not scroll its options: a list taller than the window is cut.
  Tab within an open list moves among its options rather than closing it.
  A tooltip shows for the keys' focus alone, not the program's, and is not placed beside the pointer.
  A floating panel has a least size of its own; the dock's floating panels dock again by the program's "Move to" ([ADR-0174](adr/0174-layouts-kept-floating-panels-and-closed-panels.md)), not by a drag, which M6c.8 adds.
  A floating panel does not keep its place against a window that shrinks: it is placed within the window, but keeps what the user left.
  The bar of menus takes Alt let go alone whenever an interface holds one: a game whose interface holds a bar loses Alt as a key of its own.
- **Rich fields** ([ADR-0151](adr/0151-rich-widgets.md)).
  A press on a focused field's prefix that does not drag places its caret at its start.
  A field's prefix and its unit's symbol are drawn whatever their width, cut by nothing.
  A bar of progress without a share that less motion stills stays still until it is drawn again.
  The look's fallbacks for a magnifier and a cross, without a font of icons, are one disc.
  Units are of three families, lengths, angles and times, not masses, speeds or colors.
  The box of a section's header is placed by the interface after taffy lays it out, which placed it from the wrong box.
  A content box takes its padding from the left whatever the root's direction: an asymmetric padding is mirrored wrongly from right to left, which the fields' marks allow for.
- **What the editor tells and finds** ([ADR-0151](adr/0151-rich-widgets.md)).
  The palette finds commands by letters in order, without forgiving a letter typed wrong.
  The sheet of shortcuts takes no focus: a screen reader says nothing as it opens.
  A notification's mark that closes it is named `close` in English.
  No check hears the notifications of the engine's windows as a screen reader does; uwui's desktop host's does, on Linux.
  The stack of notifications turns from its corner as a layer at a point does, which holds for a stack wider and taller than its margin, as every notification is.
- **What the log says of agents' changes has limits** ([ADR-0340](adr/0340-the-authors-of-an-editors-steps-kept-a-number-for-the-time-agents-alone-named-in-the-panel-the-log-without-values.md)).
  The tools read its last 1,000 lines (`slime_channel::MAX_LOG_LINES`), and each change of an agent is one: a thousand values set push out what the program said of itself.
- **What agents see** ([ADR-0143](adr/0143-what-agents-see-of-the-interface.md)).
  A tool reads an interface only in a windowed run, from its last frame; a list of its elements walks the tree by pages, each within its share of a frame ([ADR-0260](adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md)).
  A list's rows named by number keep their ids while their content shifts: a list read by pages while rows come and go may skip or double one, as the editor's hierarchy's; so may siblings that change their order between pages, one moved to another parent, and the element where a page ended removed with the sibling that followed it ([ADR-0263](adr/0263-the-cursor-of-elements-anchored-on-its-next-sibling-what-a-list-may-skip-the-slots-read.md)).
  A path holds while the roots below its own stay.
  A key's name that holds `/`, or that `#` and digits make, cannot be read back from a path.
  A row of a list is found by its number; the names of its texts are not gathered into its own, unless its builder names it, as the editor's hierarchy names its items.
  Followed at uwui's first stage, whose lists key their rows by what they show, and whose paths read back every key.
  Games link `uwui` through `slime-app`, whether they have an interface or not.
- **The dev overlay** ([ADR-0152](adr/0152-the-dev-overlay-on-the-engines-interface.md), [ADR-0153](adr/0153-tab-and-f6-in-a-games-interface.md)).
  A frame after an entity is spawned or despawned makes the world panel's list again, every name read and filtered: past the budget of a list's frame at 100 000 entities.
  A frame after a rename reads again the names that changed and filters the list: under a millisecond there ([measurements](measurements.md#m6c5a-ryzen-7-5800x)).
  The frames standing still, scrolled, or after the selection changed stay within the budget.
  Its panels keep the size that they open at, their content scrolling, where egui's fitted theirs.
  It holds its interface's tables of shortcuts, which a game's interface would share.
  A game loses F6 while its interface shows a root that holds an element that can take the focus, and F6 gives a panel's bar the focus first.
  Its look, the editor's, is built into the program: its themes are files of `uwui`, read as the program starts, not from the disk while it runs.
  No check of CI runs a screen reader on it.
- **Screen readers** ([ADR-0146](adr/0146-screen-readers.md), [ADR-0397](adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)).
  No check of CI runs a screen reader itself.
  CI reads and uses the `interface` example through AT-SPI on Linux ([ADR-0147](adr/0147-the-screen-readers-check-in-ci.md)), and uwui's `application` through AT-SPI and through Windows' UI Automation; the engine's windows are read by no check on Windows.
  The owner checks Orca and Narrator by hand, on the `interface` example, on the `world` example's dev overlay and on uwui's `application`.
  A label's text gives no runs: a screen reader reads it whole.
  A field of numbers takes no increment or decrement.
  The hover and the press are given to agents, not to screen readers, which AccessKit does not ask.
  A target resized marks all that its roots hold; a modal root opened or closed makes its target's next changes whole.
  A screen reader may act on an element that changed since the person heard it, a row of a list reused for another item: no platform that AccessKit adapts tells which tree a request was asked on, so no number guards it ([ADR-0261](adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md)); a node's number, never given again, and the actions an element takes now are the guard.
  Each target's tree is a tree of its own, not a subtree grafted into the window's: a target drawn as a region of another's image, a texture in the game, is not read there.
  Each element's meaning is made again from the tree when marked, the boxes that only lay others out below it walked, and a field's runs laid out from its text, as it draws it.
  On Windows, which never says that no client reads any more, a window whose tree was asked for once is given an update after each frame until it closes.
  A text that its builder names gives screen readers its name, not its words.
  A caret at the end of a line that breaks within the text is placed at the start of the next, its side lost.
  Screen readers scroll by an item or by what shows, not to an offset.
  A window's title set while the program runs does not reach its node: `slime-app` keeps the title it opened with.
  A host that gives `uwui-accesskit`'s tree another interface leaves the window's reader in the one it left, which keeps it until it goes, of 64 at most; `slime-app`'s presentations give one interface for a run ([ADR-0262](adr/0262-uwui-accesskits-api-one-tree-per-window-the-hosts-node-made-when-needed.md)).
  `deny.toml` ignores three advisories of unmaintained crates that the adapter on Linux brings through zbus 5, zvariant, zbus_names and zvariant_derive, which zbus 6 holds: they go once AccessKit's adapter moves to zbus 6.
  It also ignores a vulnerability of zbus 5, [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724), which zbus corrects in 6.9.0 alone: another program of the person's session can cut an application off from its screen readers until it runs again, and do nothing more. It goes the same way, or once zbus corrects its version 5 too, [asked on 2026-12-27](https://github.com/z-galaxy/zbus/issues/2264); each release looks at it again.
  Of AccessKit's adapters, in uwui's desktop host, each to be looked at again at AccessKit's next release:
  AT-SPI turned off then on within a few milliseconds is seen as one change: the program comes back on the bus without its windows, until it is turned off again.
  AT-SPI hears neither that a section opens or folds nor what a list to choose from holds ([its issue 824](https://github.com/AccessKit/accesskit/issues/824)); on Linux, a program is named after its executable's file; one object stays on the bus for each window closed while it is read.
  Its queue to AT-SPI has no bound; its thread ends with the bus, and nothing is read again until the program restarts; the text of a field is compared whole at each change.
  Where Windows refuses an event, AccessKit panics ([912](https://github.com/AccessKit/accesskit/issues/912)): uwui's layer catches it, and the change is not announced, the panic's backtrace captured each time at a cost not measured; the engine's windows, through winit, do not.
  A client of UI Automation that asks an element's box as its window is destroyed can end the program.
  Once a window was read there, a worker of Windows' own thread pool runs for some 30 µs now and then, though the program rests: the test lets it.
  On uwui's desktop host, the end of a motion longer than some 200 ms, in a hidden window, is told at the next ask; while a window's surface is given up, what changes waits.
  A press that a screen reader makes within the first half second of a guarded element, the agents' question or mark, is left out without a word, as a person's click is, though the mark's buttons are told enabled.
  The agents' question and mark are read by a check on Windows alone; no test holds that a reader's answer is taken before what an agent asks at the same turn.
  macOS' layer serves no screen reader yet: VoiceOver comes with M6d.7d3, after uwui's 1.0.
  Followed at AccessKit's next release for the above; a target's tree grafted into another's, with its first reader, a target drawn in another's image.
- **uwui's reader of KDL** ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  Random inputs test it in `cargo test`, from a seed; no fuzzer guided by coverage runs on it: `cargo-fuzz` needs a nightly compiler, and `bolero` cannot join the workspace; followed at uwui's first stage, in its CI.
  `Document::normal_form` converts a number in binary, octal or hexadecimal in time quadratic in its length, and its output grows with the square of a node's depth (its rustdoc has the figures): a program that writes a document from outside in its normal form may hang for hours on one number; the documents that uwui writes, from typed values, hold neither.
  In a multi-line string, an unknown escape is named before a line indented wrongly above it: its indentation is known only at its end.
  Its tests include the engine's helper of damaged files by its path; at the move, M6d.11, the helper is copied into uwui under uwui's licence, with the owner's go.
- **uwui's package for the web exceeds its budget before it reads a document** ([ADR-0181](adr/0181-uwuis-scope.md), [ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  A probe that lays out and draws a label and a button, built for `wasm32-unknown-unknown` in release, its size optimised, weighs 2.35 MB compressed by brotli, against the provisional budget of 1 MB ([measurements](measurements.md#m6d3b2-style-sheets-in-kdl)).
  1.93 MB of it are the dictionaries of words of Chinese and Japanese, Burmese, Khmer, Lao and Thai that `parley`'s feature `complex-scripts` brings; without them, the core weighs 0.42 MB.
  The owner kept it as debt on 2026-11-11: followed at uwui's milestone of fonts given as bytes, which loads the dictionaries when a text first needs them, as fonts, the budget leaving them out by an amendment of ADR-0181 then; the web's trial confirms or corrects the budget.
- **Shortcuts on macOS are written in part by Apple's rules, and checked by no machine** ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  A chord's modifiers, and Escape, Tab, Delete, Return and the arrows, show as Apple's symbols; Apple's pages give none for Forward Delete, Page Up and Down, Home, End, Space and the function keys, which show by their names, `⌘PageUp`.
  A text field reads macOS's keys of ⌘ and Option, not those of Control, as Control and A to a line's start.
  CI's Mac runs their tests, which press no key of a window; followed by the owner's check on macOS ([`PLAN.md`](checks-by-hand.md)).
- **A build for the web holds the paths of the machine that built it.**
  The probe's module holds some 160 absolute paths, of `cargo`'s registry under the home folder and of the repository, where a panic's place is written: a package for the web built on a person's machine would publish their user name.
  Nothing remaps them (`--remap-path-prefix`); followed at uwui's packaging for the web, before a package is published.
- **Style sheets and themes** ([ADR-0141](adr/0141-style-sheets-and-themes.md), [ADR-0229](adr/0229-styles-typed-as-declarations.md), [ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)).
  A token has no kind of text, though a theme gives texts in a group of their own and a sheet's field of text names them: code gets no token of text until something reads one ([ADR-0241](adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)).
  A token names a colour, a length, a duration or a number alone: no shadow, easing nor font, and a shadow written in code stays under high contrast; followed at uwui's first stage.
  A token is read by an own style alone: a component drawn on the canvas, a knob or a meter, cannot read one, nor less motion when it draws; followed at uwui's first stage, with live values ([ADR-0242](adr/0242-the-canvas-moved-in-three-steps-tokens-read-when-drawn-later.md)).
  The frames' times since M6d.2b2b1, measured at M6d.3a under a load of 2.2 to 2.6, were not measured at rest: they need the benchmarks run before and after on the owner's machine at rest, which no milestone since has had time for; followed at M6d.5, which changes the host that draws them.
  A token that a reload of code adds takes its fallback until the next `Ui::set_style`, which reads the lists declared; followed at uwui's first stage, which builds `uwui dev`.
  The styles made are kept up to a number for each set of rules, each for a kind's defaults, an element's own style and its own states that hold (`Ui::set_style`).
  Past it, an element's style is composed again at each change, its declarations applied one by one, and a transition makes a style of its own for it at each frame.
  Elements folded in a section make styles of their own too, which no other element shares.
  The frame after a change of theme has its targets ([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)), but `ui.tree.look` holds a dozen styles, far below the cap: no benchmark measures a tree past it.
  Followed at uwui's first stage, which benchmarks its own cascade.
  Selectors hold no combinators but an ancestor's kind or class.
  A rule of a style sheet that names `Hovered` or `Pressed` may set what lays out the element, which a hover or a press written in code cannot ([ADR-0231](adr/0231-an-elements-own-style-written-in-code.md)); no rule of the repository does; followed at uwui's first stage, which types rules for each state.
- **uwui's own layers take no defaults, and selected text no color of its own** ([ADR-0230](adr/0230-the-cores-roles-and-each-kinds-defaults.md)).
  The tooltip, the palette of commands, the notifications and the colour picker are containers that the look styles by their classes: without a look they draw no box, and their colors are their elements' kinds' alone.
  A field's selected text keeps the text's color, over the selection drawn at 40 % of the role `highlight`: under forced colours, whose selection is opaque, it would not show.
  The roles `canvas`, `button_text` and `link_text` are not declared, having no reader yet.
  Followed at uwui's first stage, which writes these layers as parts and builds forced colours.
- **Drawing an element again allocates for each element** ([ADR-0232](adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md)).
  An element drawn again makes the lists of its primitives anew, and a control copies its text's look; under the editor's look, each frame of a transition allocates some eight times for each element that it draws ([measurements](measurements.md#m6d2b2b1-transitions-and-the-frame-of-a-change-of-theme)).
  An element of no display, folded in a section, is drawn again while it moves, unseen: `paint` does not skip it, as gathering the display list does.
  A frame whose transition only changes colours draws its elements whole again, not their colours alone.
  A frame after a change of the user's size of text lays every text out again and allocates as much as the tree's first frame at that size ([measurements](measurements.md#m6d2b2b2-the-users-layer-over-what-code-writes)).
  Followed at uwui's first stage, which benchmarks its own paint.
- **The system's fallback is checked only where the system has fonts** ([ADR-0136](adr/0136-the-interfaces-text.md)).
  Its test checks nothing, and says so, on a machine whose fontconfig, or whose lack of it, gives no font for Greek or Japanese, as CI's Linux runners may.
- **An editor's journal grows across recoveries** ([ADR-0135](adr/0135-the-editors-program.md)).
  Each recovery goes on with the journal that it recovered; only a start with nothing unwritten begins it anew.
  The history of steps outlives a stop only when something is unwritten.
  A tool reads the journal by pages, but opening a level still reads its journal whole on the editor's thread, twice when it recovers it (`Session::open`, `Editor::recover`), and the search of a level's journal reads each journal of its asset ID whole (`journal_in`) ([ADR-0265](adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md)).
  Followed at [M6c.Q4](plan/m6c.q4.md), which reshapes the journal's recovery.
- **A selection made just before a crash is lost** ([ADR-0134](adr/0134-the-editors-core.md)).
  The journal writes a selection made apart from a step with the entry that follows it.
- **A journal whose last entry a crash of the system tore is not recovered** ([ADR-0135](adr/0135-the-editors-program.md)).
  The program stops; `--discard` sets the journal aside with every step that it holds, those before the tear included, which only a journal mended by hand plays again.
  It misses [ADR-0215](adr/0215-the-engine-measured-against-the-market.md)'s rule that no work is lost after a crash.
  [M6c.Q4](plan/m6c.q4.md) keeps a journal that a torn write does not stop, and a test in CI kills the editor at random ([ADR-0220](adr/0220-the-roadmap-reshaped-by-the-market.md)).
- **Two editors of one level, each with a journal of its own, do not see each other's changes** ([ADR-0135](adr/0135-the-editors-program.md)).
  The second to write the level is refused, the file changed apart from it, and its changes stay in its journal alone.
- **Two lookups read Cargo's build directory, whose layout Cargo keeps internal** ([R1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#r1--rust-1100), [ADR-0304](adr/0304-rust-1100-in-a-milestone-of-its-own-after-s1-new-crate-versions-three-days-old.md)).
  ADR-0304 asks that a test or script find its programs through Cargo; Windows CI does (`scripts/test-directories.sh`), these two do not.
  Play's `profile` in `slime-editor` reads a test program's profile from `<profile>/build/<package>/<hash>/out/`: Cargo tells no program its own profile; a test fails if the layout moves.
  `uwui-desktop`'s `rest` test finds its example in its nearest ancestor that holds one: with `build.build-dir` set outside the target directory, it finds none and fails.
  Asking cargo for the example's path, as `scripts/canvas-cost.sh` does, would settle the second, once cargo inside `cargo test` is shown not to wait on the build directory's lock.
- **A Windows test that runs without DXC still passes** ([ADR-0066](adr/0066-shipping-dxc-beside-the-programs.md)).
  Direct3D 12 falls back to FXC with a warning in the log when no `dxcompiler.dll` lies beside the program (`slime-gfx`'s `gpu.rs`).
  Cargo 1.100 moved the test programs, and the Windows jobs ran on FXC without failing until R1 asked cargo where they are; a check that the tests loaded DXC, as `windows-release` checks its programs, would catch the next move.

## Left by the audit of 0.4

Defects that the audit of 0.4 confirmed and that neither the audit pass nor the foundations pass fixed ([ADR-0097](adr/0097-an-audit-pass-and-a-foundations-pass-before-stage-6.md)).
Each has its number, its rank on [ADR-0096](adr/0096-the-files-the-engine-reads.md)'s scale and the stage or milestone it waits for.
G01 to G56 are groups of defects; B1 to B4 performance (the build, the world, the renderer, loading), each finding numbered within its group, B4-F01 for instance; C1 to C7 architecture.
A test that confirms each is kept outside the repository, and comes in with its fix.
The audit did not cover NVIDIA and Intel GPUs, X11, a game outside the workspace, the delay from a key to the image shown, nor determinism between Linux and Windows.

- **A mesh that a passing error failed is not tried again** (G16, medium; M6c.7).
  A mesh of an asset cache's request fails alone ([ADR-0128](adr/0128-asset-requests.md)), and is not asked for again until the cooked data changes, even after a passing error such as GPU memory running out.
  A scene's load still fails whole.
  Trying a passing error again is to decide with the editor's asset browser.
- **On Windows, a `.meta` whose name differs from its source's by case only loses its ID** (G20, medium; M6c.7): the next cook writes a new one, and what refers to the asset is refused.
  The scan matches the two files by the file system's rule, which ignores case on NTFS, then looks the ID up by the exact path.
  On a hosted machine on 2026-12-24, one cook changed the ID, `scene.glb`'s; the cooks after it kept the new one, and `slime-cook watch` rested, where the audit expected a new ID at each.
- **Importing a glTF file takes time quadratic in its named meshes** (G23, medium; M6c.7): 38 to 57 s for 80 000 meshes, as each name is counted against the whole list.
- **The world's storage keeps 4 MB per component type and per million slots, and gives nothing back after destruction** (G28, medium; Stage 10a).
  Each type keeps an index of 4 bytes per slot up to the highest slot that held it.
  Neither the index, the nodes nor the slots shrink ([ADR-0082](adr/0082-the-worlds-storage-and-handles.md)).
- **Masked foliage loses its coverage in its smaller mip levels** (G30, medium; Stage 9a).
  The cooker averages alpha from one level to the next: the share of texels above the cutoff falls in the levels drawn far away, down to none, and trees fade in the distance.
  Preserving coverage per level for textures that a masked material reads is to do before large exteriors.
- **Between two fixed steps, the children of a turning parent cut the arc's chord while their siblings stay on it** (G38, low; [M7.8](plan/m7.6.md), part 2).
  A child moved by its parent is drawn in a straight line between its two positions.
  Interpolating through the hierarchy is to decide before skeletal animation turns many hierarchies.
- **A camera target farther than about 2 × 10¹⁹ m draws nothing, without a message** (G44, low; later): `view_from_eye` squares the direction in `f32`.
- **`Registry::register_dynamic` accepts version 0, which the derive refuses** (G48, low; Stage 8): the values are written, then never read back, with a wrong message.
- **Two cooks in one process share their temporary files** (G49, low; M6c.7, before the editor cooks).
  Named after the process, they separate processes, not threads: one cook fails at random, naming a file that exists.
- **An output directory inside the sources breaks the next cook** (G50, low; M6c.7): cooked glTF scenes take the `.scene` extension of scene files, which the next scan reads as sources.
- **After a glTF file is moved with its `.meta`, the cooker's cache keeps the old path** (G51, low; M6c.7): the manifest names it, and warnings blame tables that are right.
- **Two `.meta` with one ID, one of them without a source, make the cook stop without saying which is the orphan** (G52, low; M6c.7).
- **`Manifest::from_bytes` refuses a valid manifest whose names are short** (G53, low; M6c.7): it assumes 45 bytes per entry where the least is 37.
- **With `--watch`, after the cooked data is cleaned, a reload that the game refuses leaves it unable to save** (G56, low; M6c.7, with cooking from the editor).
  `SceneLibrary::reload` forgets the changed scenes before the game accepts them, and the files of the old manifest are gone.

## Left by the review of the architecture before M6d.10

A review of 2026-11-16 read the code against what contributors, a change and a failure ask of it; it built and ran nothing, and its counts come from searches.
Each item below is costlier the longer it waits: more code written on it, or more files in the wild.
How the engine follows uwui is [ADR-0276](adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md); its crates and their names are [ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md) and [ADR-0408](adr/0408-uwui-names-the-core-that-its-1-0-freezes-the-facade-is-uwui-app.md); the rest of uwui's boundary with the engine is M6d.10b's ([`PLAN.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/PLAN.md#ideas-waiting-for-their-milestone)).

- **A case that uwui gains is told to its own crates by no compiler** ([ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md)).
  uwui's public enumerations are `#[non_exhaustive]`: `uwui-render`, `uwui-accesskit`, the engine and the examples match them with a behaviour for the cases they do not know, nothing drawn, a plain container read.
  A case added is followed through them by hand and by their tests; nightly's `non_exhaustive_omitted_patterns` would name the cases that a wildcard hides, and is not stable.
- **An element of a new kind can be made only inside uwui** ([ADR-0283](adr/0283-uwuis-widgets-and-a-programs-on-one-public-path.md)).
  `Kind` lists 29 kinds, their behaviour is private (`tree/control.rs`), and uwui's public traits are sealed.
  A surface declares its role and name, but not its actions: a screen reader or an agent cannot use what a program draws in it (`tree/meaning.rs`).
  An application forks uwui to add a widget; each widget built before the public path has to move onto it.
  The path is decided ([ADR-0401](adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)) and built at uwui's first stage; M6d.10b places the surface's actions.
- **The interface's text has no identity for translation** ([ADR-0284](adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)).
  A label is a `String`; uwui has no catalogue of messages, no plurals and no formatting by locale ([`uwui-needs.md`](uwui-needs.md) asks for Fluent).
  Every label written before them is to be found and keyed again.
  uwui's authoring API carries messages, a locale and a fake language of test from its first stage, Fluent before its 1.0; M6d.10b places them.
- **uwui's input follows one pointer at a time** ([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md)).
  Since M6d.7a2b1, `Input`'s pointer events name their `Pointer`, the mouse, a finger or a stylus; each target follows the first finger or stylus down, else the mouse, and a second finger on a screen does nothing (`crates/uwui/src/tree/interact.rs`).
  A touch that the compositor cancels, for a gesture of its own, leaves without lifting, and lets go of what it pressed without an action; touch is checked by unit tests alone, no compositor of the series injecting it.
  Hover, press and capture kept per pointer, gestures, scroll inertia and a stylus translated by the desktop host's layers come with touch, which M6d.10b places before uwui's library of components ([ADR-0302](adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)).
- **The simulation is written for one thread, and draws identities from the system's randomness.**
  `Simulation::fixed_step` takes `&mut World`, as do 119 parameters of the engine and its games.
  `World::new_id` draws from `RandomState::new()` (`crates/slime-world/src/scene.rs`); queries walk in no particular order, which changes as components come and go.
  [ADR-0208](adr/0208-the-engines-promises-and-systems.md) promises a simulation that runs in parallel and replays bit for bit, its randomness seeded by the engine.
  Each system written before these rules is one more to change; meanwhile a simulation reads no clock and no randomness of the system ([ADR-0345](adr/0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md)).
  Decided by [ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md) and [ADR-0366](adr/0366-the-same-bits-on-every-system-by-default.md); followed at [M7.2b2](plan/m7.2b2.md) for identities, randomness and order, at [M7.6](plan/m7.6.md) for the cores.
- **No game's rules are built without the window yet.**
  *Hunna Wood*'s rules lie in one crate with its view, on `slime-app`: they take `slime_app::error_chain` (`games/hunnawood/src/saves.rs`), `slime_platform::KeyCode` and glam through `slime-render`.
  `slime-sim` runs a simulation without a window, a GPU or uwui; a server of that game, or its replay in CI, would build them all.
  Followed at [M7.2b3](plan/m7.2b3.md), which replays it.
- **Entities that an editor deletes one by one walk the world once each.**
  Once a component type may refer to an entity, each deletion that can be undone looks for who refers to it among every entity (`crates/slime-world/src/deletion.rs`): 4,096 of them took 9.9 s in a world of 100,000, on a loaded machine.
  A run's deletions record nothing to undo, and walk nothing (`World::carry_out`). One walk could serve all the deletions of a step of the editor's.
  Followed by the first level whose deletions a person waits for: no component of the engine's refers to an entity yet.
- **A game's own kinds of assets need a cooking program of their own** ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)).
  The program `slime-cook` and the editor, which cooks its data when it is missing (`crates/slime-editor/src/session.rs`), run the engine's importers alone.
  A game that adds an importer calls `slime_cook::Cooker` from a program of its own, and cooks before it opens its editor.
  Of its own cook, the editor tells the error alone, neither the warnings nor the files that no importer reads.
  No game has a kind of its own yet; followed by the first milestone that gives one to a game or to an official module.
- **An importer from outside the engine's crates derives by itself the IDs of the several assets that it makes of one source** ([ADR-0351](adr/0351-an-asset-kind-by-its-name-declared-by-its-importer.md)).
  `slime_cook::ids::sub_asset_ids` derives those of what a glTF file holds, for the four kinds of `SubAssetKind`; an ID derived once can never change, so the rule for other kinds waits for the first importer that needs it.
  Until then such an importer writes the IDs in its source, or derives them; a cook refuses two assets under one ID, and does not see an ID that changes from one cook to the next.
  Followed with the item above.
- **Four files hold more than 3,000 lines, 47 more than 1,000.**
  The editor's `window.rs` (5,674), the renderer's `renderer.rs` (5,213, `Renderer::prepare` 635 of them), uwui's `tree.rs` (3,167) and the world's `document.rs` (3,110).
  A change and its review cost more there, and two changes at once meet.
  Each is split by feature when a milestone works in it.
- **Restoring a device does not check that the program let the old one go.**
  Direct3D 12 opens no device while a removed one lives in the process ([`ARCHITECTURE.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/ARCHITECTURE.md#losing-the-gpu)); `slime-gfx`'s restore trusts that no clone of the old `Gpu` remains.
  No check of CI loses a device on Direct3D 12 with a window.
  Not followed yet; cheap within a milestone that touches `slime-gfx`.
- **The renderer's lane of loads looks for its next task among all that wait.**
  `drain` (`crates/slime-render/src/loads.rs`) scans every waiting task under one lock of the process, and a load makes a task per mesh and per texture: a cost that grows with the square of the tasks waiting, inferred, not measured.
  The lane and the task pool are the process's: tests that load take turns.
  Followed at Stage 10a, whose cells load thousands of assets.
- **An `expect` on what comes from outside is found by review alone** ([ADR-0291](adr/0291-a-panic-says-why-no-bare-unwrap-outside-tests.md)).
  `clippy::unwrap_used` refuses a bare `unwrap()` outside tests; an `expect("…")` names its invariant, and no lint tells an invariant from an input.
  The tests of damaged files catch what review misses ([ADR-0102](adr/0102-a-damaged-file-gives-an-error.md)).
- **No Mac checks uwui by hand** ([ADR-0233](adr/0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md)).
  CI's hosted Macs are the only ones that run it: they tell neither its speed, nor how it feels, nor a real display's scale and rate.
  The checks that wait are the "By hand" of [M6d.7d](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7d--macos)'s parts; followed once a Mac with Apple's chips is at hand.
- **What uwui's windows on macOS lack** ([ADR-0342](adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md), [ADR-0361](adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md)).
  Neither the trackpad's pinch nor its rotation is read: they come with touch and gestures, in uwui's first stage. The menu bar's texts are English, and an application adds nothing to it before uwui declares actions ([ADR-0293](adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md)).
  While the system takes a window to full screen or back, for half a second, it says that the window does not show: what moves in it stands still meanwhile.
  A key pressed is not read, nor sounds the system's alert. A timer armed before the Mac sleeps ends late by the length of the sleep, and the wake turns nothing by itself: the host learns of it at its next turn. Followed at M6d.7d3.
  A window covered then shown again within the second while something moves in it may hold the main thread up to a second, the application's other windows with it: images given to a hidden window wait for a display ([seen in wgpu](https://github.com/gfx-rs/wgpu/issues/11001), and so for any layer of Metal's), and the layer gives none before a second. Not seen; followed at M6d.7d3.
  macOS wakes a program at rest that opened a window, uwui or not: about once a second in the 30 s after its launch, once 30 s after a surface made again, and now and then for news that it sends to every program ([measured](measurements.md#what-wakes-a-program-at-rest-on-macos), on macOS 26; macOS 15 wakes it for as long). No way to refuse these was found. More ran in CI where an agent is attached, which the measures do not explain by the agent.
  Once in 276 launches on hosted Macs, on macOS 26, the wakes of the first 30 s went on for as long as the program was watched, 190 s: Core Animation never said what became of the last image given to it, which `FramePacing`, Apple's, counts as in flight. Why is not known. Such an application wakes once a second for some 0.15 ms, on worker threads of the system's; whether its next image ends it was not seen.
  The tests of rest therefore seek 16 s in a row without a thread that runs, from whichever wake they follow, for up to 108 s after a launch or a loss of the surface, 78 s elsewhere: a program kept awake for less is not told, nor one that wakes every 16 s or more. Past that time, they let such ticks alone be, on threads without a name, while `FramePacing` holds an image in flight. They may still fail by chance where such news come closer than that all along ([issue 65](https://github.com/Slime-Corp/SlimeEngine/issues/65), [issue 66](https://github.com/Slime-Corp/SlimeEngine/issues/66)); a failure names the threads that ran.
  After a stall while something moves without end, the images stay queued: each frame waits for one, some 16 ms at 60 Hz, holds the main thread meanwhile and shows a refresh or two late, for a second or more. Seen on hosted Macs, after a stall of 60 to 250 ms whose cause is not known. No frame is left out to empty the queue; followed at M6d.7d3, which reads when each image showed.
  macOS may slow a display of 120 Hz while a list scrolls at a steady speed, as it does for others whose frames are light: no hosted Mac has such a display. Checked by hand.
  On macOS 26, AppKit kept one closed window of forty, its images with it, for the 75 s watched after the last was closed: probably that last one, until the next event. Not seen on macOS 15.
  Its crash reports and tallies are in `~/.local/state`, as on Linux, not in `~/Library/Application Support`, where macOS's own applications keep theirs (`crates/uwui-desktop/src/crash.rs`): a decision for uwui's packaging for macOS.
- **The test of the system menu on uwui's bar may find it still open after Escape on Windows** ([ADR-0334](adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)).
  `uwuis_bar_moves_maximizes_restores_minimizes_and_closes_the_window` (`crates/uwui-desktop/tests/windows.rs`) taps Escape as soon as Windows says that the thread is in a menu. It failed so once, in CI's `windows (host)` on 2026-12-24, on `459f4ecb`; the same code of the program had passed on the commit before, and passed when run again. The key may come before the menu reads any: not verified. Followed by whoever changes the bar on Windows next.
- **CI's macOS jobs may fail without having run** ([ADR-0338](adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md)).
  GitHub gives up a job that found no Mac in 15 minutes: of eight asked of `macos-15` on 2026-12-24, five.
  It is run again by hand (`CONTRIBUTING.md`, "Checks"), and a red that is expected may hide a real one.
  Asked again the same day for M6d.7d2a, the machines came after 1 to 20 minutes, or not at all; on 2026-12-25, for M6d.7d2b, after 1 to 15 minutes, or not at all for some four in ten: no exception. Followed by whoever next changes those jobs.
- **The whole check needs Nix** ([ADR-0292](adr/0292-a-quick-check-without-nix-when-contributions-open.md)).
  `scripts/check.sh` stops without `SLIME_LAVAPIPE_ICD`; images of reference are strict for any adapter named llvmpipe (`examples/common/reference_image.rs`), so another Mesa's lavapipe may fail them (not tried); on macOS, the engine's examples draw only with `WGPU_BACKEND=metal`.
  A contributor without Nix runs cargo's commands by hand, as `CONTRIBUTING.md` says.
  A quick check with rustup alone, and images strict for the pinned lavapipe alone, come when contributions open.
- **Outside contributors have no files of their own** ([ADR-0289](adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md)).
  `SECURITY.md` and a template of pull requests exist; a code of conduct and templates of issues come when contributions open.
  Contributions' terms are decided ([ADR-0214](adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md)), without the agreement's text or anything that checks it; source files carry no SPDX line.
  uwui's crates' names are kept on crates.io by versions without code ([ADR-0407](adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)); the names' policy that ADR-0207 promises before 0.14 is not written.
  Decisions for the owner; the agreement waits for the lawyer.
- **The documentation is long, and older rules spread across amendments.**
  About 645,000 words of Markdown; `ARCHITECTURE.md` near 28,000.
  From [ADR-0281](adr/0281-decisions-written-whole-consolidated-before-the-move-the-changelog-in-fragments.md) on, a changed decision supersedes the old one whole, and the changelog is written in fragments; the ADRs amended before stay chains until D1 consolidates them, before the move.
  `docs/PLAN.md` still changes at nearly every commit, so two changes made at once conflict there.

A review of uwui's architecture of 2026-11-17, read-only too, added these:

- **A kept field given another text drops what the person typed.**
  A kept field that the program gives another text drops its composition and its undo (`crates/uwui/src/tree/field.rs`, `Field::give`).
  A list's rows are keyed by their number: a row that reorders moves the typing onto another item.
  A field removed, or made another kind, commits what the person typed, and the editor's hierarchy keeps a rename on its entity, since [M6d.9a3a1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a1--secrets-and-what-a-person-types) ([ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)); items keyed by what they show, and a text that waits while a person types, are [ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md)'s, for uwui's first stage.
- **The editor's rename shows the entity's name for a frame as its row moves.**
  When rows added above a rename move its field to the next row, the field built there holds the entity's name for one frame, until the commit of the field that went gives back what the person typed (`crates/slime-editor/src/hierarchy.rs`).
  The text comes back before any key reaches the new field; only the frame shows.
  Followed at uwui's first stage, whose items keyed by what they show keep the field itself ([ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md)).
- **An agent can keep a guarded element waiting.**
  What covered it makes it wait for half a second once it goes, whoever covered it (`crates/uwui/src/tree/person.rs`, `guards_wait_under`): an agent that opens and closes a list of its own over it, again and again, leaves the person no time to answer.
  It never answers in their place, and the person can detach it. To be settled with a limit on what an agent covers, if one ever does it.
- **A focused field shorter than its line moves its text at every other frame.**
  The field scrolls to keep its caret in view (`crates/uwui/src/tree/field.rs`, `settle_field`), and a line taller than the field never fits: U1's review found it on fields drawn at random.
  Whether the look has a field so short was not checked. To be settled with uwui's fields.
- **An agent that scrolls a list commits what a person is typing in one of its rows.**
  While a person types, an agent may still scroll (`crates/uwui/src/agents.rs`); the list then drops the row that left, whose field commits the half-typed text (`crates/uwui/src/tree.rs`, `free_subtree`).
  Read, not run, by E1a's reviews. The person's own scroll does the same.
  Followed at uwui's first stage, which holds the row in which a person is busy ([ADR-0402](adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md)).
- **A secret field's text stays in memory, and the engine's host does not tell input methods it is secret** ([ADR-0319](adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)).
  `Element::secret_field` keeps its text in a `String`, as every field does: its copies are freed without being cleared, and may land in a core dump.
  In the engine's host, winit's, the input method is not told, so it may compose, suggest or learn what is typed there; uwui's desktop host tells it on Wayland, and gives it no such field on Windows. winit's `set_ime_purpose` would tell it there.
  The program receives the text in its actions, which a `Debug` print would show.
  Screen readers cannot follow its caret nor tell each character typed: it gives them no runs, as ADR-0319 chose, where AccessKit's adapters read the runs of a text, here of its mask, for both.
  Followed at uwui's stages ([`uwui-needs.md`](uwui-needs.md)): a type that holds a secret, wipes it and prints a mask ([ADR-0403](adr/0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md), rule 8).
- **`slime-mcp`'s `edit` test fails now and then on a loaded machine.**
  It asks a read while 600 steps run, and checks that the read is answered first: where the server is late to send it, the steps have all run (`crates/slime-mcp/tests/edit.rs`).
  On 2026-12-24, at a load of about 30 on 16 threads, 1 run of 11 failed so on `809dd453`, and 1 of 18 on the milestone after it.
  Followed at M6d.12: the read sent once the game says that its steps started.
- **An agent's levels have limits** ([ADR-0343](adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md), [ADR-0360](adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
  A lowering and a detach hold by the names that an agent gives, as a refusal does: the token's holder comes back under another name at the token's level.
  Two sessions of one name are one agent to the game that an editor plays: what the person takes away from one in the editor's mark is taken from both there.
  An agent detached in the editor, then allowed again, enters the game that it plays only once the game is played again.
  Another run of the same program, already open, keeps the grants that it read: it learns of a lowering or of a grant forgotten as it next changes a grant itself, or starts again.
  An agent's key let go comes up even if the person holds the same key.
  *Look* reads everything, the paths of the code's files that `interface/style` gives included.
  The levels bind a program, not `slime-mcp`'s own tools (`start_game`, `cook`, `run_tests`), which the agent's client allows or not.
  Followed when a program shows agents what a person must be able to withhold, or when agents prove who they are.
- **What agents run by name has limits** ([ADR-0386](adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md)).
  An operation that works on the editor's window, and any action of a program without an editor's core, is answered `given`: whether it failed shows in the window alone. Followed when a program needs to tell uwui how an action ended.
  `editing/undo`, `editing/redo` and `editing/write` do what the actions `edit.undo`, `edit.redo` and `file.save` do, under the same rules: two ways, one of which goes when the family next changes its version.
  A program built with uwui's feature `agents` listens when `UWUI_AGENTS=listen` is in its environment, a shipped one too: who can set it can already run what they want as the person.
  What the person put below an entity that an agent saw selected goes with it when the agent deletes it, unseen: the selection did not change. *Undo* gives it back. Followed when agents and people work on the same entities at once.
  To run one action, an agent is let read all that the program shows and do all that a person could: no level holds the declared actions alone.
- **A windowed run that panics is checked under Wayland alone** ([ADR-0298](adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md)).
  `slime-app`'s windowed driver catches a panic in each call that the event loop makes of it (`crates/slime-app/src/windowed.rs`); `windowed_lifecycle.rs` checks it in a headless Yuna.
  On Windows, while the user resizes or moves the window, the loop does not ask the driver whether to end until the user lets go: a panic then leaves the window on screen, undrawn, until that moment, which nobody has seen.
  No program makes a windowed run panic, so no check by hand covers Windows or macOS.
  Followed by M6d.7c and M6d.7d2a, which catch the panics of Win32's and AppKit's callbacks in uwui's layer, onto which the engine moves.
- **A panic's message is read from its payload in two places** (`crates/slime-reflect/src/support.rs`, `crates/slime-app/src/error.rs`), and uwui's desktop host makes a third.
  The three crates share no dependency where one helper could live; the standard library gives none for a payload that `catch_unwind` caught.
  Followed by D1, which consolidates the rule on errors.
- **uwui's crash reports hold no lines of the log.**
  uwui's desktop host keeps no log: it emits `tracing`'s events, which the application sends where it chooses (`crates/uwui-desktop/src/crash.rs`), so a report cannot say what came before the panic.
  The owner's choice ([ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)); followed when uwui keeps a log ([`uwui-needs.md`](uwui-needs.md)).
- **uwui's desktop host writes again what the engine's files and signals do.**
  Its crash directory finds the user's state directory, writes the tally beside and renames it, and holds its marker by a lock (`crates/uwui-desktop/src/crash.rs`), as `slime-files` does (`directories.rs`, `write.rs`, `held.rs`); its second termination signal follows `crates/slime-app/src/signal.rs` (`crates/uwui-windowing/src/wake.rs`); one copy under each licence.
  Its tally's write does not sync its directory, which `slime-files` does: a power cut just after may leave one run uncounted.
  Followed when the engine stands on uwui's host, at a port ([ADR-0306](adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)).
- **uwui drawn with Vulkan itself is tried on AMD's cards and on the processor alone.**
  Its tests run on lavapipe in CI (`crates/uwui-render/tests/canvas_vulkan.rs`, `drawing_vulkan.rs`, and `crates/uwui-desktop/src/gpu/vulkan/tests.rs` for the desktop host's device and swap chains), and by hand on RADV; none runs on Windows, a phone, or a card of NVIDIA's or Intel's, and no device was really lost, no GPU stayed silent and no driver forgot the end of a present: their answers are imitated.
  On the integrated GPU tried, a Ryzen 7 7800X3D's under RADV, a pixel or a few come out otherwise in about one image in thirty of hundreds of small shapes, in the engine's drawing through wgpu as in uwui's own, and never on an RX 9070 XT nor on lavapipe: the tests that compare such images to the byte fail there now and then. The cause was not looked for.
  The host's way on a driver older than `VK_EXT_swapchain_maintenance1` is tested by leaving the extension aside where the driver has it.
  Followed by [uwui's plan](https://github.com/Slime-Corp/uwui/blob/main/docs/PLAN.md#beside-it-before-stage-1), after [ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md).
- **A window on uwui's desktop host may stay still for up to 32 s after its lost GPU is back, and that wait was tried on no real loss** ([ADR-0409](adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md)).
  The host asks for another device after waits that double (`crates/uwui-desktop/src/recovery.rs`), and nothing hastens an attempt: each system has an event of its own that tells a GPU arrived, and none covers every loss.
  The tests have attempts refused on purpose, on Linux and Windows (`crates/uwui-desktop/tests/rest.rs`, `windows.rs`); no test of the repository does so on a Mac, no driver was updated while an application ran, and no window went from a card to the GPU within the processor.
- **uwui's desktop host writes the formula of sRGB's encoding again, `slime-color`'s.**
  It gives DXGI the color around a window's image (`crates/uwui-desktop/src/gpu/direct3d/choice.rs`), and does not name that crate: the formula goes there, or to `uwui`, with uwui's own colour ([ADR-0296](adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md)).
- **The canvas's shader cannot be replaced while a program runs, and few of uwui's objects have a name in a captured frame.**
  Each way of drawing compiles or loads the shader once, as its renderer is made (`crates/uwui-render/src/vulkan.rs`, `d3d12.rs`, `metal.rs`, `webgpu.rs`): who changes it builds the program again. On Linux, Windows and macOS the crate holds no compiler of its WGSL, which would weigh on every program.
  With Vulkan and Direct3D 12, a tool that captures a frame, as RenderDoc, shows the renderer's objects by their addresses: nothing names them.
  Followed when somebody works on the shader for long enough to need either.
- **uwui drawn with the browser's WebGPU itself is tried in Chromium and on the processor alone.**
  Its tests run in CI on SwiftShader (`crates/uwui-render/tests/canvas_webgpu.rs`, `drawing_webgpu.rs`); none runs in Firefox, in Safari, on a phone or on a graphics card, and what a browser refuses is imitated, but for a pipeline that it really refuses.
  Its times on a graphics card are not measured, nor what a page of the atlas copied while frames are in flight costs there.
  Followed by [uwui's plan](https://github.com/Slime-Corp/uwui/blob/main/docs/PLAN.md#beside-it-before-stage-1), after [ADR-0400](adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md).
- **uwui's desktop host takes no image from a program.**
  uwui holds images' keys alone, the program their textures (`crates/uwui-render/src/display_list.rs`); the host gives `uwui-render` none, and its `App` has no way to give one.
  When it takes them, a program gives each with its source, a file or its encoded bytes, which the host decodes and makes again after a lost device, the program told nothing ([ADR-0305](adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md)).
  Followed by the milestone that gives the host images, placed when Stage 6d's audit plans uwui's first stage.

A review of the engine's architecture of 2026-11-17, read-only too, added these:

- **The process's threads and queues have no end and, most, no bound.**
  `slime-tasks`' pool starts its threads once for the process and never stops them, its count fixed, its two queues unbounded (`crates/slime-tasks/src/lib.rs`); the renderer's lane of loads and the asset cache's loads are unbounded too.
  The threads that read standard input, the system's dialogs and Play's log are not joined; the channel's thread that accepts connections ends with its `Listener` since M6d.9a3a2b, but is not joined either (`crates/uwui-channel/src/listener.rs`).
  Followed at [M7.6](plan/m7.6.md), part 2, for the pool, its queues and the loads. No milestone holds the threads that are not joined yet.
- **The pool takes only work that owns its data.**
  `slime_tasks::map` and `run` ask for `'static` work (`crates/slime-tasks/src/lib.rs`): a system that walks the world on every core cannot borrow it there, and would copy it or share it by reference counts.
  M7.0b's trial went round it with `unsafe`: that code, or a library that holds it, belongs in the pool alone, and is put to the owner first ([ADR-0005](adr/0005-lints-and-unsafe-policy.md)).
  Followed at [M7.6](plan/m7.6.md), part 2 ([ADR-0365](adr/0365-systems-in-the-order-written-each-loop-on-every-core.md)).
- **The same inputs do not give the same world on every machine.**
  *Hunna Wood*'s rules work in `f32` on the world's `f64` translations, and transforms compose their rotations in `f32` (`crates/slime-world/src/transform.rs`).
  Followed at [M7.2b2](plan/m7.2b2.md).
- **Four public functions return their errors as text.**
  `SceneLight::check` in `slime-assets` and three of the editor's window return `Result<_, String>`, against [ADR-0282](adr/0282-errors-logging-assertions-uwuis-public-enumerations-open-to-new-cases.md); a caller cannot tell their cases apart.
  Followed by each milestone that touches one of them; a check once none is left.
- **The cooker never removes what no source makes any more.**
  The directory of cooked data grows with every change of a source (`crates/slime-cook/src/cook.rs`).
  Followed at [M7.6](plan/m7.6.md), part 2.
- **The editor's look misses two criteria of WCAG 2.2, one by choice** ([ADR-0374](adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).
  A field is told from its panel by a shade alone, about 1.1 to 1, where 1.4.11 asks 3 to 1: the owner's choice; the theme of high contrast draws the edge.
  In the compact density, rows are 22 px high and fields 20, under the 24 px of 2.5.8; the balanced one, the default, meets it.
  Decided, not built: followed at [M6c.L](plan/m6c.l.md), and at the owner's trial, [Checkpoint B](plan/checkpoint-b.md).
- **A level's file written by another program leaves the editor with no way on.**
  Writing the level is refused from then on (`Level::write`, `crates/slime-editor/src/level.rs`), so that nothing is lost, but neither version can be chosen in the editor; after a restart, `--discard` alone opens the level, the steps not written set aside.
  An agent that edits files, or a change of branch, is enough. Followed at [M7.17](plan/m7.12.md), with the agent's tile, which asks the person ([ADR-0375](adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md), [Stage 7](plan/m7.12.md)).
- **`uwui-channel` does not warn of a closed public enumeration,** as the [rule on uwui's errors](rules/uwui/errors.md) asks and its other crates do: `#![warn(clippy::exhaustive_enums)]` is missing from `crates/uwui-channel/src/lib.rs`.
  `Notice`, which `Client::connect_with` hands out, is closed there without saying why.
  Followed before uwui's crates move to their own repository.
