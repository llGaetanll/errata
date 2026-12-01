import csv
import gzip
import json
import sys
from pathlib import Path

source, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
fields = ["title", "brand", "description", "price", "currency"]
with open(out / "records.csv", "w", newline="") as records, open(out / "truth.csv", "w", newline="") as truth:
    rw, tw = csv.writer(records), csv.writer(truth)
    rw.writerow(["record_id", "source"] + fields)
    tw.writerow(["record_id", "entity_id"])
    for number, line in enumerate(gzip.open(source, "rt")):
        offer = json.loads(line)
        value = lambda key: " ".join(str(offer.get(key) or "").split())[:2000]
        rw.writerow([number, "web", value("title"), value("brand"), value("description"), value("price"), value("priceCurrency")])
        tw.writerow([number, offer["cluster_id"]])
