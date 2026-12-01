use std::collections::BTreeMap;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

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
use crate::Field;
use crate::GenConfig;
use crate::NoiseConfig;
use crate::address::Address;
use crate::date::Date;
use crate::date::days_in_month;
use crate::gazetteer::Gazetteer;
use crate::history::History;
use crate::household::Household;
use crate::names::Names;
use crate::noise::corrupt;
use crate::noise::initial;
use crate::noise::mistyped_digit;
use crate::noise::typo;
use crate::person::Person;
use crate::sex::Sex;

const EMAIL_DOMAINS: [(&str, f64); 6] = [
    ("gmail.com", 40.0),
    ("yahoo.com", 15.0),
    ("outlook.com", 15.0),
    ("hotmail.com", 10.0),
    ("icloud.com", 10.0),
    ("aol.com", 5.0),
];

const SUFFIXES: [(&str, f64); 5] = [
    ("Jr", 64.0),
    ("III", 14.0),
    ("Sr", 12.0),
    ("II", 8.0),
    ("IV", 2.0),
];

pub struct Generator {
    config: GenConfig,
    rng: ChaCha8Rng,
    names: Names,
    gazetteer: Gazetteer,
    sources: WeightedIndex<f64>,
    domains: WeightedIndex<f64>,
    suffixes: WeightedIndex<f64>,
}

impl Generator {
    pub fn new(config: GenConfig, seed: u64) -> Self {
        let sources = WeightedIndex::new(config.sources.iter().map(|source| source.weight))
            .expect("source weights are validated");

        Self {
            names: Names::load(config.population.clipped_name_rate),
            config,
            rng: ChaCha8Rng::seed_from_u64(seed),
            gazetteer: Gazetteer::load(),
            sources,
            domains: WeightedIndex::new(EMAIL_DOMAINS.map(|(_, weight)| weight))
                .expect("domain weights are positive"),
            suffixes: WeightedIndex::new(SUFFIXES.map(|(_, weight)| weight))
                .expect("suffix weights are positive"),
        }
    }

