# 3. Own sensor data, borrow it for display

**Builds on:** [the average library](02-first-library.md). A practical CLI
needs to retain sensor IDs and accept a varying number of readings.

**Exercise.** In your CLI, turn the fixed array into `let mut readings =
vec![19.0, 20.0];` and push the third sample. Add an owned `String` sensor ID
and a helper `show(id: &str, mean: f64)`. Borrow both the vector and the ID
when doing work that only reads them. After printing, move the ID into an
array of archived IDs and print it through the array. The mean
library should not change.

**Reference.** [owned_sensor.rs](../apps/sensor-cli/examples/owned_sensor.rs):
`cargo run --locked -p sensor-cli --example owned_sensor`.

- `Vec<T>` and `String` own heap allocations; because they aren't `Copy`,
  assignment or a by-value argument usually moves ownership. Think RAII rather
  than garbage collection. Unlike `std::move`, a Rust move generally makes the
  source unusable at compile time. Ordinary C# reference assignment instead
  shares the same object.
- `&T` lends shared access; `&mut T` lends exclusive access for the duration of
  the borrow. From `&String` you can coerce to `&str`; from `&Vec<f64>` you can
  coerce to `&[f64]`. A slice borrows data; it is not an implicit clone.
- `if let Some(value) = ...` handles one matching variant; unlike a `match`,
  it does not demand arms for cases you choose not to handle.

**Compiler experiments.** Try printing `id` after `let archived_ids = [id];`. Separately,
borrow `let sample = &readings[0];`, push a reading, and then print `sample`.
Make each fail only in your lab, then fix it without gratuitous `clone()`.

<details>
<summary>Worked check</summary>

Print `&archived_ids[0]` after the move. For the vector, either use the borrow
before `push`, take it after `push`, or copy the `f64` with `let sample =
readings[0];` if you want its old value. `push` can reallocate; the compiler
will not let a live reference into the old buffer cross that mutation.

</details>

[Next: validated records](04-validated-records.md) · [Course map](../CURRICULUM.md)
