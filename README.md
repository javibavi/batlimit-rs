# batlimit-rs

A command-line interface written in Rust for checking Linux battery status, health, and charge thresholds via sysfs (`/sys/class/power_supply`).

> **Status:** Early development. Battery discovery and basic status reporting work today; threshold configuration, health metrics, and a TUI are planned.

## Current Features

- Dynamically discovers laptop/system batteries under `/sys/class/power_supply` (skips non-battery supplies, peripheral batteries with `scope = Device`, and empty battery bays with `present = 0`).
- Reads `uevent` metadata and charge threshold files (supports both `charge_control_*_threshold` and legacy `charge_*_threshold` names).
- Displays a readable summary per battery via the `status` subcommand.

## Requirements

- Linux with `/sys/class/power_supply` sysfs entries
- Rust toolchain with Cargo (Rust 2024 edition)

## Usage

Check battery status:

```sh
cargo run -- status
```

Example output:

```text
BAT0:
  Status:          Not charging
  Capacity:        62%
  Start threshold: N/A
  Stop threshold:  40%
```

A `set <threshold>` subcommand is stubbed in the CLI and is not yet implemented:

```sh
cargo run -- set 80
```

## Project Structure

- `src/error.rs` — Structured error types (`BatlimitError`)
- `src/lib.rs` — Battery discovery and sysfs reading/parsing
- `src/main.rs` — CLI definition (`clap`), exit codes, and output formatting

## Roadmap

### 1. Core Status & CLI Foundations
- [x] Dynamic battery discovery under `/sys/class/power_supply`
- [x] Basic `status` output (status, capacity, start/stop thresholds)
- [x] Structured error types (using `thiserror`) and cleaner exit codes
- [ ] Unit tests using mock sysfs directory trees

### 2. Battery Health & Detailed Metrics
- [ ] Health / wear calculation from design vs. full-charge capacity
- [ ] Cycle count, power draw, voltage, and temperature (when exposed by hardware)
- [ ] Estimated time remaining to full / empty

### 3. Charge Threshold Control
- [ ] Implement `set` for start and stop charge thresholds
- [ ] Input validation and clear handling for unsupported hardware or insufficient permissions
- [ ] Optional persistence across reboots (e.g., systemd unit or udev rules)

### 4. Output & Scripting Ergonomics
- [ ] Optional machine-readable output (e.g., JSON) for status bars and scripts
- [ ] Filtering by specific battery name
- [ ] Profiles or config file for preferred limits

### 5. Interactive TUI
- [ ] Terminal user interface for live battery monitoring
- [ ] At-a-glance health, charge state, and power draw views
- [ ] Interactive threshold editing
