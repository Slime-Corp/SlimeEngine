# Presses that grant something in Yuna, and what fails there

Concerns: `crates/uwui-render`, `crates/uwui/src/host.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Two parts of [the contract between uwui and Yuna](yuna.md), the owner's compositor, whose words it uses: a press by which the person
grants something, and what becomes of a fault on either side.

- **An interface, a `Ui`, holds nothing of the GPU's,** so a fault of the GPU leaves its state whole.
  ([ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))

## Not built yet

### A press that grants something

- **It counts only if it began once the layout shown had stood 500 ms,** uwui's `PERSON_ROOT_DELAY`. The delay starts again when an
  interactive box moves, comes, goes, is enabled or not, or when a root or a layer comes over it or leaves it, which the `Ui` tells by
  a number that changes. What only draws over a box, in its own root, is not told. Refusing works at once.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))
- **The keyboard's choice follows the item,** never its rank in a list that moves.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **A session that locks refuses the question that is open.** So does any fault, closing it, or the end of the program that asked:
  never a grant.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))

### What fails

- **`release` drops the GPU half without waiting.** The host calls it once the guest's last number is reached, or the device is lost.
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md))
- **Each fault has its answer:**
  ([ADR-0359](../../adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md),
  [ADR-0405](../../adr/0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md))

| What fails | What happens |
|---|---|
| A panic in uwui or an interface | Caught inside the call, inline too. That interface closes, the GPU half is made again, the others keep their state |
| A panic as an interface is dropped | uwui [still drops the rest](errors.md#not-built-yet), and tells how many panicked |
| The device lost or replaced, a submission refused, memory lacking | `release`, then lent again; states kept. A second lack of memory in a row closes the interface |
| A call past its limit, which the host sets, longer for `prepare` and on a software device | On a task: the door and the interfaces close, the session goes on, the person is told. They open again if the call returns, else once Yuna restarts. A device lost meanwhile is leaked with its images, a new one made beside. Inline: *not contained* |
| The guest stuck inside the driver; a second panic while the first unwinds, an abort, a stack overflow, undefined behaviour | *Not contained:* Yuna's keeper, which comes with its Stage 2b, restarts it |
| GPU work without end | *Not contained:* the screen stops until the driver resets; then the device is lost, as above |

## See also

- [Who lets an agent in](agent-rights.md): the same delay, in uwui today
