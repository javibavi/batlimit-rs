# AGENTS.md — batlimit-rs

Context and conventions for AI assistants (including web chatbots) helping with `batlimit-rs`. If you don't have repository access, ask the user to paste the relevant file(s) from `src/` alongside this document.

## Project Overview

`batlimit-rs` is a Linux Rust CLI (and library) for checking battery status, health, and charge thresholds via sysfs (`/sys/class/power_supply`). The long-term goal includes writing charge limits and adding an interactive TUI.

- **Package:** `batlimit-rs` v0.1.0 (`Cargo.toml`, Rust **edition 2024**)
- **CLI binary name:** `batlimit` (version pulled directly from `Cargo.toml`)
- **Dependencies:** `clap` `4.6.10` (`derive`), `thiserror` `2.0.26`
- **Dev status:** Early development; `status` works, `set <threshold>` is still a stub.
- **Note:** `Cargo.lock` is intentionally tracked in git because this crate builds a binary.

## Repository Layout

- `src/error.rs` — `BatlimitError` enum (`#[derive(Error, Debug)]`):
  - `NoBatteriesFound(PathBuf)`
  - `BatteryNotFound(String)`
  - `PermissionDenied(PathBuf)`
  - `Io { path: PathBuf, #[source] source: std::io::Error }`
- `src/lib.rs` — Library code:
  - Keeps `mod error` private and re-exports `pub use error::BatlimitError;`
  - `map_io_err(path: PathBuf, source: io::Error) -> BatlimitError` maps `ErrorKind::PermissionDenied` to `PermissionDenied` and everything else to `Io`
  - `BatteryInfo { name: String, status: Option<String>, capacity: Option<u8>, start_threshold: Option<u8>, stop_threshold: Option<u8> }`
  - `read_battery_info(battery_dir: &Path) -> Result<BatteryInfo, BatlimitError>`
  - `discover_batteries(base_dir: &Path) -> Result<Vec<PathBuf>, BatlimitError>` (already path-injectable for testing)
  - `read_trimmed(path: &Path) -> Option<String>`
- `src/main.rs` — CLI entrypoint:
  - `POWER_SUPPLY_DIR = "/sys/class/power_supply"`
  - `Commands`: `Status` (implemented), `Set { threshold: u8 }` (stub)
  - `exit_code_for(&BatlimitError) -> ExitCode`
  - `main() -> ExitCode` calls `run()` and only prints `error: {err}` on `Err`
  - `run() -> Result<ExitCode, BatlimitError>`
- `README.md` — Project description, usage, and 5-phase roadmap.
- `.gitignore` — Ignores `/target/`, coverage/profiling outputs, `.env*`, editor/OS files.

## Key Design Decisions & Invariants

1. **Missing thresholds are NOT errors.**
   - `START_THRESHOLD_FILES`: `charge_control_start_threshold`, `charge_start_threshold`
   - `STOP_THRESHOLD_FILES`: `charge_control_end_threshold`, `charge_stop_threshold`
   - Missing or non-numeric threshold files (and missing/non-numeric capacity) become `None`, display as `N/A`, and exit `0`.
2. **Unreadable/missing `<battery>/uevent` IS an error.**
   - `read_battery_info` returns `Err(BatlimitError::...)`.
   - In `Commands::Status`, the CLI logs `Failed to read <name>: <err>` to `stderr`, continues printing any remaining batteries, records the first failure's exit code in `failure_code: Option<ExitCode>` (`std::process::ExitCode` does not implement `PartialEq`), and returns `Ok(exit_code)` so `main()` does not double-print the error.
3. **Exit codes:**
   - `0` — Success (including when optional thresholds are missing)
   - `2` — `NoBatteriesFound` or `BatteryNotFound`
   - `13` — `PermissionDenied` (`EACCES`)
   - `1` (`ExitCode::FAILURE`) — Other errors (`Io`, etc.)
4. **Battery discovery rules (`discover_batteries`):**
   - Skip non-directories.
   - Require `type == "Battery"`.
   - Skip peripheral batteries where `scope == "Device"`.
   - Skip empty bays where `present == "0"`.
   - Push the discovered entry `path` directly and sort the returned `Vec<PathBuf>`.
5. **Sample `status` output:**
   ```text
   BAT0:
     Status:          Not charging
     Capacity:        62%
     Start threshold: N/A
     Stop threshold:  40%
   ```

## Current Roadmap Status

From `README.md`:

- **Phase 1 — Core Status & CLI Foundations**
  - [x] Dynamic battery discovery under `/sys/class/power_supply`
  - [x] Basic `status` output (status, capacity, start/stop thresholds)
  - [x] Structured error types (`thiserror`) and cleaner exit codes
  - [ ] **Next step:** Unit tests using mock sysfs directory trees (`discover_batteries` already accepts `base_dir: &Path`; `read_battery_info` accepts `battery_dir: &Path`)
- **Phase 2:** Battery health & detailed metrics (design vs. full capacity, cycle count, power draw, voltage, temp, ETA)
- **Phase 3:** Charge threshold control (`set` start/stop, validation, permissions, optional persistence)
- **Phase 4:** Output & scripting ergonomics (JSON, battery filter, config/profiles)
- **Phase 5:** Interactive TUI

## Conventions for Assistants

- Target **Rust 2024 edition** idioms (e.g., inline format args like `"{v}%"`).
- Keep changes small, focused, and consistent with `BatlimitError` and `exit_code_for`.
- Add brief comments explaining *why* on non-obvious changes.
- Preserve the distinction between optional sysfs files (`Option` / `N/A` / exit `0`) and required files like `uevent` (`Err` / non-zero exit).
- Don't assume `set` is implemented, and call out any new crate dependencies (such as `tempfile` under `[dev-dependencies]` for unit tests).
- Verify suggestions with `cargo check`, `cargo test`, and `cargo run -- status`.
- Use conventional commit prefixes when suggesting commits (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).
