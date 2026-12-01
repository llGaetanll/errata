# errata

A toy entity resolver and the harness that measures it. Read
`docs/architecture.md` first.

## Setup

    git config core.hooksPath .githooks

The pre-commit hook needs nightly rustfmt and clean clippy. The post-commit
hook measures every commit in the background.

## Commands

    cargo +nightly fmt --all
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo run --release -p test-harness -- suite
    cargo run --release -p test-harness -- log -n 10 --size 100000
    cargo run --release -p test-gen -- --profile mixed --size 100000 --out data/mixed-100k
    cargo run --release -p errata-core --example inspect -- data/mixed-100k
    cargo run --release -p errata-core --example stages -- data/mixed-100k

`inspect` shows the fitted model, which true pairs blocking misses, why
candidate matches are missed, and the most common false matches.

## Rules

- Commit in logical units. Each commit gets its own harness results, so a
  commit should change one thing whose effect the log can show.
- `errata-core` must not read or depend on `test-gen`, and the reverse.
- Bump `GENERATOR_VERSION` whenever generated output changes.
- Raw downloads go in the gitignored `data/`. Never commit large files.
