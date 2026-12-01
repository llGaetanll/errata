#!/bin/sh
set -eu

common=$(git rev-parse --path-format=absolute --git-common-dir)
root=$(dirname "$common")
raw="$root/data/raw/ncvoter"
real="$root/data/real"
mkdir -p "$raw" "$root/data/realism" "$root/.harness/realism"

fetch() {
    [ -s "$raw/$1" ] || curl -sSfL -o "$raw/$1" "https://s3.amazonaws.com/dl.ncsbe.gov/data/$2"
}
fetch current.zip ncvoter_Statewide.zip
fetch snapshot-2016.zip Snapshots/VR_Snapshot_20160101.zip

cargo build --release --quiet --manifest-path "$root/Cargo.toml" -p test-realism
tool="$root/target/release/test-realism"

pipes=$(mktemp -d)
trap 'rm -rf "$pipes"' EXIT
mkfifo "$pipes/current" "$pipes/snapshot"
unzip -p "$raw/current.zip" > "$pipes/current" &
unzip -p "$raw/snapshot-2016.zip" | iconv -f UTF-16LE -t UTF-8 > "$pipes/snapshot" &
"$tool" prepare-nc --current "$pipes/current" --snapshot "$pipes/snapshot" --snapshot-year 2016 --out "$real"
wait

"$tool" profile --dataset "$real/dev/pairs" --households "$real/dev/households" --out "$root/data/realism/dev.json"
"$tool" profile --dataset "$real/test/pairs" --households "$real/test/households" --out "$root/.harness/realism/test.json"
echo "realism references written"
