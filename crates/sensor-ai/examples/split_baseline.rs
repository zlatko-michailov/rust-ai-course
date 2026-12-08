use rust_ai_course_sensor::{MeanModel, Split, mse, readings_in};
use sensor_ai::data::{Standardizer, load};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: split_baseline <data.csv>")?;
    let rows = load(path)?;
    let scaling = Standardizer::fit(&rows)?;
    let baseline = MeanModel::fit(&rows)?;
    for split in [Split::Train, Split::Validation] {
        let count = readings_in(&rows, split).count();
        println!(
            "{split:?}: {count} rows, baseline MSE {:.4}",
            mse(&baseline, &rows, split)?
        );
    }
    println!("scaled [20, 3]: {:?}", scaling.transform([20., 3.])?);
    Ok(())
}
