use batlimit_rs::{discover_batteries, read_battery_info};
use clap::{Parser, Subcommand};

// CLI defintion for usage:
#[derive(Parser)]
#[command(
    name = "batlimit",
    version = "0.1.0",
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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Status => {
            let batteries = discover_batteries()
                .expect("Failed to discover batteries");

            if batteries.is_empty() {
                println!("No batteries found.");
                return;
            }

            let fmt_percent = |value: Option<u8>| {
                value.map_or_else(|| "N/A".to_string(), |v| format!("{v}%"))
            };

            // Read and print battery information for each discovered battery
            for (i, battery) in batteries.iter().enumerate() {
                if i > 0 {
                    println!();
                }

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
                    Err(err) => {
                        let name = battery
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Unknown");
                        eprintln!("Failed to read {name}: {err}");
                    }
                }
            }
        }
        Commands::Set { threshold } => {
            // Implement the logic to set battery threshold
            println!("Setting battery threshold to {}%", threshold);
        }
    }
}
