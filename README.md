# Rust Cargo Commands Cheat Sheet

A practical reference for creating, building, running, testing, and managing Rust projects with **Cargo**.

Cargo is Rust's official package manager and build tool. It manages dependencies, compiles code, runs tests, and creates executable binaries.

## 1. Check your Rust installation

```bash
rustc --version
cargo --version
rustup --version
```

- `rustc`: Rust compiler.
- `cargo`: Project, dependency, and build manager.
- `rustup`: Rust toolchain installer and manager.

Install Rust (macOS/Linux):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## 2. Create and initialize projects

Create a new binary application:

```bash
cargo new my_project
cd my_project
```

Create a new library crate:

```bash
cargo new my_library --lib
```

Initialize a Cargo project in the current directory:

```bash
cargo init
```

Initialize a library in the current directory:

```bash
cargo init --lib
```

Create a project without initializing a Git repository:

```bash
cargo new my_project --vcs none
```

## 3. Typical project structure

A new binary project usually looks like this:

```text
my_project/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── src/
    └── main.rs
```

- `Cargo.toml`: Project metadata, package settings, and dependencies.
- `Cargo.lock`: Exact resolved dependency versions for reproducible builds (normally committed for applications).
- `src/main.rs`: Binary application's entry point.
- `src/lib.rs`: Library crate entry point, when present.
- `target/`: Build output; generated automatically and normally excluded from version control.

## 4. Run and build a project

Run the application (builds it first if needed):

```bash
cargo run
```

Compile in development mode:

```bash
cargo build
```

Compile an optimized release build:

```bash
cargo build --release
```

Run the optimized release build:

```bash
cargo run --release
```

Run without rebuilding when Cargo determines the executable is up to date:

```bash
cargo run
```

Run a specific binary in a project with multiple binaries:

```bash
cargo run --bin binary_name
```

Pass arguments to your program after `--`:

```bash
cargo run -- --name Tohid
```

### Build output locations

```text
target/debug/      # Development build artifacts
target/release/    # Optimized release build artifacts
```

For example:

```bash
./target/debug/my_project
./target/release/my_project
```

## 5. Check and validate code

Check the project for compiler errors without producing a final executable:

```bash
cargo check
```

Check all targets (including tests and examples):

```bash
cargo check --all-targets
```

Format Rust code:

```bash
cargo fmt
```

Check formatting without changing files:

```bash
cargo fmt -- --check
```

Run Clippy lints:

```bash
cargo clippy
```

Treat Clippy warnings as errors:

```bash
cargo clippy -- -D warnings
```

## 6. Manage dependencies

Add a dependency:

```bash
cargo add serde
```

Add a dependency with features:

```bash
cargo add serde --features derive
```

Add a development-only dependency (used for tests, examples, and benchmarks):

```bash
cargo add pretty_assertions --dev
```

Add a dependency from a specific Git repository:

```bash
cargo add some_crate --git https://github.com/owner/repository
```

Remove a dependency:

```bash
cargo remove serde
```

Show the dependency tree:

```bash
cargo tree
```

Show dependencies that can be updated:

```bash
cargo outdated
```

> `cargo outdated` is provided by the separately installed `cargo-outdated` tool; install it with `cargo install cargo-outdated`.

Update dependencies according to the version requirements in `Cargo.toml`:

```bash
cargo update
```

Fetch dependencies without building:

```bash
cargo fetch
```

Check dependency security advisories with the separately installed `cargo-audit` tool:

```bash
cargo install cargo-audit
cargo audit
```

## 7. Run tests

Run all unit and integration tests:

```bash
cargo test
```

Run tests and display output from `println!`:

```bash
cargo test -- --show-output
```

Run tests whose names match a filter:

```bash
cargo test test_name
```

Run tests in a specific integration-test target:

```bash
cargo test --test integration_test_name
```

Run tests without parallel execution:

```bash
cargo test -- --test-threads=1
```

## 8. Documentation

Generate documentation for your crate and its dependencies:

```bash
cargo doc
```

Generate documentation and open it in your browser:

```bash
cargo doc --open
```

Generate documentation for public items only:

```bash
cargo doc --no-deps
```

## 9. Clean build artifacts

Remove generated build artifacts:

```bash
cargo clean
```

This removes the project's `target/` directory. Cargo will rebuild artifacts when needed.

## 10. Run examples and benchmarks

Run an example:

```bash
cargo run --example example_name
```

Run benchmarks (for benchmark targets supported by your project):

```bash
cargo bench
```

## 11. Workspaces and packages

List packages in the current workspace:

```bash
cargo metadata --no-deps
```

Build every package in a workspace:

```bash
cargo build --workspace
```

Run tests across the workspace:

```bash
cargo test --workspace
```

Build one package in a workspace:

```bash
cargo build -p package_name
```

## 12. Useful Cargo configuration commands

Show Cargo configuration and environment information:

```bash
cargo -V
rustc -Vv
rustup show
```

List installed Rust toolchains:

```bash
rustup toolchain list
```

Update Rust and installed toolchains:

```bash
rustup update
```

Install an additional compilation target (example: WebAssembly):

```bash
rustup target add wasm32-unknown-unknown
```

Install a Cargo-provided executable:

```bash
cargo install cargo-watch
```

Run it (after installation):

```bash
cargo watch -x check
```

> `cargo watch` is an external Cargo subcommand, not built into Cargo itself.

## 13. Common commands: quick reference

| Command | What it does |
|---|---|
| `cargo new NAME` | Create a new binary project |
| `cargo new NAME --lib` | Create a library project |
| `cargo init` | Initialize a project in the current directory |
| `cargo run` | Build and run the application |
| `cargo build` | Build in development mode |
| `cargo build --release` | Build an optimized release binary |
| `cargo check` | Check code quickly |
| `cargo test` | Run tests |
| `cargo fmt` | Format code |
| `cargo clippy` | Run lints |
| `cargo add NAME` | Add a dependency |
| `cargo remove NAME` | Remove a dependency |
| `cargo tree` | Display the dependency tree |
| `cargo doc --open` | Build and open documentation |
| `cargo clean` | Delete build artifacts |
| `cargo update` | Update locked dependencies within constraints |

## 14. Recommended daily workflow

For everyday development:

```bash
# 1. Create a project (once)
cargo new my_project
cd my_project

# 2. Check for errors while developing
cargo check

# 3. Format the code
cargo fmt

# 4. Run static analysis
cargo clippy

# 5. Run tests
cargo test

# 6. Run the application
cargo run

# 7. Build an optimized version when ready to deploy
cargo build --release
```

## Notes

- Run Cargo commands from the project directory (or specify a manifest with `--manifest-path`).
- Commit `Cargo.lock` for applications to keep dependency resolution reproducible. Libraries commonly omit it when publishing, though repository policy may vary.
- Do not commit `target/`; Cargo regenerates it.
- `cargo check` is usually faster than a full build and is useful during development.
- Use `--release` for performance testing and production builds; debug and release builds can behave differently due to optimization and overflow-check settings.
- Some commands in this guide (`cargo add`, `cargo remove`, `cargo outdated`, `cargo audit`, `cargo watch`) are Cargo subcommands or separately installed tools. If a command is unavailable, install the relevant tool or update your Rust toolchain.
