use rust_ai_course_sensor::{Reading, Split, csv_input, readings_in};
use serde::{Deserialize, Serialize};
use std::{error::Error, fs::File, path::Path};

pub fn load(path: impl AsRef<Path>) -> Result<Vec<Reading>, Box<dyn Error>> {
    csv_input::read(File::open(path)?)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standardizer {
    mean: [f64; 2],
    scale: [f64; 2],
}

impl Standardizer {
    pub fn fit(rows: &[Reading]) -> Result<Self, Box<dyn Error>> {
        let train: Vec<_> = readings_in(rows, Split::Train)
            .map(Reading::features)
            .collect();
        if train.is_empty() {
            return Err("cannot fit scaling without training rows".into());
        }
        let count = train.len() as f64;
        let mean = std::array::from_fn(|col| train.iter().map(|row| row[col]).sum::<f64>() / count);
        let scale = std::array::from_fn(|col| {
            let variance = train
                .iter()
                .map(|row| (row[col] - mean[col]).powi(2))
                .sum::<f64>()
                / count;
            if variance == 0. { 1. } else { variance.sqrt() }
        });
        let fitted = Self { mean, scale };
        fitted.validate()?;
        Ok(fitted)
    }

    pub(crate) fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.mean.iter().all(|value| value.is_finite())
            && self
                .scale
                .iter()
                .all(|value| value.is_finite() && *value > 0.)
        {
            Ok(())
        } else {
            Err("invalid feature scaling statistics".into())
        }
    }

    pub fn transform(&self, raw: [f64; 2]) -> Result<[f32; 2], Box<dyn Error>> {
        let normalized =
            std::array::from_fn(|col| ((raw[col] - self.mean[col]) / self.scale[col]) as f32);
        if normalized.iter().all(|value| value.is_finite()) {
            Ok(normalized)
        } else {
            Err("expected two finite measurements in the model's numeric range".into())
        }
    }
}