    pub fn generate(&mut self, size: usize) -> Dataset {
        let mut observations = Vec::with_capacity(size);
        let mut person_id = 0;
        'households: while observations.len() < size {
            let household = self.household();
            for person in &household.members {
                let count = self.record_count().min(size - observations.len());
                for index in 0..count {
                    if let Some((source, fields)) = self.observe(person, &household, index) {
                        observations.push((person_id, source, fields));
                    }
                }
                person_id += 1;
                if observations.len() == size {
                    break 'households;
                }
            }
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

    fn household(&mut self) -> Household {
        let population = self.config.population;
        let end = self.config.end_year;
        let surname = self.names.last(&mut self.rng);
        let partnered = self.rng.random_bool(population.partner_rate);
        let head_sex = if partnered {
            self.sex()
        } else if self.rng.random_bool(population.single_head_female_rate) {
            Sex::Female
        } else {
            Sex::Male
        };
        let head_year = self.rng.random_range(end - MAX_AGE..=end - 22);
        let mut head = self.person(head_sex, head_year, surname);

        let mut members = Vec::new();
        if partnered {
            let sex = if self.rng.random_bool(0.9) {
                head_sex.opposite()
            } else {
                head_sex
            };
            let year = self
                .rng
                .random_range(head_year - 6..=head_year + 6)
                .min(end - 18);
            let birth_surname = self.names.last(&mut self.rng);
            let mut partner = self.person(sex, year, birth_surname);
            if birth_surname != surname && self.rng.random_bool(population.shared_surname_rate) {
                let married = self.rng.random_range((year + 20).min(end)..=end);
                let married_surname = if sex == Sex::Female
                    && self.rng.random_bool(population.compound_surname_rate)
                {
                    let separator = if self.rng.random_bool(0.55) { '-' } else { ' ' };
                    if self.rng.random_bool(0.65) {
                        format!("{birth_surname}{separator}{surname}")
                    } else {
                        format!("{surname}{separator}{birth_surname}")
                    }
                } else {
                    surname.to_string()
                };
                partner.surnames.change(married, married_surname);
            }
            members.push(partner);
        } else if self.rng.random_bool(population.roommate_rate) {
            loop {
                let sex = self.sex();
                let year = self
                    .rng
                    .random_range(head_year - 8..=head_year + 8)
                    .min(end - 18);
                let surname = self.names.last(&mut self.rng);
                members.push(self.person(sex, year, surname));
                if !self.rng.random_bool(population.extra_roommate_rate) {
                    break;
                }
            }
        }

        let children = self.poisson(population.children_mean);
        let earliest = head_year + 20;
        let latest = (head_year + 45).min(end);
        let other_parent = self.names.last(&mut self.rng);
        for index in 0..children {
            if earliest > latest {
                break;
            }
            let junior =
                index == 0 && head_sex == Sex::Male && self.rng.random_bool(population.junior_rate);
            let sex = if junior { Sex::Male } else { self.sex() };
            let year = self.rng.random_range(earliest..=latest);
            let surname = if !junior && self.rng.random_bool(population.other_parent_rate) {
                other_parent
            } else {
                surname
            };
            let mut child = self.person(sex, year, surname);
            if junior {
                child.first_name = head.first_name;
                child.middle_name = head.middle_name.clone();
                child.suffix = Some("Jr");
                child.email = child.email.map(|_| self.email(head.first_name, surname));
                if self.rng.random_bool(0.5) {
                    head.suffix = Some("Sr");
                }
            }
            if self.rng.random_bool(population.twin_rate) {
                let twin_sex = self.sex();
                let mut twin = self.person(twin_sex, year, surname);
                twin.dob = child.dob;
                members.push(twin);
            }
            members.push(child);
        }
        members.insert(0, head);

        let mut addresses = History::new(self.gazetteer.address(
            None,
            population.unit_rate,
            population.directional_rate,
            &mut self.rng,
        ));
        let mut landlines = History::new(self.phone());
        for year in self.config.start_year..=end {
            let move_rate = match addresses.latest().unit {
                Some(_) => population.unit_move_rate,
                None => population.move_rate,
            };
            if self.rng.random_bool(move_rate) {
                let address = self.gazetteer.address(
                    Some(addresses.latest()),
                    population.unit_rate,
                    population.directional_rate,
                    &mut self.rng,
                );
                let phone = self.phone();
                if address.city != addresses.latest().city {
                    landlines.change(year, phone);
                }
                addresses.change(year, address);
            } else if addresses.latest().unit.is_none()
                && self.rng.random_bool(population.street_move_rate)
            {
                let address = self
                    .gazetteer
                    .down_the_street(addresses.latest(), &mut self.rng);
                addresses.change(year, address);
                self.phone();
            }
        }

        Household {
            addresses,
            landlines,
            members,
        }
    }

    fn person(&mut self, sex: Sex, year: u32, surname: &'static str) -> Person {
        let population = self.config.population;
        let first_name = self.names.first(sex, year, &mut self.rng);
        let middle_name = self
            .rng
            .random_bool(population.middle_name_rate)
            .then(|| self.middle(sex, year))
            .filter(|middle| *middle != first_name)
            .map(|middle| {
                let weight = match sex {
                    Sex::Female => 1.0,
                    Sex::Male => 0.2,
                } + f64::from(year.saturating_sub(DOUBLE_MIDDLE_FROM)) / 15.0;
                if !self
                    .rng
                    .random_bool((population.double_middle_rate * weight).min(1.0))
                {
                    return middle.to_string();
                }
                let second = self.middle(sex, year);
                if second == middle {
                    return middle.to_string();
                }

                format!("{middle} {second}")
            });
        let month = self.rng.random_range(1..=12);
        let day = self.rng.random_range(1..=days_in_month(year, month));

        let mut phones = History::new(self.phone());
        for change in self.config.start_year.max(year)..=self.config.end_year {
            if self.rng.random_bool(population.phone_change_rate) {
                let phone = self.phone();
                phones.change(change, phone);
            }
        }
        let email = (self.config.end_year - year >= 13).then(|| self.email(first_name, surname));
        let start = self.config.start_year;
        let survived = year >= start || self.rng.random_bool(survival(start - year));
        let death = if survived {
            (start.max(year)..=self.config.end_year).find(|&now| {
                let hazard = (GOMPERTZ_BASE + GOMPERTZ_SLOPE * f64::from(now - year)).exp();
                self.rng.random_bool(hazard.min(1.0))
            })
        } else {
            Some(start - 1)
        };

        let suffix = (sex == Sex::Male && self.rng.random_bool(population.suffix_rate))
            .then(|| SUFFIXES[self.suffixes.sample(&mut self.rng)].0);

        Person {
            first_name,
            middle_name,
            suffix,
            sex,
            dob: Date { year, month, day },
            death,
            surnames: History::new(surname.to_string()),
            phones,
            email,
            uses_landline: self.rng.random_bool(population.landline_rate),
            seed: self.rng.random(),
        }
    }

    fn middle(&mut self, sex: Sex, year: u32) -> &'static str {
        if self
            .rng
            .random_bool(self.config.population.filler_middle_rate)
        {
            self.names.middle(sex, &mut self.rng)
        } else {
            self.names.first(sex, year, &mut self.rng)
        }
    }

