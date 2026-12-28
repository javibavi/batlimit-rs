use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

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
const POWER_SUPPLY_DIR: &str = "/sys/class/power_supply";
const START_THRESHOLD_FILES: &[&str] = &[
    "charge_control_start_threshold",
    "charge_start_threshold",
];
const STOP_THRESHOLD_FILES: &[&str] = &[
    "charge_control_end_threshold",
    "charge_stop_threshold",
];

// Function to read the battery information for a given battery name
pub fn read_battery_info(battery_dir: &Path) -> std::io::Result<BatteryInfo> {
    // 1. Read and parse uevent into a quick lookup map
    let uevent_text = fs::read_to_string(battery_dir.join("uevent"))?;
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

// Discover batteries in the system dynamically by checking the /sys/class/power_supply/ directory
pub fn discover_batteries() -> std::io::Result<Vec<PathBuf>> {
    // Initialize an empty vector to hold the names of discovered batteries
    let mut batteries = Vec::new();

    // Iterate over the entries in the /sys/class/power_supply directory
    for entry in fs::read_dir(POWER_SUPPLY_DIR)? {
        // Get the path of the current entry
        let path = entry?.path();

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
