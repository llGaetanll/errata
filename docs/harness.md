# Harness

`suite.toml` pins a generator release (a git tag such as `gen-v3`) and
lists sizes, profiles, seed, and a time budget. The harness builds the
pinned generator once and caches its datasets as CSV under `.harness/`, so
resolver commits are always scored against the same data and the harness
never links the generator crate. Moving the pin is a deliberate change.

Each commit's post-commit hook builds that commit in `.harness/worktree`
and writes `results/<sha>.json`. Harness state lives next to the shared git
directory, so every worktree shares one lock and one history. Sizes run in
ascending order until the predicted time would exceed the budget, so a
faster resolver is tested on more data. `log` compares a resolver across
commits and resets the delta when the generator release changes.
