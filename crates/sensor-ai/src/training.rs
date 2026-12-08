use crate::{
    data::Standardizer,
    portable::{Head, HiddenUnit},
    scoring::{label, sigmoid},
};
use candle_core::{Device, Tensor, Var};
use candle_nn::{Linear, Module, Optimizer, SGD, loss};
use rust_ai_course_sensor::{DataError, Reading, Split, readings_in};
use std::error::Error;

pub struct Partition {
    inputs: Tensor,
    targets: Vec<f64>,
}

impl Partition {
    pub fn new(
        rows: &[Reading],
        split: Split,
        scaling: &Standardizer,
    ) -> Result<Self, Box<dyn Error>> {
        let mut features = Vec::new();
        let mut targets = Vec::new();
        for row in readings_in(rows, split) {
            features.extend(scaling.transform(row.features())?);
            targets.push(row.target());
        }
        if targets.is_empty() {
            return Err(DataError::EmptySplit(split).into());
        }
        let inputs = Tensor::from_vec(features, (targets.len(), 2), &Device::Cpu)?;
        Ok(Self { inputs, targets })
    }

    fn regression_targets(&self) -> Result<Tensor, Box<dyn Error>> {
        let targets: Vec<_> = self.targets.iter().map(|&y| y as f32).collect();
        if !targets.iter().all(|value| value.is_finite()) {
            return Err("target is outside the f32 range".into());
        }
        Ok(Tensor::from_vec(
            targets,
            (self.targets.len(), 1),
            &Device::Cpu,
        )?)
    }

    pub fn labels(&self) -> Result<Vec<bool>, Box<dyn Error>> {
        self.targets.iter().copied().map(label).collect()
    }

    fn class_targets(&self) -> Result<Tensor, Box<dyn Error>> {
        let classes: Vec<u32> = self.labels()?.into_iter().map(u32::from).collect();
        Ok(Tensor::from_vec(classes, self.targets.len(), &Device::Cpu)?)
    }
}

pub struct Dense {
    layer: Linear,
    vars: [Var; 2],
}

impl Dense {
    fn new(
        input: usize,
        output: usize,
        weights: &[f32],
        bias: &[f32],
    ) -> candle_core::Result<Self> {
        let weight = Var::from_slice(weights, (output, input), &Device::Cpu)?;
        let bias = Var::from_slice(bias, output, &Device::Cpu)?;
        let layer = Linear::new(weight.as_tensor().clone(), Some(bias.as_tensor().clone()));
        Ok(Self {
            layer,
            vars: [weight, bias],
        })
    }

    fn forward(&self, inputs: &Tensor) -> candle_core::Result<Tensor> {
        self.layer.forward(inputs)
    }
}

pub fn train_regression(
    train: &Partition,
    epochs: usize,
    batch_size: usize,
    rate: f64,
) -> Result<Dense, Box<dyn Error>> {
    if batch_size == 0 {
        return Err("batch size must be positive".into());
    }
    let model = Dense::new(2, 1, &[0., 0.], &[0.])?;
    let targets = train.regression_targets()?;
    let mut optimizer = SGD::new(model.vars.to_vec(), rate)?;
    let size = train.targets.len();
    for _ in 0..epochs {
        for start in (0..size).step_by(batch_size) {
            let count = batch_size.min(size - start);
            let inputs = train.inputs.narrow(0, start, count)?;
            let expected = targets.narrow(0, start, count)?;
            optimizer.backward_step(&loss::mse(&model.forward(&inputs)?, &expected)?)?;
        }
    }
    Ok(model)
}

pub fn regression_mse(model: &Dense, partition: &Partition) -> Result<f32, Box<dyn Error>> {
    let predictions = model.forward(&partition.inputs)?;
    Ok(loss::mse(&predictions, &partition.regression_targets()?)?.to_scalar()?)
}

