# uwui's repository, licence, launch and names

Concerns: `crates/uwui`, `LICENSE.md`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

uwui is the user-interface library that the engine, its games and the owner's applications draw with. This page says where its code
lives, on which terms, what its crates are called, and what waits for its *public launch*, the stage that comes after its 1.0.

## Its repository

- **uwui has a repository of its own,** [`Slime-Corp/uwui`](https://github.com/Slime-Corp/uwui), public but not announced. It holds
  what is uwui's alone: its licences, its rules for agents, its roadmap with its quality bar, its open decisions.
  ([ADR-0197](../../adr/0197-uwuis-repository-public-from-now.md))
- **Its code and its decisions are here until the move,** [M6d.11](../../plan/m6d.11b.md). A fact is in one repository, and
  the other links to it: uwui's direction and quality bar there, the milestones that change both sides here.
  ([ADR-0197](../../adr/0197-uwuis-repository-public-from-now.md))

## Its licence and its logo

- **uwui is under MIT OR Apache-2.0,** at the user's choice, so that programs under GPL-2.0 and GPL-3.0 can use it too. The fonts and
  icons that it ships keep their own licences. What it depends on must let it ship so. How a crate says its licence, and which code
  of the engine may pass under uwui's, are in [The engine's licence](../engine/licence.md).
  ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **The logo is not under the code's licences:** its author keeps its rights. It may be shown, unchanged, to refer to uwui. It may
  not be the logo of another project, a fork included, nor suggest that a project is uwui or endorsed by it. The note beside it
  says so, and the README names the exception. ([ADR-0183](../../adr/0183-uwuis-logo.md))

## On crates.io

- **No version of uwui that works is on crates.io before the public launch.** Until then, a program names uwui by one exact commit, a
  release's own once there are releases.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Its names are kept there** by a version 0.0.0 each, which holds no code and says so: `uwui`, `uwui-app`, `uwui-types`,
  `uwui-render`, `uwui-desktop`, `uwui-windowing`, `uwui-accesskit`, `uwui-agent`, `uwui-agent-channel`, `uwui-mcp`, `uwui-kdl`,
  `uwui-macros` and `uwui-system-preferences`. Any other publication waits for the owner's go. crates.io forbids holding a name for
  long without development behind it. ([ADR-0290](../../adr/0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))

## What comes from outside

- **uwui takes nothing from outside before its public launch.** In its repository, issues are not taken, and a pull request of code is
  closed without review, as its template says.
  ([ADR-0289](../../adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **A vulnerability is the exception:** it is reported privately, through GitHub, as `SECURITY.md` says in each repository. Before
  1.0, `main` alone is supported.
  ([ADR-0289](../../adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md))

## Not built yet

### At the move, M6d.11

- **uwui's files leave with their history,** filtered from a clone, their former paths followed, and joined to its repository in one
  merge. The logo, uwui's ADRs, its terms of the glossary, its architecture and its guide for contributors go with them.
  ([ADR-0181](../../adr/0181-uwuis-scope.md), [ADR-0197](../../adr/0197-uwuis-repository-public-from-now.md))
- **The canvas's shadows are checked against vello's,** the renderer whose computation they follow: if their code derives from it, it
  keeps vello's notice. ([ADR-0181](../../adr/0181-uwuis-scope.md))
- **The crates that leave** are those named `uwui…`, and `slime-input`; every other `slime-*` crate stays. `slime-input`, `uwui-time`
  and [uwui's own colour](colour.md) become one crate, `uwui-types`, and `uwui-channel` becomes `uwui-agent-channel`. The others keep
  their names. Until then, the code keeps today's. ([ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **`uwui-types` holds the types that the core, `uwui`, shares with what stands beside or below it,** and nothing else; its README will
  say so. It depends on the standard library alone. `uwui` gives its modules again, `uwui::input`, `uwui::time` and `uwui::color`, so
  that a component's crate names `uwui` alone. The windowing layer and the engine's `slime-platform` name `uwui-types`, without
  building the interface. Two modules join it in uwui's first stage: `window`, whose words are written twice today, in `uwui` and
  `uwui-windowing`, and `preferences`.
  ([ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **`main` is never rewritten in uwui's repository:** a commit that the engine names must stay there to be fetched.
  ([ADR-0276](../../adr/0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md))

### From uwui's first stage to its 1.0

- **`uwui-system-preferences` reads the system's preferences,** from the first stage on. uwui's hosts and `slime-platform` name it, never
  an application. `uwui::preferences` stays [what the person chose](preferences.md), which comes before the system's.
  ([ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **The 1.0 freezes `uwui` and `uwui-types`,** which reach it together; the renderer, the hosts and the components keep versions of
  their own. The types of `uwui-kdl` and `uwui-agent` that the core shows are hidden or frozen too before it.
  ([ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))

### At the public launch

The 1.0 is for the owner's own projects. The launch is a stage of its own after it
([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)), and
brings:

- **The first real versions on crates.io, the announcement, and contributions from outside,** taken under MIT OR Apache-2.0 without an
  agreement. With them come a code of conduct, templates of issues, and what
  [the engine's repository gains](../engine/licence.md) to check a change without Nix.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md),
  [ADR-0289](../../adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md),
  [ADR-0292](../../adr/0292-a-quick-check-without-nix-when-contributions-open.md))
- **The documentation:** a site whose demonstrations run in the browser, a book from nothing to a whole application, small finished
  applications to read and copy. A compact reference and a skill, written for agents, are decided too, without a date.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md))
- **Three tools:** `uwui new` makes an application from a template, with its `AGENTS.md`; `uwui doctor` checks the environment;
  `uwui bundle` makes each package through the tool that exists for it, uwui bringing their common configuration only.
  ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0199](../../adr/0199-uwuis-targets-tools-and-references-narrowed.md),
  [ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md))
- **Three comparisons:** a gallery of the market's mock-ups, chosen with the owner, each reproduced and judged against its mock-up; one
  small whole application written with each rival and measured on the owner's machines; the *test of signature*, where judges guess
  which applications share a library, and must do no better than chance. ([ADR-0190](../../adr/0190-uwuis-requirements.md),
  [ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md),
  [ADR-0215](../../adr/0215-the-engine-measured-against-the-market.md))
- **The *agent bench*:** the same tasks given to the same agents with uwui and with six rivals, run again at each release. Each figure
  names the models, their versions and its date. The goal, provisional: at least as many successes as with the best rival, on fewer
  tokens. ([ADR-0213](../../adr/0213-uwuis-reach-its-lead-its-themes-and-agents.md))
- **Patronage,** through GitHub Sponsors or Open Collective. uwui has no other paid offer for now.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))

## See also

- [uwui's repository: its rules, its checks, its numbers](repository.md)
- [How the engine follows uwui](../engine/following.md): its commit, moved by the engine alone
- [uwui's stages to its 1.0](stages.md), and [what it offers an application](offer.md)
- [An application started in one call](start.md): `uwui-app`, the crate that an application names
