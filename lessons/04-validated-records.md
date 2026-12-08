# 4. Use structs, enums, and recoverable errors

**Builds on:** [owned IDs and borrowed display](03-ownership.md). Replace
separate variables with a validated record containing an ID, two features
(input measurements: temperature and vibration), a target (the recorded
answer, here a number), and a split (a tag that says how this row will be
used). For now these are ordinary fields. We'll learn why they matter
when we use them to make predictions.

**Exercise.** Add a `Reading` to your library, with private fields and a
constructor that owns the `String`. Use a fixed `[f64; 2]`, not a length-checked
`Vec`. Add `Split::{Train, Validation, Test}` and an error enum for a blank
ID and non-finite numeric data. Have `Reading::new` return
`Result<Self, DataError>`. Keep a getter returning `&str` rather than `String`.
Change your CLI to construct and print a valid row, then report a bad row
without panicking. Add a test that passes `f64::NAN`.

**Reference.** [Library types and constructor](../crates/sensor-kit/src/lib.rs);
[validated_reading.rs](../apps/sensor-cli/examples/validated_reading.rs):
`cargo run --locked -p sensor-cli --example validated_reading`.

Rust enums can have variant payloads, not just integer values; next we will
also use `EmptySplit(Split)`. A `match` on a `Result` is exhaustive and
`?` exits early on `Err` (converting the error if needed). In the reference
`main`, `Box<dyn Error>` can hold multiple concrete error types at the
application boundary; the library still returns its useful typed error.
Implementing `Display` defines human-readable formatting; `Debug` is for
inspection. `#[derive]` generates selected trait implementations. The two
feature values are `Copy`, so returning their array by value is inexpensive.

**Experiment.** Try a blank ID, positive infinity in the target, and a normal
negative value in a feature. Which should fail given our stated contract?

<details>
<summary>Worked check</summary>

A whitespace-only ID gives `EmptySensor`; infinity gives `NonFiniteReading`.
A negative finite value passes. The input contract concerns representation; a
real domain range check would be a separate, explicit requirement.

</details>

[Next: borrowed split iteration](05-borrowed-splits.md) · [Course map](../CURRICULUM.md)