pub fn regression_predictions(
    model: &Dense,
    partition: &Partition,
) -> Result<Vec<f32>, Box<dyn Error>> {
    Ok(model.forward(&partition.inputs)?.squeeze(1)?.to_vec1()?)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Architecture {
    Linear,
    Relu,
}

pub struct Classifier {
    hidden: Option<Dense>,
    output: Dense,
}

impl Classifier {
    fn new(architecture: Architecture) -> candle_core::Result<Self> {
        match architecture {
            Architecture::Linear => Ok(Self {
                hidden: None,
                output: Dense::new(2, 1, &[0., 0.], &[0.])?,
            }),
            Architecture::Relu => Ok(Self {
                hidden: Some(Dense::new(
                    2,
                    4,
                    &[0.2, 0.1, -0.3, -0.1, 0.15, -0.25, -0.15, 0.35],
                    &[0.05; 4],
                )?),
                output: Dense::new(4, 1, &[0.1, -0.1, 0.15, -0.05], &[0.])?,
            }),
        }
    }

    fn logits(&self, inputs: &Tensor) -> candle_core::Result<Tensor> {
        match &self.hidden {
            Some(layer) => self.output.forward(&layer.forward(inputs)?.relu()?),
            None => self.output.forward(inputs),
        }
    }

    pub fn class_loss(&self, partition: &Partition) -> Result<f32, Box<dyn Error>> {
        let logits = self.logits(&partition.inputs)?;
        let value: f32 = binary_logit_loss(&logits, &partition.class_targets()?)?.to_scalar()?;
        if !value.is_finite() {
            return Err("non-finite classification loss".into());
        }
        Ok(value)
    }

    pub fn scores(&self, partition: &Partition) -> Result<Vec<f32>, Box<dyn Error>> {
        let logits = self
            .logits(&partition.inputs)?
            .squeeze(1)?
            .to_vec1::<f32>()?;
        if !logits.iter().all(|value| value.is_finite()) {
            return Err("non-finite classification logit".into());
        }
        Ok(logits.into_iter().map(sigmoid).collect())
    }

    pub fn export(&self) -> Result<Head, Box<dyn Error>> {
        let output = self.output.vars[0].to_vec2::<f32>()?.remove(0);
        let bias = self.output.vars[1].to_vec1::<f32>()?[0];
        match &self.hidden {
            Some(layer) => {
                let hidden = layer.vars[0]
                    .to_vec2::<f32>()?
                    .into_iter()
                    .zip(layer.vars[1].to_vec1::<f32>()?)
                    .map(|(row, bias)| {
                        Ok(HiddenUnit {
                            weights: two_weights(row)?,
                            bias,
                        })
                    })
                    .collect::<Result<_, Box<dyn Error>>>()?;
                Ok(Head::Relu {
                    hidden,
                    output_weights: output,
                    output_bias: bias,
                })
            }
            None => Ok(Head::Linear {
                weights: two_weights(output)?,
                bias,
            }),
        }
    }
}

fn two_weights(weights: Vec<f32>) -> Result<[f32; 2], Box<dyn Error>> {
    weights
        .try_into()
        .map_err(|_| "expected two feature weights".into())
}

fn binary_logit_loss(logits: &Tensor, target: &Tensor) -> candle_core::Result<Tensor> {
    // Two-class softmax on [0, z] is sigmoid(z) for class 1, with stable log-softmax.
    let two_classes = Tensor::cat(&[&logits.zeros_like()?, logits], 1)?;
    loss::cross_entropy(&two_classes, target)
}

pub fn train_classifier(
    train: &Partition,
    architecture: Architecture,
    epochs: usize,
    rate: f64,
) -> Result<Classifier, Box<dyn Error>> {
    let model = Classifier::new(architecture)?;
    let targets = train.class_targets()?;
    let mut vars = model.output.vars.to_vec();
    if let Some(hidden) = &model.hidden {
        vars.extend_from_slice(&hidden.vars);
    }
    let mut optimizer = SGD::new(vars, rate)?;
    for _ in 0..epochs {
        let logits = model.logits(&train.inputs)?;
        optimizer.backward_step(&binary_logit_loss(&logits, &targets)?)?;
    }
    Ok(model)
}

pub const CLASSIFIER_EPOCHS: usize = 400;
pub const CLASSIFIER_RATE: f64 = 0.12;

pub struct Comparison {
    linear: Classifier,
    relu: Classifier,
    pub linear_loss: f32,
    pub relu_loss: f32,
}

impl Comparison {
    pub fn fit(train: &Partition, validation: &Partition) -> Result<Self, Box<dyn Error>> {
        let linear = train_classifier(
            train,
            Architecture::Linear,
            CLASSIFIER_EPOCHS,
            CLASSIFIER_RATE,
        )?;
        let relu = train_classifier(
            train,
            Architecture::Relu,
            CLASSIFIER_EPOCHS,
            CLASSIFIER_RATE,
        )?;
        let linear_loss = linear.class_loss(validation)?;
        let relu_loss = relu.class_loss(validation)?;
        Ok(Self {
            linear,
            relu,
            linear_loss,
            relu_loss,
        })
    }

    pub fn selected(&self) -> (Architecture, &Classifier) {
        if self.relu_loss < self.linear_loss {
            (Architecture::Relu, &self.relu)
        } else {
            (Architecture::Linear, &self.linear)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_logit_loss_stays_finite_for_extreme_logits() -> candle_core::Result<()> {
        let logits = Tensor::new(&[[-1000f32], [1000.]], &Device::Cpu)?;
        let correct = Tensor::new(&[0u32, 1], &Device::Cpu)?;
        let wrong = Tensor::new(&[1u32, 0], &Device::Cpu)?;
        assert!(binary_logit_loss(&logits, &correct)?.to_scalar::<f32>()? < 1e-5);
        assert!((binary_logit_loss(&logits, &wrong)?.to_scalar::<f32>()? - 1000.).abs() < 1e-4);
        Ok(())
    }
}
