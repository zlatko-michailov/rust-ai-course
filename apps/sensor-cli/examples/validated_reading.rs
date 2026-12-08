use rust_ai_course_sensor::{Reading, Split};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let row = Reading::new("bench-a".into(), Split::Train, [19., 2.], 2.)?;
    println!(
        "{}: {:?}, target={}",
        row.sensor(),
        row.features(),
        row.target()
    );
    let invalid = Reading::new("bench-b".into(), Split::Train, [f64::NAN, 4.], 4.);
    if let Err(error) = invalid {
        println!("rejected: {error}");
    }
    Ok(())
}
