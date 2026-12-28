// Keep the `error` module private and re-export `BatlimitError` at the crate root
// so callers can import it directly as `batlimit_rs::BatlimitError`.
mod error;
pub use error::BatlimitError;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Maps an `io::Error` on a sysfs path into a `BatlimitError` so callers
/// know which path failed and can distinguish permission errors from other I/O failures.
fn map_io_err(path: PathBuf, source: io::Error) -> BatlimitError {
    match source.kind() {
        io::ErrorKind::PermissionDenied => BatlimitError::PermissionDenied(path),
        _ => BatlimitError::Io { path, source },
    }
}

#[derive(Debug, Clone)]
// Struct to hold battery information
pub struct BatteryInfo {
    pub name: String,
    pub status: Option<String>,
    pub capacity: Option<u8>,
    pub start_threshold: Option<u8>,
    pub stop_threshold: Option<u8>,
}

// Constants for power supply directory and threshold files
const START_THRESHOLD_FILES: &[&str] =
    &["charge_control_start_threshold", "charge_start_threshold"];
const STOP_THRESHOLD_FILES: &[&str] = &["charge_control_end_threshold", "charge_stop_threshold"];

// Function to read the battery information for a given battery name
pub fn read_battery_info(battery_dir: &Path) -> Result<BatteryInfo, BatlimitError> {
    // 1. Read and parse uevent into a quick lookup map
    // (Keep the path in a binding so we can attach it to `BatlimitError` if reading fails.)
    let uevent_path = battery_dir.join("uevent");
    let uevent_text =
        fs::read_to_string(&uevent_path).map_err(|source| map_io_err(uevent_path, source))?;
    let uevent: HashMap<&str, &str> = uevent_text
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(k, v)| (k, v.trim()))
        .collect();

    // 2. Small local closure to grab the first existing threshold file as a u8
    let read_threshold = |candidates: &[&str]| -> Option<u8> {
        candidates
            .iter()
            .find_map(|name| fs::read_to_string(battery_dir.join(name)).ok())
            .and_then(|s| s.trim().parse::<u8>().ok())
    };

    // 3. Populate and return the struct
    let name = uevent
        .get("POWER_SUPPLY_NAME")
        .map(|s| s.to_string())
        .or_else(|| {
            battery_dir
                .file_name()
                .and_then(|n| n.to_str())
                .map(String::from)
        })
        .unwrap_or_else(|| "Unknown".to_string());

    Ok(BatteryInfo {
        name,
        status: uevent.get("POWER_SUPPLY_STATUS").map(|s| s.to_string()),
        capacity: uevent
            .get("POWER_SUPPLY_CAPACITY")
            .and_then(|s| s.parse::<u8>().ok()),
        start_threshold: read_threshold(START_THRESHOLD_FILES),
        stop_threshold: read_threshold(STOP_THRESHOLD_FILES),
    })
}

// Helper function to read a file and trim whitespace
fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

// Discover batteries in the system dynamically by checking the given power supply directory
pub fn discover_batteries(base_dir: &Path) -> Result<Vec<PathBuf>, BatlimitError> {
    // Initialize an empty vector to hold the names of discovered batteries
    let mut batteries = Vec::new();

    // Iterate over the entries in the power supply directory, attaching `base_dir` to any I/O error
    let entries =
        fs::read_dir(base_dir).map_err(|source| map_io_err(base_dir.to_path_buf(), source))?;
    for entry in entries {
        // Get the path of the current entry
        let path = entry
            .map_err(|source| map_io_err(base_dir.to_path_buf(), source))?
            .path();

        if !path.is_dir() {
            continue; // Skip if it's not a directory
        }

        if read_trimmed(&path.join("type")).as_deref() != Some("Battery") {
            continue; // Skip if the type is not "Battery"
        }

        // Determine if the battery powers the laptop or some other device by checking the "scope" file
        if let Some("Device") = read_trimmed(&path.join("scope")).as_deref() {
            continue;
        }

        // skip empty battery bays
        if read_trimmed(&path.join("present")).as_deref() == Some("0") {
            continue;
        }

        // If all checks pass, add the battery path to the vector
        batteries.push(path);
    }

    batteries.sort(); // Sort the battery names for consistent ordering

    // Return the vector of discovered battery names
    Ok(batteries)
}
