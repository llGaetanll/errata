use api_common::RecordId;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MetricsError {
    #[error("record {0:?} is in the truth but not in the prediction")]
    Missing(RecordId),
    #[error("record {0:?} is in the prediction but not in the truth")]
    Extra(RecordId),
}
