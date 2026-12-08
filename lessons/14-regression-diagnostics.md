# 14. Read a regression model's mistakes

**Builds on:** [the trained two-feature regression](13-batch-regression.md).
The validation MSE beats the constant. Now find out which predictions are
wrong, by how much, and whether the same mistake happens more than once.

A **residual** is the prediction minus the known answer in this course.
A positive one means the model predicts too high. (Some texts use the
opposite sign; pick a convention and state it.) If two residuals are `-2`
and `+2`, their mean is zero, but neither answer is correct. Summarize them
with a measure that doesn't cancel signs:

| Measure | How to compute it | How to read it |
|---|---|---|
| MAE, mean absolute error | Average `abs(residual)` | Typical magnitude in the target's units |
| MSE, mean squared error | Average `residual * residual` | In squared target units; gives a large error disproportionate weight |
| RMSE, root mean squared error | Take the square root of MSE | In target units again, but still more sensitive to large errors than MAE |

For `-2` and `+2`, MAE is `2`, MSE is `4`, and RMSE is `2`. For `0` and
`+4`, MAE is still `2`, but MSE doubles to `8`. The two summaries answer
different questions; choose one based on the problem, not which looks better.
A **loss** is minimized during fitting. An evaluation **metric** is what we
report to judge usefulness; it can differ from the training loss.

**Exercise.** Keep Lesson 13's training settings and saved split. Add a
method to extract `[N,1]` predictions as one number per row, retaining row
order. Print each validation row's ID, answer, prediction, and signed error.
Calculate MAE and MSE from those errors. Verify that your MSE agrees with
the earlier command to rounding. Compare the temperature ranges of the
training and validation fixture before deciding what those four predictions
can establish.

**Reference.** [regression_errors.rs](../crates/sensor-ai/examples/regression_errors.rs)
uses [`regression_predictions`](../crates/sensor-ai/src/training.rs):

```text
cargo run --locked -p sensor-ai --features training --example regression_errors -- data/regression.csv
```

**Experiment.** Copy the fixture. Add `10` to one validation target, leaving
every input and every training row unchanged. Predict which output columns
can change, then rerun. Separately, change a validation input temperature
to `27` and explain why testing outside the training temperature range
is a different question from testing at intermediate temperatures. Don't
interpret the second error as meaningful without an answer valid for that
new input.

<details>
<summary>Worked check</summary>

On the original four rows the reference MAE is about `0.150` and MSE about
`0.030`, consistent with Lesson 13. Changing the validation answer leaves
every prediction unchanged. One
residual changes by `-10`; its squared contribution is much larger,
even though the other three rows are untouched. A change to the expected
answer can expose a metric's sensitivity; it didn't degrade the fitted
model. The original validation temperatures `18` and `22` are inside the
training span `17` to `23` (interpolation in temperature). `27` is outside
that span (extrapolation); an affine model will still return a number but
we haven't established its accuracy there. Test data must reflect where
and how predictions will be used.

</details>

[Next: classification scores and decisions](15-classification-scores.md) · [Course map](../CURRICULUM.md)
