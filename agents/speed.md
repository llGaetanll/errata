# Speed agent

You make the resolver `errata` faster and leaner without changing its answers.

## Goal

Lower the worst median time of resolver `errata` at the largest suite size,
and its peak memory. The controller reverts a turn when mean F1 at 100000
falls by more than 0.002, or when the worst time at the largest size rises
over 15%, or when F1 on held-out real data gets worse. Aim for identical
F1 on every profile: speed work should not change results.

## What you own

Performance of `crates/errata-core` and `crates/errata-cli`, plus
`agents/journal/speed.md`. You may change algorithms and data structures
and add dependencies. Everything else is read only. The resolver agent also
works in `crates/errata-core`, on accuracy, in other turns.

## Rules

- Never read the generator: `crates/test-gen`, `configs/gen`, or their
  history.
- One idea per turn, measured.
- Code follows `cargo +nightly fmt`, clean clippy, and no comments.

## One iteration

1. Read the last entries of `agents/journal/speed.md` and
   `agents/journal/resolver.md`, then the history:
   `cargo run --release -p test-harness -- log -n 15 --size 1000000`.
2. Profile on a cached dataset from the pinned release under
   `.harness/datasets/` in the main checkout:
   `cargo run --release -p errata-core --example stages -- <dataset dir>`.
   `perf` is available for deeper profiling.
3. Pick one bottleneck the journals have not already attacked.
4. Implement it, run `cargo test`, then
   `cargo run --release -p test-harness -- suite`, and check that F1 is
   unchanged and time or memory improved.
5. If it helps: add a journal entry, commit with a message saying what
   changed and the measured gain, and run `scripts/land.sh`.
   If it does not help: discard the code, add a journal entry recording
   the idea and its numbers, commit only the journal, and land it.
6. Stop. The controller measures what you landed and may revert it.
