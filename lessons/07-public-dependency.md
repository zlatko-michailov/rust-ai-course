# 7. Consume a public crate and read CSV

**Builds on:** [the baseline and record API](06-predictor-trait.md).
Replace the CLI's fixture literals with input processed by the public
[`csv`](https://crates.io/crates/csv) crate. Keep `Predictor`, `mse`, and
`Reading::new` unchanged.

**Lab.** Use Cargo to add the public dependency:

```text
cargo add -p rust-ai-course-sensor csv@1.4 --optional
```

In your library manifest, declare the package feature explicitly:

```toml
[features]
csv = ["dep:csv"]
```

Check whether `cargo add` already added it. In `lib.rs` add
`#[cfg(feature = "csv")] pub mod csv_input;`. Implement
`read(reader: impl std::io::Read)` in `src/csv_input.rs`. Check the header
order, match the text split into a `Split`, parse numeric columns, and reuse
the constructor. Change your CLI to open a path and fit the previous model;
enable the library's `csv` feature in the CLI's dependency declaration.
Verify that quoted sensor IDs work and malformed numbers don't enter training.

**Reference.** [CSV boundary](../crates/sensor-kit/src/csv_input.rs) and
[consumer example](../crates/sensor-kit/examples/read_csv.rs):

```text
cargo run --locked -p rust-ai-course-sensor --features csv --example read_csv -- data/regression.csv
cargo test --locked -p rust-ai-course-sensor --all-features
cargo tree --locked -p rust-ai-course-sensor --features csv -e normal
```

`csv` is a registry package like one from NuGet or vcpkg, but Cargo's manifest,
lockfile and features are distinct. A `1.4` requirement allows compatible
later 1.x versions; the workspace lockfile records what was selected for
this reference. `impl Read` allows an input file *or* a byte slice in a test.
`Iterator::collect` over `Result` values stops at the first error.

**Experiment.** Copy the fixture into your lab, quote one ID containing a
comma, and then swap the feature headers or insert `NaN`. Compare each
result with the previous exercise's constructor behavior and with naive
`line.split(',')`.

<details>
<summary>Worked check</summary>

The reference reads 20 rows; an embedded comma in a quoted ID is not a
delimiter. Header reordering is rejected; `NaN` parses as a float but is
then rejected by `Reading::new`. The package feature leaves the library's
core usable independently of CSV.

</details>

[Next: packaging and publication](08-package-release.md) · [Course map](../CURRICULUM.md)
