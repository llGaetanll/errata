import csv
import sys
from pathlib import Path

import duckdb

real = Path(sys.argv[1])
release = "2026-11-18.0"
overture = f"s3://overturemaps-us-west-2/release/{release}/theme=places/type=place/*"
bridge = f"s3://overturemaps-us-west-2/bridgefiles/{release}/provider=foursquare/theme=places/type=place/*"
foursquare = "s3://us-west-2.opendata.source.coop/fused/fsq-os-places/2025-02-06/places/*.parquet"
regions = {
    "dev": {
        "portland": (-122.80, 45.42, -122.55, 45.62),
        "munich": (11.45, 48.08, 11.70, 48.20),
        "melbourne": (144.90, -37.86, 145.02, -37.77),
    },
    "test": {
        "manchester": (-2.35, 53.40, -2.15, 53.55),
        "lyon": (4.78, 45.70, 4.92, 45.80),
        "toronto": (-79.45, 43.63, -79.33, 43.72),
    },
}

db = duckdb.connect()
db.sql("INSTALL httpfs; LOAD httpfs; SET s3_region='us-west-2';")
fields = ["name", "address", "city", "postal_code", "country"]
for split, boxes in regions.items():
    out = real / split / "places"
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "records.csv", "w", newline="") as records, open(out / "truth.csv", "w", newline="") as truth:
        rw, tw = csv.writer(records), csv.writer(truth)
        rw.writerow(["record_id", "source"] + fields)
        tw.writerow(["record_id", "entity_id"])
        number, entities = 0, {}
        for region, (xmin, ymin, xmax, ymax) in boxes.items():
            inside = f"bbox.xmin >= {xmin} AND bbox.xmax <= {xmax} AND bbox.ymin >= {ymin} AND bbox.ymax <= {ymax}"
            places = db.sql(f"""
                SELECT id, names.primary AS name, addresses[1].freeform AS address,
                       addresses[1].locality AS city, addresses[1].postcode AS postal_code,
                       addresses[1].country AS country,
                       len(list_filter(sources, lambda s: s.property = ''
                         AND s.dataset NOT IN ('Foursquare', 'Overture'))) > 0 AS mixed
                FROM read_parquet('{overture}') WHERE {inside}
            """).fetchall()
            mixed = [row[0] for row in places if row[6]]
            db.sql("CREATE OR REPLACE TEMP TABLE wanted(id VARCHAR)")
            db.executemany("INSERT INTO wanted VALUES (?)", [(i,) for i in mixed])
            links = dict(db.sql(f"SELECT b.record_id, b.id FROM read_parquet('{bridge}') b JOIN wanted w ON b.id = w.id").fetchall())
            db.sql("CREATE OR REPLACE TEMP TABLE linked(record_id VARCHAR)")
            db.executemany("INSERT INTO linked VALUES (?)", [(r,) for r in links])
            fsq = db.sql(f"""
                SELECT f.fsq_place_id, f.name, f.address, f.locality, f.postcode, f.country
                FROM read_parquet('{foursquare}') f JOIN linked l ON f.fsq_place_id = l.record_id
                WHERE f.longitude BETWEEN {xmin} AND {xmax} AND f.latitude BETWEEN {ymin} AND {ymax}
            """).fetchall()
            for row in places:
                entities.setdefault(row[0], len(entities))
                rw.writerow([number, "overture"] + [value or "" for value in row[1:6]])
                tw.writerow([number, entities[row[0]]])
                number += 1
            for row in fsq:
                rw.writerow([number, "foursquare"] + [value or "" for value in row[1:6]])
                tw.writerow([number, entities[links[row[0]]]])
                number += 1
            print(split, region, len(places), "overture places,", len(mixed), "from other providers,", len(fsq), "foursquare matches", flush=True)
