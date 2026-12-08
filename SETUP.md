# Setup

Use the [official Rust installer](https://rustup.rs/) with its default options
and your normal terminal. If `rustc` and `cargo` already work on current stable,
keep your setup and skip to [verify your installation](#verify-your-installation).
The references use Rust 2024 edition and were verified on Rust 1.100.1 on
openSUSE in WSL.

## Windows PowerShell

1. If you don't already have the MSVC linker, install
   [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
   Select **Desktop development with C++** with the MSVC toolset and Windows SDK.
2. Download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs/).
   Accept the default MSVC toolchain and reopen PowerShell.

No WSL is required. If you prefer WSL, follow its Linux distribution's
instructions below **inside** WSL rather than using the Windows Rust installer.

## Ubuntu Linux

```sh
sudo apt update
sudo apt install build-essential curl ca-certificates
```

Then [install Rust for Linux and macOS](#install-rust-for-linux-and-macos).

## openSUSE Linux

```sh
sudo zypper install gcc glibc-devel curl ca-certificates
```

Then [install Rust for Linux and macOS](#install-rust-for-linux-and-macos).

## macOS

If `xcode-select -p` does not report an installed developer tools path, run
`xcode-select --install` and finish the Command Line Tools installation.
Then [install Rust for Linux and macOS](#install-rust-for-linux-and-macos).

## Install Rust for Linux and macOS

Run the [official installer](https://rustup.rs/), accept its defaults, and
open a new terminal:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Verify your installation

Confirm `rustc --version` and `cargo --version`. Run the following from the
directory containing this course's `Cargo.toml` unless a lesson says
otherwise:

```text
cargo run --locked -p sensor-cli --example hello_sensor
```

Native Windows examples use PowerShell and Windows paths. In a POSIX shell,
use `/` for local path separators. The relative `data/...` paths in the
reference commands are accepted by Cargo's programs on either platform. Use
one environment for a given build; Windows and WSL artifacts and toolchains
are not interchangeable.

The checked-in `Cargo.lock` pins the reference workspace. By contrast,
published *library* dependency ranges tell downstream Cargo what it may
resolve; they do not force the downstream application's lockfile. The first
workspace command may resolve registry packages even for a standard-library
example. If the registry is unavailable, the standalone learner binary and
library in Lessons 1–6 can still be built offline before adding `csv`.
For the full references, use an approved registry or a populated Cargo cache.
From a connected environment, `cargo fetch --locked` fetches the locked
dependencies; in an already populated environment, add `--offline` to Cargo
commands. The optional `sensor-ai/training` feature enables Candle's CPU
backend; inference does not compile Candle.

To format and check edits to the reference workspace:

```text
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
cargo test --locked --workspace --all-features --all-targets
```

Use `cargo fmt --all` (without `-- --check`) to apply formatting. If those
tools are missing, install them with `rustup component add rustfmt clippy`.
The first Candle build can take several minutes; training uses dozens of rows.
If Cargo cannot find `link.exe` or `cc`, fix the host linker first. If you see
`target ... requires the features: training`, use the lesson's `--features
training` switch. `--` separates Cargo's options from your program's arguments.

## Included data

- [`data/regression.csv`](data/regression.csv): 12 training, 4 validation, and 4
  test rows. The target is a continuous synthetic response with small hand-set
  perturbations. The design is approximately
  `10 + 2*(temp_c - 20) - 1.5*(vibration_mm_s - 3)`.
- [`data/alerts.csv`](data/alerts.csv): 16 rows per split, with distinct feature
  coordinates across splits. The synthetic binary label is `1` when the two
  measurements are on the same side of their respective centers (20, 3).
  Validation includes points closer to the decision boundaries.

Both use `split,sensor,temp_c,vibration_mm_s,target` in that exact order.
The IDs are fictional row identifiers, not measurements or model features.
Use explicit paths and keep generated files in the ignored `artifacts`
directory. Changing the data rule is an exercise, not evidence that these
models generalize to real machinery.
