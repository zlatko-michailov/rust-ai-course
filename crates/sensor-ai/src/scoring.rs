use std::{cmp::Reverse, error::Error};

pub const THRESHOLDS: [f32; 5] = [0.50, 0.35, 0.65, 0.80, 0.95];
pub const MIN_RECALL: f64 = 0.75;

pub fn sigmoid(logit: f32) -> f32 {
    if logit >= 0. {
        1. / (1. + (-logit).exp())
    } else {
        let exp = logit.exp();
        exp / (1. + exp)
    }
}

pub fn label(target: f64) -> Result<bool, Box<dyn Error>> {
    match target {
        0. => Ok(false),
        1. => Ok(true),
        _ => Err("classification target must be exactly 0 or 1".into()),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Confusion {
    pub tp: usize,
    pub fp: usize,
    pub tn: usize,
    pub fn_: usize,
}

impl Confusion {
    pub fn precision(&self) -> Option<f64> {
        ratio(self.tp, self.tp + self.fp)
    }

    pub fn recall(&self) -> Option<f64> {
        ratio(self.tp, self.tp + self.fn_)
    }

    pub fn accuracy(&self) -> Option<f64> {
        ratio(self.tp + self.tn, self.tp + self.fp + self.tn + self.fn_)
    }
}

fn ratio(numerator: usize, denominator: usize) -> Option<f64> {
    (denominator != 0).then(|| numerator as f64 / denominator as f64)
}

pub fn confusion(
    scores: &[f32],
    labels: &[bool],
    threshold: f32,
) -> Result<Confusion, Box<dyn Error>> {
    let in_unit_interval = |value: f32| (0. ..=1.).contains(&value);
    if scores.is_empty() || scores.len() != labels.len() {
        return Err("scores and labels must have equal, nonzero length".into());
    }
    if !in_unit_interval(threshold) || !scores.iter().copied().all(in_unit_interval) {
        return Err("scores and threshold must be finite values in [0, 1]".into());
    }
    let mut result = Confusion::default();
    for (&score, &target) in scores.iter().zip(labels) {
        match (score >= threshold, target) {
            (true, true) => result.tp += 1,
            (true, false) => result.fp += 1,
            (false, true) => result.fn_ += 1,
            (false, false) => result.tn += 1,
        }
    }
    Ok(result)
}

pub fn choose_threshold(
    validation_scores: &[f32],
    validation_labels: &[bool],
) -> Result<(f32, Confusion), Box<dyn Error>> {
    let mut candidates = Vec::new();
    for threshold in THRESHOLDS {
        let counts = confusion(validation_scores, validation_labels, threshold)?;
        if counts.recall().is_some_and(|recall| recall >= MIN_RECALL) {
            candidates.push((threshold, counts));
        }
    }
    candidates
        .into_iter()
        .min_by_key(|(_, counts)| (counts.fp, Reverse(counts.tp)))
        .ok_or_else(|| "no validation threshold meets the recall requirement".into())
}
