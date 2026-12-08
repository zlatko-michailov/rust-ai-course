# 19. Export the model and run inference independently

**Builds on:** [the frozen architecture and threshold](18-threshold-policy.md).
A new process needs everything that maps raw measurements to an alert, not
just weights. Persist version, feature order, scaler statistics, architecture,
weights, biases and threshold.

**Exercise.** Add `serde` with its `derive` feature and `serde_json` to your
AI package. Add a `portable` module with a tagged `Head` enum for a linear
or ReLU model. Implement scalar inference there using the same operations,
and extract fitted arrays from Candle in the training module. Serialize to
JSON, reload, and compare the scores and decisions to the original Candle
predictor on validation inputs. Check the artifact version, feature order, and
weight shapes before trusting it. Put `train_alerts` and `predict_alerts` in
`src/bin`; only the former requires the `training` feature.

**Reference.** [Artifact](../crates/sensor-ai/src/portable.rs),
[trainer/exporter](../crates/sensor-ai/src/bin/train_alerts.rs), and
[inference executable](../crates/sensor-ai/src/bin/predict_alerts.rs).
Create the `artifacts` directory if it is missing, then run:

```text
cargo run --locked -p sensor-ai --features training --bin train_alerts -- data/alerts.csv artifacts/alerts.json
cargo run --locked -p sensor-ai --bin predict_alerts -- artifacts/alerts.json 22 5
cargo run --locked -p sensor-ai --bin predict_alerts -- artifacts/alerts.json 18 5
```

The first command fits and verifies a round trip on validation, not test.
The others read only the model artifact and two raw feature values, with
no Candle dependency compiled for those commands. Deriving `Deserialize`
checks syntax and declared field types; your semantic validation still
checks the version, scales, finiteness, and lengths that depend on each other.
Use a tolerance for float agreement, and check class equality separately
because a score very near a threshold can cross it.

**Experiment.** Copy the JSON, change the version to 99, and explain the
rejection. Restore a valid file, then pass `NaN` as an input and compare
that failure with the library constructor in Lesson 4. Finally change one
raw measurement while keeping the same artifact.

<details>
<summary>Worked check</summary>

The reference predicts an alert at `(22,5)` and no alert at `(18,5)`. An
unsupported version and invalid raw measurements both fail instead of
producing a plausible decision. Omitting scaling or swapping features can
change the function without any tensor shape error. This is a tiny model
format for teaching, not a general model interchange standard.

</details>

[Next: final evaluation](20-capstone.md) · [Course map](../CURRICULUM.md)
