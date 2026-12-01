use rand::Rng;

use crate::address::Address;
use crate::address::STREET_KINDS;
use crate::city::City;
use crate::weighted::Weighted;
use crate::weighted::lines;

pub(crate) struct Gazetteer {
    streets: Weighted<&'static str>,
    cities: Weighted<City>,
}

impl Gazetteer {
    pub(crate) fn load() -> Self {
        let cities = lines(include_str!("../data/cities.txt"))
            .into_iter()
            .filter_map(|line| {
                let mut parts = line.split(',');
                Some(City {
                    name: parts.next()?,
                    state: parts.next()?,
                    zip_prefix: parts.next()?,
                })
            })
            .collect();

        Self {
            streets: Weighted::ranked(lines(include_str!("../data/streets.txt"))),
            cities: Weighted::ranked(cities),
        }
    }

    pub(crate) fn address(&self, near: Option<City>, rng: &mut impl Rng) -> Address {
        let city = match near {
            Some(city) if rng.random_bool(0.6) => city,
            _ => *self.cities.sample(rng),
        };
        let unit = rng.random_bool(0.25).then(|| rng.random_range(1..=40));

        Address {
            number: rng.random_range(1..=9999),
            street: self.streets.sample(rng),
            kind: rng.random_range(0..STREET_KINDS.len()),
            unit,
            city,
            zip: format!("{}{:02}", city.zip_prefix, rng.random_range(1..=99)),
        }
    }
}
