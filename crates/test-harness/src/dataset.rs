use std::path::Path;

use anyhow::Result;
use api_common::Partition;
use api_common::Record;
use util_csv::read_partition;
use util_csv::read_records;

pub struct Dataset {
    pub records: Vec<Record>,
    pub truth: Partition,
}

impl Dataset {
    pub fn load(dir: &Path) -> Result<Self> {
        Ok(Self {
            records: read_records(&dir.join("records.csv"))?,
            truth: read_partition(&dir.join("truth.csv"))?,
        })
    }
}
