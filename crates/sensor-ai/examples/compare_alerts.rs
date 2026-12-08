use rust_ai_course_sensor::Split;
use sensor_ai::{
    data::{Standardizer, load},
    training::{Comparison, Partition},
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: compare_alerts <data.csv>")?;
    let rows = load(path)?;
    let scaling = Standardizer::fit(&rows)?;
    let train = Partition::new(&rows, Split::Train, &scaling)?;
    let validation = Partition::new(&rows, Split::Validation, &scaling)?;
    let fits = Comparison::fit(&train, &validation)?;
    println!(
        "validation log loss: linear={:.4}, ReLU={:.4}",
        fits.linear_loss, fits.relu_loss
    );
    Ok(())
}
