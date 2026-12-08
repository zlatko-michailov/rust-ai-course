use rust_ai_course_sensor::{MeanModel, Predictor, Reading, Split, mse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rows = [
        Reading::new("bench-a".into(), Split::Train, [19., 2.], 2.)?,
        Reading::new("bench-b".into(), Split::Train, [21., 4.], 4.)?,
        Reading::new("bench-c".into(), Split::Validation, [20., 3.], 5.)?,
    ];
    let baseline = MeanModel::fit(&rows)?;
    println!("baseline prediction: {:.1}", baseline.predict([20., 3.]));
    println!(
        "validation MSE: {:.1}",
        mse(&baseline, &rows, Split::Validation)?
    );
    Ok(())
}
