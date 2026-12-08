# 5. Return borrowed rows without allocating

**Builds on:** [validated records](04-validated-records.md). Select training
rows without cloning their owned IDs. Your `Vec<Reading>` or array remains the
sole owner.

**Exercise.** Add `readings_in` to the library. Write the explicit lifetime
form first, then elide it as the reference does:

```rust
pub fn readings_in<'a>(
    rows: &'a [Reading],
    split: Split,
) -> impl Iterator<Item = &'a Reading> {
    rows.iter().filter(move |row| row.split == split)
}
```

Use it to print the training IDs and the length of the original collection.
Then add a validation row and verify it is not selected. Try consuming the
iterator with `.count()` and then trying to use the same iterator again.

**Reference.** [borrowed_split.rs](../apps/sensor-cli/examples/borrowed_split.rs):
`cargo run --locked -p sensor-cli --example borrowed_split`. See the matching
function in [the library](../crates/sensor-kit/src/lib.rs).

`'a` relates the validity of yielded references to the borrowed `rows`; it
doesn't extend the lifetime of anything. Elision works here because there is
exactly one input lifetime. `filter` is lazy, so its closure must retain the
requested `split` until it runs. The `move` closure captures that small
`Copy` enum by value; it does not move each `Reading`. `impl Iterator` hides a
concrete adapter type, not a boxed interface or a runtime polymorphic object.

**Experiment.** Try returning `readings_in(&rows, Split::Train)` from a
function that constructs `rows` locally. Compare the error to the C++ bug of
returning a view into a destroyed container.

<details>
<summary>Worked check</summary>

Construct `rows` in the caller, pass a borrow into the function, and keep the
owner alive while using the result. `.count()` consumes an iterator; create a
fresh view if you need a second pass. `.collect::<Vec<&str>>()` can allocate a
collection of references without cloning the underlying `String`s.

</details>

[Next: traits and tests](06-predictor-trait.md) · [Course map](../CURRICULUM.md)
