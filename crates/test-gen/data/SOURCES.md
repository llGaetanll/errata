# Sources

- `surnames.txt`: the 20,000 most common US Census 2000 surnames, covering 75% of people, and a `*` row with the weight of the rest of the published list; `rare_surnames.txt` holds ranks 20,001 to 40,000, drawn uniformly for that row. Each count is multiplied by the name's race shares reweighted from the file's own mix (white 0.669, black 0.137, API 0.033, AIAN 0.007, two races 0.015, Hispanic 0.139) to NC registered voters (0.722, 0.220, 0.010, 0.008, 0.015, 0.025); suppressed shares split the remainder evenly. Via https://github.com/fivethirtyeight/data/tree/master/most-common-name. Public domain.
- `first_names.txt`: US Social Security Administration top 1000 first names per sex per year, 1880 to 2008, summed by birth decade from 1920, plus a `*` row per decade and sex with the share of births outside the top 1000, via https://github.com/hadley/data-baby-names. Public domain. `rare_first_names.txt` holds the names outside each decade's top 1000 from the full SSA yearly files (names with 5+ births), 1920 to 2009, via https://github.com/wesm/pydata-book/tree/3rd-edition/datasets/babynames, with names under 1000 births thinned. Public domain.
- `cities.txt`: US cities and suburbs by state with approximate populations in thousands and 3-digit zip prefixes, hand-written.
- `middle_names.txt`: common US filler middle names by sex with rough relative weights, hand-written. SSA publishes no middle name data.
- `clipped_names.txt`: clipped first names by sex (Mike, Bill, Pam) and the formal name they shorten, hand-written from `nicknames.txt`.

Rebuild them with `scripts/build-names.sh`. The raw downloads go to the gitignored `data/raw/`.
