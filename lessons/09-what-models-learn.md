# 9. What does it mean to learn from data?

**Builds on:** [the packaged sensor kit](08-package-release.md), its
[mean predictor](06-predictor-trait.md), and the CSV you already know
how to read. You don't need prior machine learning or math beyond ordinary
arithmetic for this lesson.

## What goes in and what comes out?

A normal hand-written rule might say "alert if the vibration exceeds 5."
Machine learning is useful when we want to infer a rule from examples instead.
We still write the training and prediction code; the data determines the fitted
numbers or other stored state used by that code.

| Term | In our sensor project |
|---|---|
| Example or row | One pair of measurements and its known answer |
| Features or inputs | Temperature and vibration, in that order; the ID is for inspection only |
| Target or label | The answer recorded for the row, such as a measured continuous response or a yes/no alert |
| Model | A rule with fitted state that maps inputs to a prediction without seeing the answer |
| Training, or fitting | Use examples and their answers to choose that state |
| Inference | Use the fitted state on new inputs; no answers or updates are needed |
| Baseline | A simple competitor measured on the same rows, such as the training mean |

This is **supervised learning** because training examples include answers.
Predicting a quantity is **regression**; choosing among categories is
**classification**. Both are common machine-learning tasks. Machine learning
is one way to build AI systems; this course is about learning predictors,
not about every kind of AI or about training a language model.

## Why not just remember every answer?

Suppose training contains `[19, 2] -> 2` and `[21, 4] -> 4`. The mean
predictor learns `3` and predicts it for everything. The memorizer predicts
`2` and `4` on those exact inputs, so its training mean squared error (MSE)
is `0`; the mean predictor's is `(1² + (-1)²)/2 = 1`. But if we ask for
`[20, 3]`, the memorizer has no matching answer. Let it fall back to `3`.
If the known answer is `5`, both predictors now make the *same* error.

We care about **generalization**: behavior on examples not used to fit the
model. A **validation set** helps compare choices under that condition.
If you repeatedly change the model in response to validation scores, those
scores aren't an independent final check. Reserve a **test set** until the
choices are frozen. Training loss alone can't tell you whether the model found
a useful pattern or merely learned training-specific details.

## Lab: make the memorizer lose its advantage

Create a library package to hold the new work in your existing lab:

```text
cargo new --lib --vcs none --edition 2024 crates/sensor-ai
```

Confirm that the workspace lists `crates/sensor-ai`. Give it a path
dependency on your sensor kit with `csv` enabled. Reuse the CSV input code
from Lesson 7; factor the file-to-rows call into `data::load`. In
`examples/generalization.rs`, implement `Predictor` for a memorizer that
borrows only the training rows, matches the two features exactly, and uses
the fitted mean when no match is found. Both predictors should use the
same `mse` function and validation rows.

**Reference.** [generalization.rs](../crates/sensor-ai/examples/generalization.rs):

```text
cargo run --locked -p sensor-ai --example generalization -- data/regression.csv
```

**Experiment.** Before running, predict which model wins on training and
which wins on validation. In a copy of the CSV, replace the first validation
row's measurements and target with those of the first training row
(`17,1,7.2`), leaving its split and ID unchanged. Explain why the new
comparison is misleading rather than an improvement to the model.

<details>
<summary>Worked check</summary>

The original training MSE is about 25.77 for the mean and zero for the
memorizer. The original validation MSE is about 18.43 for both because
none of its measurement pairs match training. Copying an example across the
split lets the memorizer answer from its training table on a supposedly
unseen row. That's a form of **data leakage**. The first model ignores inputs
even when they contain useful signal; the second is an extreme example of
**overfitting**, fitting training cases in a way that doesn't transfer.
We want a rule that uses the inputs without storing an answer for each row.

</details>

[Next: learn a line by hand](10-manual-training.md) · [Course map](../CURRICULUM.md)
