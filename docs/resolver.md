# Resolver (`errata-core`)

The resolver knows nothing about people. A config file declares the
dataset: each field is a column name plus a kind, and the config also holds
weights, blocking keys, swappable field pairs, and identity rules.
`configs/resolve/default.toml` describes people.

Kinds (`kind.rs`) each normalize a raw value, name their comparison levels,
and compare two values: `given_name` (with nickname forms, plus the forms
of its reading with "rn" as "m", a common OCR error, and of its spelling
with "ie" as "y", as in Jamie/Jamy or Riean/Ryan, and of its sound-alike
spelling with "ph" as "f", "c" as "k" and "z" as "s", as in Phred/Fred or
Cim/Kim), `family_name` (kept in that sound-alike spelling, as in
Zmith/Smith or Karter/Carter, after reading "rn" as "m", as in
Bames/Barnes; the given name uses the same text for term frequency and
swaps), `middle_name`, `date` (every valid reading), `phone`, `email`, `address`,
`category`, `postal_code`. A new domain such as products needs new kinds
(identifiers, quantities with units, titles) and a new config, not changes
to the pipeline.

1. Normalize (`normalizer.rs`): each field's kind turns its column into a
   `Value`.
2. Block (`blocking.rs`): each `[[blocking]]` key combines transformed
   field values (exact, soundex, year, local part, halves). Halves splits a
   value into its two halves, so a name plus either half of a phone still
   blocks a pair whose phone has one typo. Records sharing a key
   become candidate pairs. Keys with the same name share a namespace, and
   `unordered` keys ignore part order. Blocks over `max_block_size` are
   skipped.
3. Compare (`schema.rs`): each field of a pair gets a level, or none when
   either side is missing. Given and family names are fuzzy at Jaro-Winkler
   0.9 or within one edit when both have at least four letters, since
   Jaro-Winkler punishes errors in the first letters. `swaps` lets two fields match crosswise, such
   as first and last name, when both crosswise pairs are exact or fuzzy; a
   field then takes the better of its straight and crosswise level.
4. Score (`model.rs`, `estimation.rs`): Fellegi-Sunter. m comes from the
   config. u is estimated from random record pairs and blended with the
   config by evidence. Fields with `term_frequency` weigh exact agreement
   by the value's frequency. EM for m exists but is off because it learns
   households.
5. Assign (`identity_rule.rs`, `clusters.rs`): a pair needs a match
   probability over `threshold`, agreement on an `identity.agree` field,
   and no `identity.distinct` pattern. Matches merge strongest first, and a
   merge is refused when any two records across the clusters conflict.
