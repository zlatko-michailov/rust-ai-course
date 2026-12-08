# Rust and AI with Rust

An incremental, project-based course for experienced C++ and C# developers.
**No prior machine learning, statistics, calculus, or linear algebra is
required.** Bring your programming experience and basic arithmetic. The
lessons explain Rust and the math as they use it. You'll build one sensor
application from a fresh `main.rs` through a reusable library, **CPU training
in Rust**, and standalone inference.

## Start here

1. Follow [SETUP.md](SETUP.md) for Windows PowerShell, Ubuntu, openSUSE, or macOS.
2. Read the [20-lesson curriculum](CURRICULUM.md) and open
   [Lesson 1: a first executable](lessons/01-first-executable.md).
3. Make the exercise change before reading the worked check. Predict the result
   first, then compare your run with the supplied reference.

From this directory, the first reference prints `3 readings, mean 20.0`:

```text
cargo run --locked -p sensor-cli --example hello_sensor
```

### How to use the course

Keep one learner workspace, `rust-ai-lab`, alongside this reference. Each lab
adds to its previous state; keep your passing changes but revert temporary
experiments before moving on. Commands labeled **Reference** run from
`rust-ai-course`; commands labeled **Lab** run from your learner workspace
unless the lesson says otherwise. Reference source links are worked
implementations, not prerequisites to copy wholesale. The final library shares
code across examples, so some files contain methods introduced in later labs.
Read only the named functions at first.

Part I teaches ownership and moves, borrowing and lifetimes, enums and
recoverable errors, iterators and traits, testing, dependency features, and the
package/release workflow. Part II starts with
[what it means for a model to learn](lessons/09-what-models-learn.md).
Then you derive a slope by hand, check it with Candle, train a regression
model and a neural network, diagnose their mistakes, and choose a policy
when alerts are rare. Finally you export a predictor with its preprocessing
and evaluate the frozen system. You train the model rather than calling
a remote AI service.

**No GPU, Python, downloaded dataset, or cloud account is required.** First
building the references needs access to a Cargo registry or an existing cache.
Actual crates.io publication is optional and is never performed by these
examples. The fixtures are synthetic and say nothing about real sensor safety
or accuracy. Neither the course nor an exercise needs a GitHub repository to
get started.
