use std::collections::BTreeMap;

use api_common::Record;
use api_common::RecordId;
use errata_core::Date;
use errata_core::Errata;
use errata_core::NormalizedRecord;
use errata_core::Value;

const CONFIG: &str = include_str!("../../../configs/resolve/default.toml");

fn normalize(fields: &[(&str, &str)]) -> (Errata, NormalizedRecord) {
    let errata = Errata::from_toml(CONFIG).unwrap();
    let record = Record {
        id: RecordId(0),
        source: "test".to_string(),
        fields: fields
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect::<BTreeMap<_, _>>(),
    };
    let normalized = errata.normalize(&[record]).remove(0);

    (errata, normalized)
}

fn text(fields: &[(&str, &str)], field: &str) -> Option<String> {
    let (errata, record) = normalize(fields);

    record
        .text(errata.schema().index(field).unwrap())
        .map(str::to_string)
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
    let fields = [("first_name", "MARY-ANN"), ("last_name", "8ROWN")];

    assert_eq!(text(&fields, "first_name").as_deref(), Some("maryann"));
    assert_eq!(text(&fields, "last_name").as_deref(), Some("brown"));
}

#[test]
fn nicknames_add_formal_forms() {
    let (errata, record) = normalize(&[("first_name", "Pat")]);
    let first = errata.schema().index("first_name").unwrap();

    assert_eq!(
        record.value(first),
        Some(&Value::Name {
            name: "pat".into(),
            forms: vec!["pat".into(), "patricia".into(), "patrick".into()],
        })
    );
}

#[test]
fn phones_keep_only_digits() {
    let phone = |value| text(&[("phone", value)], "phone");

    assert_eq!(phone("(512) 555-0101").as_deref(), Some("5125550101"));
    assert_eq!(phone("1-512-555-0101").as_deref(), Some("5125550101"));
    assert_eq!(phone("555"), None);
}

#[test]
fn streets_expand_abbreviations() {
    assert_eq!(
        text(&[("street", "42 OAK ST #3")], "street").as_deref(),
        Some("42 oak street unit 3")
    );
}

#[test]
fn unknown_columns_are_ignored() {
    let (errata, record) = normalize(&[("favorite_color", "blue")]);

    assert_eq!(record.values.len(), errata.schema().len());
    assert!(record.values.iter().all(Option::is_none));
}

#[test]
fn categories_repair_ocr_digits_inside_words() {
    assert_eq!(text(&[("suffix", "5R")], "suffix").as_deref(), Some("sr"));
    assert_eq!(
        text(&[("city", "C1eveland")], "city").as_deref(),
        Some("cleveland")
    );
}
