use rust_ai_course_sensor::Split;
use sensor_ai::{
    data::{Standardizer, load},
    scoring::{THRESHOLDS, choose_threshold, confusion},
    training::{Comparison, Partition},
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: choose_threshold <data.csv>")?;
    let rows = load(path)?;
    let scaling = Standardizer::fit(&rows)?;
    let train = Partition::new(&rows, Split::Train, &scaling)?;
    let validation = Partition::new(&rows, Split::Validation, &scaling)?;
    let fits = Comparison::fit(&train, &validation)?;
    let (_, selected) = fits.selected();
    let scores = selected.scores(&validation)?;
    let labels = validation.labels()?;
    for threshold in THRESHOLDS {
        let counts = confusion(&scores, &labels, threshold)?;
        println!(
            "{threshold:.2} {counts:?} precision={:?} recall={:?}",
            counts.precision(),
            counts.recall()
        );
    }
    let (threshold, _) = choose_threshold(&scores, &labels)?;
    println!("selected validation threshold: {threshold:.2}");
    Ok(())
}
