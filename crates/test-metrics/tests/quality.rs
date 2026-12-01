use api_common::EntityId;
use api_common::Partition;
use api_common::RecordId;
use test_metrics::MetricsError;
use test_metrics::Quality;

fn partition(entities: &[u64]) -> Partition {
    entities
        .iter()
        .enumerate()
        .map(|(record, entity)| (RecordId(record as u64), EntityId(*entity)))
        .collect()
}

fn truth() -> Partition {
    partition(&[0, 0, 0, 1, 1, 2])
}

#[test]
fn perfect_prediction_scores_one() {
    let quality = Quality::measure(&partition(&[7, 7, 7, 3, 3, 9]), &truth()).unwrap();

    assert_eq!(quality.f1, 1.0);
    assert_eq!(quality.b3_f1, 1.0);
    assert_eq!(quality.predicted_entities, 3);
}

#[test]
fn singletons_have_full_precision_and_no_recall() {
    let quality = Quality::measure(&partition(&[0, 1, 2, 3, 4, 5]), &truth()).unwrap();

    assert_eq!(quality.precision, 1.0);
    assert_eq!(quality.recall, 0.0);
    assert_eq!(quality.f1, 0.0);
    assert_eq!(quality.b3_precision, 1.0);
}

#[test]
fn one_entity_has_full_recall() {
    let quality = Quality::measure(&partition(&[0; 6]), &truth()).unwrap();

    assert_eq!(quality.recall, 1.0);
    assert_eq!(quality.precision, 4.0 / 15.0);
    assert_eq!(quality.b3_recall, 1.0);
}

#[test]
fn split_entity_loses_recall() {
    let quality = Quality::measure(&partition(&[0, 0, 5, 1, 1, 2]), &truth()).unwrap();

    assert_eq!(quality.precision, 1.0);
    assert_eq!(quality.recall, 0.5);
}

#[test]
fn missing_record_is_an_error() {
    let result = Quality::measure(&partition(&[0, 0, 0, 1, 1]), &truth());

    assert!(matches!(result, Err(MetricsError::Missing(RecordId(5)))));
}

#[test]
fn extra_record_is_an_error() {
    let result = Quality::measure(&partition(&[0, 0, 0, 1, 1, 2, 2]), &truth());

    assert!(matches!(result, Err(MetricsError::Extra(RecordId(6)))));
}
