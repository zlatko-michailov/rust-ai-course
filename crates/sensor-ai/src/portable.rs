use crate::{data::Standardizer, scoring::sigmoid};
use rust_ai_course_sensor::FEATURES;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs::File,
    io::{BufReader, Write},
    path::Path,
};

const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "architecture", rename_all = "snake_case", deny_unknown_fields)]
pub enum Head {
    Linear {
        weights: [f32; 2],
        bias: f32,
    },
    Relu {
        hidden: Vec<HiddenUnit>,
        output_weights: Vec<f32>,
        output_bias: f32,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiddenUnit {
    pub weights: [f32; 2],
    pub bias: f32,
}

impl Head {
    fn validate(&self) -> Result<(), Box<dyn Error>> {
        let valid = match self {
            Self::Linear { weights, bias } => finite(weights) && bias.is_finite(),
            Self::Relu {
                hidden,
                output_weights,
                output_bias,
            } => {
                !hidden.is_empty()
                    && hidden.len() == output_weights.len()
                    && hidden
                        .iter()
                        .all(|unit| finite(&unit.weights) && unit.bias.is_finite())
                    && finite(output_weights)
                    && output_bias.is_finite()
            }
        };
        if valid {
            Ok(())
        } else {
            Err("invalid model weights or shapes".into())
        }
    }

    fn logit(&self, [x, y]: [f32; 2]) -> f32 {
        match self {
            Self::Linear {
                weights: [wx, wy],
                bias,
            } => wx * x + wy * y + bias,
            Self::Relu {
                hidden,
                output_weights,
                output_bias,
            } => hidden
                .iter()
                .zip(output_weights)
                .fold(*output_bias, |total, (unit, weight)| {
                    let activation = unit.weights[0] * x + unit.weights[1] * y + unit.bias;
                    total + weight * activation.max(0.)
                }),
        }
    }
}

fn finite(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite())
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    version: u32,
    features: [String; 2],
    scaling: Standardizer,
    threshold: f32,
    head: Head,
}

impl Artifact {
    pub fn new(scaling: Standardizer, threshold: f32, head: Head) -> Result<Self, Box<dyn Error>> {
        let artifact = Self {
            version: SCHEMA_VERSION,
            features: FEATURES.map(str::to_owned),
            scaling,
            threshold,
            head,
        };
        artifact.validate()?;
        Ok(artifact)
    }

    fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.version != SCHEMA_VERSION {
            return Err(format!("unsupported artifact version {}", self.version).into());
        }
        if self.features != FEATURES {
            return Err("unexpected artifact feature order".into());
        }
        if !(0. ..=1.).contains(&self.threshold) {
            return Err("invalid artifact threshold".into());
        }
        self.scaling.validate()?;
        self.head.validate()
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), Box<dyn Error>> {
        let mut file = File::create(path)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        writeln!(file)?;
        Ok(())
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        Self::from_reader(BufReader::new(File::open(path)?))
    }

    pub fn from_reader(reader: impl std::io::Read) -> Result<Self, Box<dyn Error>> {
        let artifact: Self = serde_json::from_reader(reader)?;
        artifact.validate()?;
        Ok(artifact)
    }

    pub fn predict(&self, raw: [f64; 2]) -> Result<(f32, bool), Box<dyn Error>> {
        let logit = self.head.logit(self.scaling.transform(raw)?);
        if !logit.is_finite() {
            return Err("non-finite model output".into());
        }
        let score = sigmoid(logit);
        Ok((score, score >= self.threshold))
    }
}
