use sensor_ai::portable::Artifact;
use std::{error::Error, ffi::OsString};

fn number(arg: OsString) -> Result<f64, Box<dyn Error>> {
    Ok(arg
        .into_string()
        .map_err(|_| "measurement must be text")?
        .parse()?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let usage = "usage: predict_alerts <model.json> <temp_c> <vibration_mm_s>";
    let mut args = std::env::args_os().skip(1);
    let model = args.next().ok_or(usage)?;
    let temp = number(args.next().ok_or(usage)?)?;
    let vibration = number(args.next().ok_or(usage)?)?;
    if args.next().is_some() {
        return Err(usage.into());
    }
    let (score, alert) = Artifact::load(model)?.predict([temp, vibration])?;
    println!("score={score:.6} alert={alert}");
    Ok(())
}
