use rust_ai_course_sensor::{Reading, Split, readings_in};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rows = [
        Reading::new("bench-a".into(), Split::Train, [19., 2.], 2.)?,
        Reading::new("bench-b".into(), Split::Validation, [21., 4.], 4.)?,
    ];
    let ids: Vec<&str> = readings_in(&rows, Split::Train)
        .map(Reading::sensor)
        .collect();
    println!("training IDs: {ids:?}; total owned rows: {}", rows.len());
    Ok(())
}
