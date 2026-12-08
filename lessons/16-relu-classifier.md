# 16. Train a nonlinear alert classifier

**Builds on:** [batched training](13-batch-regression.md) and
[logits and label handling](15-classification-scores.md). The synthetic
alert is positive when centered temperature and vibration have the same
sign. Draw these four points in centered coordinates:

| | Temperature `-1` | Temperature `+1` |
|---|---|---|
| Vibration `-1` | alert | no alert |
| Vibration `+1` | no alert | alert |

No straight cut can separate both positive points from both negatives:
the segments connecting each pair intersect. A single affine score
has a straight cutoff, so fitting it longer won't fix this limitation.

A **neural network** combines layers whose parameters are learned
together. Here a **dense** layer computes several different weighted
sums and biases from the same inputs. A **hidden layer** produces
intermediate values, not the final answer. An **activation** changes
those values before the next sum: `ReLU(x) = max(0, x)` passes positive
values through and sets negative ones to zero. This bend lets the two-layer
model combine several regions instead of using one straight cut. For a
single hidden unit, if its input is positive the local ReLU slope is `1`;
if negative the slope is `0`. Backpropagation uses those local slopes
when it works back from loss to both layers' weights.

**Exercise.** Load `data/alerts.csv` with the same parser; fit a fresh scaler
on its training rows. Start with the one-output affine layer from regression
but replace MSE with binary log loss. Then add a hidden width-4 dense layer
and ReLU and feed it into a one-output dense layer. Keep the CPU, split,
optimizer, update budget and loss fixed between models. Use the reference's
explicit initial parameters rather than relying on a global RNG seed. Compare
validation log loss before selecting either model.

**Reference.** [`Classifier`, `train_classifier`, and `Comparison`](../crates/sensor-ai/src/training.rs)
and [compare_alerts.rs](../crates/sensor-ai/examples/compare_alerts.rs):

```text
cargo run --locked -p sensor-ai --features training --example compare_alerts -- data/alerts.csv
```

The hidden path maps `[N,2] -> [N,4] -> [N,4] -> [N,1]` (linear, ReLU,
linear). The width `4` is a hyperparameter, not a feature count. Logits
and labels are different shapes on purpose: concatenate
a constant zero logit with the model logit `z` along axis 1 to form `[N,2]`,
and use class indices `u32` of shape `[N]`. Softmax on `[0,z]` gives
`p(class=1) = sigmoid(z)`, so stable two-class cross-entropy has exactly the
same objective. Softmax scores each class by its exponential divided by
the sum of both exponentials: class `1` gets `exp(z)/(1+exp(z))`, the
sigmoid written another way. Candle uses log-softmax for the loss rather
than taking the log of rounded probabilities. Pass raw logits to the loss,
never precomputed sigmoid scores.

**Experiment.** Bypass just `.relu()` without changing shapes or training
budget. Compare its validation loss with the linear and ReLU references.
Restore ReLU. Why won't adding another affine layer, by itself, solve this
failure? Why are equal hidden parameter rows usually a poor initialization?

<details>
<summary>Worked check</summary>

The linear model stays near the balanced constant log loss `ln(2) ≈ 0.693`.
The reference ReLU model gets about 0.237. Two stacked affine maps compose to
another affine map; removing the nonlinearity removes this change in
capacity. Identically initialized hidden units can receive identical
gradients and stay redundant. This comparison demonstrates a mechanism on
a designed dataset, not a general architecture ranking. Here, multiplying
the two centered features and checking the sign would solve the rule
directly. A neural network is not automatically the simplest solution.

</details>

[Next: when alerts are rare](17-rare-alerts.md) · [Course map](../CURRICULUM.md)
