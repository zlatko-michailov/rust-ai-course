use rust_ai_course_sensor::{MeanModel, Split, mse};
use sensor_ai::{
    data::{Standardizer, load},
    training::{Partition, regression_mse, train_regression},
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: train_regression <data.csv>")?;
    let rows = load(path)?;
    let scaling = Standardizer::fit(&rows)?;
    let train = Partition::new(&rows, Split::Train, &scaling)?;
    let validation = Partition::new(&rows, Split::Validation, &scaling)?;
    let model = train_regression(&train, 100, 5, 0.03)?;
    let baseline = MeanModel::fit(&rows)?;
    println!("train model MSE: {:.4}", regression_mse(&model, &train)?);
    println!(
        "validation model MSE: {:.4}",
        regression_mse(&model, &validation)?
    );
    println!(
        "validation baseline MSE: {:.4}",
        mse(&baseline, &rows, Split::Validation)?
    );
    Ok(())
}
