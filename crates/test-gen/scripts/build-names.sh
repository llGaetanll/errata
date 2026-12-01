#!/bin/sh
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
raw=$(git -C "$here" rev-parse --show-toplevel)/data/raw
mkdir -p "$raw"

fetch() {
    [ -s "$raw/$1" ] || curl -sSfL -o "$raw/$1" "$2"
}
fetch surnames.csv https://raw.githubusercontent.com/fivethirtyeight/data/master/most-common-name/surnames.csv
fetch baby-names.csv https://raw.githubusercontent.com/hadley/data-baby-names/master/baby-names.csv

awk -F, -v keep=20000 'NR > 1 && $3 ~ /^[0-9]+$/ {
    covered += $3
    coverage = $5 / 100000
    if (NR - 1 <= keep) {
        name[NR - 1] = substr($1, 1, 1) tolower(substr($1, 2))
        count[NR - 1] = $3
        kept += $3
        n = NR - 1
    }
} END {
    rare = (covered / coverage - kept) / n
    for (i = 1; i <= n; i++) printf "%s %d\n", name[i], count[i] + rare + 0.5
}' "$raw/surnames.csv" > "$here/data/surnames.txt"

awk -F, 'NR > 1 {
    gsub(/"/, "")
    decade = int($1 / 10) * 10
    if (decade < 1920) next
    sex = $4 == "girl" ? "F" : "M"
    weight[decade " " sex " " $2] += $3
    covered[decade " " sex] += $3
    if (!((decade " " sex " " $1) in seen)) {
        seen[decade " " sex " " $1] = 1
        years[decade " " sex] += 1
    }
} END {
    for (key in weight) printf "%s %d\n", key, weight[key] * 1000000 + 0.5
    for (key in covered) printf "%s * %d\n", key, (years[key] - covered[key]) * 1000000 + 0.5
}' "$raw/baby-names.csv" | sort -k1,1n -k2,2 -k4,4nr > "$here/data/first_names.txt"

wc -l "$here/data/surnames.txt" "$here/data/first_names.txt"
