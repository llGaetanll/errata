# resolver journal

## 2026-12-01: one-edit names are fuzzy

Hypothesis: Jaro-Winkler calls single errors near the start of short names
different ("zteve"/"steve" 0.867), so given and family names within one OSA
edit (both at least 4 letters) should be fuzzy. Noisy inspect: scored too
low 11879 to 11249, failing identity 8272 to 7233, false matches 589 to 588.
F1 at 100000: noisy 0.867 to 0.875, mixed 0.950 to 0.955, lookalike 0.945
to 0.950, clean 0.995 unchanged; mean 0.9393 to 0.9438. Worst 1M time about
3459ms to 4009ms. Landed.
