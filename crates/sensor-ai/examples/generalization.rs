use rust_ai_course_sensor::{MeanModel, Predictor, Reading, Split, mse, readings_in};
use sensor_ai::data::load;
use std::error::Error;

struct Memorizer<'a> {
    examples: Vec<&'a Reading>,
    fallback: MeanModel,
}

impl Predictor for Memorizer<'_> {
    fn predict(&self, features: [f64; 2]) -> f64 {
        self.examples
            .iter()
            .find(|row| row.features() == features)
            .map_or_else(|| self.fallback.predict(features), |row| row.target())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: generalization <data.csv>")?;
    let rows = load(path)?;
    let mean = MeanModel::fit(&rows)?;
    let memory = Memorizer {
        examples: readings_in(&rows, Split::Train).collect(),
        fallback: MeanModel::fit(&rows)?,
    };
    for split in [Split::Train, Split::Validation] {
        println!(
            "{split:?} MSE: mean={:.4}, memorizer={:.4}",
            mse(&mean, &rows, split)?,
            mse(&memory, &rows, split)?
        );
    }
    Ok(())
}
