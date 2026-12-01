#!/bin/sh
set -eu
root=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
uv run -q --with duckdb python -I "$root/scripts/data/places.py" "$root/data/real"
