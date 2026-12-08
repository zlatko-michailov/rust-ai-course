# 6. Put a baseline behind a trait

**Builds on:** [borrowed split iteration](05-borrowed-splits.md). Before
training a model with inputs, ask how well a constant estimate does. Fit the
mean on **training targets only** and measure it on the validation rows.

**No ML assumed.** *Fitting* just means picking a value from examples; here
the value is the average of the known answers in the training rows. To
*validate* it, predict for a row that was not used to pick that average and
then compare to its known answer. If the answer is `5` and we predicted `3`,
the signed error is `3 - 5 = -2` and its square is `4`. Averaging those
squares over the rows gives **mean squared error (MSE)**. Squaring prevents
positive and negative errors from canceling. The constant predictor is our
starting comparison, or **baseline**. The test rows are reserved for later.

**Exercise.** Define `Predictor::predict(&self, features: [f64; 2]) -> f64`
and implement it for a private-field `MeanModel`. Have `MeanModel::fit`
consume only a borrow of your records. Implement `mse(&impl Predictor,
&[Reading], Split)`: sum squared residuals divided by the number of selected
rows. Upgrade the library error with `EmptySplit(Split)` so missing data
cannot silently produce a number. Add one integration test with training
targets `2, 4`, a validation target `5`, and no test rows.

**Reference.** [CLI](../apps/sensor-cli/src/main.rs),
[library](../crates/sensor-kit/src/lib.rs), and
[integration tests](../crates/sensor-kit/tests/pipeline.rs):

```text
cargo run --locked -p sensor-cli
cargo test --locked -p rust-ai-course-sensor
```

`&impl Predictor` is shorthand for a generic trait bound (like a constrained
C++ template), so this interface need not use virtual dispatch. A `&dyn
Predictor` would use a vtable and permit passing different implementations
through one dynamically dispatched type. Defining a trait does not by itself
add inheritance. `tests/` exercises the exported library as a downstream
caller would; unit tests in `src/` may exercise private details.

**Experiment.** Implement a second `Predictor` that uses the first feature
divided by five. Evaluate both against your single validation row without
changing `mse`. Then increase only the held-out target and verify that the
fitted mean is unchanged.

<details>
<summary>Worked check</summary>

The fit predicts `3`; on target `5` the MSE is `4`, and the empty test split
returns an error. For input temperature `20`, the second predictor gives `4`
and MSE `1`. One point is too little to claim the second model is better.
Changing only the validation target changes the score, not either fit.

</details>

[Next: public dependencies](07-public-dependency.md) · [Course map](../CURRICULUM.md)
