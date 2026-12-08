//! Validated sensor records and library-level evaluation for the course.

use std::fmt;

#[cfg(feature = "csv")]
pub mod csv_input;

pub const FEATURES: [&str; 2] = ["temp_c", "vibration_mm_s"];

pub fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Split {
    Train,
    Validation,
    Test,
}

#[derive(Debug)]
pub struct Reading {
    sensor: String,
    split: Split,
    features: [f64; 2],
    target: f64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DataError {
    EmptySensor,
    NonFiniteReading,
    EmptySplit(Split),
}

impl fmt::Display for DataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySensor => write!(formatter, "sensor ID must not be blank"),
            Self::NonFiniteReading => write!(formatter, "reading must contain only finite numbers"),
            Self::EmptySplit(split) => write!(formatter, "{split:?} split has no readings"),
        }
    }
}

impl std::error::Error for DataError {}

impl Reading {
    pub fn new(
        sensor: String,
        split: Split,
        features: [f64; 2],
        target: f64,
    ) -> Result<Self, DataError> {
        if sensor.trim().is_empty() {
            return Err(DataError::EmptySensor);
        }
        if !features.iter().all(|value| value.is_finite()) || !target.is_finite() {
            return Err(DataError::NonFiniteReading);
        }
        Ok(Self {
            sensor,
            split,
            features,
            target,
        })
    }

    pub fn sensor(&self) -> &str {
        &self.sensor
    }

    pub fn features(&self) -> [f64; 2] {
        self.features
    }

    pub fn target(&self) -> f64 {
        self.target
    }
}

pub fn readings_in(rows: &[Reading], split: Split) -> impl Iterator<Item = &Reading> {
    rows.iter().filter(move |row| row.split == split)
}

pub trait Predictor {
    fn predict(&self, features: [f64; 2]) -> f64;
}

pub struct MeanModel(f64);

impl MeanModel {
    pub fn fit(rows: &[Reading]) -> Result<Self, DataError> {
        average_in(rows, Split::Train, Reading::target).map(Self)
    }
}

impl Predictor for MeanModel {
    fn predict(&self, _features: [f64; 2]) -> f64 {
        self.0
    }
}

pub fn mse(model: &impl Predictor, rows: &[Reading], split: Split) -> Result<f64, DataError> {
    average_in(rows, split, |row| {
        (model.predict(row.features()) - row.target()).powi(2)
    })
}

fn average_in(
    rows: &[Reading],
    split: Split,
    value: impl Fn(&Reading) -> f64,
) -> Result<f64, DataError> {
    let (sum, count) =
        readings_in(rows, split).fold((0., 0), |(sum, count), row| (sum + value(row), count + 1));
    if count == 0 {
        return Err(DataError::EmptySplit(split));
    }
    Ok(sum / count as f64)
}
