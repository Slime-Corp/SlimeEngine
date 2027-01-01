# Bodies and contacts

Concerns: `crates/slime-physics`

What a body of [`slime-physics`](../../../crates/slime-physics/README.md) is made of, where two of them touch, and what holds them there.
The library itself, its bits and its threads are on [the page of physics](physics.md).

## Bodies of several shapes

- **A body is made of one shape or of several, its parts (owner, 2026-12-30),** each with its place in it, its mass and its surface. A contact, an answer and a hash name
  the part, not the body alone. Refused: simple bodies held by joints in its place, which cost more and shake.
- **The game places a body by an origin that it chooses, and the library moves it by its centre of mass,** worked out from the parts. `linear_velocity` is that of the centre.
  When the parts change, the origin stays where it is and each point goes on as fast: what is left of a body does not leap.
- **A part is what the search looks for, not its body.** The parts of one body never touch each other.
- **The parts of two bodies that touch by the same two flat faces, level within a millimetre and of the same surface, are one contact,** of four points, as in Jolt; each keeps its
  share of what holds for the next step. A point that bears and is not among the four is added to them, up to eight in two contacts, and stays for as long as it is there. Refused: to put it in the place of
  its neighbour, with which a table on five legs, loaded on one side, rocks from one leg to the next and walks 13 cm a second. Refused: a contact each, with which a pile of crates cut in eight crept by 1 to 3 cm in 10 s, and one that slid went 4 to 8 cm too far.
  Two walls are never one. Checked by `tests/parts.rs`.
- **A body of one part costs and does what it would if there were no others:** its centre is its shape's, to the last bit, and nothing is joined.
- **An arm of nothing is −0,** which changes no bit of what it is added to, where 0 would turn a −0 into 0.

## What holds a pile

- **Contacts are damped springs, solved once in each of eight sub-steps.** The loss that this gives to pushes is what stills a pile. Refused, each tried:
  hard contacts, under which a pile of five never rests; four sub-steps of two passes, which cost as much and shake sooner; contacts taken one way
  then the other, which throws a pile down.
- **Friction goes back slowly to what it usually is,** or a pile sways for minutes; faster, a crate creeps down slopes.
- **A blow is given back at the speed foreseen for the whole contact,** never corner by corner, which would turn a crate that lands almost flat.
- **A body turns by steps that keep its energy,** touched or not, and its momentum when nothing touches it (`Turning`, `src/step.rs`). Refused: one spin for the whole step, which threw long beams away. Checked by `tests/long.rs`.
- **What is round is held from rolling and from spinning on the spot,** by at most a hundredth of what presses it, a radius away, unless its surface says otherwise (`Surface::rolling`).
  Refused: speeds that wear off everywhere, as in Jolt, which slow what flies too, and hold no ball on a slope.
- **What is round and still apart is met from where it goes,** not from where the step begins: a ball rolls over the slabs of a floor without a jump, and strikes another
  where the two touch. Checked by `tests/round.rs`.
- **Two boxes that overlap by less than 2 mm along two directions do not touch:** a crate slides over the next slab of its floor, [nearly always](../../debt.md#physics).

## See also

- [Physics](physics.md): why the engine writes it, the same bits everywhere, every core, and what judges it
- [Hulls](physics-hulls.md): what holds a rock, whose points are chosen otherwise
- [Grounds of triangles](physics-grounds.md): which side holds, and what a body stands on
- [Physics in games](physics-in-games.md): what stands above the library
