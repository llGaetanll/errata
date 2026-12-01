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

A source's `withheld` rates are drawn once per person and source: a person
who withholds a field never has it in that source's records, on top of the
per-record `missing` rate. The registry withholds phone for 43% of voters,
so a voter's two snapshots usually agree on whether a phone is on file.

A source's `middle_initial` rate is also drawn once per person and source:
those people have only their middle initial on file in that source. The
registry uses 10%, since many voters write just an initial on the form.

A snapshot source's `removed` rate is drawn once per person and source:
those people's last-snapshot record is a removed registration, with street
`REMOVED` and no phone, email, city, state, or zip. The registry uses 8%,
and has no other missing address fields, as NC voter files redact the
address of voters removed from the rolls and never leave it blank otherwise.

Middle names are drawn from the first name table, except that a
`filler_middle_rate` share (30%) come from `middle_names.txt`, the short
names Americans favor as middle names (Ann, Marie, Lynn, Lee, Wayne, Ray)
and rarely give as first names.

People who use the household landline report its number, which changes
whenever the household moves.
