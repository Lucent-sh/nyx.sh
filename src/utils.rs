use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use chrono::Utc;

pub fn log_error(message: &str) {
    let Some(path) = log_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let _write_result = writeln!(file, "{} {message}", Utc::now().to_rfc3339());
}

fn log_path() -> Option<PathBuf> {
    dirs::cache_dir().map(|dir| dir.join("nyx").join("nyx.log"))
}
