use rust_ai_course_sensor::{
    DataError, MeanModel, Predictor, Reading, Split, mean, mse, readings_in,
};

#[test]
fn empty_slice_has_no_mean() {
    assert_eq!(mean(&[]), None);
    assert_eq!(mean(&[19., 20., 21.]), Some(20.));
}

#[test]
fn bad_measurement_is_rejected_at_construction() {
    assert_eq!(
        Reading::new("sensor".into(), Split::Train, [f64::INFINITY, 0.], 1.).unwrap_err(),
        DataError::NonFiniteReading
    );
}

#[test]
fn baseline_ignores_holdout_targets_and_reports_missing_splits() {
    let rows = [
        Reading::new("train-a".into(), Split::Train, [10., 2.], 2.).unwrap(),
        Reading::new("train-b".into(), Split::Train, [20., 3.], 4.).unwrap(),
        Reading::new("valid-a".into(), Split::Validation, [30., 4.], 9.).unwrap(),
    ];
    let model = MeanModel::fit(&rows).unwrap();
    assert_eq!(model.predict([42., 5.]), 3.);
    assert_eq!(mse(&model, &rows, Split::Validation), Ok(36.));
    assert_eq!(
        mse(&model, &rows, Split::Test),
        Err(DataError::EmptySplit(Split::Test))
    );
    assert_eq!(
        readings_in(&rows, Split::Train)
            .map(Reading::sensor)
            .collect::<Vec<_>>(),
        ["train-a", "train-b"]
    );
}

#[cfg(feature = "csv")]
#[test]
fn csv_handles_quoted_ids_and_rejects_bad_schema_or_rows() {
    use rust_ai_course_sensor::csv_input::read;

    let good = b"split,sensor,temp_c,vibration_mm_s,target\ntrain,\"lab, A\",19,2,4\n";
    assert_eq!(read(&good[..]).unwrap()[0].sensor(), "lab, A");
    let swapped = b"split,sensor,vibration_mm_s,temp_c,target\ntrain,a,2,19,4\n";
    assert!(
        read(&swapped[..])
            .unwrap_err()
            .to_string()
            .contains("columns")
    );
    let bad_value = b"split,sensor,temp_c,vibration_mm_s,target\ntrain,a,x,2,4\n";
    assert!(
        read(&bad_value[..])
            .unwrap_err()
            .to_string()
            .contains("record 1")
    );
    let too_short = b"split,sensor,temp_c,vibration_mm_s,target\ntrain,a,19,2\n";
    assert!(read(&too_short[..]).is_err());
}
