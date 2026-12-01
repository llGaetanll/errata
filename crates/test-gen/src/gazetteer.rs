use std::collections::HashMap;

use rand::Rng;

use crate::address::Address;
use crate::address::STREET_KINDS;
use crate::city::City;
use crate::weighted::Weighted;
use crate::weighted::lines;

const SAME_CITY: f64 = 0.4;
const NEARBY: f64 = 0.5;
const SAME_STATE: f64 = 0.8;
const PEOPLE_PER_ZIP: f64 = 35.0;
const SAME_ZIP: f64 = 0.4;

pub(crate) struct Gazetteer {
    streets: Weighted<&'static str>,
    cities: Weighted<City>,
    by_prefix: HashMap<&'static str, Weighted<City>>,
    by_state: HashMap<&'static str, Weighted<City>>,
}

impl Gazetteer {
    pub(crate) fn load() -> Self {
        let mut next_zip: HashMap<&'static str, u32> = HashMap::new();
        let rows: Vec<(City, f64)> = lines(include_str!("../data/cities.txt"))
            .into_iter()
            .filter_map(|line| {
                let mut parts = line.split(',');
                let name = parts.next()?;
                let state = parts.next()?;
                let zip_prefix = parts.next()?;
                let population: f64 = parts.next()?.parse().ok()?;
                let zip_count = ((population / PEOPLE_PER_ZIP).ceil() as u32).clamp(1, 99);
                let next = next_zip.entry(zip_prefix).or_insert(0);
                let first_zip = *next;
                *next += zip_count;
                let city = City {
                    name,
                    state,
                    zip_prefix,
                    first_zip,
                    zip_count,
                };

                Some((city, population))
            })
            .collect();

        Self {
            streets: Weighted::ranked(lines(include_str!("../data/streets.txt"))),
            cities: table(&rows, |_| true),
            by_prefix: group(&rows, |city| city.zip_prefix),
            by_state: group(&rows, |city| city.state),
        }
    }

    pub(crate) fn address(
        &self,
        near: Option<&Address>,
        unit_rate: f64,
        rng: &mut impl Rng,
    ) -> Address {
        let city = match near.map(|address| address.city) {
            Some(city) if rng.random_bool(SAME_CITY) => city,
            Some(city) if rng.random_bool(NEARBY) => {
                other(&self.by_prefix[city.zip_prefix], city, rng)
                    .or_else(|| other(&self.by_state[city.state], city, rng))
                    .unwrap_or(city)
            }
            Some(city) if rng.random_bool(SAME_STATE) => {
                other(&self.by_state[city.state], city, rng).unwrap_or(city)
            }
            Some(city) => other(&self.cities, city, rng).unwrap_or(city),
            None => *self.cities.sample(rng),
        };
        let unit = rng.random_bool(unit_rate).then(|| rng.random_range(1..=40));

        Address {
            number: rng.random_range(1..=9999),
            street: self.streets.sample(rng),
            kind: rng.random_range(0..STREET_KINDS.len()),
            unit,
            city,
            zip: match near {
                Some(old) if old.city == city && rng.random_bool(SAME_ZIP) => old.zip.clone(),
                _ => zip(city, rng),
            },
        }
    }
}

fn zip(city: City, rng: &mut impl Rng) -> String {
    let offset = city.first_zip + rng.random_range(0..city.zip_count);

    format!("{}{:02}", city.zip_prefix, offset % 99 + 1)
}

fn other(cities: &Weighted<City>, from: City, rng: &mut impl Rng) -> Option<City> {
    (0..20)
        .map(|_| *cities.sample(rng))
        .find(|city| *city != from)
}

fn table(rows: &[(City, f64)], keep: impl Fn(&City) -> bool) -> Weighted<City> {
    let (cities, weights) = rows.iter().filter(|(city, _)| keep(city)).copied().unzip();

    Weighted::new(cities, weights)
}

fn group(
    rows: &[(City, f64)],
    key: impl Fn(&City) -> &'static str,
) -> HashMap<&'static str, Weighted<City>> {
    let mut keys: Vec<&'static str> = rows.iter().map(|(city, _)| key(city)).collect();
    keys.sort_unstable();
    keys.dedup();

    keys.into_iter()
        .map(|value| (value, table(rows, |city| key(city) == value)))
        .collect()
}
