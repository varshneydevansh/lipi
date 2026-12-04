# One entry point for every routine task. CI runs exactly `just check`.
# List the recipes with `just`.

default:
    @just --list

# Everything that must pass before a commit is pushed.
check: fmt-check tables-check lint test wasm

# The quick subset, used by the commit hook.
check-fast: fmt-check lint

# Format the code in place.
fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all --check

lint:
    cargo clippy --workspace --all-targets --locked -- -D warnings

test:
    cargo test --workspace --locked

# The core must also build for WebAssembly, which is how Vinti runs it.
wasm:
    cargo build -p lipi-core --target wasm32-unknown-unknown --locked

# Print the course: one line per commit with its lesson.
course:
    @git log --reverse --format='%h %s%n    %(trailers:key=Lesson,valueonly)'

# Run once after cloning: use this repository's commit template and hook.
setup:
    git config core.hooksPath .githooks
    git config commit.template .gitmessage

# Licence, advisory and source checks on every dependency.
# Needs cargo-deny: `cargo install cargo-deny --locked`.
audit:
    cargo deny check

# Regenerate tables from the pinned Unicode data.
tables:
    cargo run -q -p xtask --locked -- tables

# Fail if the generated tables are out of date.
tables-check:
    cargo run -q -p xtask --locked -- tables --check
