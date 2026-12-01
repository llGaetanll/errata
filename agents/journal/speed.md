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

## 2026-12-01: clusters merge per connected component, in parallel

Merges only interact inside one connected component of the match graph, so
a plain union-find first labels the components, the matches are grouped by
component in their original strength order, and each component runs the
same ordered merge with conflict checks on its own thread. Roots and
partitions are identical. Cluster stage 0.61s serial to under 0.1s; worst
1M time 2773ms to 2234ms (lookalike), clean 2686 to 2218. Memory 1389MB to
1355MB. Landed. Left at 1M: compare 0.74s, block 0.46s, score 0.29s, model
0.25s, normalize 0.21s, drop 0.22s.

## 2026-12-01: scoring from precomputed weights and term ids

Every pair took one `ln` per field plus a string-keyed hash lookup per
term-frequency field. `Model::scorer` now builds the log weight table, the
log prior odds and one adjustment per distinct term once; term-frequency
fields are learned in parallel and give each record a term id, so a pair
compares two integers. Sums run in the same order, so probabilities and
partitions are identical. Model stage 0.26s to 0.15s, score 0.29s to about
0.1s; worst 1M time 2234ms to 1904ms (lookalike), clean 2218 to 1855.
Memory unchanged. Landed.

## 2026-12-01: normalized values hold short strings inline

Normalized records were about 850MB at 1M, one heap string per field.
`Value` now stores `CompactString` (new dependency `compact_str`), which
keeps strings up to 24 bytes inline, so names, phones, zips, cities and
most forms need no allocation and comparisons chase one pointer less.
Partitions identical. Worst 1M time 1904ms to 1718ms (lookalike), clean
1855 to 1660; peak memory 1339MB to 1174MB. Landed.

Left at 1M lookalike, 1.73s: compare 0.69s (parallel), block 0.47s (key
strings and SipHash per record, then two sorts), normalize 0.17s, model
0.13s. Untried: hashing blocking keys without building strings; a
symmetric pair cache for the remaining cross-pair conflict checks was
rejected because swapped name levels depend on argument order; `Value` is
still 48 bytes per field, so a per-record arena would cut memory further.
