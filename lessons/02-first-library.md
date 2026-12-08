# 2. Start a library and consume it locally

**Builds on:** [the executable](01-first-executable.md). Extract the averaging
operation without changing what the executable prints. Now a second program
could use the same code.

**Lab.** In `rust-ai-lab`, create the library from scratch:

```text
cargo new --lib --name rust-ai-course-sensor --vcs none --edition 2024 crates/sensor-kit
```

Create this `Cargo.toml` at the lab root (not inside either package):

```toml
[workspace]
members = ["apps/sensor-cli", "crates/sensor-kit"]
resolver = "3"
```

Add a path dependency and change the CLI to call the library:

```text
cargo add --offline -p sensor-cli rust-ai-course-sensor --path crates/sensor-kit
cargo run --offline -p sensor-cli
cargo test --offline -p rust-ai-course-sensor
```

In the library's `src/lib.rs`, write `pub fn mean(values: &[f64]) ->
Option<f64>`: return `None` for zero readings and `Some(mean)` otherwise. Use
`match` in `main` to display either case. Replace Cargo's starter test with
assertions for both an empty slice and the known mean.

**Reference.** [`mean`](../crates/sensor-kit/src/lib.rs) and
[its caller](../apps/sensor-cli/examples/library_mean.rs):
`cargo run --locked -p sensor-cli --example library_mean`.

A *package* is described by `Cargo.toml`; a *crate* is a compilation target,
here a binary (`src/main.rs`) or a library (`src/lib.rs`). A workspace
coordinates multiple packages with one lockfile and target directory. The
manifest name uses hyphens; Rust code imports `rust_ai_course_sensor` with
underscores. `pub` is an explicit part of the API, not the equivalent of
exporting a C++ header. `&[f64]` is a borrowed pointer-and-length view, like
`std::span<const double>` or `ReadOnlySpan<double>`, with borrow checking.

**Experiment.** Run with `let readings: [f64; 0] = [];` and then restore the
sample. Why is `Some(0.0)` not a good result for the empty case?

<details>
<summary>Worked check</summary>

The same function accepts both array lengths because they coerce to slices.
The caller still owns the array after calling `mean(&readings)`. For empty
input, `None` distinguishes no estimate from a genuine mean of zero; the CLI
prints `no readings`.

</details>

[Next: ownership](03-ownership.md) · [Course map](../CURRICULUM.md)
