# 1. Start a Rust executable from scratch

**Goal:** make the smallest sensor tool: report a mean from three known
readings. **Already assumed:** types, functions, arrays, and a command line.

**Lab.** From the directory that contains `rust-ai-course`, run:

```text
mkdir rust-ai-lab
cd rust-ai-lab
cargo new --bin --vcs none --edition 2024 apps/sensor-cli
cargo run --manifest-path apps/sensor-cli/Cargo.toml
```

Cargo generates a manifest and `src/main.rs`. `cargo run` builds and launches;
`cargo check` checks without linking the executable. No GitHub project or Git
initialization is required. Replace `main.rs` with your own summary of
`[19.0, 20.0, 21.0]`: print the count and the mean to one decimal place.
Use an array rather than reading a file yet.

**Reference.** [hello_sensor.rs](../apps/sensor-cli/examples/hello_sensor.rs)
is the full solution. Run `cargo run --locked -p sensor-cli --example hello_sensor`.

| Rust used here | What to notice |
|---|---|
| `fn main()` | The entry point. A unit return `()` is implicit, not a C-style exit code. |
| `let readings = [19.0_f64, 20.0, 21.0];` | A fixed-size array. One type annotation is enough to infer the remaining literals. Bindings are immutable unless marked `mut`. |
| `readings.iter().sum()` | `.iter()` borrows the array. The destination type `f64` selects the generic sum type. |
| `readings.len() as f64` | The length is `usize`. Rust does not implicitly mix it with `f64`. |
| `println!(...)` | The exclamation mark calls a macro; the format string and its arguments are checked at compile time. `{mean:.1}` names the variable and fixes precision. |

**Experiment.** Append `28.0`; predict the new count and mean before running.
Then remove `as f64` and compare the compiler's error with what your C++
compiler would do. Restore the original input and explicit cast.

<details>
<summary>Worked check</summary>

The original output is `3 readings, mean 20.0`. The new sum is 88, so the
extended array gives `4 readings, mean 22.0`. Without the cast Rust rejects
division of `f64` by `usize`. We will move that calculation into a library
next, and let callers supply arrays of different lengths.

</details>

[Next: first library](02-first-library.md) · [Course map](../CURRICULUM.md)
