use std::collections::BTreeMap;

use api_common::Record;
use api_common::RecordId;
use er_core::Date;
use er_core::Normalizer;

fn record(fields: &[(&str, &str)]) -> Record {
    Record {
        id: RecordId(0),
        source: "test".to_string(),
        fields: fields
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn date(year: u32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).unwrap()
}

#[test]
fn iso_dates_have_one_reading() {
    assert_eq!(Date::readings("1984-03-12"), vec![date(1984, 3, 12)]);
}

#[test]
fn slashed_dates_keep_both_valid_readings() {
    assert_eq!(
        Date::readings("03/12/1984"),
        vec![date(1984, 3, 12), date(1984, 12, 3)]
    );
    assert_eq!(Date::readings("03/25/1984"), vec![date(1984, 3, 25)]);
    assert_eq!(Date::readings("05/05/1984"), vec![date(1984, 5, 5)]);
}

#[test]
fn ocr_damaged_dates_still_parse() {
    assert_eq!(Date::readings("10/L9/1965"), vec![date(1965, 10, 19)]);
    assert_eq!(Date::readings("1O/19/1965"), vec![date(1965, 10, 19)]);
}

#[test]
fn invalid_dates_have_no_reading() {
    assert!(Date::readings("1984-02-30").is_empty());
    assert!(Date::readings("unknown").is_empty());
}

#[test]
fn names_are_lowercased_and_ocr_repaired() {
    let normalized = Normalizer::new().normalize(&record(&[
        ("first_name", "MARY-ANN"),
        ("last_name", "8ROWN"),
    ]));

    assert_eq!(normalized.first_name.as_deref(), Some("maryann"));
    assert_eq!(normalized.last_name.as_deref(), Some("brown"));
}

#[test]
fn nicknames_add_formal_forms() {
    let normalized = Normalizer::new().normalize(&record(&[("first_name", "Pat")]));

    assert_eq!(
        normalized.first_name_forms,
        vec!["pat", "patricia", "patrick"]
    );
}

#[test]
fn phones_keep_only_digits() {
    let normalizer = Normalizer::new();
    let phone = |value| normalizer.normalize(&record(&[("phone", value)])).phone;

    assert_eq!(phone("(512) 555-0101").as_deref(), Some("5125550101"));
    assert_eq!(phone("1-512-555-0101").as_deref(), Some("5125550101"));
    assert_eq!(phone("555"), None);
}

#[test]
fn streets_expand_abbreviations() {
    let normalized = Normalizer::new().normalize(&record(&[("street", "42 OAK ST #3")]));

    assert_eq!(normalized.street.as_deref(), Some("42 oak street unit 3"));
}
