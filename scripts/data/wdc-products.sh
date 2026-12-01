#!/bin/sh
set -eu
root=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
raw="$root/data/raw/wdc-products"
base=https://data.dws.informatik.uni-mannheim.de/largescaleproductcorpus/data/wdc-products
mkdir -p "$raw"
for variant in 50multi 80multi; do
    [ -f "$raw/$variant.zip" ] || curl -sSfL -o "$raw/$variant.zip" "$base/$variant.zip"
    unzip -oq "$raw/$variant.zip" -d "$raw/$variant"
done
python3 -I "$root/scripts/data/wdc_products.py" \
    "$raw/50multi/wdcproductsmulti50cc50rnd000un_train_large.json.gz" "$root/data/real/dev/wdc-products"
python3 -I "$root/scripts/data/wdc_products.py" \
    "$raw/80multi/wdcproductsmulti80cc20rnd100un_gs.json.gz" "$root/data/real/test/wdc-products"
