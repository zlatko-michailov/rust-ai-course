# 17. When accuracy hides a bad decision

**Builds on:** [the fitted alert classifier](16-relu-classifier.md) and its
[confusion counts](15-classification-scores.md). The fixture was deliberately
balanced so you could see the decision boundary. What changes if actual
alerts are rare?

**Prevalence** (or the base rate) is the fraction of all examples that are
actually positive. **Accuracy** is correct predictions divided by all
predictions. **Recall** asks how many real positives were detected; the
**false-positive rate** asks how many real negatives were incorrectly flagged.
**Precision** asks a different question: of the flags an operator receives,
how many are genuine?

Suppose your threshold catches 80% of real positives and falsely flags 5%
of real negatives. Apply those exact rates to two populations:

| Out of 10,000 rows | True positives | False positives | Precision | Always-negative accuracy |
|---|---:|---:|---:|---:|
| 5,000 positives (50%) | 4,000 | 250 | 4,000 / 4,250 ≈ 94% | 50% |
| 100 positives (1%) | 80 | 495 | 80 / 575 ≈ 14% | 99% |

The rare-alert case has the same recall, but the queue now has more than six
false alerts for every true alert. The always-negative rule looks good by
accuracy and correctly detects **none** of the positives.

**Exercise.** Keep the classifier API and `confusion` function. Before
choosing a threshold, use `Comparison::selected()` to get the classifier
with lower validation log loss. Compute its validation scores and pass
them and `validation.labels()` to `confusion` at `0.5`. Compare with a
predictor that emits `0` for every validation row. Then simulate the two
populations in the table: give every flagged row score `0.9` and every
unflagged row `0.2`, and reuse the exact same threshold rule and metric
code. Explain why it would be misleading to choose a production threshold
using the balanced training fixture alone.

**Reference.** [rare_alerts.rs](../crates/sensor-ai/examples/rare_alerts.rs)
performs the controlled simulation separately from the trained model:

```text
cargo run --locked -p sensor-ai --example rare_alerts
```

**Experiment.** Before changing the reference's false-positive rate from
5% to 1%, predict the new precision for the 1%-positive case. Choose two
counts an operator should ask for in addition to accuracy. Don't read the
test split to make this choice.

<details>
<summary>Worked check</summary>

The change gives 99 false alerts and the same 80 true alerts, so precision
is `80/(80+99)`, or about 45%. Recall is still 80%. Report missed positives
and false alerts (and denominators) rather than accuracy alone. The rates
in this simulation are deliberately held fixed; a shift in the actual input
population can change those rates too. Choose and test the policy on data
that reflects the intended use.

</details>

[Next: choose a threshold](18-threshold-policy.md) · [Course map](../CURRICULUM.md)
