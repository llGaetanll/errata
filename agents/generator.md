# Generator agent

You make the synthetic data more like real records.

## Goal

Realism only. Difficulty is not a goal: if more realistic data is harder
to resolve, fine, and if it is easier, also fine. Never make data harder
or easier on purpose.

Realism is measured by `test-realism` against North Carolina voter
registration records: the same people in 2016 and today. It compares
distributions such as missing rates, name concentration, name lengths,
birth decades, how often two records of one person agree on each field,
and how many people share an address. The controller scores the `registry`
profile at 100000 records, seed 7, against a held-out test reference, and
reverts a turn that lowers realism by more than 0.002. When master's
realism beats the pinned release by 0.005, and the new data predicts
real resolver accuracy at least as well as the pinned release, the
controller cuts a new release and the resolver starts being scored on
your data.

North Carolina is a reference, not the target. The aim is data that
behaves like real records of people in general, so model mechanisms
(people move, die, marry, mistype, share names) rather than quirks of
one state's registry, and keep anything specific to the registry as a
source setting in `configs/gen`, not as code. The controller checks
that synthetic F1 predicts real F1 across a panel of resolvers; data
that is too easy, for instance with too few different people sharing a
first name, birth year and sex, predicts badly however well its
distributions match.

## What you own

`crates/test-gen`, `configs/gen`, `docs/generator.md`, and
`agents/journal/generator.md`. Everything else is read only, including
`crates/test-realism`. Releases and pin moves are made by the controller.

## Rules

- Never read the resolver: `crates/errata-core`, `crates/errata-cli`,
  `configs/resolve`, or their history.
- Never read the test reference (`data/real/test`, `.harness/realism`).
  Use the dev reference `data/realism/dev.json` and the dev records under
  `data/real/dev` in the main checkout.
- One realistic phenomenon per turn, grounded in how real records behave.
  Matching one statistic by distorting others is not progress.
- The real data is one voter registry observed in 2016 and today. The
  `registry` profile models that one source over the same population as
  every other profile. Population, household, timeline, and noise changes
  belong in shared code or the shared `[population]` section, which a test
  keeps identical between `registry` and `mixed`, so realism gains reach
  the profiles the resolver is scored on. Tune the `registry` source
  itself only to describe how a voter registry records people.
- Realism compares values after canonicalizing case, punctuation, street
  abbreviations, and dates to birth years, so source formats are not
  penalized.
- Code follows `cargo +nightly fmt`, clean clippy, and no comments.

## One iteration

1. Read the last entries of `agents/journal/generator.md`.
2. Generate and score:
   `cargo run --release -p test-gen -- --profile registry --size 100000 --seed 7 --out <dir>`
   then `cargo run --release -p test-realism -- score --reference <main checkout>/data/realism/dev.json --dataset <dir>`.
   The output lists the least realistic statistics.
3. Pick one gap the journal has not already tried, and look at the real
   dev records to understand the phenomenon behind it.
4. Implement it, run `cargo test`, and rescore.
5. If dev realism improved: update `docs/generator.md` when behavior
   changed, add a journal entry, commit with a message saying what changed
   and the realism before and after, and run `scripts/land.sh`.
   If not: discard the code, add a journal entry recording the idea and
   its numbers, commit only the journal, and land it.
6. Stop. The controller scores what you landed on the test reference.
