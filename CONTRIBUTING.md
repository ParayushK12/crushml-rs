# Contributing to crushml-rs

Thank you for considering contributing to **crushml**!

## Social Winter of Code (`SWoC27`)

This repository participates in **Social Winter of Code (`SWoC27`)**.  
To ensure your contributions count toward points:

- Pick an unassigned open issue labeled **`SWoC27`** along with its difficulty (**`Easy`**, **`Medium`**, or **`Hard`**), and comment `/assign` along with a brief implementation plan (which files you will update, your approach, and how you will test it) to get auto-assigned.
- **One active issue at a time:** Contributors may hold only one assigned issue at a time; once that PR is merged, you are welcome to claim another. Comment `/unassign` on an assigned issue if you need to release it, and note that issues with no linked open PR receive a reminder after 3 days and are automatically unassigned after 5 days.
- **Daily PR limit:** Contributors may open at most 5 PRs per 24-hour window; additional PRs are closed automatically.
- Every merged PR must carry **`SWoC27`** and one difficulty label (**`Easy`**, **`Medium`**, or **`Hard`**) applied by a maintainer.

> **First-time onboarding (No Code Required):** Want a quick way to verify your local setup first? Try [#51](https://github.com/yashmehla/crushml-rs/issues/51) (run `crushml run --demo --ui` and submit a `Ref #51` PR with two screenshots and `contributors/<your-github-username>.md`; no assignment needed, and it does not count against your one-active-issue limit).

## Raising an Issue

1. Search [open issues](https://github.com/yashmehla/crushml-rs/issues) and [ROADMAP.md](ROADMAP.md) first to avoid duplicates.
2. Use the [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml) or [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml) template and provide clear reproduction steps or context.
3. New feature requests must be triaged and labeled by a maintainer (`SWoC27`, `help wanted`, or `good first issue`) before they can be assigned with `/assign`. Please check `ROADMAP.md` and pick from existing labeled issues when possible.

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

## Pull Request Process

When opening a PR, complete [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md):

1. Reference your assigned issue (`Closes #<issue-number>`, or `Ref #51` for the onboarding task) and summarize what changed and why. Unassigned PRs (other than `#51`) are closed automatically.
2. Confirm `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass cleanly.
3. Add unit or integration tests in `tests/` for new functionality.
