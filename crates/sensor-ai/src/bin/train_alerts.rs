use rust_ai_course_sensor::{Reading, Split, readings_in};
use sensor_ai::{
    data::{Standardizer, load},
    portable::Artifact,
    scoring::{choose_threshold, confusion, label},
    training::{Comparison, Partition},
};
use std::{error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let usage = "usage: train_alerts <data.csv> <model.json> [--final-test]";
    let mut args = std::env::args_os().skip(1);
    let input = PathBuf::from(args.next().ok_or(usage)?);
    let output = PathBuf::from(args.next().ok_or(usage)?);
    let final_test = match args.next() {
        None => false,
        Some(flag) if flag == "--final-test" && args.next().is_none() => true,
        _ => return Err(usage.into()),
    };

    let rows = load(input)?;
    let scaling = Standardizer::fit(&rows)?;
    let train = Partition::new(&rows, Split::Train, &scaling)?;
    let validation = Partition::new(&rows, Split::Validation, &scaling)?;
    let fits = Comparison::fit(&train, &validation)?;
    println!(
        "validation log loss: linear={:.4}, ReLU={:.4}",
        fits.linear_loss, fits.relu_loss
    );
    let (architecture, model) = fits.selected();
    let labels = validation.labels()?;
    let scores = model.scores(&validation)?;
    let (threshold, counts) = choose_threshold(&scores, &labels)?;
    println!("selected {architecture:?}, threshold {threshold:.2}; validation {counts:?}");

    let artifact = Artifact::new(scaling, threshold, model.export()?)?;
    artifact.save(&output)?;
    let artifact = Artifact::load(&output)?;
    verify_export(
        &artifact,
        readings_in(&rows, Split::Validation),
        &scores,
        threshold,
    )?;
    println!("saved {}", output.display());

    if final_test {
        let test_labels = readings_in(&rows, Split::Test)
            .map(|row| label(row.target()))
            .collect::<Result<Vec<_>, _>>()?;
        let test_scores = readings_in(&rows, Split::Test)
            .map(|row| artifact.predict(row.features()).map(|(score, _)| score))
            .collect::<Result<Vec<_>, _>>()?;
        let train_labels = train.labels()?;
        let positives = train_labels.iter().filter(|&&class| class).count();
        let majority = if positives > train_labels.len() - positives {
            1.
        } else {
            0.
        };
        let baseline = confusion(&vec![majority; test_labels.len()], &test_labels, 0.5)?;
        let measured = confusion(&test_scores, &test_labels, threshold)?;
        println!("frozen test: majority={baseline:?}; model={measured:?}");
    }
    Ok(())
}

fn verify_export<'a>(
    artifact: &Artifact,
    validation: impl Iterator<Item = &'a Reading>,
    scores: &[f32],
    threshold: f32,
) -> Result<(), Box<dyn Error>> {
    let validation: Vec<_> = validation.collect();
    if validation.len() != scores.len() {
        return Err("validation scores and rows do not match".into());
    }
    for (row, &expected) in validation.into_iter().zip(scores) {
        let (actual, class) = artifact.predict(row.features())?;
        if (expected - actual).abs() > 1e-5 || class != (expected >= threshold) {
            return Err(format!("exported prediction disagrees for {}", row.sensor()).into());
        }
    }
    Ok(())
}
