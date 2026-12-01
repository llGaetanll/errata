# Architecture

## Crates

| Crate | Role |
|---|---|
| `api-common` | Shared contract: `Record`, `Partition`, `Resolution`, the `Resolver` trait |
| `util-csv` | Records and partitions as CSV |
| `er-core` | The resolver |
| `er-cli` | The `er` binary (`er resolve`) |
| `test-gen` | Synthetic people, households, sources, and noise, with an answer key |
| `test-metrics` | Pairwise and B-cubed precision, recall, F1 |
| `test-harness` | Runs the suite per commit and shows history |

`er-core` and `test-gen` never depend on each other or share data tables.
Each has its own nickname list. Keep it that way: a resolver that knows the
generator's internals only learns to undo them.

## Resolver pipeline (`er-core`)

The resolver knows nothing about people. A config file declares the
dataset: each field is a column name plus a kind, and the config also holds
weights, blocking keys, swappable field pairs, and identity rules.
`configs/resolve/default.toml` describes people.

Kinds (`kind.rs`) each normalize a raw value, name their comparison levels,
and compare two values: `given_name` (with nickname forms), `family_name`,
`middle_name`, `date` (every valid reading), `phone`, `email`, `address`,
`category`, `postal_code`. A new domain such as products needs new kinds
(identifiers, quantities with units, titles) and a new config, not changes
to the pipeline.

1. Normalize (`normalizer.rs`): each field's kind turns its column into a
   `Value`.
2. Block (`blocking.rs`): each `[[blocking]]` key combines transformed
   field values (exact, soundex, year, local part). Records sharing a key
   become candidate pairs. Keys with the same name share a namespace, and
   `unordered` keys ignore part order. Blocks over `max_block_size` are
   skipped.
3. Compare (`schema.rs`): each field of a pair gets a level, or none when
   either side is missing. `swaps` lets two fields match crosswise, such
   as first and last name.
4. Score (`model.rs`, `estimation.rs`): Fellegi-Sunter. m comes from the
   config. u is estimated from random record pairs and blended with the
   config by evidence. Fields with `term_frequency` weigh exact agreement
   by the value's frequency. EM for m exists but is off because it learns
   households.
5. Assign (`identity_rule.rs`, `clusters.rs`): a pair needs a match
   probability over `threshold`, agreement on an `identity.agree` field,
   and no `identity.distinct` pattern. Matches merge strongest first, and a
   merge is refused when any two records across the clusters conflict.

## Generator (`test-gen`)

Households of people with timelines (moves, marriages, phone changes) are
observed by sources, each with its own fields, formats, time window,
missing rates, and noise rates. Profiles live in `configs/gen/`. Names come
from census and SSA tables in `crates/test-gen/data/`. Changing generated
output requires bumping `GENERATOR_VERSION`.

## Harness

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
