use std::collections::HashSet;

use test_gen::GenConfig;
use test_gen::Generator;

const PROFILES: [(&str, &str); 4] = [
    ("clean", include_str!("../../../configs/gen/clean.toml")),
    ("noisy", include_str!("../../../configs/gen/noisy.toml")),
    ("mixed", include_str!("../../../configs/gen/mixed.toml")),
    (
        "lookalike",
        include_str!("../../../configs/gen/lookalike.toml"),
    ),
];

fn config(text: &str) -> GenConfig {
    toml::from_str(text).unwrap()
}

#[test]
fn profiles_are_valid() {
    for (name, text) in PROFILES {
        let config: GenConfig =
            toml::from_str(text).unwrap_or_else(|error| panic!("{name}: {error}"));
        config
            .validate()
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

#[test]
fn generates_exactly_the_requested_size() {
    for (_, text) in PROFILES {
        let dataset = Generator::new(config(text), 7).generate(2_345);

        assert_eq!(dataset.records.len(), 2_345);
        assert_eq!(dataset.truth.len(), 2_345);
    }
}

#[test]
fn truth_covers_every_record() {
    let dataset = Generator::new(config(PROFILES[2].1), 7).generate(1_000);
    let ids: HashSet<_> = dataset.records.iter().map(|record| record.id).collect();

    assert_eq!(ids.len(), 1_000);
    assert!(ids.iter().all(|id| dataset.truth.entity_of(*id).is_some()));
}

#[test]
fn same_seed_same_dataset() {
    let first = Generator::new(config(PROFILES[1].1), 42).generate(500);
    let second = Generator::new(config(PROFILES[1].1), 42).generate(500);
    let other = Generator::new(config(PROFILES[1].1), 43).generate(500);

    assert_eq!(first.records, second.records);
    assert_eq!(first.truth, second.truth);
    assert_ne!(first.records, other.records);
}

#[test]
fn record_ids_do_not_reveal_entities() {
    let dataset = Generator::new(config(PROFILES[0].1), 7).generate(1_000);
    let adjacent_matches = dataset
        .records
        .windows(2)
        .filter(|pair| dataset.truth.entity_of(pair[0].id) == dataset.truth.entity_of(pair[1].id))
        .count();

    assert!(
        adjacent_matches < 20,
        "{adjacent_matches} adjacent records share an entity"
    );
}

#[test]
fn rejects_invalid_rates() {
    let text = PROFILES[0].1.replace("twin_rate = 0.02", "twin_rate = 1.5");

    assert!(config(&text).validate().is_err());
}

#[test]
fn registry_shares_the_mixed_population() {
    let registry: GenConfig =
        toml::from_str(include_str!("../../../configs/gen/registry.toml")).unwrap();
    let mixed: GenConfig = toml::from_str(PROFILES[2].1).unwrap();

    assert_eq!(
        format!("{:?}", registry.population),
        format!("{:?}", mixed.population)
    );
    assert_eq!(registry.start_year, mixed.start_year);
    assert_eq!(registry.end_year, mixed.end_year);
}
