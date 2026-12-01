use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use api_common::EntityId;
use api_common::Partition;
use api_common::RecordId;

pub fn write_partition(path: &Path, partition: &Partition) -> Result<()> {
    let mut writer =
        csv::Writer::from_path(path).with_context(|| format!("creating {}", path.display()))?;
    writer.write_record(["record_id", "entity_id"])?;
    for (record, entity) in partition.iter() {
        writer.write_record([record.0.to_string(), entity.0.to_string()])?;
    }
    writer.flush()?;

    Ok(())
}

pub fn read_partition(path: &Path) -> Result<Partition> {
    let mut reader =
        csv::Reader::from_path(path).with_context(|| format!("opening {}", path.display()))?;
    let mut partition = Partition::default();
    for row in reader.records() {
        let row = row?;
        let parse = |index: usize| -> Result<u64> {
            row.get(index)
                .unwrap_or_default()
                .parse()
                .with_context(|| format!("{}: bad id in {row:?}", path.display()))
        };
        partition.assign(RecordId(parse(0)?), EntityId(parse(1)?));
    }

    Ok(partition)
}
