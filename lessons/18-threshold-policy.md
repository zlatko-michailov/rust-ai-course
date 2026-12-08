# 18. Choose a policy on validation data

**Builds on:** [the alert classifier](16-relu-classifier.md) and the
[cost of mistakes when alerts are rare](17-rare-alerts.md). Training
produced a score; the decision policy depends on the consequences of
missed alerts and false alarms. Changing the threshold does not change
the scores. At a higher cutoff a smaller or equal subset is flagged,
so both true-positive and false-positive counts can only stay the same
or fall on the same rows.

Our teaching policy: among thresholds with validation recall at least
0.75, choose the one with the fewest false positives. Break ties by
higher true positives, then use the grid's order (starting at 0.5).
For eight actual positives, the policy requires at least six detections
before comparing false alarms. This is a goal we chose for the lab,
not a property the trainer learned or a guarantee on future rows.

**Exercise.** Use the lower-log-loss classifier (prefer linear if equal).
Score the validation rows once, then evaluate the candidate thresholds
`[0.50, 0.35, 0.65, 0.80, 0.95]` on those same scores. Implement the
selection rule and return an error if no candidate qualifies. Keep the test
partition out of this function. Record the chosen architecture, threshold,
and validation confusion counts for the next lesson.

**Reference.** [Selection and metrics](../crates/sensor-ai/src/scoring.rs)
and [choose_threshold.rs](../crates/sensor-ai/examples/choose_threshold.rs):

```text
cargo run --locked -p sensor-ai --features training --example choose_threshold -- data/alerts.csv
```

In the reference, `min_by_key` minimizes `(false_positives,
Reverse(true_positives))`; tuple order compares the first member before the
second. `Option::is_some_and` excludes undefined recall. With a fixed set of
labels, maximizing recall among valid candidates is equivalent to maximizing
TP. Eight positive validation rows mean a difference of one detected alert
moves recall by 0.125.

**Experiment.** Keeping the fitted scores fixed, set the minimum recall to
1.0 and compare eligible thresholds. Remove every validation positive in a
copy and verify that the policy fails explicitly. Do not repair a failure by
peeking at test scores; adjust the validation protocol or the candidate grid.

<details>
<summary>Worked check</summary>

Raising the recall requirement cannot add eligible thresholds. Sometimes the
chosen threshold doesn't change because it already has perfect validation
recall: the reference chooses 0.50, while 0.80 catches only 2 of 8 validation
positives. With no positives, recall is undefined at every threshold, so
the reference returns an error. At an equal score and threshold, the row is
positive because the comparison is `>=`.

</details>

[Next: export and run inference](19-portable-inference.md) · [Course map](../CURRICULUM.md)
