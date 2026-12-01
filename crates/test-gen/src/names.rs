use std::collections::BTreeMap;
use std::collections::HashMap;

use rand::Rng;

use crate::sex::Sex;
use crate::weighted::Weighted;
use crate::weighted::lines;

const RARE: &str = "*";
const CLIPPED_BEFORE: u32 = 1980;

type Table = (Vec<&'static str>, Vec<f64>);

pub(crate) struct Names {
    first: BTreeMap<(Sex, u32), Weighted<&'static str>>,
    rare: BTreeMap<(Sex, u32), Weighted<&'static str>>,
    last: Weighted<&'static str>,
    rare_last: Vec<&'static str>,
    middle: BTreeMap<Sex, Weighted<&'static str>>,
    nicknames: HashMap<&'static str, Vec<&'static str>>,
}

impl Names {
    pub(crate) fn load(clipped_name_rate: f64) -> Self {
        let mut first = decade_tables(include_str!("../data/first_names.txt"));
        formalize(&mut first, clipped_name_rate);
        let first = weighted(first);
        let rare = weighted(decade_tables(include_str!("../data/rare_first_names.txt")));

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
            first,
            rare,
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
        match *nearest(&self.first, sex, birth_year).sample(rng) {
            RARE => nearest(&self.rare, sex, birth_year).sample(rng),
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

fn decade_tables(text: &'static str) -> BTreeMap<(Sex, u32), Table> {
    let mut tables: BTreeMap<(Sex, u32), Table> = BTreeMap::new();
    for line in lines(text) {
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
        let (names, weights) = tables.entry((sex, decade)).or_default();
        names.push(name);
        weights.push(weight);
    }

    tables
}

fn formalize(tables: &mut BTreeMap<(Sex, u32), Table>, rate: f64) {
    for line in lines(include_str!("../data/clipped_names.txt")) {
        let mut parts = line.split_whitespace();
        let (Some(sex), Some(clipped), Some(formal)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let Some(sex) = Sex::from_code(sex) else {
            continue;
        };
        for (_, (names, weights)) in tables.range_mut((sex, 0)..(sex, CLIPPED_BEFORE)) {
            let Some(at) = names.iter().position(|name| *name == clipped) else {
                continue;
            };
            let moved = weights[at] * rate;
            weights[at] -= moved;
            match names.iter().position(|name| *name == formal) {
                Some(to) => weights[to] += moved,
                None => {
                    names.push(formal);
                    weights.push(moved);
                }
            }
        }
    }
}

fn weighted(tables: BTreeMap<(Sex, u32), Table>) -> BTreeMap<(Sex, u32), Weighted<&'static str>> {
    tables
        .into_iter()
        .map(|(key, (names, weights))| (key, Weighted::new(names, weights)))
        .collect()
}

fn nearest<T>(tables: &BTreeMap<(Sex, u32), T>, sex: Sex, birth_year: u32) -> &T {
    let decade = birth_year / 10 * 10;
    tables
        .range((sex, 0)..=(sex, decade))
        .next_back()
        .or_else(|| tables.range((sex, decade)..=(sex, u32::MAX)).next())
        .map(|(_, table)| table)
        .expect("name tables cover both sexes")
}
