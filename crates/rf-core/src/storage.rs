//! Centralized storage root for all RustyFiles application-generated files on Windows.

use std::path::{Path, PathBuf};

/// Root directory for all RustyFiles application data, settings, caches, indexes, logs, and temp files on Windows.
pub const ROOT_DIR: &str = r"D:\RustyFiles";

/// Ensures `path` exists on disk (best effort).
pub fn ensure_dir(path: &Path) {
    if !path.exists() {
        let _ = std::fs::create_dir_all(path);
    }
}

/// Returns `D:\RustyFiles` on Windows, creating it automatically if it does not exist.
#[cfg(windows)]
pub fn root_dir() -> PathBuf {
    let dir = PathBuf::from(ROOT_DIR);
    ensure_dir(&dir);
    dir
}

/// Returns the centralized temporary folder (`D:\RustyFiles\temp`) on Windows, creating it if needed.
#[cfg(windows)]
pub fn temp_dir() -> PathBuf {
    let dir = root_dir().join("temp");
    ensure_dir(&dir);
    dir
}

#[cfg(not(windows))]
pub fn temp_dir() -> PathBuf {
    std::env::temp_dir()
}
