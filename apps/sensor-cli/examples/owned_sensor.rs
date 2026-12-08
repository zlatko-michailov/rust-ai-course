fn show(id: &str, mean: f64) {
    println!("{id}: mean {mean:.1}");
}

fn main() {
    let id = String::from("bench-a");
    let mut readings = vec![19.0, 20.0];
    readings.push(21.0);
    if let Some(value) = rust_ai_course_sensor::mean(&readings) {
        show(&id, value);
    }
    let archived_ids = [id];
    println!("archived {}", archived_ids[0]);
}
