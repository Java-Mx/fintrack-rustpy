# Project Governance

This document describes the ownership, authority, and decision-making model for **FinTrack-RustPy** (`Java-Mx/fintrack-rustpy`).

## Project Ownership & Maintainer Authority

FinTrack-RustPy is a single-maintainer open-source project owned and maintained by **Ashwin Chhawaniya (`@Java-Mx`)**.

The maintainer holds sole authority over:
- Repository administration, releases, and versioning.
- Project roadmap, architectural direction, and accounting invariants.
- Reviewing, approving, requesting changes on, or declining pull requests and issues.
- Enforcing the [Code of Conduct](CODE_OF_CONDUCT.md) and coordinating [Security](SECURITY.md) advisories.

## Decision-Making Process

- **Minor fixes and documentation updates**: Reviewed directly via pull requests.
- **Architectural, accounting, or schema changes**: Discussed in a GitHub Issue prior to implementation to ensure alignment with FinTrack-RustPy's core principles:
  1. Offline-first local execution with zero telemetry.
  2. Exact integer minor-unit financial accounting.
  3. Clean, accessible keyboard-and-mouse terminal UX.
  4. Append-only, backwards-compatible SQLite schema migrations.

## Contribution Review

External contributions are welcome under the terms of the [MIT License](LICENSE) and [`CONTRIBUTING.md`](CONTRIBUTING.md). Merging a pull request requires passing automated CI checks (`fmt`, `clippy`, `test`, `build`) and explicit approval from `@Java-Mx`.

## Changes to Governance

This governance model may evolve as the project matures. Any updates will be committed transparently to `GOVERNANCE.md` on the `main` branch.
