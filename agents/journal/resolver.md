# resolver journal

## 2026-12-01: one-edit names are fuzzy

Hypothesis: Jaro-Winkler calls single errors near the start of short names
different ("zteve"/"steve" 0.867), so given and family names within one OSA
edit (both at least 4 letters) should be fuzzy. Noisy inspect: scored too
low 11879 to 11249, failing identity 8272 to 7233, false matches 589 to 588.
F1 at 100000: noisy 0.867 to 0.875, mixed 0.950 to 0.955, lookalike 0.945
to 0.950, clean 0.995 unchanged; mean 0.9393 to 0.9438. Worst 1M time about
3459ms to 4009ms. Landed.

## 2026-12-01: exact phone satisfies identity

Hypothesis: a shared exact phone is as strong an identity anchor as an exact
email, so true pairs missing a first name or dob but agreeing on last name
and phone should not fail identity. Noisy inspect: failing identity 7233 to
2384, false matches 588 to 1610 (mostly household members with different
first names). F1 at 100000: noisy 0.875 to 0.888, mixed 0.955 to 0.959,
lookalike 0.950 to 0.950 (precision 0.985 to 0.977), clean 0.995 to 0.996;
mean 0.9438 to 0.9483. Worst 1M time about 4009ms to 4317ms. Landed.

## 2026-12-01: swapped names with a typo

Hypothesis: first and last names entered in the wrong fields often also
carry a typo ("Zchoonover Linda" / "Linda Schoonover"), so a swap should
count when both crosswise pairs are exact or fuzzy, not only exact. To pay
for the extra comparisons, `similar` first checks an exact necessary
condition on shared letters before Jaro-Winkler. F1 at 100000: noisy 0.888
to 0.894, mixed 0.959 to 0.963, lookalike 0.950 to 0.953, clean 0.996
unchanged; mean 0.9481 to 0.9515. Worst 1M time on the same machine 4804ms
on master to 3447ms (5719ms without the prefilter). Landed.

## 2026-12-01: block on a name and half a phone

Hypothesis: one-digit phone typos keep true pairs out of every block, since
the phone key is exact. Blocking on first or last name soundex plus either
half of the phone recovers them. Noisy inspect: never compared 26816 to
23783. F1 at 100000 (gen-v13): noisy 0.889 to 0.894, mixed 0.962 unchanged,
lookalike 0.953 to 0.954, clean 0.995 unchanged; mean 0.9498 to 0.9513.
Worst 1M time 3447ms to 3718ms. Landed.

## 2026-12-01: a phone one typo away satisfies identity

Hypothesis: a phone within one typo plus an agreeing last name is as much an
identity anchor as an exact phone; household members share the exact
number, so a near miss is more likely a typo than a relative. Noisy
inspect: failing identity 2867 to 2014, false matches 1240 to 1302. F1 at
100000 (gen-v103): noisy 0.904 to 0.905 (recall 0.827 to 0.830), mixed
0.964 to 0.965, lookalike 0.957 unchanged (recall 0.935 to 0.936), clean
0.996 unchanged; mean about 0.9553 to 0.9558. Worst 1M time about 3317ms,
unchanged. Landed.

## 2026-12-01: "rn" in a given name may be an OCR "m"

Hypothesis: scanned names turn "m" into "rn" ("jarnes", "thornas",
"kirnberly"), which no edit-distance or Jaro-Winkler rule calls close, so a
given name containing "rn" also gets the forms of its "m" reading. Among
noisy candidate pairs with different first names, the rewrite equalizes 211
true pairs and no false ones. Noisy inspect: failing identity 2014 to 1821,
never compared 22213 to 22043, false matches 1302 to 1339. F1 at 100000
(gen-v103): noisy 0.905 to 0.907, mixed 0.965 unchanged (recall 0.935 to
0.936), lookalike 0.957 to 0.958, clean 0.996 unchanged; mean about 0.9558
to 0.9566. Worst 1M time 3305ms to 3353ms. Landed. Untried next: "ie"/"y"
spelling variants (692 true, 180 false, 104 of them marie/mary).

## 2026-12-01: "ie" in a given name may be spelled "y"

Hypothesis: "ie" and "y" are interchangeable spellings of the same sound
("jimmie"/"jimmy", "riean"/"ryan", "taielor"/"taylor"), so a given name also
gets the forms of its reading with "ie" as "y". Among probable noisy pairs
with different first names, true 4341 to 3685, false 1654 to 1650. Noisy
inspect: failing identity 1821 to 1531, false matches 1339 to 1341. F1 at
100000 (gen-v103): noisy 0.907 to 0.912, mixed 0.965 to 0.967, lookalike
0.958 to 0.960, clean 0.996 unchanged; mean about 0.9565 to 0.9588. Worst
1M time about 1686ms to 1748-1838ms. Landed. Untried next: nickname gaps
mary/molly/polly/mae, gary/gaz, amanda/mandy, ray/raymond.

## 2026-12-01: common nicknames missing from the list

