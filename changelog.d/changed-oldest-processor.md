- On `x86-64`, the engine is compiled for a processor with AVX2 and FMA, as most of Intel's Core have
  since 2013 and every AMD Ryzen ([the rule](../docs/rules/engine/tiers.md#the-processor)). A game so
  compiled says that it cannot run on another, and stops. One in a repository of its own is
  compiled so by the same lines in its `.cargo/config.toml` as in the engine's; without them, it
  computes slower.
