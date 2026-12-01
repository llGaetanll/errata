pub const MAX_FIELDS: usize = 24;

const MISSING: u8 = u8::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Comparison {
    levels: [u8; MAX_FIELDS],
}

impl Comparison {
    pub fn from_levels(levels: impl IntoIterator<Item = Option<u8>>) -> Self {
        let mut packed = [MISSING; MAX_FIELDS];
        for (slot, level) in packed.iter_mut().zip(levels) {
            *slot = level.unwrap_or(MISSING);
        }

        Self { levels: packed }
    }

    pub fn level(&self, field: usize) -> Option<u8> {
        let level = self.levels[field];

        (level != MISSING).then_some(level)
    }
}
