#!/bin/sh
set -eu
root=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
raw="$root/data/raw/companies"
mkdir -p "$raw"
query() {
    curl -sSfG -m 120 https://query.wikidata.org/sparql -H 'Accept: text/csv' \
        -A 'errata-er-benchmark/0.1 (research script)' --data-urlencode "query=$2" -o "$raw/$1"
    sleep 2
}
[ -f "$raw/wd1.csv" ] || query wd1.csv 'SELECT ?item ?lei ?name WHERE { ?item wdt:P1278 ?lei . ?item rdfs:label ?name . FILTER(LANG(?name) = "en") }'
[ -f "$raw/wd2.csv" ] || query wd2.csv 'SELECT ?item ?country WHERE { ?item wdt:P1278 ?lei . ?item wdt:P17 ?c . ?c rdfs:label ?country . FILTER(LANG(?country) = "en") }'
[ -f "$raw/wd3.csv" ] || query wd3.csv 'SELECT ?item ?city WHERE { ?item wdt:P1278 ?lei . ?item wdt:P159 ?h . ?h rdfs:label ?city . FILTER(LANG(?city) = "en") }'
if [ ! -f "$raw/gleif-lei2.csv.zip" ]; then
    url=$(curl -sSf https://goldencopy.gleif.org/api/v2/golden-copies/publishes/lei2/latest | jq -r .data.full_file.csv.url)
    curl -sSfL -o "$raw/gleif-lei2.csv.zip" "$url"
fi
python3 -I "$root/scripts/data/companies.py" "$raw" "$root/data/real"
