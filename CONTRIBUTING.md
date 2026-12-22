# Contributing to FinTrack-RustPy

Thank you for your interest in contributing to **FinTrack-RustPy** (`fintrack-rustpy`). Whether you are reporting a bug, improving documentation, fixing a UI layout edge case, or strengthening the accounting engine, your contributions are appreciated.

By participating in this project, you agree to abide by the [Code of Conduct](CODE_OF_CONDUCT.md).

---

## Repository Setup & Development Environment

1. **Prerequisites**:
   - Rust stable toolchain supporting **Edition 2024** (`rustc` >= 1.85) with `rustfmt` and `clippy`.
   - A C compiler toolchain for building bundled SQLite (`rusqlite`).
2. **Fork and clone**:
   ```bash
   git clone https://github.com/<your-username>/fintrack-rustpy.git
   cd fintrack-rustpy
   git remote add upstream https://github.com/Java-Mx/fintrack-rustpy.git
   ```
3. **Verify your local setup**:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test --all-targets
   ```

See [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) for deeper technical notes on database migrations, UI testing, and frame dumps.

---

## Coding Standards & Conventions

### Rust & Financial Invariants
- Follow idiomatic Rust (`rustfmt` defaults and `cargo clippy --all-targets -- -D warnings` with zero warnings).
- **Never use floating-point types (`f32`/`f64`) for monetary values or accounting totals.** Always use exact signed 64-bit minor units (`i64` / `Money`) with checked arithmetic (`checked_add`, `checked_sub`, `checked_mul`).
- **Keep SQLite queries parameterized** (`rusqlite::params!`). Never interpolate user-controlled values into SQL strings.
- **Database migrations are append-only.** Never modify an existing numbered SQL file in `migrations/`; add a new numbered migration and increment `CURRENT_SCHEMA_VERSION`.
- **Keep rendering pure and fast.** Do not execute blocking I/O or database queries inside Ratatui `draw` functions.
- **Keep FinTrack-RustPy strictly offline-first.** Do not introduce telemetry, analytics, or unrequested network dependencies.

### Naming Conventions
- **Rust modules & files**: `snake_case` (e.g., `src/keybindings.rs`, `src/ui/components.rs`).
- **Types, structs & enums**: `PascalCase` (e.g., `MonthEndReview`, `CarryForwardOutcome`).
- **Functions & variables**: `snake_case`.
- **Constants & spacing tokens**: `SCREAMING_SNAKE_CASE` (e.g., `NAV_STRIP_HEIGHT`, `MAX_AMOUNT_CENTS`).

### Branch Naming Conventions
Use short, descriptive branch names prefixed by change type:
- `feat/<short-description>` — new features or capabilities
- `fix/<short-description>` — bug fixes
- `docs/<short-description>` — documentation improvements
- `refactor/<short-description>` — code restructuring without behavior change
- `security/<short-description>` — security hardening fixes
- `chore/<short-description>` — maintenance, CI, or dependency updates

### Commit Message Conventions
Use [Conventional Commits](https://www.conventionalcommits.org/):
- `feat: add recurring transaction template model`
- `fix: preserve swapped keybindings across application restart`
- `docs: document SQLite migration rules in ARCHITECTURE.md`
- `security: neutralize CSV formula injection on export`
- `test: add arrow-key isolation tests for settings modal`
- `chore: update CI workflow permissions`

---

## Reporting Bugs

Before opening an issue, please search existing [GitHub Issues](https://github.com/Java-Mx/fintrack-rustpy/issues). When filing a new bug report, use the **Bug Report** issue template and include:
- Operating system and terminal emulator (e.g., Windows Terminal, Kitty, Alacritty, macOS Terminal).
- Rust toolchain version (`rustc --version`).
- Clear steps to reproduce, expected behavior, and actual behavior.
- **Do not attach your personal `finance.sqlite3` database or unredacted financial records.**

> **Security bugs**: Never open a public issue for a vulnerability. Follow [`SECURITY.md`](SECURITY.md).

---

## Feature Proposals

Use the **Feature Request** issue template to describe:
- The personal finance or usability problem you are solving.
- How the feature fits FinTrack-RustPy's offline-first, exact-accounting principles.
- Any database schema or keyboard-navigation implications.

For substantial changes, opening an issue for discussion before writing code helps ensure alignment with the project's direction.

---

## Pull Request Submission & Testing Expectations

Every pull request must:
1. Target the `main` branch and stay focused on a single clear purpose.
2. Include unit or integration tests covering new behavior, edge cases, or bug regressions.
3. Pass all local quality checks without warnings:
   ```bash
   cargo fmt --all -- --check
   cargo check --all-targets
   cargo clippy --all-targets -- -D warnings
   cargo test --all-targets
   ```
4. Update relevant documentation (`README.md`, `CHANGELOG.md`, `docs/`) when user-visible behavior, shortcuts, or schema changes.
5. Complete the pull request template checklist.

---

## Code Review Process

- All pull requests are reviewed by the project maintainer (`@Java-Mx`) as defined in [`CODEOWNERS`](CODEOWNERS) and [`GOVERNANCE.md`](GOVERNANCE.md).
- CI checks (`fmt`, `clippy`, `test`, `build` across Windows, Linux, and macOS) must pass before merging.
- Maintainers may request changes for correctness, accounting accuracy, terminal compatibility, security, or code clarity.
