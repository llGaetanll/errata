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

## Generator validity

The generator exists so that F1 on synthetic data predicts F1 on real
data. `validity.toml` freezes a panel of resolver versions and
threshold variants. `test-harness validity --sha` generates the
`registry` profile at that commit, projects it to what the real
reference holds (birth year instead of date of birth), resolves it
with every panel member, and compares each member's synthetic F1 with
its F1 on the held-out NC voters: the mean absolute gap (mae) and the
rank correlation. A pin moves only when the candidate's mae is no more
than `max_mae_rise` above the pinned release's. Results live under
`.harness/holdout/validity`.

## Collecting real data

Real datasets live under `data/real/{dev,test}/<name>`, never
committed. Each has a script under `scripts/data`:

- `wdc-products.sh`: WDC Products, offers from web shops labeled by
  product. Dev is the large 50% corner-case training split; held-out is
  the 80% corner-case gold standard of unseen products.
- `companies.sh`: Wikidata companies that carry an LEI, each as a
  Wikidata record and its GLEIF legal record, with unlinked GLEIF
  entities sharing a rare name word as distractors.
- `places.sh`: Overture places whose base record is not from
  Foursquare but which Overture's bridge files link to a Foursquare
  record, with every other Overture place nearby as a distractor. Dev
  cities are Portland, Munich and Melbourne; held-out cities are
  Manchester, Lyon and Toronto.
- `scripts/realism/prepare.sh`: NC voters, 2016 and current snapshots
  joined by voter id.

Each domain has a baseline resolver config in `configs/resolve`, set on
dev only.
