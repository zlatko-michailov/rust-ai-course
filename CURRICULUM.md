# Curriculum: from a Rust executable to a deployable model

You will practice what an experienced programmer cannot safely infer from
syntax alone: ownership across API boundaries, the difference between
Cargo's package graph and Rust's module graph, and the difference between
successful optimization and an honest evaluation.

**Starting point:** C++ or C# programming and basic arithmetic. The course
does not assume any AI, machine learning, statistics, calculus, linear
algebra, or PyTorch. Part I introduces the vocabulary it uses; Part II
introduces each mathematical operation on a worked example before relying
on its implementation in Candle.

## Part I — General Rust

| Lesson | Build on | Deliverable |
|---|---|---|
| [1. First executable](lessons/01-first-executable.md) | C++/C# programming experience | A scratch-built Cargo binary that summarizes readings |
| [2. First library](lessons/02-first-library.md) | The executable's averaging logic | A workspace with a package dependency and a tested slice API |
| [3. Ownership and borrowing](lessons/03-ownership.md) | Calling a library without consuming input | Owned sensor IDs and a growable buffer with borrowed views |
| [4. Validated records](lessons/04-validated-records.md) | Owned IDs and borrowed access | `Reading`, a `Split` enum, and typed errors |
| [5. Lifetimes and iterators](lessons/05-borrowed-splits.md) | `Reading` plus split labels | Lazy split selection without copying rows |
| [6. Traits and evaluation](lessons/06-predictor-trait.md) | Training and validation iterators | A training-only mean predictor and generic validation MSE |
| [7. Consume a public crate](lessons/07-public-dependency.md) | The tested record and model APIs | An optional CSV boundary using the crates.io `csv` crate |
| [8. Package and publish](lessons/08-package-release.md) | The library with a public dependency | A verified `.crate` and an opt-in release/downstream workflow |

## Part II — AI with Rust

| Lesson | Build on | Deliverable |
|---|---|---|
| [9. What models learn](lessons/09-what-models-learn.md) | Sensor records, CSV, and the mean predictor | A comparison showing why memorizing training examples is not enough |
| [10. Learn a line by hand](lessons/10-manual-training.md) | MSE and the need for a rule that generalizes | An adjustable rule with slopes worked out and checked in plain Rust |
| [11. Split and scale](lessons/11-preprocessing.md) | A trainable toy rule plus sensor CSV records | Training-fitted preprocessing and a fair validation baseline |
| [12. Candle tensors and gradients](lessons/12-candle-gradients.md) | Hand gradients and scaled numerical data | The same scalar problem verified in Candle on CPU |
| [13. Batch regression](lessons/13-batch-regression.md) | Candle training and the sensor preprocessing contract | A two-feature model compared with the mean on validation |
| [14. Read a regression model's mistakes](lessons/14-regression-diagnostics.md) | The trained regression model | Per-row errors, MAE versus MSE, and an extrapolation check |
| [15. Scores and decisions](lessons/15-classification-scores.md) | Error analysis and held-out evaluation | Separate scores, decisions, and metrics for a yes/no task |
| [16. Train a nonlinear classifier](lessons/16-relu-classifier.md) | Binary scores, tensor batches, and gradient updates | A controlled comparison of a single layer and a neural network |
| [17. When alerts are rare](lessons/17-rare-alerts.md) | Fitted classifier and confusion counts | An accuracy baseline and a simulation of false alarms at different alert rates |
| [18. Choose a threshold](lessons/18-threshold-policy.md) | Scores and the cost of decision errors | A decision threshold selected from validation only |
| [19. Save and serve](lessons/19-portable-inference.md) | Frozen architecture and threshold | A versioned JSON artifact and a separate inference binary |
| [20. Defend the pipeline](lessons/20-capstone.md) | The complete training and inference path | A frozen evaluation, failure diagnosis, and a defensible decision |

## Projects and exit criteria

- **A reusable Rust tool (1–8):** you can create a binary and library without a
  template repository, explain who owns each sensor record, extend the predictor
  interface, and specify what a downstream crate gets when it depends on yours.
- **A reproducible trainer (9–14):** you can distinguish fitting from
  evaluating, derive and check a gradient, trace tensor shapes, and explain
  errors on rows that were not used for training.
- **A shipped inference contract (15–20):** you can explain when nonlinearity
  helps and when accuracy misleads, choose a threshold for an explicit goal,
  restore the model in a separate process, and state what its test result
  does and does not establish.

Throughout, separate **new mechanism** from **reused code**. Change one thing
at a time, write down the outcome, then explain it before moving forward.
