# Sources

- `surnames.txt`: the 20,000 most common US Census 2000 surnames, covering 75% of people. The other 25% is spread evenly over these names as extra weight, so rare surnames stay rare. Via https://github.com/fivethirtyeight/data/tree/master/most-common-name. Public domain.
- `first_names.txt`: US Social Security Administration top 1000 first names per sex per year, 1880 to 2008, summed by birth decade from 1920, plus a `*` row per decade and sex with the share of births outside the top 1000, via https://github.com/hadley/data-baby-names. Public domain.
- `cities.txt`: US cities and suburbs by state with approximate populations in thousands and 3-digit zip prefixes, hand-written.
- `middle_names.txt`: common US filler middle names by sex with rough relative weights, hand-written. SSA publishes no middle name data.

Rebuild both with `scripts/build-names.sh`. The raw downloads go to the gitignored `data/raw/`.
