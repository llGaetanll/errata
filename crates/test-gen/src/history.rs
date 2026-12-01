pub(crate) struct History<T> {
    entries: Vec<(u32, T)>,
}

impl<T> History<T> {
    pub(crate) fn new(initial: T) -> Self {
        Self {
            entries: vec![(0, initial)],
        }
    }

    pub(crate) fn change(&mut self, year: u32, value: T) {
        self.entries.push((year, value));
    }

    pub(crate) fn at(&self, year: u32) -> &T {
        let (_, value) = self
            .entries
            .iter()
            .rev()
            .find(|(from, _)| *from <= year)
            .unwrap_or(&self.entries[0]);

        value
    }

    pub(crate) fn since(&self, year: u32) -> u32 {
        self.entries
            .iter()
            .rev()
            .map(|(from, _)| *from)
            .find(|from| *from <= year)
            .unwrap_or(0)
    }

    pub(crate) fn first(&self) -> &T {
        &self.entries[0].1
    }

    pub(crate) fn latest(&self) -> &T {
        let (_, value) = self.entries.last().unwrap_or(&self.entries[0]);

        value
    }
}
