use crate::Partition;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolution {
    pub partition: Partition,
    pub candidate_pairs: Option<u64>,
}

impl From<Partition> for Resolution {
    fn from(partition: Partition) -> Self {
        Self {
            partition,
            candidate_pairs: None,
        }
    }
}
