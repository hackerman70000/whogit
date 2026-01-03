use whogit::output::generate_json_filename;

#[test]
fn generates_filename_from_github_https() {
    let filename = generate_json_filename("https://github.com/anthropics/claude-cookbooks.git");
    assert_eq!(filename.to_str().unwrap(), "whogit-anthropics-claude-cookbooks.json");
}

#[test]
fn generates_filename_from_github_https_no_git_suffix() {
    let filename = generate_json_filename("https://github.com/user/repo");
    assert_eq!(filename.to_str().unwrap(), "whogit-user-repo.json");
}

#[test]
fn generates_filename_from_gitlab() {
    let filename = generate_json_filename("https://gitlab.com/group/project.git");
    assert_eq!(filename.to_str().unwrap(), "whogit-group-project.json");
}

#[test]
fn generates_filename_from_ssh() {
    let filename = generate_json_filename("git@github.com:user/repo.git");
    assert_eq!(filename.to_str().unwrap(), "whogit-user-repo.json");
}

#[test]
fn generates_filename_for_local_repo() {
    let filename = generate_json_filename(".");
    assert_eq!(filename.to_str().unwrap(), "whogit-local.json");
}

#[test]
fn generates_filename_for_empty_input() {
    let filename = generate_json_filename("");
    assert_eq!(filename.to_str().unwrap(), "whogit-local.json");
}

#[test]
fn handles_trailing_slash() {
    let filename = generate_json_filename("https://github.com/user/repo/");
    assert_eq!(filename.to_str().unwrap(), "whogit-user-repo.json");
}

#[test]
fn handles_nested_paths() {
    let filename = generate_json_filename("https://github.com/org/group/subgroup/repo.git");
    assert_eq!(filename.to_str().unwrap(), "whogit-org-group-subgroup-repo.json");
}
