# speed journal

## 2026-12-01: baseline profile

Lookalike 1M, 3.63s wall: normalize 0.21, block 0.47, compare 1.02
(parallel), model 0.27, score 0.30, sort 0.03, cluster 1.10 (serial),
dropping the working data 0.22. Peak memory about 1.4GB, mostly the
normalized records (one heap string per field). `strsim::osa_distance` is
12 to 16% of CPU, `Schema::level` 17%.

## 2026-12-01: the matched pair's conflict comes from its comparison

A merge re-derived levels for every cross pair, including the matched pair
itself, whose levels are already in its comparison. Matches whose own pair
conflicts are now dropped in the parallel scoring pass (they could never
merge), the merge skips that pair, and a conflict check computes each
field's level at most once. Partitions are identical on all profiles at
100k and 1M. Cluster stage 1.10s to about 0.55s; worst 1M time 3438ms to
3019ms (lookalike), clean 3183 to 2966. Memory unchanged. Landed.

## 2026-12-01: one-edit check instead of a full edit distance

`osa_distance` ran a full allocating dynamic program for every phone pair
and every fuzzy name test, only to ask whether the distance is at most 1.
`within_one_edit` answers that in one pass over ASCII bytes (falling back
to `osa_distance` otherwise), is tested against it exhaustively on short
strings, and runs before Jaro-Winkler in `similar`. Partitions identical.
Compare stage 1.02s to 0.75s; worst 1M time 3019ms to 2773ms (lookalike).
Memory unchanged. Landed.
