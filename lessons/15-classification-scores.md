# 15. Separate scores from alert decisions

**Builds on:** [looking at individual errors](14-regression-diagnostics.md).
Keep the two input measurements and the way we split data, but change
the question. Instead of asking "how much?", ask "alert or no alert?".
This is **binary classification**: two possible labels, `0` (no alert)
and `1` (alert). Put this label check at the classifier's input boundary,
not in the shared regression parser.

One model can give three different outputs depending on what the caller needs:

| Output | Example | Meaning |
|---|---|---|
| Raw score, or **logit** | `2.0` | A real-valued number before conversion; greater favors alert |
| **Sigmoid** score | about `0.88` | `1/(1+exp(-z))`, which maps any finite logit into `[0,1]` after rounding |
| **Decision** | `alert` at threshold `0.5` | Apply an explicit cutoff to the sigmoid score |

`exp` is the exponential function. A zero logit gives a score of `0.5`;
large positive and negative logits give scores near `1` and `0`. Scores can
rank examples, but a score of `0.88` does not by itself establish an 88%
chance. A model's scores are **calibrated** if, for example, about 88% of
many comparable examples scored near `0.88` are actually positive, and
other score groups show similar agreement. We're not measuring calibration
on this tiny fixture.

**Exercise.** Add a `scoring` module. Write a stable sigmoid from a raw `f32`
logit `z`; for `z < 0`, compute `exp(z)/(1+exp(z))` instead of `exp(-z)`.
Implement `confusion(scores, labels, threshold)` using the exact rule
`score >= threshold`. Count TP/FP/TN/FN; calculate precision `TP/(TP+FP)`
and recall `TP/(TP+FN)` with `None` when the denominator is zero. Reject a
length mismatch instead of letting `.zip()` silently truncate. Start with
fixed logits, independent of how the model is fit.

**Reference.** [scoring functions](../crates/sensor-ai/src/scoring.rs)
and [alert_scores.rs](../crates/sensor-ai/examples/alert_scores.rs):
`cargo run --locked -p sensor-ai --example alert_scores`.

The **confusion matrix** groups all rows by predicted and actual labels.
For example, "false positive" means we predicted alert when the actual
label was no alert. Its two words describe whether the decision was
correct and which label we predicted, respectively. False negatives
are alerts we missed.

To train, we'll use **binary log loss** instead of MSE. First ask what
score the model gave the *correct* answer: `p` if the answer is `1`, or
`1-p` if it is `0`. The loss is the negative natural log of that number.
For an actual alert, a score of `0.9` gives loss about `0.105`, and `0.1`
gives about `2.303`: confident mistakes cost more. The loss changes even
when the decision at a fixed cutoff does not, so it gives the optimizer
more information than counts of correct decisions. At probability zero
the log is undefined; the next lesson computes the same loss stably
straight from logits.

**Experiment.** Run logits `[2.0, 0.8, 0.4, -1.0]` against labels
`[true, false, true, false]`. Change the threshold from `0.5` to `0.7`
without changing any scores. Add a case with no predicted positives.

<details>
<summary>Worked check</summary>

At `0.5` expect TP=2, FP=1, TN=1, FN=0. At `0.7` expect TP=1, FP=0,
TN=2, FN=1: precision increases from 2/3 to 1, but recall falls from 1 to 1/2.
When no positives are predicted, precision is undefined. No retraining
occurred in any of these decisions.

</details>

[Next: train a nonlinear classifier](16-relu-classifier.md) · [Course map](../CURRICULUM.md)
