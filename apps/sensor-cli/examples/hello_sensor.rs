fn main() {
    let readings = [19.0_f64, 20.0, 21.0];
    let total: f64 = readings.iter().sum();
    let mean = total / readings.len() as f64;
    println!("{} readings, mean {mean:.1}", readings.len());
}
