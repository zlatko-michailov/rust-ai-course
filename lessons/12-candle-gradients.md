# 12. Check the same gradient in Candle

**Builds on:** [the numerical gradient check](10-manual-training.md) and
[f32 preprocessing](11-preprocessing.md). Introduce the
[Candle](https://github.com/huggingface/candle) tensor and autodiff libraries
on the *same* five examples; changing the problem now would hide mistakes.
A **tensor** is a number or array of numbers with a shape and a data type:
a scalar is rank zero (no axes), a list has one axis, and a table with
rows and columns has two. Think of fixed or multidimensional arrays in
C++ or C#, with operations defined over the whole shape.

**Exercise.** Add pinned `candle-core = "=0.9.2"` and
`candle-nn = "=0.9.2"` dependencies to your AI package. To follow the supplied
manifest, mark both optional, define `training = ["dep:candle-core",
"dep:candle-nn"]`, and mark your `candle_line` example as requiring
`training`. Create `Tensor`s from the earlier inputs and targets, use
zero-initialized `Var`s for the two parameters, and implement the same
objective on CPU. Compare both entries of `loss.backward()` with
`Line::loss_and_gradient()`. Then let `SGD::backward_step` do the update.

**Reference.** [candle_line.rs](../crates/sensor-ai/examples/candle_line.rs):
`cargo run --locked -p sensor-ai --features training --example candle_line`.

| Value | Shape | New behavior |
|---|---|---|
| `input`, `target` | `[5]` | A rank-one array of `f32` values on a named device |
| `weight`, `bias` | `[]` | Scalar, trainable `Var`s, unlike fixed input tensors |
| predictions | `[5]` | Broadcast a scalar multiplication and addition to each row |
| MSE | `[]` | Reduce all residual squares to one objective |
| gradient store | One tensor per differentiated variable | `backward()` computes local derivatives, not a weight update |

`SGD`'s cloned variable *handles* refer to the same parameters; `.clone()`
here doesn't mean "make an independent weight." The closure rebuilds the
loss from the current values each step. **Automatic differentiation**
works through the operations that produced the loss in reverse order
(*backpropagation*). It combines local slopes; it isn't trying different
weight values like the finite-difference check. The **optimizer** then
uses the gradients to choose an update. `SGD` is the gradient-descent
optimizer we'll use; next it will use subsets of the data for each update.
This API produces a new gradient store on each backward pass.

**Experiment.** Change the starting bias in both implementations to `0.5`
and predict the two gradients before running the comparison. Then restore
zero. Explain what happens if you omit the optimizer step.

<details>
<summary>Worked check</summary>

The weight gradient stays `-8` because the inputs sum to zero. The bias
gradient becomes `-1`. Backward alone never changes either parameter. At the
original start and budget, both implementations approach `w=2, b=1`; use
tolerance, not bitwise equality between `f32` and `f64`.

</details>

[Next: batch regression](13-batch-regression.md) · [Course map](../CURRICULUM.md)
