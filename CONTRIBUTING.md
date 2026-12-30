# Contributing to crushml-rs

Thank you for considering contributing to **crushml**!

## Local Setup

```bash
git clone https://github.com/yashmehla/crushml-rs.git
cd crushml-rs
cargo test
```

## CI & Workflow Checks

Every push to `main` and every pull request runs [`.github/workflows/ci.yml`](.github/workflows/ci.yml) on Ubuntu, macOS, and Windows:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- run --demo --output /tmp/crushml-rs-smoke
```

## Pull Request Template & Process

When opening a PR, please complete [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md):

1. Describe what changed and why.
2. Ensure `cargo fmt --check`, `cargo clippy`, and `cargo test` pass cleanly.
3. Add unit or integration tests in `tests/` for new functionality.
