# Contributing to crushml-rs

Thank you for considering contributing to **crushml**!

## Social Winter of Code (`SWoC27`)

This repository participates in **Social Winter of Code (`SWoC27`)**.  
To ensure your contributions count toward points:

- Pick an open issue labeled **`SWoC27`** along with its difficulty (**`Easy`**, **`Medium`**, or **`Hard`**), and comment on the issue to be assigned before starting.
- If you open a new issue and check **`I want to submit a PR for this issue`**, our PR guard workflow reserves PRs on that issue for you (unless a maintainer/mentor/admin assigns it to someone else). PRs opened by unassigned users on claimed or assigned issues are automatically closed.
- Every merged PR must carry **`SWoC27`** and one difficulty label (**`Easy`**, **`Medium`**, or **`Hard`**) added by maintainers.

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

1. Reference the issue (`Closes #...`) and describe what changed and why.
2. Ensure `cargo fmt --check`, `cargo clippy`, and `cargo test` pass cleanly.
3. Add unit or integration tests in `tests/` for new functionality.
