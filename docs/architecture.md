# Architecture

## Crates

| Crate | Role |
|---|---|
| `api-common` | Shared contract: `Record`, `Partition`, `Resolution`, the `Resolver` trait |
| `util-csv` | Records and partitions as CSV |
| `errata-core` | The resolver |
| `errata-cli` | The `errata` binary (`errata resolve`) |
| `test-gen` | Synthetic people, households, sources, and noise, with an answer key |
| `test-metrics` | Pairwise and B-cubed precision, recall, F1 |
| `test-harness` | Runs the suite per commit and shows history |

`errata-core` and `test-gen` never depend on each other or share data tables.
Each has its own nickname list. Keep it that way: a resolver that knows the
generator's internals only learns to undo them.

## Docs

- `docs/resolver.md`: the resolver pipeline
- `docs/generator.md`: the synthetic data generator
- `docs/harness.md`: the per-commit harness and pinned generator releases
- `docs/agents.md`: how the overnight agents work

Agent worktrees only check out their own side's doc.
