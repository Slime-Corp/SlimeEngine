# 0327. Yuna's build kept in CI's cache, an exception to ADR-0228

- Status: Accepted; amends [0228](0228-ci-split-again-each-job-within-20-minutes.md) (a second
  cache, Yuna's build)
- Date: 2026-12-14

## Context

[ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)
moved the windowed checks from a headless Weston to a headless Yuna, the owner's compositor, a
tool of the development shell. Yuna has no public binary cache: `nix develop` builds it from its
source, with a Rust toolchain of its own. Every Linux job of CI and of the series of compositors
enters that shell, so that each would build Yuna.

[ADR-0228](0228-ci-split-again-each-job-within-20-minutes.md) keeps every job within the owner's
limit of 20 minutes and lets no job depend on a cache but the sample game's zone: a cache of the
compiled dependencies was rejected twice, for a third party's action, the cache's storage, and runs
that depend on what the cache holds. It estimated `check (headless)` at about 19 minutes on the
slowest runners.

Measured at M6d.9a3a2a ([`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m6d9a3a2a-the-windowed-checks-in-yuna)):
Yuna's build takes each Linux job's shell step 2 to 2 min 40 s; imported from a cache, about
46 s. `check (headless)` took 16 min 53 s with Yuna built.

The owner asked at M6d.9a3a2a's start, on 2026-12-12, that Yuna's build in CI be kept in a cache,
keyed on its version pinned in `flake.lock`, so that each job stays within its 20 minutes.

## Decision

Yuna's build is the second cache of CI, beside the zone's; nothing else is cached.

- **What is kept.** Yuna's store path alone, as `nix-store --export` writes it, with the list of
  the paths it refers to, in GitHub's own cache (`actions/cache`, the action the zone's cache uses
  already). Its references, nixpkgs' Mesa among them, come from nixpkgs' public cache.
- **Its key.** `flake.nix` and `flake.lock`, which say how Yuna is built and pin it with the nixpkgs
  and rust-overlay that build it, the runner's system, and the format of what is kept, `v1`. A
  change of any of them builds Yuna again, once a branch.
- **Its trust.** The import is unsigned, as the runner's user, whom the Nix installer trusts. An
  entry is written by this repository's runs alone; a run reads the caches of its own branch, of
  the branch that a pull request targets and of the default branch, and writes its own branch's: an
  entry that a pull request wrote reaches no other branch.
- **Its failure.** A run that finds no entry builds Yuna and keeps it, whatever its checks then
  give; a missing reference makes the import fail loudly. The jobs that run side by side each
  build Yuna once, and one of them keeps it.
- **Where.** `.github/actions/nix-shell`, through which every Linux job of CI and of the series
  enters the shell.

## Alternatives considered

- **Yuna built in every job**: nothing kept, but about 2 minutes more in each Linux job,
  `check (headless)` then close to its 20 minutes on a slow runner.
- **A binary cache of files, read as a substituter**: Nix refuses to add a path whose references
  it does not hold, and Yuna's closure weighs hundreds of megabytes.
- **A binary cache that Yuna publishes**, as Cachix or a store of its own: an account and a secret
  for a project of the owner's, and Yuna's own decision.
- **A third party's action that keeps the Nix store**: the kind of action ADR-0228 refused.

## Consequences

- `.github/actions/nix-shell` keeps and imports Yuna; CI and the series use it.
- A change of `flake.nix` or `flake.lock` costs each Linux job about 2 minutes once on its branch.
- A newcomer's first `nix develop` builds Yuna too, about 2 minutes on the owner's Steam Deck
  ([`CONTRIBUTING.md`](../../CONTRIBUTING.md)).

## Validation and reconsideration

Validated by CI's runs of M6d.9a3a2a: one found no entry and built Yuna in each job, one imported
it in about 3 seconds. Reconsidered if Yuna publishes a binary cache, or if a cached Yuna is ever
found to differ from the one that `flake.lock` pins.
