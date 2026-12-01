# errata

errata is an entity resolution engine designed to be fast and accurate.

errata takes a CSV of records from several sources (a DMV extract, a CRM, a
voter registry) and decides which ones describe the same real-world entity.
It blocks records into candidate pairs, scores each pair with a
Fellegi-Sunter model, and merges matches into clusters. Every commit is
scored against synthetic data with a known answer key, so changes to the
resolver are judged by numbers, not by feel.

## Performance

Measured by the harness on the pinned synthetic datasets (see
[Testing](#testing)). The baseline links records only when first name, last
name, and birth date match exactly.

![Match quality by dataset profile](docs/img/quality.svg)

![Accuracy per commit](docs/img/accuracy.svg)

![Speed per commit](docs/img/speed.svg)

The profiles vary how hard the data is:

| Profile | What it stresses |
|---|---|
| `clean` | Few missing values and no typos |
| `mixed` | Moderate noise and missing values |
| `lookalike` | Large households, twins, juniors, shared surnames |
| `noisy` | Typos, OCR errors, nicknames, initials, swapped names and dates |

The post-commit hook redraws these charts from `results/` after each
harness run. To redraw them by hand:

    python3 scripts/readme/charts.py

## Usage

Build and resolve a records CSV:

    cargo run --release -p errata-cli -- resolve records.csv --out entities.csv

The input needs `record_id` and `source` as its first two columns; any other
columns are fields. Empty cells count as missing.

```csv
record_id,source,first_name,last_name,dob,phone,email,street,city,zip
0,dmv,JULIANNA,SHAW,05/16/2020,,,113 MAIN RD #8,SEATTLE,98158
1,crm,Julie,Shaw,2020-05-16,808-496-0591,jshaw@example.com,113 Main Rd,Seattle,98158
```

The output has one `record_id,entity_id` row per record. Records with the
same `entity_id` were resolved to the same entity. The model estimates its
weights from the input itself, so it needs a realistically sized input, not
a handful of rows.

By default the resolver uses `configs/resolve/default.toml`, which describes
people. Pass `--config` to use another.

To use it as a library, depend on `errata-core` and `api-common`:

```rust
use api_common::Resolver;
use errata_core::Errata;

let errata = Errata::from_toml(&std::fs::read_to_string("my-config.toml")?)?;
let resolution = errata.resolve(&records);
for (record, entity) in resolution.partition.iter() {
    println!("{} -> {}", record.0, entity.0);
}
```

## Custom records

The pipeline knows nothing about people; the config does. To resolve your
own records, write a config that maps your columns to field kinds and says
how to block, weigh, and accept matches.

**Fields.** Each `[[fields]]` entry names a column, picks a kind, and gives
m (the chance a true match lands on each comparison level) and u (the same
for a non-match). There is one value per level, in this order:

| Kind | Levels |
|---|---|
| `given_name` | exact, fuzzy, initial, different |
| `family_name` | exact, fuzzy, different |
| `middle_name` | exact, initial, different |
| `date` | exact, close, same_year, different |
| `phone` | exact, close, different |
| `email` | exact, same_local, different |
| `address` | exact, fuzzy, different |
| `postal_code` | exact, same_prefix, different |
| `category` | exact, different |

```toml
[[fields]]
name = "dob"
kind = "date"
m = [0.90, 0.05, 0.02, 0.03]
u = [0.0005, 0.001, 0.02, 0.9785]
```

u is re-estimated from random pairs at run time, so a rough guess is fine.
Set `term_frequency = true` on fields where a common value is weaker
evidence than a rare one, like surnames. A config holds at most 24 fields.

**Blocking.** Only records sharing a blocking key are compared. Each key
combines field values, optionally transformed (`exact`, `soundex`, `year`,
`local_part`, `halves`). Blocks larger than `max_block_size` are skipped.

```toml
[[blocking]]
name = "name-dob"
parts = [{ field = "last_name", transform = "soundex" }, { field = "dob" }]
```

**Accepting matches.** A pair is merged when its match probability exceeds
`threshold`, it agrees on at least one `[identity] agree` field, and it
matches no `distinct` pattern (for example, different birth dates).

`configs/resolve/default.toml` is a complete example. A domain whose
fields don't fit the kinds above, such as product identifiers or quantities
with units, needs a new kind in `crates/errata-core/src/kind.rs`; the rest of
the pipeline stays the same. See [docs/resolver.md](docs/resolver.md) for
the details of each stage.

To compare a different resolver altogether, implement the `Resolver` trait
from `api-common` and add it to `resolvers()` in
`crates/test-harness/src/suite.rs`:

```rust
pub trait Resolver {
    fn name(&self) -> &str;
    fn resolve(&self, records: &[Record]) -> Resolution;
}
```

## Testing

Unit and integration tests:

    cargo test

Formatting and lints, which the pre-commit hook enforces:

    cargo +nightly fmt --all
    cargo clippy --all-targets -- -D warnings

### The harness

The harness scores the resolver on synthetic datasets from a pinned
generator release (`suite.toml`), across four profiles and sizes from 1,000
to 1,000,000 records. It reports pairwise and B-cubed precision, recall, and
F1, plus run time and peak memory, alongside three baselines.

Enable the hooks once after cloning, and every commit on master is measured
in the background into `results/<sha>.json`:

    git config core.hooksPath .githooks

Run the suite on your working tree, or compare recent commits:

    cargo run --release -p test-harness -- suite
    cargo run --release -p test-harness -- log -n 10 --size 100000

### Generating data

Generate a dataset with an answer key (`records.csv` and `truth.csv`):

    cargo run --release -p test-gen -- --profile mixed --size 100000 --out data/mixed-100k

Then see what the resolver gets wrong on it: the fitted model, true pairs
that blocking misses, and the most common false matches:

    cargo run --release -p errata-core --example inspect -- data/mixed-100k
    cargo run --release -p errata-core --example stages -- data/mixed-100k

## Layout

| Crate | Role |
|---|---|
| `api-common` | Shared types: `Record`, `Partition`, `Resolution`, `Resolver` |
| `util-csv` | Records and partitions as CSV |
| `errata-core` | The resolver |
| `errata-cli` | The `errata` binary |
| `test-gen` | Synthetic people, households, sources, and noise |
| `test-metrics` | Pairwise and B-cubed precision, recall, F1 |
| `test-realism` | Scores generated data against real voter files |
| `test-harness` | Runs the suite per commit and shows history |

More in [docs/architecture.md](docs/architecture.md).
