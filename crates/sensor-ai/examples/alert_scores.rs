use sensor_ai::scoring::{confusion, sigmoid};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let scores = [2., 0.8, 0.4, -1.].map(sigmoid);
    let labels = [true, false, true, false];
    let counts = confusion(&scores, &labels, 0.5)?;
    println!(
        "scores={scores:?}; {counts:?}; precision={:?}; recall={:?}",
        counts.precision(),
        counts.recall()
    );
    Ok(())
}
