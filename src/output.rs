#![allow(clippy::missing_errors_doc)]

use crate::contributor::ContributorMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

pub fn print_summary(contributor_map: &ContributorMap) {
    println!(
        "Scanned {} commits, found {} unique contributors",
        contributor_map.total_commits,
        contributor_map.contributors.len()
    );

    if contributor_map.hidden_noreply > 0 {
        println!(
            "(hidden {} noreply emails, use --show-noreply to include)",
            contributor_map.hidden_noreply
        );
    }
}

#[must_use]
pub fn generate_json_filename(repo: &str) -> PathBuf {
    let name = repo
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .replace("https://", "")
        .replace("http://", "")
        .replace("git@", "")
        .replace("github.com/", "")
        .replace("github.com:", "")
        .replace("gitlab.com/", "")
        .replace("gitlab.com:", "")
        .replace(['/', ':'], "-");

    let name = if name == "." || name.is_empty() {
        "local".to_string()
    } else {
        name
    };

    PathBuf::from(format!("whogit-{name}.json"))
}

pub fn save_json(contributor_map: &ContributorMap, path: &Path) -> Result<(), String> {
    if path.exists() {
        println!("File {} already exists (previously scanned)", path.display());
        return Ok(());
    }

    let json = serde_json::to_string_pretty(contributor_map)
        .map_err(|e| format!("Failed to serialize JSON: {e}"))?;

    fs::write(path, json).map_err(|e| format!("Failed to write file: {e}"))?;

    println!("Saved JSON to {}", path.display());
    Ok(())
}

const MAX_DISPLAY: usize = 100;

#[must_use]
pub fn format_text(contributor_map: &ContributorMap) -> String {
    let mut output = String::new();
    let total = contributor_map.contributors.len();
    let display_count = total.min(MAX_DISPLAY);

    output.push_str(&"=".repeat(60));
    output.push('\n');

    for contributor in contributor_map.contributors.iter().take(MAX_DISPLAY) {
        let _ = writeln!(output, "\nEmail: {}", contributor.email);
        let _ = writeln!(output, "Commits: {}", contributor.commit_count);

        if contributor.names.is_empty() {
            output.push_str("Names: (none found)\n");
        } else {
            let _ = writeln!(output, "Names: {}", contributor.names.join(", "));
        }

        output.push_str(&"-".repeat(40));
        output.push('\n');
    }

    if total > MAX_DISPLAY {
        let _ = writeln!(
            output,
            "\n... and {} more (use --format json for full list)",
            total - display_count
        );
    }

    output
}