    fn sex(&mut self) -> Sex {
        if self.rng.random_bool(0.5) {
            Sex::Female
        } else {
            Sex::Male
        }
    }

    fn phone(&mut self) -> String {
        format!(
            "{}{}{:04}",
            self.rng.random_range(201..=989),
            self.rng.random_range(200..=999),
            self.rng.random_range(0..=9999)
        )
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

    fn geometric(&mut self, mean: f64) -> usize {
        let another = mean / (1.0 + mean);
        let mut count = 0;
        while self.rng.random_bool(another) {
            count += 1;
        }

        count
    }

    fn poisson(&mut self, mean: f64) -> usize {
        let limit = (-mean).exp();
        let mut product = self.rng.random::<f64>();
        let mut count = 0;
        while product > limit {
            product *= self.rng.random::<f64>();
            count += 1;
        }

        count
    }

    fn record_count(&mut self) -> usize {
        1 + self.geometric(self.config.mean_records_per_person - 1.0)
    }

    fn observe(
        &mut self,
        person: &Person,
        household: &Household,
        index: usize,
    ) -> Option<(String, BTreeMap<String, String>)> {
        let source_index = self.sources.sample(&mut self.rng);
        let source = &self.config.sources[source_index];
        let [from, to] = source.years;
        let alive_until = person.death.map_or(to, |death| death.saturating_sub(1));
        if alive_until < from
            && !(source.snapshots && persists(person, source_index, LINGERING, source.lingering))
        {
            return None;
        }
        let adult = person.dob.year + source.min_age;
        let deceased = source.snapshots
            && alive_until < to
            && alive_until >= from.max(adult)
            && persists(person, source_index, DECEASED, source.deceased_removed);
        let died_between = alive_until < to && alive_until >= from && adult <= from;
        let year = if source.snapshots && adult <= to {
            match index {
                0 if died_between => from,
                1 if died_between && deceased => to,
                1 if died_between => return None,
                0 if alive_until == to || deceased => to,
                1 if adult <= from => from,
                2.. if adult <= from && self.rng.random_bool(source.duplicate) => from,
                _ => return None,
            }
        } else if adult <= alive_until {
            self.rng.random_range(from.max(adult)..=alive_until)
        } else if source.min_age == 0 {
            person.dob.year
        } else {
            return None;
        };
        let noise = &source.noise;
        let address = household.addresses.at(year);
        let moved_away = source.snapshots
            && address.city.state != household.addresses.at(from).city.state
            && persists(person, source_index, MOVED_AWAY, source.moved_away);
        let removed = year == to
            && year > from
            && (deceased || moved_away || persists(person, source_index, REMOVED, source.removed));

        let typo_key = person.seed
            ^ ((source_index as u64) << 32)
            ^ TYPO
            ^ if year == to
                && year > from
                && persists(person, source_index, REKEYED, source.rekeyed)
            {
                REKEYED
            } else {
                0
            };

        let registered = source.snapshots.then(|| {
            let mut rng =
                ChaCha8Rng::seed_from_u64(person.seed ^ ((source_index as u64) << 32) ^ REREGISTER);
            let updated = (self.config.start_year..=year)
                .filter(|_| rng.random_bool(source.reregister))
                .last()
                .unwrap_or(0);
            household.addresses.since(year).max(updated)
        });

        let mut fields = BTreeMap::new();
        for &field in &source.fields {
            if removed && field.is_contact() {
                if field == Field::Street {
                    fields.insert(field.name().to_string(), REMOVED_STREET.to_string());
                }
                continue;
            }
            let missing = match registered {
                Some(registered) if field == Field::Phone => ChaCha8Rng::seed_from_u64(
                    person.seed
                        ^ ((source_index as u64) << 32)
                        ^ REGISTERED
                        ^ u64::from(registered),
                )
                .random_bool(source.missing_rate(field)),
                Some(_) if source.recent_missing.contains_key(&field) => {
                    self.rng.random_bool(source.missing_rate(field));
                    let enrolled = household.addresses.since(year).max(adult);
                    let rate = if enrolled > from {
                        source.recent_missing[&field]
                    } else {
                        source.missing_rate(field)
                    };
                    ChaCha8Rng::seed_from_u64(
                        person.seed
                            ^ ((source_index as u64) << 32)
                            ^ RECENT_MISSING
                            ^ u64::from(enrolled),
                    )
                    .random_bool(rate)
                }
                _ => self.rng.random_bool(source.missing_rate(field)),
            };
            if missing || withholds(person, source_index, field, source.withheld_rate(field)) {
                if let Some(code) = source.unknown.get(&field) {
                    fields.insert(field.name().to_string(), code.clone());
                }
                continue;
            }
            let value = match field {
                Field::FirstName => {
                    let nicknames = self.names.nicknames(person.first_name);
                    let initialed = persists(
                        person,
                        source_index,
                        FIRST_INITIAL,
                        (source.first_initial * legacy_gradient(person.dob.year)).min(1.0),
                    ) && !(source.snapshots
                        && year == to
                        && year > from
                        && persists(
                            person,
                            source_index,
                            INITIAL_COMPLETED,
                            source.initial_completed,
                        ));
                    let drawn = if !nicknames.is_empty() && self.rng.random_bool(noise.nickname) {
                        nicknames[self.rng.random_range(0..nicknames.len())].to_string()
                    } else if self.rng.random_bool(noise.first_initial()) {
                        initial(person.first_name)
                    } else {
                        person.first_name.to_string()
                    };
                    if initialed {
                        initial(person.first_name)
                    } else {
                        drawn
                    }
                }
                Field::MiddleName => {
                    let birth_surname = person.surnames.first();
                    let surname = person.surnames.at(year);
                    if surname != birth_surname
                        && !surname.split(['-', ' ']).any(|part| part == birth_surname)
                        && persists(
                            person,
                            source_index,
                            MAIDEN_MIDDLE ^ registered.map_or(0, u64::from),
                            source.maiden_middle,
                        )
                    {
                        match &person.middle_name {
                            Some(middle)
                                if persists(
                                    person,
                                    source_index,
                                    MAIDEN_APPENDED,
                                    source.maiden_appended,
                                ) =>
                            {
                                format!("{middle} {birth_surname}")
                            }
                            _ => birth_surname.to_string(),
                        }
                    } else {
                        let Some(middle) = &person.middle_name else {
                            continue;
                        };
                        let legacy = persists(
                            person,
                            source_index,
                            LEGACY_INITIAL,
                            (source.legacy_initial * legacy_shape(person.dob.year)).min(1.0),
                        ) && !(source.snapshots
                            && year == to
                            && year > from
                            && persists(
                                person,
                                source_index,
                                INITIAL_COMPLETED,
                                source.initial_completed,
                            ));
                        if self.rng.random_bool(noise.initial)
                            || legacy
                            || persists(person, source_index, MIDDLE_INITIAL, source.middle_initial)
                        {
                            initial(middle)
                        } else {
                            middle.to_string()
                        }
                    }
                }
                Field::LastName => person.surnames.at(year).to_string(),
                Field::Suffix => {
                    let Some(suffix) = person.suffix else {
                        continue;
                    };
                    suffix.to_string()
                }
                Field::Sex => person.sex.code().to_string(),
                Field::Dob => {
                    let mut rng = ChaCha8Rng::seed_from_u64(typo_key ^ field as u64);
                    let year_only = persists(
                        person,
                        source_index,
                        YEAR_ONLY,
                        (source.year_only * legacy_gradient(person.dob.year)).min(1.0),
                    );
                    let dob = if year_only {
                        Date {
                            month: 1,
                            day: 1,
                            ..person.dob
                        }
                    } else {
                        person.dob
                    };
                    let dob = if source.snapshots && rng.random_bool(noise.typo) {
                        dob.mistyped(source.year_misread, &mut rng)
                    } else {
                        dob
                    };
                    let undated_living = source.snapshots
                        && alive_until == to
                        && (year < to
                            || persists(person, source_index, UNDATED_KEPT, source.undated_kept))
                        && persists(
                            person,
                            source_index,
                            UNDATED_LIVING,
                            (source.undated_living * legacy_gradient(person.dob.year).powi(2))
                                .min(1.0),
                        );
                    let dob = if undated_living
                        || year < to
                            && alive_until < to
                            && !deceased
                            && persists(person, source_index, UNDATED, source.undated)
                    {
                        UNDATED_DOB
                    } else {
                        dob
                    };
                    let dob = if source.aged_snapshots && year < to {
                        dob.aged(year + 1)
                    } else {
                        dob
                    };
                    let date = if self.rng.random_bool(noise.day_month_swap) {
                        dob.day_month_swapped()
                    } else {
                        dob
                    };
                    date.format(source.date_format)
                }
                Field::Phone => {
                    let year = registered.unwrap_or(year);
                    let digits = if person.uses_landline {
                        household.landlines.at(year)
                    } else {
                        person.phones.at(year)
                    };
                    source.phone_format.format(digits)
                }
                Field::Email => {
                    let Some(email) = &person.email else {
                        continue;
                    };
                    email.clone()
                }
                Field::Street => {
                    let abbreviate = self.rng.random_bool(source.abbreviate_street);
                    let bare_unit = source.snapshots
                        && year < to
                        && source.bare_unit > 0.0
                        && self.rng.random_bool(source.bare_unit);
                    let directional = !(source.snapshots
                        && year < to
                        && restandardized(address, source_index, source.directional_dropped));
                    address.street_line(abbreviate, bare_unit, directional)
                }
                Field::City => address.city.name.to_string(),
                Field::State => address.city.state.to_string(),
                Field::Zip => address.zip.clone(),
            };
            let value = if source.snapshots {
                let typo_rate = noise.typo;
                let carried = matches!(field, Field::FirstName | Field::LastName);
                let keyed_phone =
                    registered.filter(|_| source.validated_phone && field == Field::Phone);
                let validated = keyed_phone.is_some()
                    || source.validated_address && matches!(field, Field::City | Field::Zip);
                let noise = NoiseConfig {
                    typo: if carried || field == Field::Dob {
                        0.0
                    } else {
                        typo_rate
                    },
                    ..*noise
                };
                let corrupted = corrupt(field, value.clone(), &noise, &mut self.rng);
                let value = if validated { value } else { corrupted };
                let mut rng = ChaCha8Rng::seed_from_u64(typo_key ^ field as u64);
                if let Some(registered) = keyed_phone {
                    let mut rng = ChaCha8Rng::seed_from_u64(
                        person.seed
                            ^ ((source_index as u64) << 32)
                            ^ PHONE_TYPO
                            ^ u64::from(registered),
                    );
                    if rng.random_bool(typo_rate) {
                        mistyped_digit(&value, &mut rng)
                    } else {
                        value
                    }
                } else if carried && rng.random_bool(typo_rate) {
                    typo(&value, &mut rng)
                } else {
                    value
                }
            } else {
                corrupt(field, value, noise, &mut self.rng)
            };
            let value = if source.uppercase {
                value.to_uppercase()
            } else {
                value
            };
            fields.insert(field.name().to_string(), value);
        }

        if self.rng.random_bool(noise.name_swap) {
            let first = fields.remove(Field::FirstName.name());
            let last = fields.remove(Field::LastName.name());
            if let Some(last) = last {
                fields.insert(Field::FirstName.name().to_string(), last);
            }
            if let Some(first) = first {
                fields.insert(Field::LastName.name().to_string(), first);
            }
        }

        Some((source.name.clone(), fields))
    }
}

const MAX_AGE: u32 = 115;
const DOUBLE_MIDDLE_FROM: u32 = 1965;
const GOMPERTZ_BASE: f64 = -10.2;
const GOMPERTZ_SLOPE: f64 = 0.09;
const MIDDLE_INITIAL: u64 = 1 << 48;
const REMOVED: u64 = 1 << 49;
const LINGERING: u64 = 1 << 50;
const TYPO: u64 = 1 << 51;
const MAIDEN_APPENDED: u64 = 1 << 52;
const REREGISTER: u64 = 1 << 53;
const REGISTERED: u64 = 1 << 54;
const DECEASED: u64 = 1 << 55;
const REKEYED: u64 = 1 << 56;
const UNDATED: u64 = 1 << 57;
const LEGACY_INITIAL: u64 = 1 << 58;
const INITIAL_COMPLETED: u64 = 1 << 59;
const FIRST_INITIAL: u64 = 1 << 60;
const MAIDEN_MIDDLE: u64 = 1 << 61;
const MOVED_AWAY: u64 = 1 << 62;
const YEAR_ONLY: u64 = 1 << 63;
const UNDATED_LIVING: u64 = 1 << 47;
const UNDATED_KEPT: u64 = 1 << 46;
const PHONE_TYPO: u64 = 1 << 45;
const RECENT_MISSING: u64 = 1 << 44;
const LEGACY_PIVOT: u32 = 1945;
const LEGACY_HALVING: f64 = 10.0;
const LEGACY_SHAPE: [(u32, f64); 9] = [
    (1915, 1.44),
    (1925, 1.24),
    (1935, 1.0),
    (1945, 0.8),
    (1955, 0.68),
    (1965, 0.6),
    (1975, 0.4),
    (1985, 0.08),
    (1995, 0.0),
];
const UNDATED_DOB: Date = Date {
    year: 1900,
    month: 1,
    day: 1,
};
const REMOVED_STREET: &str = "REMOVED";

fn survival(years: u32) -> f64 {
    let hazard = GOMPERTZ_BASE.exp() * (GOMPERTZ_SLOPE * f64::from(years)).exp_m1()
        / GOMPERTZ_SLOPE.exp_m1();
    (-hazard).exp()
}

fn legacy_shape(birth_year: u32) -> f64 {
    let (first_year, first) = LEGACY_SHAPE[0];
    if birth_year <= first_year {
        return first;
    }
    LEGACY_SHAPE
        .windows(2)
        .find(|pair| birth_year <= pair[1].0)
        .map_or(0.0, |pair| {
            let ((from, low), (to, high)) = (pair[0], pair[1]);
            low + (high - low) * f64::from(birth_year - from) / f64::from(to - from)
        })
}

fn legacy_gradient(birth_year: u32) -> f64 {
    let years = f64::from(LEGACY_PIVOT) - f64::from(birth_year);
    (years / LEGACY_HALVING).exp2()
}

fn withholds(person: &Person, source: usize, field: Field, rate: f64) -> bool {
    persists(person, source, field as u64, rate)
}

fn restandardized(address: &Address, source: usize, rate: f64) -> bool {
    if rate == 0.0 || address.directional.is_none() {
        return false;
    }
    let mut hasher = DefaultHasher::new();
    (address.number, address.street, &address.zip, source).hash(&mut hasher);

    ChaCha8Rng::seed_from_u64(hasher.finish()).random_bool(rate)
}

fn persists(person: &Person, source: usize, trait_key: u64, rate: f64) -> bool {
    if rate == 0.0 {
        return false;
    }
    let key = person.seed ^ ((source as u64) << 32) ^ trait_key;

    ChaCha8Rng::seed_from_u64(key).random_bool(rate)
}
