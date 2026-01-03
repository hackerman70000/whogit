use whogit::git::is_git_url;

#[test]
fn detects_https_url() {
    assert!(is_git_url("https://github.com/user/repo.git"));
    assert!(is_git_url("https://gitlab.com/user/repo"));
}

#[test]
fn detects_http_url() {
    assert!(is_git_url("http://github.com/user/repo.git"));
}

#[test]
fn detects_ssh_url() {
    assert!(is_git_url("git@github.com:user/repo.git"));
    assert!(is_git_url("ssh://git@github.com/user/repo.git"));
}

#[test]
fn detects_git_protocol() {
    assert!(is_git_url("git://github.com/user/repo.git"));
}

#[test]
fn rejects_local_path() {
    assert!(!is_git_url("."));
    assert!(!is_git_url("/path/to/repo"));
    assert!(!is_git_url("./relative/path"));
    assert!(!is_git_url("repo-name"));
}
