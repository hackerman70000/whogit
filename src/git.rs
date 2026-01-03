#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]

use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

pub struct ClonedRepo {
    pub path: PathBuf,
    _temp_dir: Option<TempDir>,
}

impl ClonedRepo {
    #[must_use]
    pub fn from_path(path: PathBuf) -> Self {
        Self {
            path,
            _temp_dir: None,
        }
    }

    pub fn from_url(url: &str) -> Result<Self, String> {
        let spinner = ProgressBar::new_spinner();
        spinner.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} {msg}")
                .expect("Invalid template"),
        );
        spinner.set_message("Cloning repository...");
        spinner.enable_steady_tick(std::time::Duration::from_millis(100));

        let temp_dir = TempDir::new().map_err(|e| format!("Failed to create temp directory: {e}"))?;
        let path = temp_dir.path().to_path_buf();
        let path_str = path.to_str().ok_or("Invalid temp path")?;

        let output = Command::new("git")
            .args(["clone", "--progress", url, path_str])
            .output()
            .map_err(|e| format!("Failed to execute git clone: {e}"))?;

        spinner.finish_and_clear();

        if !output.status.success() {
            return Err(format!(
                "git clone failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        Ok(Self {
            path,
            _temp_dir: Some(temp_dir),
        })
    }
}

#[must_use]
pub fn is_git_url(input: &str) -> bool {
    input.starts_with("https://")
        || input.starts_with("http://")
        || input.starts_with("git@")
        || input.starts_with("git://")
        || input.starts_with("ssh://")
}

pub fn resolve_repo(input: &str) -> Result<ClonedRepo, String> {
    if is_git_url(input) {
        ClonedRepo::from_url(input)
    } else {
        Ok(ClonedRepo::from_path(PathBuf::from(input)))
    }
}
