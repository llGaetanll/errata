use std::collections::BTreeMap;

use api_common::Record;
use api_common::RecordId;
use api_common::Resolver;
use er_core::Comparison;
use er_core::Er;
use er_core::ErConfig;
use er_core::Field;
use er_core::IdentityRule;
use er_core::Normalizer;

const CONFIG: &str = include_str!("../../../configs/resolve/default.toml");

fn record(id: u64, fields: &[(&str, &str)]) -> Record {
    Record {
        id: RecordId(id),
        source: "test".to_string(),
        fields: fields
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn level(field: Field, a: &[(&str, &str)], b: &[(&str, &str)]) -> Option<&'static str> {
    let normalizer = Normalizer::new();
    let comparison = Comparison::new(
        &normalizer.normalize(&record(0, a)),
        &normalizer.normalize(&record(1, b)),
    );

    comparison.levels[field.index()].map(|level| field.levels()[usize::from(level)])
}

#[test]
fn nicknames_compare_as_exact_first_names() {
    assert_eq!(
        level(
            Field::FirstName,
            &[("first_name", "Bob")],
            &[("first_name", "ROBERT")]
        ),
        Some("exact")
    );
    assert_eq!(
        level(
            Field::FirstName,
            &[("first_name", "R")],
            &[("first_name", "Robert")]
        ),
        Some("initial")
    );
}

#[test]
fn swapped_names_compare_as_exact() {
    let a = [("first_name", "Smith"), ("last_name", "John")];
    let b = [("first_name", "John"), ("last_name", "Smith")];

    assert_eq!(level(Field::FirstName, &a, &b), Some("exact"));
    assert_eq!(level(Field::LastName, &a, &b), Some("exact"));
}

#[test]
fn near_dates_compare_as_close() {
    let dob = |value| [("dob", value)];

    assert_eq!(
        level(Field::Dob, &dob("1984-03-12"), &dob("12/03/1984")),
        Some("exact")
    );
    assert_eq!(
        level(Field::Dob, &dob("1984-03-12"), &dob("1984-03-13")),
        Some("close")
    );
    assert_eq!(
        level(Field::Dob, &dob("1984-03-12"), &dob("1984-03-21")),
        Some("close")
    );
    assert_eq!(
        level(Field::Dob, &dob("1984-03-12"), &dob("1984-07-30")),
        Some("same_year")
    );
    assert_eq!(
        level(Field::Dob, &dob("1984-03-12"), &dob("1961-07-30")),
        Some("different")
    );
}

#[test]
fn missing_values_have_no_level() {
    assert_eq!(level(Field::Phone, &[("phone", "5125550101")], &[]), None);
}

#[test]
fn twins_and_juniors_are_distinct() {
    let config = ErConfig::parse(CONFIG).unwrap();
    let rule = IdentityRule::new(&config.identity).unwrap();
    let normalizer = Normalizer::new();
    let normalize = |fields: &[(&str, &str)]| normalizer.normalize(&record(0, fields));

    let twin = normalize(&[
        ("first_name", "Anna"),
        ("last_name", "Lee"),
        ("dob", "2001-05-01"),
    ]);
    let sister = normalize(&[
        ("first_name", "Emma"),
        ("last_name", "Lee"),
        ("dob", "2001-05-01"),
    ]);
    assert!(rule.conflicts(&twin, &sister));

    let senior = normalize(&[
        ("first_name", "John"),
        ("last_name", "Day"),
        ("dob", "1960-02-02"),
    ]);
    let junior = normalize(&[
        ("first_name", "John"),
        ("last_name", "Day"),
        ("dob", "1988-09-14"),
    ]);
    assert!(rule.conflicts(&senior, &junior));

    let same = normalize(&[
        ("first_name", "Jon"),
        ("last_name", "Day"),
        ("dob", "1960-02-02"),
    ]);
    assert!(!rule.conflicts(&senior, &same));
}

#[test]
fn resolves_one_person_across_sources_without_their_household() {
    let records = [
        record(
            0,
            &[
                ("first_name", "Robert"),
                ("last_name", "Smith"),
                ("dob", "1984-03-12"),
                ("phone", "512-555-0101"),
                ("street", "42 Oak St"),
                ("zip", "78701"),
            ],
        ),
        record(
            1,
            &[
                ("first_name", "BOB"),
                ("last_name", "SMITH"),
                ("dob", "12/03/1984"),
                ("street", "42 OAK STREET"),
                ("zip", "78701"),
            ],
        ),
        record(
            2,
            &[
                ("first_name", "Rob"),
                ("last_name", "Smith"),
                ("phone", "(512) 555-0101"),
                ("email", "rsmith84@gmail.com"),
            ],
        ),
        record(
            3,
            &[
                ("first_name", "Robert"),
                ("last_name", "Smtih"),
                ("email", "rsmith84@gmail.com"),
            ],
        ),
        record(
            4,
            &[
                ("first_name", "Linda"),
                ("last_name", "Smith"),
                ("dob", "1985-06-30"),
                ("phone", "512-555-0101"),
                ("street", "42 Oak St"),
                ("zip", "78701"),
            ],
        ),
        record(
            5,
            &[
                ("first_name", "Mary"),
                ("last_name", "Smith"),
                ("dob", "1984-03-12"),
                ("street", "42 Oak St"),
                ("zip", "78701"),
            ],
        ),
    ];
    let er = Er::from_toml(CONFIG).unwrap();
    let partition = er.resolve(&records).partition;
    let entity = |id| partition.entity_of(RecordId(id)).unwrap();

    assert_eq!(entity(1), entity(0));
    assert_eq!(entity(2), entity(0));
    assert_eq!(entity(3), entity(0));
    assert_ne!(entity(4), entity(0));
    assert_ne!(entity(5), entity(0));
    assert_ne!(entity(4), entity(5));
}

#[test]
fn resolution_is_deterministic() {
    let records: Vec<Record> = (0..50)
        .map(|id| {
            record(
                id,
                &[
                    ("first_name", ["Ann", "Bo", "Cy"][id as usize % 3]),
                    ("last_name", "Lee"),
                    ("dob", "2000-01-01"),
                ],
            )
        })
        .collect();
    let er = Er::from_toml(CONFIG).unwrap();

    assert_eq!(er.resolve(&records), er.resolve(&records));
}
