# 11. Split and scale the sensor data

**Builds on:** [the trainable line](10-manual-training.md) and
[CSV ingestion](07-public-dependency.md). The toy line established the math;
now bring that training plan back to the full sensor schema. Temperature and
vibration have different units, and the continuous target contains noise.

## Two distinct kinds of fitting

| Rows | Allowed use |
|---|---|
| Train | Learn the preprocessing statistics **and** the model parameters |
| Validation | Compare models or settings that were fit on training; use the already learned preprocessing |
| Test | Check the selected pipeline once choices are frozen; don't use it to pick features, fit scaling, or tune settings |

**Preprocessing** prepares inputs for the model. Temperature and vibration
are in different units, so equally sized numerical weights need not affect
both inputs equally. Measurement scales can also make optimization take
steps of very different size. **Standardization** centers each column and
divides by its typical spread. For a training column `[2, 4]`, the mean
is `3`. The squared distances from `3` are `[1, 1]`; their mean is the
variance, `1`, and its square root is the standard deviation, also `1`.
So the column becomes `[-1, +1]`. A validation value `6` uses the same
training statistics and becomes `3`; it is not recentered separately.
Input scaling is not changing the units of the answer.

**Exercise.** Keep Lesson 9's parser and mean model; copy `data/regression.csv`
into your lab if not already present. Add a `Standardizer` to `data` that
fits per-column means and spreads on training only (divide the squared
distance sum by the number of training rows, not one less). Map each value
to `(value - mean) / scale`. Use an effective scale of `1` for a constant
column, and reject training with no rows. Report train and validation
baseline MSE and print the transformed center `[20, 3]`. Do not report
the test metric yet.

**Reference.** [Standardizer and loader](../crates/sensor-ai/src/data.rs) and
[split_baseline.rs](../crates/sensor-ai/examples/split_baseline.rs):

```text
cargo run --locked -p sensor-ai --example split_baseline -- data/regression.csv
```

`std::array::from_fn` building `[f64; 2]` runs once per feature index.
The reference computes statistics in `f64` and emits `f32` for the network.
The conversion uses `as`, so explicitly check for overflow to infinity
or a non-finite result. Ignore the reference's `serde` derives until
[Lesson 19](19-portable-inference.md); the scaler needs no serialization
in this lab.

**Experiment.** In a fixture copy, change only a validation temperature to
100. Transform the same original probe `[20, 3]` before and after refitting;
it must be unchanged. Then make the training vibration column constant and
verify that transform remains defined. Explain why validation and test
statistics must not participate in fitting either the model or the scaler.

<details>
<summary>Worked check</summary>

The original (population) means are 20 and 3, so the center transforms to
`[0.0, 0.0]`. Altering a held-out feature does not change those means.
With a constant training column the transformed training entries in that
column are zero. Data can influence a system even without labels: fitting
the scaler on held-out features would leak information into the trainer.

</details>

[Next: Candle tensors and gradients](12-candle-gradients.md) · [Course map](../CURRICULUM.md)
