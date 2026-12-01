# Overnight agents

Three agents take turns improving the project. One is on duty at a time,
chosen by the controller from the latest harness results on master.

| Agent | Works on | Goal |
|---|---|---|
| speed | `errata-core` performance | Faster, leaner, same answers |
| resolver | `errata-core` accuracy, `configs/resolve` | Mean F1 on the pinned generator |
| generator | `test-gen`, `configs/gen` | Realism against real North Carolina voter records |

## Duty

Thresholds live in `agents.toml`. Each turn the controller checks, in
order: if the suite does not reach the largest size or the worst time
there is over `max_ms`, speed is on duty; if mean F1 at `quality_size` is
under `quality_target`, resolver is on duty; otherwise generator, or speed
while generator duty is disabled.

When drift over the last `drift_window` commits passes `max_drift`, the
resolver's synthetic gains are not reaching real data, so the generator
takes duty ahead of the quality check, unless it has just stalled.

A kept turn that gains less than its role's `stall_gain` (realism for the
generator, mean F1 for the resolver) is a stall. After `stall_turns`
generator turns in a row that stall, revert, or land nothing, the resolver
takes duty even above `quality_target`, and keeps it until one of its own
turns makes no progress. Configs are read from git, never the working
tree: `agents.toml` at master and `suite.toml` at the commit in question.

## A turn

The agent runs headless in its own worktree under `.agents/`. Each
worktree is a sparse checkout without the other side's code, and its
`.claude/settings.local.json` denies reading that code and editing the
harness, metrics, shared crates, scripts, and these docs. The agent lands
at most one change with `scripts/land.sh`, which rebases onto master,
checks everything in a full checkout, and moves master forward.

The controller then measures master and asks `test-harness judge` whether
to keep the turn. A rejected turn gets a revert commit explaining why.
History only grows, and every turn ends in a landed change, a revert, or
nothing, so stopping at any moment leaves master consistent.

Generator turns are judged on realism instead: the controller scores
the generator at master against the held-out test reference and reverts a
turn that lowers it. After a kept generator turn, if master's realism beats
the pinned release by `pin_margin`, the controller tags the next `gen-vN`
release and commits the new pin to `suite.toml`. The resolver is then
scored on the new data, which may put it back on duty.

Agents keep journals in `agents/journal/` so later turns do not retry
failed ideas.

## Running

Realism needs real reference data once (about 1.4GB of downloads, kept in
the gitignored `data/`):

    scripts/realism/prepare.sh

Then:

    scripts/agents/setup.sh
    tmux new -s agents scripts/agents/run.sh

`setup.sh` creates or refreshes the worktrees and their permission files.
`run.sh` detaches the main checkout so master can move, and reattaches it
when it stops. Do not commit in the main checkout while it runs.

To stop: `scripts/agents/stop.sh` stops after the current turn, and Ctrl-C
in the tmux session stops at once. After repeated failed turns, which is
what running out of tokens looks like, the controller stops by itself.
Its log is `.agents/controller.log`.
