use rust_ai_course_sensor::mean;

fn main() {
    let readings = [19.0, 20.0, 21.0];
    match mean(&readings) {
        Some(value) => println!("{} readings, mean {value:.1}", readings.len()),
        None => println!("no readings"),
    }
}
