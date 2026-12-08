use rust_ai_course_sensor::{Reading, Split};
use sensor_ai::{
    data::Standardizer,
    portable::{Artifact, Head},
    scoring::{choose_threshold, confusion},
};

#[test]
fn scaling_ignores_holdouts_and_handles_constant_feature() {
    let rows = [
        Reading::new("a".into(), Split::Train, [19., 3.], 2.).unwrap(),
        Reading::new("b".into(), Split::Train, [21., 3.], 4.).unwrap(),
        Reading::new("c".into(), Split::Validation, [100., 12.], 8.).unwrap(),
    ];
    let scaling = Standardizer::fit(&rows).unwrap();
    assert_eq!(scaling.transform([20., 3.]).unwrap(), [0., 0.]);
    assert_eq!(scaling.transform([21., 4.]).unwrap(), [1., 1.]);
    assert!(scaling.transform([f64::NAN, 4.]).is_err());
}

#[test]
fn policy_enforces_recall_before_minimizing_false_alerts() {
    let scores = [0.98, 0.75, 0.70, 0.40, 0.60, 0.55];
    let labels = [true, true, true, true, false, false];
    let (threshold, counts) = choose_threshold(&scores, &labels).unwrap();
    assert_eq!(threshold, 0.65);
    assert_eq!(counts.recall(), Some(0.75));
    assert_eq!(counts.fp, 0);
    assert!(choose_threshold(&[0.6], &[false]).is_err());
    assert!(confusion(&scores, &labels[..5], 0.5).is_err());
}

#[test]
fn artifact_round_trip_preserves_predictions_and_rejects_bad_contracts() {
    let rows = [
        Reading::new("a".into(), Split::Train, [19., 3.], 0.).unwrap(),
        Reading::new("b".into(), Split::Train, [21., 3.], 1.).unwrap(),
    ];
    let scaling = Standardizer::fit(&rows).unwrap();
    let head = Head::Linear {
        weights: [2., 0.],
        bias: 0.,
    };
    let artifact = Artifact::new(scaling, 0.7, head).unwrap();
    let mut json = serde_json::to_value(&artifact).unwrap();
    let encoded = serde_json::to_vec(&json).unwrap();
    let restored = Artifact::from_reader(encoded.as_slice()).unwrap();
    for (raw, expected) in [([21., 3.], true), ([20., 3.], false)] {
        let prediction = restored.predict(raw).unwrap();
        assert_eq!(prediction, artifact.predict(raw).unwrap());
        assert_eq!(prediction.1, expected);
    }

    json["version"] = 99.into();
    assert!(Artifact::from_reader(serde_json::to_vec(&json).unwrap().as_slice()).is_err());
    json["version"] = 1.into();
    json["features"] = serde_json::json!(["vibration_mm_s", "temp_c"]);
    assert!(Artifact::from_reader(serde_json::to_vec(&json).unwrap().as_slice()).is_err());
}

#[cfg(feature = "training")]
#[test]
fn relu_improves_validation_and_exports_equivalent_scores() {
    use rust_ai_course_sensor::readings_in;
    use sensor_ai::training::{Architecture, Comparison, Partition};

    let rows = rust_ai_course_sensor::csv_input::read(
        include_bytes!("../../../data/alerts.csv").as_slice(),
    )
    .unwrap();
    let scaling = Standardizer::fit(&rows).unwrap();
    let train = Partition::new(&rows, Split::Train, &scaling).unwrap();
    let validation = Partition::new(&rows, Split::Validation, &scaling).unwrap();
    let fits = Comparison::fit(&train, &validation).unwrap();
    let (architecture, fitted) = fits.selected();
    assert_eq!(architecture, Architecture::Relu);
    assert!(fits.relu_loss < 0.5 * fits.linear_loss);

    let scores = fitted.scores(&validation).unwrap();
    let (threshold, _) = choose_threshold(&scores, &validation.labels().unwrap()).unwrap();
    let artifact = Artifact::new(scaling, threshold, fitted.export().unwrap()).unwrap();
    for (row, score) in readings_in(&rows, Split::Validation).zip(scores) {
        let (exported, alert) = artifact.predict(row.features()).unwrap();
        assert!((exported - score).abs() < 1e-5);
        assert_eq!(alert, score >= threshold);
    }
}
