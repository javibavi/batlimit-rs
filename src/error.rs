use std::path::PathBuf;
use thiserror::Error;

// Custom error type for the batlimit application
#[derive(Error, Debug)]
pub enum BatlimitError {
    #[error("no system batteries found under {0}")]
    NoBatteriesFound(PathBuf),

    #[error("battery '{0}' not found")]
    BatteryNotFound(String),

    #[error("permission denied accessing {0} (try running with sudo)")]
    PermissionDenied(PathBuf),

    #[error("failed to read sysfs path {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
