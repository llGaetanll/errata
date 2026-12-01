use std::collections::HashMap;

use rand::Rng;

use crate::ranked::Ranked;
use crate::ranked::lines;
use crate::sex::Sex;

pub(crate) struct Names {
    female: Ranked<&'static str>,
    male: Ranked<&'static str>,
    last: Ranked<&'static str>,
    nicknames: HashMap<&'static str, Vec<&'static str>>,
}

impl Names {
    pub(crate) fn load() -> Self {
        let nicknames = lines(include_str!("../data/nicknames.txt"))
            .into_iter()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                Some((words.next()?, words.collect()))
            })
            .collect();

        Self {
            female: Ranked::new(lines(include_str!("../data/female_names.txt"))),
            male: Ranked::new(lines(include_str!("../data/male_names.txt"))),
            last: Ranked::new(lines(include_str!("../data/last_names.txt"))),
            nicknames,
        }
    }

    pub(crate) fn first(&self, sex: Sex, rng: &mut impl Rng) -> &'static str {
        match sex {
            Sex::Female => self.female.sample(rng),
            Sex::Male => self.male.sample(rng),
        }
    }

    pub(crate) fn last(&self, rng: &mut impl Rng) -> &'static str {
        self.last.sample(rng)
    }

    pub(crate) fn nicknames(&self, name: &str) -> &[&'static str] {
        self.nicknames.get(name).map_or(&[], Vec::as_slice)
    }
}
