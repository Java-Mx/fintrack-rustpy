# Build, Packaging & Deployment Guide — FinTrack-RustPy

FinTrack-RustPy is distributed as a self-contained native executable with SQLite bundled statically via `rusqlite`. No external database daemon, runtime interpreter, or internet connection is required on the target machine.

---

## 1. Building Native Release Binaries

Build on each target operating system with:

```bash
cargo build --release
```

Output locations:
- **Windows**: `target\release\personal-finance-manager.exe`
- **Linux / macOS**: `target/release/personal-finance-manager`

Because FinTrack-RustPy is an interactive terminal application, launch it from a terminal emulator (Windows Terminal, PowerShell, GNOME Terminal, Kitty, Alacritty, iTerm2, or macOS Terminal) so an interactive TTY is available.

---

## 2. Platform Packaging

### Windows
- Build `target\release\personal-finance-manager.exe` via `cargo build --release`.
- Distribute the standalone `.exe` directly (or copy it onto your `PATH`).
- User data is stored separately at `%LOCALAPPDATA%\PersonalFinanceManager\PersonalFinanceManager\finance.sqlite3`.

### Debian / Ubuntu (`.deb` Package)
Requires [`cargo-deb`](https://github.com/kornelski/cargo-deb) on Linux:

```bash
cargo build --release
cargo install cargo-deb --locked
cargo deb --no-build
```

The resulting package in `target/debian/*.deb` installs:
- `/usr/bin/personal-finance-manager`
- `/usr/share/doc/personal-finance-manager/README.md`

Uninstalling the `.deb` package never deletes `~/.local/share/personal-finance-manager/`.

### macOS (`.app` Bundle)
Run the included packaging script on macOS:

```bash
bash packaging/macos/build-app.sh
```

This produces `target/macos/Personal Finance Manager.app` containing the native binary and `Info.plist`. Launch the bundled executable from Terminal to provide an interactive TTY.

---

## 3. Continuous Integration Artifacts

The GitHub Actions workflow (`.github/workflows/ci.yml`) runs automatically on `push` and `pull_request`:
- **Test & Release Build Matrix** (`windows-latest`, `ubuntu-latest`, `macos-latest`): runs `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, and `cargo build --release`.
- **Packaging Jobs**: builds and uploads workflow artifacts for the Windows `.exe`, Debian `.deb`, and zipped macOS `.app` bundle.

---

## 4. Upgrading & Uninstalling

- **Upgrading**: Replace the existing binary or install the newer package. On first run, FinTrack-RustPy automatically executes any pending append-only SQLite migrations in `migrations/` without deleting existing data. Creating a backup via **Tools → Backup Database** before upgrading is recommended.
- **Uninstalling**: Remove the binary or uninstall the OS package. If you also want to erase your financial records, manually delete the application-data directory shown in **Settings → Database Info** along with any backup or CSV files.
