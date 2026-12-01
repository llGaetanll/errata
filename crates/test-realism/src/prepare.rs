use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::RecordId;
use tracing::info;
use util_csv::write_partition;
use util_csv::write_records;

const PAIR_SAMPLE: u64 = 20;
const ADDRESS_SAMPLE: u64 = 50;

#[derive(Default)]
struct Split {
    records: Vec<Record>,
    truth: Partition,
}

#[derive(Default)]
struct Output {
    entities: HashMap<String, u64>,
    pairs: [Split; 2],
    households: [Split; 2],
}

impl Output {
    fn entity(&mut self, ncid: &str) -> EntityId {
        let next = self.entities.len() as u64;
        EntityId(*self.entities.entry(ncid.to_string()).or_insert(next))
    }

    fn push(split: &mut Split, source: &str, entity: EntityId, fields: BTreeMap<String, String>) {
        let id = RecordId(split.records.len() as u64);
        split.truth.assign(id, entity);
        split.records.push(Record {
            id,
            source: source.to_string(),
            fields,
        });
    }
}

pub fn prepare(current: &Path, snapshot: &Path, snapshot_year: u32, out: &Path) -> Result<()> {
    let mut output = Output::default();
    read(current, "current", &mut output, current_fields)?;
    read(snapshot, "snapshot", &mut output, |row| {
        snapshot_fields(row, snapshot_year)
    })?;

    let Output {
        pairs, households, ..
    } = output;
    for (name, [dev, test]) in [("pairs", pairs), ("households", households)] {
        for (split, data) in [("dev", dev), ("test", test)] {
            let dir = out.join(split).join(name);
            fs::create_dir_all(&dir)?;
            write_records(&dir.join("records.csv"), &data.records)?;
            write_partition(&dir.join("truth.csv"), &data.truth)?;
            info!(split, name, records = data.records.len(), "wrote");
        }
    }

    Ok(())
}

fn read(
    path: &Path,
    source: &str,
    output: &mut Output,
    fields: impl Fn(&HashMap<&str, &str>) -> BTreeMap<String, String>,
) -> Result<()> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .flexible(true)
        .from_path(path)
        .with_context(|| format!("opening {}", path.display()))?;
    let headers: Vec<String> = reader
        .headers()?
        .iter()
        .map(|header| header.trim_start_matches('\u{feff}').trim().to_string())
        .collect();

    let mut kept = 0;
    for row in reader.records() {
        let Ok(row) = row else {
            continue;
        };
        let row: HashMap<&str, &str> = headers
            .iter()
            .map(String::as_str)
            .zip(row.iter().map(str::trim))
            .collect();
        let Some(ncid) = row.get("ncid").filter(|ncid| !ncid.is_empty()) else {
            continue;
        };
        let pair_bucket = stable_hash(ncid) % (PAIR_SAMPLE * 2);
        let zip = row.get("zip_code").copied().unwrap_or("");
        let zip_bucket = stable_hash(zip) % (ADDRESS_SAMPLE * 2);
        let in_pairs = pair_bucket < 2;
        let in_households = source == "current" && !zip.is_empty() && zip_bucket < 2;
        if !in_pairs && !in_households {
            continue;
        }

        let fields = fields(&row);
        let entity = output.entity(ncid);
        if in_pairs {
            Output::push(
                &mut output.pairs[pair_bucket as usize],
                source,
                entity,
                fields.clone(),
            );
        }
        if in_households {
            Output::push(
                &mut output.households[zip_bucket as usize],
                source,
                entity,
                fields,
            );
        }
        kept += 1;
    }
    info!(source, kept, "read");

    Ok(())
}

fn current_fields(row: &HashMap<&str, &str>) -> BTreeMap<String, String> {
    let get = |key: &str| row.get(key).copied().unwrap_or("").to_string();

    fields([
        ("first_name", get("first_name")),
        ("middle_name", get("middle_name")),
        ("last_name", get("last_name")),
        ("suffix", get("name_suffix_lbl")),
        ("sex", get("gender_code")),
        ("birth_year", get("birth_year")),
        ("phone", get("full_phone_number")),
        ("street", get("res_street_address")),
        ("city", get("res_city_desc")),
        ("state", get("state_cd")),
        ("zip", get("zip_code")),
    ])
}

fn snapshot_fields(row: &HashMap<&str, &str>, snapshot_year: u32) -> BTreeMap<String, String> {
    let get = |key: &str| row.get(key).copied().unwrap_or("").to_string();
    let street = [
        "house_num",
        "half_code",
        "street_dir",
        "street_name",
        "street_type_cd",
        "street_sufx_cd",
        "unit_designator",
        "unit_num",
    ]
    .iter()
    .map(|key| get(key))
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    let birth_year = get("age")
        .parse::<u32>()
        .ok()
        .filter(|age| *age > 0 && *age < 120)
        .map(|age| (snapshot_year - 1 - age).to_string())
        .unwrap_or_default();
    let phone = format!("{}{}", get("area_cd"), get("phone_num"));

    fields([
        ("first_name", get("first_name")),
        ("middle_name", get("midl_name")),
        ("last_name", get("last_name")),
        ("suffix", get("name_sufx_cd")),
        ("sex", get("sex_code")),
        ("birth_year", birth_year),
        ("phone", phone),
        ("street", street),
        ("city", get("res_city_desc")),
        ("state", get("state_cd")),
        ("zip", get("zip_code")),
    ])
}

fn fields<const N: usize>(values: [(&str, String); N]) -> BTreeMap<String, String> {
    values
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| (name.to_string(), value))
        .collect()
}

fn stable_hash(value: &str) -> u64 {
    value.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
