use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub struct Contributor {
    pub email: String,
    pub names: Vec<String>,
    pub commit_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContributorMap {
    pub contributors: Vec<Contributor>,
    pub total_commits: usize,
    pub hidden_noreply: usize,
    #[serde(skip)]
    pub email_to_names: HashMap<String, Vec<String>>,
    #[serde(skip)]
    hidden_emails: HashSet<String>,
    #[serde(skip)]
    show_noreply: bool,
}

impl ContributorMap {
    #[must_use]
    pub fn new() -> Self {
        Self {
            contributors: Vec::new(),
            total_commits: 0,
            hidden_noreply: 0,
            email_to_names: HashMap::new(),
            hidden_emails: HashSet::new(),
            show_noreply: false,
        }
    }

    #[must_use]
    pub fn with_show_noreply(show_noreply: bool) -> Self {
        Self {
            contributors: Vec::new(),
            total_commits: 0,
            hidden_noreply: 0,
            email_to_names: HashMap::new(),
            hidden_emails: HashSet::new(),
            show_noreply,
        }
    }

    pub fn add(&mut self, email: &str, name: &str) {
        let email = email.to_lowercase().trim().to_string();
        let name = name.trim().to_string();

        if email.is_empty() {
            return;
        }

        if !self.show_noreply && email.ends_with("@users.noreply.github.com") {
            if self.hidden_emails.insert(email) {
                self.hidden_noreply += 1;
            }
            return;
        }

        let names = self.email_to_names.entry(email.clone()).or_default();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }

    pub fn build_contributors(&mut self, commit_counts: &HashMap<String, usize>) {
        self.total_commits = commit_counts.values().sum();

        self.contributors = self
            .email_to_names
            .iter()
            .map(|(email, names)| Contributor {
                email: email.clone(),
                names: names.clone(),
                commit_count: *commit_counts.get(email).unwrap_or(&0),
            })
            .collect();

        self.contributors
            .sort_by(|a, b| b.commit_count.cmp(&a.commit_count));
    }
}

impl Default for ContributorMap {
    fn default() -> Self {
        Self::new()
    }
}
