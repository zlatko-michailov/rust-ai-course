use sensor_ai::scoring::confusion;
use std::error::Error;

fn report(name: &str, positives: usize, negatives: usize) -> Result<(), Box<dyn Error>> {
    let tp = positives * 80 / 100;
    let fp = negatives * 5 / 100;
    let groups = [
        (true, 0.9, tp),
        (true, 0.2, positives - tp),
        (false, 0.9, fp),
        (false, 0.2, negatives - fp),
    ];
    let mut labels = Vec::new();
    let mut scores = Vec::new();
    for (label, score, count) in groups {
        labels.extend(std::iter::repeat_n(label, count));
        scores.extend(std::iter::repeat_n(score, count));
    }
    let counts = confusion(&scores, &labels, 0.5)?;
    let no_alerts = confusion(&vec![0.; scores.len()], &labels, 0.5)?;
    let percents =
        |ratio: Option<f64>| format!("{:.1}%", ratio.expect("nonzero group count") * 100.);
    println!("{name}: {counts:?}");
    println!(
        "  precision {}, recall {}, accuracy {}, always-negative accuracy {}",
        percents(counts.precision()),
        percents(counts.recall()),
        percents(counts.accuracy()),
        percents(no_alerts.accuracy()),
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    report("50% positives", 5_000, 5_000)?;
    report(" 1% positives", 100, 9_900)?;
    Ok(())
}