Hypothesis: the largest group of true pairs with differing given names
that no rule links are everyday nicknames the list lacked: mary/molly/
polly/mae, amanda/mandy, kevin/kev, frank/frankie, raymond/ray, gary/gaz,
jerry/jer, rachel/rach, brenda/bren, carolyn/carol/lyn. About 750 noisy
true pairs. F1 at 100000 (gen-v103): noisy 0.912 to 0.914 (recall 0.845),
mixed 0.967 to 0.969, lookalike 0.960 to 0.962, clean 0.996 unchanged;
precision unchanged; mean about 0.9588 to 0.9603. Worst 1M time 1774ms.
Landed. Untried next: clipped forms (a given name of three or more letters
that prefixes the other), and OCR "m"/"rn" in family names.

## 2026-12-01: sound-alike consonant spellings in given names

Hypothesis: "ph"/"f", "c"/"k" and "z"/"s" spell the same sounds
("phred"/"fred", "cim"/"kim", "jephfrey"/"jeffrey"), so a given name also
gets the forms of its spelling with "ph" as "f", "ck" and "c" as "k", and
"z" as "s". Among probable noisy pairs with different first names, the
rewrite equalizes 95 true pairs and no false ones; clipped prefixes, the
other untried idea, equalize only 15 true and 2 false. F1 at 100000
(gen-v103): noisy 0.914 to 0.919 (recall 0.845 to 0.853), mixed 0.969 to
0.971, lookalike 0.962 to 0.963, clean 0.996 unchanged; precision
unchanged; mean 0.9603 to 0.9623. Worst 1M time on the same machine 1727ms
to 1887-1967ms, since the new forms also block (1M lookalike pairs 7.14M
to 7.40M). Landed. Untried next: transposed three-letter given names
("ana"/"naa", "lee"/"ele", 53 true and 0 false), OCR "m"/"rn" in family
names.

## 2026-12-01: sound-alike spellings in family names

Hypothesis: the "ph"/"f", "c"/"k", "z"/"s" rewrite that helped given names
also fits family names ("johnzon"/"johnson", "zmith"/"smith",
"karter"/"carter"), which were only fuzzy at best and, when the first
letter changed, never blocked together by soundex. Family names are now
stored in that spelling, and the given name's text used for term
frequency and swaps is too. The rewrite equalizes 4501 of 37048 noisy true
pairs with differing family names. F1 at 100000 (gen-v103): noisy 0.919
to 0.920 (recall 0.853 to 0.855), lookalike 0.963 to 0.964, mixed 0.971
and clean 0.996 unchanged; precision unchanged; mean about 0.9623 to
0.9628. At 1M noisy 0.908 to 0.909, mixed 0.962 to 0.963. Worst 1M time
on the same machine 1822ms to 1920ms (lookalike pairs 7.40M to 7.64M).
Landed. Untried next: OCR "rn"/"m" in family names (542 true pairs),
transposed three-letter given names.

## 2026-12-01: OCR "rn" as "m" in family names

Hypothesis: the "rn"/"m" OCR misread that helped given names also hits
family names ("bames"/"barnes", "hom"/"horn"), so family names are stored
with "rn" read as "m" before the sound-alike spelling, and the given name's
text for term frequency and swaps uses the same reading. F1 at 100000
(gen-v103): noisy 0.920 to 0.921 (recall 0.855 to 0.856), lookalike 0.964
unchanged (recall 0.948 to 0.949), mixed 0.971 and clean 0.996 unchanged;
precision unchanged. At 1M lookalike 0.958 to 0.959. Worst 1M time on the
same machine 1922ms to 1934-1959ms. Landed. Untried next: name-only pairs
with exact first and last names sit at p 0.788 under the 0.8 threshold
(1045 true, 113 false in noisy); transposed three-letter given names.

## 2026-12-01: match threshold 0.8 to 0.6

Hypothesis: the model is underconfident near the threshold. Among
eligible candidate pairs (identity agrees, no conflict) scored 0.6 to 0.8,
about 85-90% are true in every profile, so the threshold drops to 0.6.
F1 at 100000 (gen-v103): noisy 0.921 to 0.924 (recall 0.856 to 0.862),
mixed 0.971 to 0.973, lookalike 0.964 to 0.965, clean 0.996 unchanged;
precision falls about 0.001; mean 0.9630 to 0.9645 (0.7 gave 0.9640). At
1M noisy 0.909 to 0.912, mixed 0.963 to 0.965, clean 0.991 to 0.992,
lookalike 0.959 unchanged. Worst 1M time unchanged (about 1915ms). Landed.
Untried next: the underconfidence points at m/u for name-only pairs;
transposed three-letter given names.

## Threshold 0.6 reverted to 0.8 (by the user's controller, not a resolver turn)

443edcc lowered the match threshold to 0.6 because synthetic pairs scored 0.6-0.8 were mostly true. On real labeled data the same change cut precision sharply and lowered F1 well beyond noise, so it was reverted when the held-out real-data gate was added. Calibration found on synthetic data does not carry over; the synthetic data has far fewer look-alike people (same first name, birth year and sex, different person) than real data.
