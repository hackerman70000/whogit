#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]

use crate::contributor::ContributorMap;
use indicatif::{ProgressBar, ProgressStyle};
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn extract_from_git_log(repo: &Path, include_committer: bool, show_noreply: bool) -> Result<ContributorMap, String> {
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg}")
            .expect("Invalid template"),
    );
    spinner.set_message("Scanning commits...");
    spinner.enable_steady_tick(std::time::Duration::from_millis(100));

    let format = if include_committer {
        "%an|%ae|%cn|%ce"
    } else {
        "%an|%ae"
    };

    let repo_str = repo.to_str().ok_or("Invalid repository path")?;

    let output = Command::new("git")
        .args(["-C", repo_str, "log", &format!("--format={format}")])
        .output()
        .map_err(|e| format!("Failed to execute git log: {e}"))?;

    if !output.status.success() {
        spinner.finish_and_clear();
        return Err(format!(
            "git log failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let log_output = String::from_utf8_lossy(&output.stdout);
    let mut contributor_map = ContributorMap::with_show_noreply(show_noreply);
    let mut commit_counts: HashMap<String, usize> = HashMap::new();

    for line in log_output.lines() {
        let parts: Vec<&str> = line.split('|').collect();

        if parts.len() >= 2 {
            let author_name = parts[0];
            let author_email = parts[1].to_lowercase();

            contributor_map.add(&author_email, author_name);
            *commit_counts.entry(author_email).or_insert(0) += 1;
        }

        if include_committer && parts.len() >= 4 {
            let committer_name = parts[2];
            let committer_email = parts[3].to_lowercase();

            contributor_map.add(&committer_email, committer_name);
        }
    }

    contributor_map.build_contributors(&commit_counts);
    spinner.finish_and_clear();
    Ok(contributor_map)
}

pub fn extract_from_patch_file(file: &Path, show_noreply: bool) -> Result<ContributorMap, String> {
    let content = fs::read_to_string(file)
        .map_err(|e| format!("Failed to read patch file: {e}"))?;

    extract_from_patch_content(&content, show_noreply)
}

pub fn extract_from_patch_content(content: &str, show_noreply: bool) -> Result<ContributorMap, String> {
    let mut contributor_map = ContributorMap::with_show_noreply(show_noreply);
    let mut commit_counts: HashMap<String, usize> = HashMap::new();

    let from_regex = Regex::new(r"^From:\s*(.+?)\s*<([^>]+)>").expect("Invalid regex");
    let author_regex = Regex::new(r"^Author:\s*(.+?)\s*<([^>]+)>").expect("Invalid regex");
    let signed_off_regex = Regex::new(r"^Signed-off-by:\s*(.+?)\s*<([^>]+)>").expect("Invalid regex");
    let reviewed_regex = Regex::new(r"^Reviewed-by:\s*(.+?)\s*<([^>]+)>").expect("Invalid regex");
    let acked_regex = Regex::new(r"^Acked-by:\s*(.+?)\s*<([^>]+)>").expect("Invalid regex");
    let co_authored_regex = Regex::new(r"^Co-authored-by:\s*(.+?)\s*<([^>]+)>").expect("Invalid regex");

    for line in content.lines() {
        let line = line.trim();

        for regex in [
            &from_regex,
            &author_regex,
            &signed_off_regex,
            &reviewed_regex,
            &acked_regex,
            &co_authored_regex,
        ] {
            if let Some(caps) = regex.captures(line) {
                let name = caps.get(1).map_or("", |m| m.as_str());
                let email = caps.get(2).map_or("", |m| m.as_str()).to_lowercase();

                contributor_map.add(&email, name);

                if from_regex.is_match(line) || author_regex.is_match(line) {
                    *commit_counts.entry(email).or_insert(0) += 1;
                }
            }
        }
    }

    contributor_map.build_contributors(&commit_counts);
    Ok(contributor_map)
}

pub fn generate_and_extract_patches(repo: &Path, range: &str, show_noreply: bool) -> Result<ContributorMap, String> {
    let repo_str = repo.to_str().ok_or("Invalid repository path")?;

    let output = Command::new("git")
        .args(["-C", repo_str, "format-patch", "--stdout", range])
        .output()
        .map_err(|e| format!("Failed to execute git format-patch: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "git format-patch failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let patch_content = String::from_utf8_lossy(&output.stdout);
    extract_from_patch_content(&patch_content, show_noreply)
}
