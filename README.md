# er

A toy entity resolver and the harness that measures it.

After cloning, enable the hooks:

    git config core.hooksPath .githooks

Every commit then runs the harness in the background and records
`results/<sha>.json`. Formatting needs nightly rustfmt.

    cargo run --release -p test-harness -- log -n 10
    cargo run --release -p test-harness -- run --sha <sha>
    cargo run --release -p test-harness -- suite
    cargo run --release -p test-harness -- generate --profile noisy --size 1000 --out data/noisy
