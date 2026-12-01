use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;

use rand::Rng;

use crate::sex::Sex;
use crate::weighted::Weighted;
use crate::weighted::lines;

const RARE: &str = "*";

type Table = (Vec<&'static str>, Vec<f64>);

pub(crate) struct Names {
    first: BTreeMap<(Sex, u32), Weighted<&'static str>>,
    rare: BTreeMap<Sex, Vec<&'static str>>,
    last: Weighted<&'static str>,
    rare_last: Vec<&'static str>,
    middle: BTreeMap<Sex, Weighted<&'static str>>,
    nicknames: HashMap<&'static str, Vec<&'static str>>,
}

impl Names {
    pub(crate) fn load() -> Self {
        let mut first: BTreeMap<(Sex, u32), Table> = BTreeMap::new();
        for line in lines(include_str!("../data/first_names.txt")) {
            let mut parts = line.split_whitespace();
            let (Some(decade), Some(sex), Some(name), Some(weight)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let (Ok(decade), Some(sex), Ok(weight)) =
                (decade.parse(), Sex::from_code(sex), weight.parse())
            else {
                continue;
            };
            let (names, weights) = first.entry((sex, decade)).or_default();
            names.push(name);
            weights.push(weight);
        }

        let mut rare: BTreeMap<Sex, BTreeSet<&'static str>> = BTreeMap::new();
        for ((sex, _), (names, _)) in &first {
            rare.entry(*sex)
                .or_default()
                .extend(names.iter().filter(|name| **name != RARE));
        }

        let (surnames, counts) = lines(include_str!("../data/surnames.txt"))
            .into_iter()
            .filter_map(|line| {
                let (name, count) = line.split_once(' ')?;
                Some((name, count.parse::<f64>().ok()?))
            })
            .unzip();

        let mut middle: BTreeMap<Sex, Table> = BTreeMap::new();
        for line in lines(include_str!("../data/middle_names.txt")) {
            let mut parts = line.split_whitespace();
            let (Some(sex), Some(name), Some(weight)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let (Some(sex), Ok(weight)) = (Sex::from_code(sex), weight.parse()) else {
                continue;
            };
            let (names, weights) = middle.entry(sex).or_default();
            names.push(name);
            weights.push(weight);
        }

        let nicknames = lines(include_str!("../data/nicknames.txt"))
            .into_iter()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                Some((words.next()?, words.collect()))
            })
            .collect();

        Self {
            first: first
                .into_iter()
                .map(|(key, (names, weights))| (key, Weighted::new(names, weights)))
                .collect(),
            rare: rare
                .into_iter()
                .map(|(sex, names)| (sex, names.into_iter().collect()))
                .collect(),
            last: Weighted::new(surnames, counts),
            rare_last: lines(include_str!("../data/rare_surnames.txt")),
            middle: middle
                .into_iter()
                .map(|(sex, (names, weights))| (sex, Weighted::new(names, weights)))
                .collect(),
            nicknames,
        }
    }

    pub(crate) fn first(&self, sex: Sex, birth_year: u32, rng: &mut impl Rng) -> &'static str {
        let decade = birth_year / 10 * 10;
        let table = self
            .first
            .range((sex, 0)..=(sex, decade))
            .next_back()
            .or_else(|| self.first.range((sex, decade)..=(sex, u32::MAX)).next())
            .map(|(_, table)| table)
            .expect("first name tables cover both sexes");

        match *table.sample(rng) {
            RARE => {
                let pool = &self.rare[&sex];
                pool[rng.random_range(0..pool.len())]
            }
            name => name,
        }
    }

    pub(crate) fn middle(&self, sex: Sex, rng: &mut impl Rng) -> &'static str {
        self.middle[&sex].sample(rng)
    }

    pub(crate) fn last(&self, rng: &mut impl Rng) -> &'static str {
        match *self.last.sample(rng) {
            RARE => self.rare_last[rng.random_range(0..self.rare_last.len())],
            name => name,
        }
    }

    pub(crate) fn nicknames(&self, name: &str) -> &[&'static str] {
        self.nicknames.get(name).map_or(&[], Vec::as_slice)
    }
}
