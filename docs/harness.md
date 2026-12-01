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

## Real data

`real.toml` lists real labeled datasets, each a `records.csv` and
`truth.csv` on local disk, as `dev` or `holdout`. After the suite, `run`
builds the commit's own CLI and resolves each dataset with the commit's
resolver config, rewritten by the dataset's `rename` entries so a config
written for one shape of data runs on another (NC voters have a birth
year where the synthetic data has a date). `test-harness real --sha`
does this alone, for backfilling.

Dev results go to `results/real/<sha>.json` and show as `real` rows in
`log`. Held-out results go to `.harness/holdout/<sha>.json`; agents
cannot read them, and `log` and `drift` hide them when `ERRATA_AGENT` is
set, which the controller does for every turn.

Each score keeps pair counts per fold of entities, so a change between
two commits has a paired standard error. The judge reverts a resolver or
speed turn whose held-out F1 drops by more than `holdout_min_drop` and
`holdout_z` standard errors.

`test-harness drift -n 30` shows, per commit, mean synthetic F1, real dev
F1, held-out F1, and drift: the running sum of synthetic gains minus
held-out gains between consecutive commits on the same generator. Drift
that grows means the resolver is learning the generator rather than
records.
