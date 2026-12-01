# Generator (`test-gen`)

Households of people with timelines (moves, marriages, phone changes) are
observed by sources, each with its own fields, formats, time window,
missing rates, and noise rates. Profiles live in `configs/gen/`. Names come
from census and SSA tables in `crates/test-gen/data/`. Changing generated
output requires bumping `GENERATOR_VERSION`.

A source with `min_age` only observes people at or above that age within
its time window; the registry uses 17, matching NC preregistration.

A source with `snapshots` observes people only in the first and last year
of its window, alternating between them per record, so a person's second
record comes from the other snapshot. The registry uses this for its 2016
and 2025 extracts.
