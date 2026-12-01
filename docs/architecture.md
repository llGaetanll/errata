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

1. Normalize (`normalizer.rs`, `text.rs`, `date.rs`): case, punctuation, OCR
   digits, every valid reading of a date, phone digits, street words,
   nickname forms of first names.
2. Block (`blocking.rs`): records sharing a key become candidate pairs.
   Keys are phonetic name plus birth date, phone, email, and phonetic
   first plus last name. Blocks over `max_block_size` are skipped.
3. Compare (`comparison.rs`): each field of a pair gets a level such as
   exact, fuzzy, initial, close, or different, or none when missing.
4. Score (`model.rs`, `estimation.rs`): Fellegi-Sunter. m comes from the
   config. u is estimated from random record pairs and blended with the
   config by evidence. Exact name agreement is weighted by the name's
   frequency. EM for m exists but is off because it learns households.
5. Assign (`identity_rule.rs`, `clusters.rs`): a pair needs a match
   probability over `threshold` and agreement on an identity field, and
   must not hit a distinct rule (twins, different birth years, Jr/Sr).
   Matches merge strongest first, and a merge is refused when any two
   records across the clusters conflict.

Everything tunable is in `configs/resolve/default.toml`.

## Generator (`test-gen`)

Households of people with timelines (moves, marriages, phone changes) are
observed by sources, each with its own fields, formats, time window,
missing rates, and noise rates. Profiles live in `configs/gen/`. Names come
from census and SSA tables in `crates/test-gen/data/`. Changing generated
output requires bumping `GENERATOR_VERSION`.

## Harness

`suite.toml` lists sizes, profiles, seed, and a time budget. Each commit's
post-commit hook builds that commit in `.harness/worktree` and writes
`results/<sha>.json`. Sizes run in ascending order until the predicted
time would exceed the budget, so a faster resolver is tested on more data.
`log` compares a resolver across commits, and resets the delta when the
generator version changes.
