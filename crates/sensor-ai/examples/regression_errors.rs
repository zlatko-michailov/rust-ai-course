use rust_ai_course_sensor::{Reading, Split, readings_in};
use sensor_ai::{
    data::{Standardizer, load},
    training::{Partition, regression_predictions, train_regression},
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: regression_errors <data.csv>")?;
    let rows = load(path)?;
    let scaling = Standardizer::fit(&rows)?;
    let train = Partition::new(&rows, Split::Train, &scaling)?;
    let validation = Partition::new(&rows, Split::Validation, &scaling)?;
    let model = train_regression(&train, 100, 5, 0.03)?;
    let predictions = regression_predictions(&model, &validation)?;
    let validation_rows: Vec<&Reading> = readings_in(&rows, Split::Validation).collect();
    if validation_rows.len() != predictions.len() {
        return Err("validation predictions and rows do not match".into());
    }

    let mut total_abs = 0.;
    let mut total_squared = 0.;
    println!("sensor  actual  predicted  error (prediction - actual)");
    for (row, predicted) in validation_rows.iter().zip(predictions) {
        let error = f64::from(predicted) - row.target();
        println!(
            "{:6}  {:6.2}  {predicted:9.2}  {error:+.3}",
            row.sensor(),
            row.target(),
        );
        total_abs += error.abs();
        total_squared += error.powi(2);
    }

    let count = validation_rows.len() as f64;
    println!(
        "validation MAE={:.4}, MSE={:.4}",
        total_abs / count,
        total_squared / count
    );
    Ok(())
}
