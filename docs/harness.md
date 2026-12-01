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

## Realism

`test-realism` profiles a dataset (missing rates, name concentration and
lengths, birth decades, per-field agreement between records of the same
person, people per address) and scores it against a reference profile as
one minus the mean total variation distance. `scripts/realism/prepare.sh`
builds the references from North Carolina voter files: the same voters in
the January 2016 snapshot and the current file, a 5% sample of voters for
records and pairs, and every voter in a 2% sample of ZIP codes for address
statistics, each split into dev and test halves. `test-harness realism`
scores a commit's generator (profile, size, and seed from `agents.toml`)
against the test reference, always using `test-realism` from master.
