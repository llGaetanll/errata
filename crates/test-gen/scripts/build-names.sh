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

awk -F, -v keep=20000 -v here="$here" '
function share(v) { return v == "(S)" ? fill : v / 100 }
NR > 1 && $3 ~ /^[0-9]+$/ {
    known = 0; hidden = 0
    for (i = 6; i <= 11; i++) if ($i == "(S)") hidden++; else known += $i
    fill = hidden ? (100 - known) / hidden / 100 : 0
    factor = share($6) * 0.722 / 0.669 + share($7) * 0.220 / 0.137 \
        + share($8) * 0.010 / 0.033 + share($9) * 0.008 / 0.007 \
        + share($10) * 0.015 / 0.015 + share($11) * 0.025 / 0.139
    name = substr($1, 1, 1) tolower(substr($1, 2))
    if (NR - 1 <= keep) printf "%s %d\n", name, $3 * factor + 0.5 > here "/data/surnames.txt"
    else {
        rare += $3 * factor
        if (NR - 1 <= 2 * keep) print name > here "/data/rare_surnames.txt"
    }
} END {
    printf "* %d\n", rare + 0.5 > here "/data/surnames.txt"
}' "$raw/surnames.csv"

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

mkdir -p "$raw/ssa"
for year in $(seq 1920 2009); do
    fetch "ssa/yob$year.txt" "https://raw.githubusercontent.com/wesm/pydata-book/3rd-edition/datasets/babynames/yob$year.txt"
done

awk -F'[ ,]' '
FNR == NR { if ($3 != "*") top[$1 " " $2 " " $3] = 1; next }
{
    decade = int(substr(FILENAME, length(FILENAME) - 7, 4) / 10) * 10
    key = decade " " $2 " " $1
    if (!(key in top)) births[key] += $3
} END {
    for (key in births) print key, births[key]
}' "$here/data/first_names.txt" "$raw"/ssa/yob19[2-9]?.txt "$raw"/ssa/yob200?.txt | sort -k1,1n -k2,2 -k4,4nr -k3,3 |
    awk -v floor=1000 'BEGIN { srand(1) }
    $4 >= floor { print; next }
    rand() * floor < $4 { print $1, $2, $3, floor }' > "$here/data/rare_first_names.txt"

wc -l "$here/data/surnames.txt" "$here/data/rare_surnames.txt" "$here/data/first_names.txt" \
    "$here/data/rare_first_names.txt"
