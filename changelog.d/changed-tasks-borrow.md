- `slime_tasks::map` takes the items to compute rather than their count, and both they and the work may borrow from
  the caller: `map(Priority::Frame, bodies.chunks_mut(256), |block| …)` changes an array in place on every core, and
  `0..count` stands for the count of before ([the rules](../docs/rules/engine/tasks.md)).
