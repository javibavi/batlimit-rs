use batlimit_rs::{BatlimitError, discover_batteries, read_battery_info};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const POWER_SUPPLY_DIR: &str = "/sys/class/power_supply";

#[derive(Parser)]
#[command(
    name = "batlimit",
    version, // pulls directly from Cargo.toml so you never have to keep it in sync
    about = "A CLI tool to limit battery usage on Linux systems."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    Set { threshold: u8 },
}

// Map an application error to a process exit code.
// Shared between `main()` and per-battery failures in `run()`.
fn exit_code_for(err: &BatlimitError) -> ExitCode {
    match err {
        // ENOENT-style exit code when no matching battery/supply is present
        BatlimitError::NoBatteriesFound(_) | BatlimitError::BatteryNotFound(_) => {
            ExitCode::from(2)
        }
        // EACCES exit code when sysfs requires elevated permissions
        BatlimitError::PermissionDenied(_) => ExitCode::from(13),
        _ => ExitCode::FAILURE,
    }
}

// Main entry point for the CLI application
fn main() -> ExitCode {
    match run() {
        // `run()` returns an `ExitCode` directly when errors have already been reported
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            exit_code_for(&err)
        }
    }
}

// Run the CLI application logic based on the parsed command-line arguments.
// Returns `Ok(ExitCode)` so partial failures (e.g., one unreadable battery) can
// print errors inline and exit non-zero without `main()` printing them a second time.
fn run() -> Result<ExitCode, BatlimitError> {
    // Parse command-line arguments using clap
    let cli = Cli::parse();

    // Match on the command provided by the user and execute the corresponding logic
    match cli.command {
        Commands::Status => {
            let batteries = discover_batteries(Path::new(POWER_SUPPLY_DIR))?;

            // If no batteries were found, return an error
            if batteries.is_empty() {
                return Err(BatlimitError::NoBatteriesFound(PathBuf::from(
                    POWER_SUPPLY_DIR,
                )));
            }

            // Helper function to format battery percentage values for display
            let fmt_percent =
                |value: Option<u8>| value.map_or_else(|| "N/A".to_string(), |v| format!("{v}%"));

            // Track the first failure's exit code while still reporting remaining batteries.
            // Uses `Option<ExitCode>` because `ExitCode` does not implement `PartialEq`.
            let mut failure_code: Option<ExitCode> = None;

            // Iterate over each discovered battery and display its information
            for (i, battery) in batteries.iter().enumerate() {
                if i > 0 {
                    println!();
                }

                // Read battery information and handle any errors that occur
                match read_battery_info(battery) {
                    Ok(info) => {
                        println!("{}:", info.name);
                        println!(
                            "  Status:          {}",
                            info.status.as_deref().unwrap_or("Unknown")
                        );
                        println!("  Capacity:        {}", fmt_percent(info.capacity));
                        println!("  Start threshold: {}", fmt_percent(info.start_threshold));
                        println!("  Stop threshold:  {}", fmt_percent(info.stop_threshold));
                    }
                    // If reading battery information fails, log it and remember the exit code,
                    // while continuing to process any remaining batteries
                    Err(err) => {
                        let name = battery
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Unknown");
                        eprintln!("Failed to read {name}: {err}");
                        // Preserve the first failure's exit code if multiple batteries fail to read
                        failure_code.get_or_insert_with(|| exit_code_for(&err));
                    }
                }
            }
            // Exit non-zero if any battery's `uevent` failed to read; missing thresholds still exit 0
            Ok(failure_code.unwrap_or(ExitCode::SUCCESS))
        }
        Commands::Set { threshold } => {
            // Stubbed until Phase 3
            println!("Setting battery threshold to {threshold}%");
            Ok(ExitCode::SUCCESS)
        }
    }
}
