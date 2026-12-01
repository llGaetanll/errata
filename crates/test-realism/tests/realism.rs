use std::collections::BTreeMap;

use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::RecordId;
use test_realism::Distribution;
use test_realism::Profile;
use test_realism::Score;
use test_realism::canonical;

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

#[test]
fn canonical_values_ignore_format() {
    assert_eq!(
        canonical("street", "42 Oak Street Apt 3").as_deref(),
        Some("42 oak st unit 3")
    );
    assert_eq!(
        canonical("street", "42 OAK ST #3").as_deref(),
        Some("42 oak st unit 3")
    );
    assert_eq!(
        canonical("birth_year", "03/12/1984").as_deref(),
        Some("1984")
    );
    assert_eq!(canonical("birth_year", "1984").as_deref(), Some("1984"));
    assert_eq!(
        canonical("phone", "1 (512) 555-0101").as_deref(),
        Some("5125550101")
    );
    assert_eq!(canonical("last_name", "O'Brien").as_deref(), Some("obrien"));
    assert_eq!(canonical("first_name", "  "), None);
}

#[test]
fn distance_is_total_variation() {
    let mut a = Distribution::default();
    a.add("x", 3.0);
    a.add("y", 1.0);
    let mut b = Distribution::default();
    b.add("x", 1.0);
    b.add("y", 1.0);
    let mut c = Distribution::default();
    c.add("z", 5.0);

    assert_eq!(a.distance(&a), 0.0);
    assert!((a.distance(&b) - 0.25).abs() < 1e-12);
    assert_eq!(a.distance(&c), 1.0);
}

#[test]
fn identical_data_is_perfectly_realistic() {
    let records = vec![
        record(
            0,
            &[
                ("first_name", "Ann"),
                ("last_name", "Lee"),
                ("dob", "1980-01-02"),
                ("street", "1 Oak St"),
                ("zip", "27701"),
            ],
        ),
        record(
            1,
            &[
                ("first_name", "ANN"),
                ("last_name", "LEE"),
                ("birth_year", "1980"),
                ("street", "9 Elm St"),
                ("zip", "27703"),
            ],
        ),
        record(
            2,
            &[
                ("first_name", "Bo"),
                ("last_name", "Lee"),
                ("dob", "2010-05-06"),
                ("street", "1 Oak St"),
                ("zip", "27701"),
            ],
        ),
    ];
    let truth: Partition = [(0, 0), (1, 0), (2, 1)]
        .into_iter()
        .map(|(record, entity)| (RecordId(record), EntityId(entity)))
        .collect();
    let profile = Profile::compute(&records, &truth, None);

    assert_eq!(Score::compare(&profile, &profile).realism, 1.0);
    assert_eq!(profile.stats["agreement/first_name"].share("exact"), 1.0);
    assert_eq!(profile.stats["agreement/street"].share("different"), 1.0);
    assert_eq!(profile.stats["residents_per_address"].share("2"), 0.5);
}
