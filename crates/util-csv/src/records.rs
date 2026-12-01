use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use api_common::Record;
use api_common::RecordId;

const ID_COLUMN: &str = "record_id";
const SOURCE_COLUMN: &str = "source";

pub fn write_records(path: &Path, records: &[Record]) -> Result<()> {
    let names: BTreeSet<&str> = records
        .iter()
        .flat_map(|record| record.fields.keys().map(String::as_str))
        .collect();
    let mut writer =
        csv::Writer::from_path(path).with_context(|| format!("creating {}", path.display()))?;

    let mut header = vec![ID_COLUMN, SOURCE_COLUMN];
    header.extend(names.iter().copied());
    writer.write_record(&header)?;

    for record in records {
        let id = record.id.0.to_string();
        let mut row = vec![id.as_str(), record.source.as_str()];
        row.extend(names.iter().map(|name| record.field(name).unwrap_or("")));
        writer.write_record(&row)?;
    }
    writer.flush()?;

    Ok(())
}

pub fn read_records(path: &Path) -> Result<Vec<Record>> {
    let mut reader =
        csv::Reader::from_path(path).with_context(|| format!("opening {}", path.display()))?;
    let headers = reader.headers()?.clone();
    ensure!(
        headers.get(0) == Some(ID_COLUMN) && headers.get(1) == Some(SOURCE_COLUMN),
        "{}: the first columns must be {ID_COLUMN},{SOURCE_COLUMN}",
        path.display()
    );

    let mut records = Vec::new();
    for row in reader.records() {
        let row = row?;
        let id = row
            .get(0)
            .unwrap_or_default()
            .parse()
            .with_context(|| format!("{}: bad record id in {row:?}", path.display()))?;
        let fields = headers
            .iter()
            .zip(row.iter())
            .skip(2)
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        records.push(Record {
            id: RecordId(id),
            source: row.get(1).unwrap_or_default().to_string(),
            fields,
        });
    }

    Ok(records)
}
