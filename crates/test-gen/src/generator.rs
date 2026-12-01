use std::collections::BTreeMap;

use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::RecordId;
use rand::Rng;
use rand::SeedableRng;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;

use crate::Dataset;
use crate::GenConfig;
use crate::name_table::NameTable;
use crate::person::Person;
use crate::typo::typo;

const EMAIL_DOMAINS: [(&str, f64); 6] = [
    ("gmail.com", 40.0),
    ("yahoo.com", 15.0),
    ("outlook.com", 15.0),
    ("hotmail.com", 10.0),
    ("icloud.com", 10.0),
    ("aol.com", 5.0),
];

pub struct Generator {
    config: GenConfig,
    rng: ChaCha8Rng,
    first_names: NameTable,
    last_names: NameTable,
    domains: WeightedIndex<f64>,
}

impl Generator {
    pub fn new(config: GenConfig, seed: u64) -> Self {
        Self {
            config,
            rng: ChaCha8Rng::seed_from_u64(seed),
            first_names: NameTable::ranked(include_str!("../data/first_names.txt")),
            last_names: NameTable::ranked(include_str!("../data/last_names.txt")),
            domains: WeightedIndex::new(EMAIL_DOMAINS.map(|(_, weight)| weight))
                .expect("domain weights are positive"),
        }
    }

    pub fn generate(&mut self, size: usize) -> Dataset {
        let mut observations = Vec::with_capacity(size);
        let mut person_id = 0;
        while observations.len() < size {
            let person = self.person();
            let count = self.record_count().min(size - observations.len());
            for _ in 0..count {
                let (source, fields) = self.observe(&person);
                observations.push((person_id, source, fields));
            }
            person_id += 1;
        }
        observations.shuffle(&mut self.rng);

        let mut records = Vec::with_capacity(size);
        let mut truth = Partition::default();
        for (index, (person_id, source, fields)) in observations.into_iter().enumerate() {
            let id = RecordId(index as u64);
            truth.assign(id, EntityId(person_id));
            records.push(Record { id, source, fields });
        }

        Dataset { records, truth }
    }

    fn person(&mut self) -> Person {
        let first_name = self.first_names.sample(&mut self.rng);
        let last_name = self.last_names.sample(&mut self.rng);
        let year = self.rng.random_range(1940..=2008);
        let month = self.rng.random_range(1..=12);
        let day = self.rng.random_range(1..=days_in_month(year, month));
        let phone = format!(
            "{}{}{:04}",
            self.rng.random_range(201..=989),
            self.rng.random_range(200..=999),
            self.rng.random_range(0..=9999)
        );
        let email = self.email(first_name, last_name);

        Person {
            first_name,
            last_name,
            dob: format!("{year:04}-{month:02}-{day:02}"),
            phone,
            email,
        }
    }

    fn email(&mut self, first_name: &str, last_name: &str) -> String {
        let first = first_name.to_lowercase();
        let last = last_name.to_lowercase();
        let initial = first.chars().next().unwrap_or('x');
        let mut local = match self.rng.random_range(0..3) {
            0 => format!("{first}.{last}"),
            1 => format!("{initial}{last}"),
            _ => format!("{first}{last}"),
        };
        if self.rng.random_bool(0.4) {
            local.push_str(&self.rng.random_range(1..100).to_string());
        }
        let domain = EMAIL_DOMAINS[self.domains.sample(&mut self.rng)].0;

        format!("{local}@{domain}")
    }

    fn record_count(&mut self) -> usize {
        let another = 1.0 - 1.0 / self.config.mean_records_per_person;
        let mut count = 1;
        while self.rng.random_bool(another) {
            count += 1;
        }

        count
    }

    fn observe(&mut self, person: &Person) -> (String, BTreeMap<String, String>) {
        let source =
            self.config.sources[self.rng.random_range(0..self.config.sources.len())].clone();
        let values = [
            ("first_name", person.first_name.to_string()),
            ("last_name", person.last_name.to_string()),
            ("dob", person.dob.clone()),
            ("phone", person.phone.clone()),
            ("email", person.email.clone()),
        ];

        let mut fields = BTreeMap::new();
        for (name, value) in values {
            if self.rng.random_bool(self.config.missing_rate) {
                continue;
            }
            let value = if self.rng.random_bool(self.config.typo_rate) {
                typo(&value, &mut self.rng)
            } else {
                value
            };
            fields.insert(name.to_string(), value);
        }

        (source, fields)
    }
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
