use std::collections::BTreeMap;

use api_common::Record;
use api_common::RecordId;
use errata_core::Errata;

const CONFIG: &str = include_str!("../../../configs/resolve/products.toml");

fn record(id: u64, title: &str) -> Record {
    Record {
        id: RecordId(id),
        source: "test".to_string(),
        fields: BTreeMap::from([("title".to_string(), title.to_string())]),
    }
}

fn level(a: &str, b: &str) -> &'static str {
    let errata = Errata::from_toml(CONFIG).unwrap();
    let schema = errata.schema();
    let field = schema.index("title").unwrap();
    let records = errata.normalize(&[record(0, a), record(1, b)]);
    let level = schema.level(field, &records[0], &records[1]).unwrap();

    schema.kind(field).levels()[usize::from(level)]
}

#[test]
fn reordered_titles_compare_as_exact() {
    assert_eq!(
        level("Apple MacBook Pro 14", "macbook pro, APPLE 14"),
        "exact"
    );
}

#[test]
fn titles_sharing_most_words_compare_as_similar() {
    assert_eq!(
        level(
            "Seagate Backup Plus Slim 2TB",
            "Seagate Backup Plus Slim 2TB silber"
        ),
        "similar"
    );
}

#[test]
fn unrelated_titles_compare_as_different() {
    assert_eq!(
        level("Shimano PD-RS500 Pedals", "Jabra Evolve 30 II headset"),
        "different"
    );
}
