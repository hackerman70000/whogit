use std::collections::HashMap;
use whogit::contributor::ContributorMap;

#[test]
fn add_associates_names_with_email() {
    let mut map = ContributorMap::new();
    map.add("test@example.com", "Test User");
    map.add("test@example.com", "Test User 2");
    map.add("TEST@EXAMPLE.COM", "Test User 3");

    assert_eq!(map.email_to_names.len(), 1);
    let names = map.email_to_names.get("test@example.com").unwrap();
    assert_eq!(names.len(), 3);
}

#[test]
fn empty_email_ignored() {
    let mut map = ContributorMap::new();
    map.add("", "Some Name");
    assert_eq!(map.email_to_names.len(), 0);
}

#[test]
fn duplicate_names_not_added() {
    let mut map = ContributorMap::new();
    map.add("test@example.com", "Same Name");
    map.add("test@example.com", "Same Name");

    let names = map.email_to_names.get("test@example.com").unwrap();
    assert_eq!(names.len(), 1);
}

#[test]
fn empty_name_not_added() {
    let mut map = ContributorMap::new();
    map.add("test@example.com", "");

    let names = map.email_to_names.get("test@example.com").unwrap();
    assert!(names.is_empty());
}

#[test]
fn build_contributors_creates_sorted_list() {
    let mut map = ContributorMap::new();
    map.add("few@example.com", "Few Commits");
    map.add("many@example.com", "Many Commits");

    let mut counts = HashMap::new();
    counts.insert("few@example.com".to_string(), 5);
    counts.insert("many@example.com".to_string(), 100);

    map.build_contributors(&counts);

    assert_eq!(map.contributors.len(), 2);
    assert_eq!(map.contributors[0].email, "many@example.com");
    assert_eq!(map.contributors[0].commit_count, 100);
    assert_eq!(map.contributors[1].email, "few@example.com");
    assert_eq!(map.contributors[1].commit_count, 5);
}

#[test]
fn build_contributors_calculates_total() {
    let mut map = ContributorMap::new();
    map.add("a@example.com", "A");
    map.add("b@example.com", "B");

    let mut counts = HashMap::new();
    counts.insert("a@example.com".to_string(), 10);
    counts.insert("b@example.com".to_string(), 20);

    map.build_contributors(&counts);

    assert_eq!(map.total_commits, 30);
}

#[test]
fn with_show_noreply_includes_noreply_emails() {
    let mut map = ContributorMap::with_show_noreply(true);
    map.add("user@users.noreply.github.com", "User");

    assert_eq!(map.email_to_names.len(), 1);
    assert_eq!(map.hidden_noreply, 0);
}

#[test]
fn without_show_noreply_hides_noreply_emails() {
    let mut map = ContributorMap::with_show_noreply(false);
    map.add("user@users.noreply.github.com", "User");

    assert_eq!(map.email_to_names.len(), 0);
    assert_eq!(map.hidden_noreply, 1);
}

#[test]
fn noreply_hidden_count_unique_emails() {
    let mut map = ContributorMap::new();
    map.add("user@users.noreply.github.com", "User");
    map.add("user@users.noreply.github.com", "User Alias");
    map.add("other@users.noreply.github.com", "Other");

    assert_eq!(map.hidden_noreply, 2);
}

#[test]
fn trims_whitespace_from_email_and_name() {
    let mut map = ContributorMap::new();
    map.add("  test@example.com  ", "  Test User  ");

    assert!(map.email_to_names.contains_key("test@example.com"));
    let names = map.email_to_names.get("test@example.com").unwrap();
    assert_eq!(names[0], "Test User");
}

#[test]
fn default_creates_empty_map() {
    let map = ContributorMap::default();
    assert!(map.contributors.is_empty());
    assert_eq!(map.total_commits, 0);
    assert_eq!(map.hidden_noreply, 0);
}
