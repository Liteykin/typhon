set shell := ["bash", "-euo", "pipefail", "-c"]

# List available recipes.
[private]
default:
    @just --list

# Build the optimized release compiler.
build:
    cargo build --release --locked

# Build and install `typhon` locally via Cargo.
install:
    cargo install --locked --path crates/typhon

# Remove local Typhon installation and global caches.
uninstall:
    -typhon clean --all 2>/dev/null || true
    rm -f ~/.local/bin/typhon ~/.cargo/bin/typhon

# Verify Rust, clang, CPython, installed binary, and repo tooling.
doctor:
    @echo "Typhon Environment Check"
    @echo "  OS:        $(uname -s) $(uname -m)"
    @echo "  Rust:      $(rustc --version 2>/dev/null || echo missing)"
    @echo "  Cargo:     $(cargo --version 2>/dev/null || echo missing)"
    @echo "  clang:     $(clang --version 2>/dev/null | head -n 1 || echo missing)"
    @echo "  Python:    $(python3 --version 2>/dev/null || echo missing)"
    @echo "  just:      $(just --version 2>/dev/null || echo missing)"
    @echo "  Installed: $(command -v typhon >/dev/null && printf '%s (%s)' "$(command -v typhon)" "$(typhon --version 2>&1)" || echo 'not installed (run: just install)')"

# Run formatting, clippy, shell syntax, doctests, and CI support checks.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked
    sh -n scripts/install.sh scripts/package.sh
    python3 -m doctest scripts/notes.py
    python3 tests/support/test_affected.py
    python3 tests/support/test_website.py

# Format all Rust source files.
format:
    cargo fmt --all

# Run the full test suite, or pass arguments through to `cargo test`.
test *args:
    cargo test --locked {{ args }}

# Run one shard of the test suite (e.g. `just test-part 1/3`).
test-part part='1/3':
    PART={{ part }} cargo test --locked

# Accept updated golden outputs for the named test target (e.g. `just bless errors`).
bless *args:
    BLESS=1 cargo test -p typhon --test run {{ args }}

# Run speed and memory benchmarks against Rust and CPython.
measure *args:
    python3 tests/speed.py {{ args }}

# Show code coverage report.
coverage *args:
    python3 tests/support/coverage.py {{ args }}

# Preview release notes for a tag or HEAD.
notes tag='HEAD':
    python3 scripts/notes.py {{ tag }}

# Build and package a release tarball in dist/ for this host.
package target='':
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --release --locked
    t="{{ target }}"
    if [[ -z "$t" ]]; then
      t="$(rustc -vV | sed -n 's/^host: //p')"
    fi
    scripts/package.sh target/release/typhon "$t" dist

# Remove local build and distribution artifacts.
clean:
    cargo clean
    rm -rf dist
