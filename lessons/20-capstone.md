# 20. Defend the complete pipeline

**Builds on:** [the exported predictor](19-portable-inference.md). Your job
is to decide whether the neural model is worthwhile for this synthetic
problem and demonstrate that a fresh process runs the decision rule you
evaluated.

**Exercise, before looking at test results:**

1. Write down the task (two raw measurements to one alert), data roles,
   validation log loss for architecture selection, and minimum-recall policy.
   Include a training-fitted majority baseline: use the more common training
   label, predicting negative on ties. Do not choose the majority from test.
2. Diagnose one controlled failure using earlier work: remove ReLU, transpose
   the feature columns (also swap the headers to test parser validation), or
   set the optimization budget to zero. Explain whether it is a capacity,
   input-contract, or optimization failure. Restore the selected design
   before measuring test results.
3. Freeze and document the architecture, scaler provenance, threshold, and
   expected CLI inputs. Evaluate the held-out rows once with `--final-test`.
   Compare the artifact's confusion counts to the majority baseline's and
   use the other executable to check two raw inputs without fitting again.

**Reference.** [End-to-end trainer](../crates/sensor-ai/src/bin/train_alerts.rs)
and [standalone inference](../crates/sensor-ai/src/bin/predict_alerts.rs).
After creating `artifacts` if needed:

```text
cargo run --locked -p sensor-ai --features training --bin train_alerts -- data/alerts.csv artifacts/alerts.json --final-test
cargo run --locked -p sensor-ai --bin predict_alerts -- artifacts/alerts.json 19.45 2.45
```

The reference reloads the actual deployed representation for test
predictions. `--final-test` is not used by default. It reproduces a fixed
teaching result; repeated invocation against the same split is not fresh
evidence. If you change the design after reading test results, declare that
split exhausted and construct a fresh held-out evaluation.

**Exit checkpoint.** Explain the complete path without relying on library
names: What do we learn from training and choose on validation? What would
make the test result misleading? Why did we use a simpler competitor?
What happens to false alarms and missed alerts if we change the threshold?
Explain one thing your result establishes, one it can't establish, and
how you'd evaluate a system with rare alerts and repeated readings from
real devices.

<details>
<summary>Worked analysis</summary>

There are eight positive and eight negative test rows. The majority tie in
training predicts all negative, so it gets 50% accuracy and zero recall.
The exported ReLU model classifies all 16 correctly at the frozen threshold.
It can represent the chosen interaction that one affine boundary cannot.
This establishes a controlled improvement on a synthetic fixture and a
runnable inference contract. It doesn't establish
reliability under drift, class imbalance, label errors, or unseen devices.
For multiple real devices, choose a group-wise or chronological split
that matches deployment rather than placing dependent rows on both sides.
Compare with a cheap interaction feature or rule baseline before paying for
a neural network; the synthetic generator itself is a simple rule.

</details>

[Course map](../CURRICULUM.md) · [Course home](../README.md)
