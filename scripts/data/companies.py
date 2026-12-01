import csv
import hashlib
import io
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

raw, real = Path(sys.argv[1]), Path(sys.argv[2])
csv.field_size_limit(10**7)


def qid(url):
    return url.rsplit("/", 1)[-1]


def read(path, value):
    out = {}
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            if row.get(value):
                out.setdefault(qid(row["item"]), row[value])
    return out


names = {}
leis = {}
with open(raw / "wd1.csv", newline="") as f:
    for row in csv.DictReader(f):
        item = qid(row["item"])
        if item not in names and row.get("name") and row.get("lei"):
            names[item], leis[item] = row["name"], row["lei"]
countries = read(raw / "wd2.csv", "country")
cities = read(raw / "wd3.csv", "city")
wanted = {lei: item for item, lei in leis.items()}


def tokens(text):
    return set(re.findall(r"[a-z0-9]{4,}", text.lower()))


frequency = defaultdict(int)
for name in names.values():
    for token in tokens(name):
        frequency[token] += 1
rare = {token for token, count in frequency.items() if count <= 3}
by_token = defaultdict(list)

gleif = {}
distractors = defaultdict(list)
unzip = subprocess.Popen(["unzip", "-p", str(raw / "gleif-lei2.csv.zip")], stdout=subprocess.PIPE)
reader = csv.reader(io.TextIOWrapper(unzip.stdout, encoding="utf-8", newline=""))
header = next(reader)
column = {name: index for index, name in enumerate(header)}
pick = lambda row, name: " ".join(row[column[name]].split())
for item, name in names.items():
    for token in tokens(name) & rare:
        by_token[token].append(item)
for row in reader:
    lei = row[column["LEI"]]
    record = {
        "name": pick(row, "Entity.LegalName"),
        "address": pick(row, "Entity.LegalAddress.FirstAddressLine"),
        "city": pick(row, "Entity.LegalAddress.City"),
        "country": pick(row, "Entity.LegalAddress.Country"),
        "postal_code": pick(row, "Entity.LegalAddress.PostalCode"),
    }
    if lei in wanted:
        gleif[wanted[lei]] = record
        continue
    for token in tokens(record["name"]) & rare:
        for item in by_token[token]:
            if len(distractors[item]) < 1:
                distractors[item].append(record)
unzip.wait()

fields = ["name", "address", "city", "country", "postal_code"]
writers = {}
for split in ("dev", "test"):
    out = real / split / "companies"
    out.mkdir(parents=True, exist_ok=True)
    records = open(out / "records.csv", "w", newline="")
    truth = open(out / "truth.csv", "w", newline="")
    writers[split] = (csv.writer(records), csv.writer(truth), [0], [0])
    writers[split][0].writerow(["record_id", "source"] + fields)
    writers[split][1].writerow(["record_id", "entity_id"])

for item in sorted(gleif):
    split = "dev" if hashlib.sha1(item.encode()).digest()[0] < 128 else "test"
    rw, tw, next_record, next_entity = writers[split]
    entity = int(item[1:])
    rows = [("wikidata", {"name": names[item], "country": countries.get(item, ""), "city": cities.get(item, "")}, entity)]
    rows.append(("gleif", gleif[item], entity))
    for record in distractors[item]:
        next_entity[0] += 1
        rows.append(("gleif", record, -next_entity[0]))
    for source, record, entity_id in rows:
        rw.writerow([next_record[0], source] + [record.get(field, "") for field in fields])
        tw.writerow([next_record[0], entity_id if entity_id > 0 else 10**12 + -entity_id])
        next_record[0] += 1
