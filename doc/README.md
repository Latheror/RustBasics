# RustBasics

This project is a minimal Rust example managed by Cargo. It contains a `main()` function with a few variables and terminal output, along with two simple tests.

## Prerequisites

Install Rust with rustup from [rustup.rs](https://rustup.rs/). On Windows, the standard installation provides `rustc`, `cargo`, and `rustup`.

Verify the installation in a PowerShell terminal:

```powershell
rustc --version
cargo --version
rustup --version
```

The VS Code task `Rust: install or update the toolchain` then runs:

```powershell
rustup toolchain install stable
```

## Project structure

- `src/main.rs`: main program and test examples.
- `Cargo.toml`: project name, version, edition, and dependencies.
- `.vscode/tasks.json`: commands available from VS Code.
- `doc/README.md`: this documentation.
- `target/`: Cargo-generated files, ignored by Git.

## Using VS Code tasks

Open the Command Palette with `Ctrl+Shift+P`, choose **Tasks: Run Task**, and select a task:

- `Rust: install or update the toolchain` installs the stable toolchain.
- `Rust: format` applies Rust formatting.
- `Rust: check` checks the project without producing an executable.
- `Rust: build` compiles the project.
- `Rust: test` runs all tests.
- `Rust: run` compiles and runs the program.
- `Rust: full quality check` formats, checks, and tests the project in that order.

## Using Cargo directly

From the project root:

```powershell
cargo fmt --all
cargo check
cargo build
cargo test
cargo run
```

The program prints:

```text
Hello from Rust in 2026!
```

## Understanding the tests

The tests are placed in the module protected by `#[cfg(test)]`. They are compiled and run by `cargo test`, but they are not part of the program launched by `cargo run`.

To add a test:

1. Add a function annotated with `#[test]` to the `tests` module.
2. Use an assertion such as `assert_eq!` or `assert!`.
3. Run `cargo test`.
