# The engine's licence, contributions and vulnerabilities

Concerns: `LICENSE.md`, `crates`, `games`, `examples`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

On which terms the code of this repository may be used and copied, what may come in from outside, and how a vulnerability is
reported. It concerns whoever adds a crate, a game or an example, writes about the licence, or moves code between the engine and
uwui, the user-interface library that leaves for [a repository of its own](../uwui/public.md). What is sold around the engine is
in [What SlimeEngine is for](aims.md).

## The licence

- **A notice stands in for the engine's licence** until its text is written: [`LICENSE.md`](../../../LICENSE.md). All rights are
  reserved. The repository is public, so that the source can be read; nobody outside may do more with it than read it, and fork
  it on GitHub as GitHub's terms allow. ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **No document calls the engine open source,** which it is not in the sense of the Open Source Initiative, nor free with no
  royalty. ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **Code already published keeps the licence that it was published under:** MPL-2.0 before 2026-11-05 and for the releases up to
  `v0.6.0`; MIT OR Apache-2.0 from that day to the notice. A later change of licence binds only the versions to come.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))

## Which part is under which licence

- **The project's code that is not named below is under the engine's licence:** the runtime, the editor, the tools and, once
  written, the SDK, the server, the relay and the modding tools. The manifest of such a crate says
  `license-file.workspace = true`.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **uwui's crates, `slime-input` and `slime-color` are under MIT OR Apache-2.0,** at the user's choice. The manifest of such a crate
  says `license = "MIT OR Apache-2.0"`, the crate holds both texts, and `LICENSE.md` names it; `scripts/check.sh` checks the
  last two. `slime-input` leaves with uwui; `slime-color` stays in the engine and keeps this licence.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md),
  [ADR-0296](../../adr/0296-slime-color-stays-in-the-engine-uwui-its-own-colour-slime-input-leaves-with-uwui.md))
- **Nothing new of the engine passes under MIT OR Apache-2.0** but what the owner, who alone holds the rights, has let pass, one
  piece at a time: the transport of the channel that agents use, moved into uwui; and, copied into uwui's desktop host, the clock
  that counts a suspend, the trace of frames, how a hidden window holds its frames, and the choice of Direct3D's shader compiler.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
  [ADR-0317](../../adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md),
  [ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **The examples are under MIT-0,** a licence without conditions, since users copy their code into their games. *Hunna Wood*, the
  sample game in `games/hunnawood`, is not: its code is under the engine's licence, its assets under CC0-1.0.
  ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md))
- **The engine's crates are not published on crates.io,** nor are their names kept there: a game takes the engine through git.
  ([ADR-0290](../../adr/0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md))

## What comes from outside

- **Code from outside is not accepted yet:** a pull request that brings some is closed without review, and the template of pull
  requests says so. Issues are welcome.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md),
  [ADR-0289](../../adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md))
- **Every contribution passes the same checks,** a person's or an agent's: the ADRs, the tests, the budgets, the review. The
  project says openly that agents write most of it.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **A vulnerability is reported privately,** through GitHub's private reporting. [`SECURITY.md`](../../../SECURITY.md) says how,
  what is supported, which is `main` before 1.0, and what matters most.
  ([ADR-0289](../../adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md))

## Not built yet

### The engine's own licence

It takes the notice's place by version 0.14, at [Stage 11](../../ROADMAP.md#stage-11--production-readiness--014-then-10)
([ADR-0220](../../adr/0220-the-roadmap-reshaped-by-the-market.md)).

- **The engine is free until a game has earned 1 million US dollars** of gross revenue over its life. Above it, the engine takes 3 %
  of the revenue beyond, whatever the store, without exclusivity; 2 % for a game that uses the engine's online services. The
  source stays visible. All of this is for good.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **The licence grants three things in writing:** a studio may give its game's modding tools to its players, free; anyone may run
  the server of a game that they own, and its relay, for games that a player hosts, free, also after its studio stops its own; the
  network's protocols and the file formats are documented publicly. ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **Its text is written with a lawyer,** and so is the agreement for contributors below. The lawyer also checks the notice's
  wording and, before the engine relies on it, the copyright of code that agents wrote, which several countries do not protect
  without enough of a person's work in it.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))

### Test games and templates

- **Their code is under MIT-0, as the examples'.** Each test game holds its licence file from its creation, `games/open-world` the
  first, at [M7.4](../../plan/m7.4.md); the templates of games come at Stage 11.
  ([ADR-0219](../../adr/0219-test-games-in-place-of-hunna-wood.md))

### With version 0.14

- **Code from outside is taken under a contributor licence agreement.** The contributor keeps the copyright, grants the owner the
  right to use, sell and license the contribution again, and warrants the right to give it, help from an AI included.
  ([ADR-0214](../../adr/0214-the-engine-under-a-licence-of-its-own-with-a-royalty.md))
- **A contribution written with an AI is accepted** when it says so and a named person answers for it.
  ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md))
- **With the first contributions come** a code of conduct, templates of issues, [a quick check that runs without Nix](ci.md), and
  [reference images](image-tests.md) compared strictly on the one version of the test driver that the development shell pins.
  ([ADR-0289](../../adr/0289-a-private-channel-for-vulnerabilities-now-the-rest-when-contributions-open.md),
  [ADR-0292](../../adr/0292-a-quick-check-without-nix-when-contributions-open.md))
- **A policy of the names SlimeEngine and uwui, and of the engine's marks,** comes before 0.14, so that nobody sells a service under
  the engine's name. ([ADR-0207](../../adr/0207-what-slimeengine-is-to-become.md),
  [ADR-0290](../../adr/0290-uwuis-crate-names-kept-on-crates-io-once-m6d10-names-them.md))

## See also

- [What SlimeEngine is for](aims.md): who decides, what is sold around the engine, which versions get security fixes after 1.0, and
  the engine's logo, which is under none of these licences
- [The toolchain, dependencies and their licences](dependencies.md): which licences a dependency may have
- [uwui's repository, licence, launch and names](../uwui/public.md): its contributions, and its logo
- [Errors, logs and crash reports](errors.md): nothing leaves the user's machine but by their choice
