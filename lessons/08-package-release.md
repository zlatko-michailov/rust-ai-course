# 8. Package it locally, then rehearse publishing

**Builds on:** [the public dependency and feature](07-public-dependency.md).
Turn the reusable library, not the entire workspace, into a distributable
source package. Auditing the source archive is different from building a
native executable.

**Exercise: package.** Add `description`, `readme`, and an `include` allowlist
to your library's manifest. Compare to the [reference manifest](../crates/sensor-kit/Cargo.toml).
Inspect the planned file list and let Cargo build from the packaged source:

```text
cargo package -p rust-ai-course-sensor --list
cargo package -p rust-ai-course-sensor --all-features
```

Inspect the resulting `target/package/rust-ai-course-sensor-0.1.0.crate`
with `tar -tf` if `tar` is installed. It is a gzipped source archive; Cargo
also extracts a verification copy in `target/package`. Check that private
fixtures, lab notes, and unrelated binaries are absent. If Cargo refuses to
package uncommitted changes, commit the intended source in your **lab**, or
use `--allow-dirty` for local verification only after reviewing the file list.
The reference sets `publish = false`; a license-metadata warning on this
local, unpublished example is expected.

**Exercise: package consumer.** Create a second empty app next to your
lab. Consume the **extracted package** by path (adjust name/version if
you changed it) and paste in the
[Lesson 2 caller](../apps/sensor-cli/examples/library_mean.rs):

```text
cargo new --bin --vcs none --edition 2024 ../sensor-package-smoke
cd ../sensor-package-smoke
cargo add rust-ai-course-sensor --path ../rust-ai-lab/target/package/rust-ai-course-sensor-0.1.0
cargo run
```

The app should print `3 readings, mean 20.0` independently of the original
workspace. Return to your lab for the release rehearsal.

**Exercise: release rehearsal.** Copy the extracted library to a separate
release-candidate directory outside the lab workspace. Give it a unique
package name and version; set your chosen license metadata and real repository
URL if available. Update any imports in the candidate's tests and examples to
the new crate name with underscores. Remove `publish = false` *only* in that
candidate. Add a short release note in its README describing the stable API
and CSV feature. Run `cargo publish --dry-run --all-features` from the
candidate directory. It packages and verifies without publishing; it is not
a guarantee that a name is available or that server-side checks will pass.

**Optional actual publication.** When ready to release your own crate under
a name you control, follow the [crates.io publishing guide](https://doc.rust-lang.org/cargo/reference/publishing.html):
sign in, use `cargo login` with an appropriately scoped registry token, then
run `cargo publish --all-features` from your release candidate. A published
version cannot be overwritten. Once the registry indexes it, remove the
smoke app's path dependency and use `cargo add` with your published name and
version (optionally `--features csv`). Update the import if you renamed the
package, and rebuild. Do not publish the sample's name or paste a token into its files.
The later labs still use a path dependency; no account or upload is needed
to continue.

**Experiment.** Use `cargo package --list` before and after creating a harmless
untracked scratch note in the library directory. Predict whether it appears.
Delete the note when done.

<details>
<summary>Worked check</summary>

With the allowlist it does not appear. Cargo always includes its normalized
manifest and other mandatory package files. Local path overrides are not a
way to distribute unpublished dependencies: Cargo needs registry versions
for dependencies that ship with a published package, and consumers resolve
them using their own lockfile.

</details>

[Next: what models learn](09-what-models-learn.md) · [Course map](../CURRICULUM.md)
