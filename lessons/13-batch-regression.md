# 13. Train a two-feature regression in mini-batches

**Builds on:** [Candle's verified update](12-candle-gradients.md),
[the CSV fixture, scaler, and mean](11-preprocessing.md). Replace the hand
scalar parameters with a `Linear` module predicting the continuous target.

The learned equation is `prediction = w0*x0 + w1*x1 + b`, with one weight
per standardized input and one shared bias. For example, with
`[x0,x1]=[1,-1]`, weights `[2,-3]` and bias `10`, the prediction is
`2*1 + (-3)*(-1) + 10 = 15`. This sum of elementwise products is a
**dot product**. A batch applies the same weights to several rows at once.
The mini-batch gradient averages their contributions; it's generally not
the same as the gradient of all training rows. Take several smaller
updates per pass instead of recomputing the full-data gradient each time.

**Exercise.** Add a training module behind `#[cfg(feature = "training")]`.
Build `Partition` from selected, standardized rows; construct a `Dense`
layer holding its `Linear` and trainable variable handles. Train with 100
epochs, batch size 5, and rate 0.03. Print train MSE and compare validation
MSE with the original training-fitted constant under identical evaluation.

**Reference.** [training module](../crates/sensor-ai/src/training.rs)
(`Partition`, `Dense`, `train_regression`, `regression_mse`) and
[train_regression.rs](../crates/sensor-ai/examples/train_regression.rs):

```text
cargo run --locked -p sensor-ai --features training --example train_regression -- data/regression.csv
```

Rows are `[B,2]`, weights are `[1,2]`, and the linear output and continuous
targets are both `[B,1]`. `Linear::forward` applies `X Wᵀ + b`; the weight
layout is `(outputs, inputs)`. If you change targets to `[B]`, do not assume
your MSE still compares the intended pairs. Check shape and rank explicitly.
`narrow(0, start, count)` slices the row axis; clip the last batch to the
remaining rows. One epoch visits all training rows once, but it can take
several updates.

**Experiment.** Compare batch sizes 5 and 12 on validation. Count updates
and try matching their update budgets before interpreting the difference.
Do not tune against the test rows. Check a temporary run with zero epochs
to verify that starting weights alone don't account for the improvement.

<details>
<summary>Worked check</summary>

Twelve training rows give batches of 5, 5, 2 (300 updates) versus one batch
of 12 (100 updates). The reference at batch size 5 gives validation
MSE about 0.030, versus 18.43 for the constant. The runs also differ in
which rows contribute to each gradient; matching updates is useful, but
not the same as matching row visits. The reference preserves input order
for repeatability.

</details>

[Next: read a regression model's mistakes](14-regression-diagnostics.md) · [Course map](../CURRICULUM.md)
