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
