# generator journal

## 2026-12-01: middle name rate

Real NC voter records lack a middle name 7.9% of the time; registry had
41.5% because the population gave only 60% of people one. Raised the shared
`middle_name_rate` from 0.6 to 0.94 in registry, mixed, clean, and noisy
(lookalike left at 0.4). Dev realism 0.8899 -> 0.9102. Remaining middle name
gaps: real two-record pairs disagree (5%) or differ by initial/close (7%)
far more than generated, and real has many 1-3 letter middle names.
Next candidates: birth decades (no voters born before 1940 or adults-only
filter for 2010s+), street/city/zip agreement (real people move more).

## 2026-12-01: registry records only adults

Real NC voters are born no later than 2008 (about 17 at observation); the
registry observed toddlers born in the 2010s and 2020s (8% of records).
Added a source `min_age` (default 0, so other sources are unchanged) and set
it to 17 for registry; people too young for a source's window get no record
from it. Dev realism 0.9102 -> 0.9127, birth_decade gap 0.288 -> 0.204.
Remaining birth_decade gap: real has many voters born before 1945 (heads
are drawn at most 80 years old) and fewer born in the 1990s.
