use rust_ai_course_sensor::{MeanModel, Split, csv_input, mse};
use std::{error::Error, fs::File};

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: read_csv <data.csv>")?;
    let rows = csv_input::read(File::open(path)?)?;
    let model = MeanModel::fit(&rows)?;
    println!(
        "{} rows, validation MSE {:.4}",
        rows.len(),
        mse(&model, &rows, Split::Validation)?
    );
    Ok(())
}
