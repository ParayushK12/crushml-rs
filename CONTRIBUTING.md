# Contributing to crushml-rs

Thank you for considering contributing to **crushml**!

## Social Winter of Code (`SWoC27`)

This repository participates in **Social Winter of Code (`SWoC27`)**.  
To ensure your contributions count toward points:

- Pick an open issue labeled **`SWoC27`** along with its difficulty (**`Easy`**, **`Medium`**, or **`Hard`**), and comment on the issue to be assigned before starting.
- Every merged PR must carry **`SWoC27`** and one difficulty label (**`Easy`**, **`Medium`**, or **`Hard`**) added by maintainers.

## Raising a New Issue & Claiming a PR

1. **Search first:** Check [open issues](https://github.com/yashmehla/crushml-rs/issues) and [ROADMAP.md](ROADMAP.md) to avoid duplicates.
2. **Use an issue template:** Open a new issue using either [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml) or [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml) and fill out the steps/summary clearly.
3. **Optional — Claim the PR (`Pull Request Intent`):** At the bottom of the issue form, you will see:
   - `[ ] I want to submit a PR for this issue`
   - **If you check this box (`[x]`):** Your issue is reserved for you until a maintainer/mentor/admin assigns it elsewhere. If another contributor opens a PR referencing that issue without being assigned, [PR Assignment Guard](.github/workflows/pr-guard.yml) will automatically close their PR.
   - **If you leave it unchecked (`[ ]`):** The issue remains open for any contributor to request assignment or submit a PR.
4. **Explicit assignment takes precedence:** Once an issue is assigned by a maintainer/mentor/admin, only the assignee(s) (or repository maintainers/collaborators) can open a PR for it—any other PR will be automatically closed.
5. **Link your issue in your PR:** Always include `Closes #<issue-number>` (or `Fixes #<issue-number>`) in your PR description using [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md).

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
