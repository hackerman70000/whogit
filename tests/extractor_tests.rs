use whogit::extractor::extract_from_patch_content;

#[test]
fn extracts_contributors_from_patch() {
    let patch_content = r#"
From: John Doe <john@example.com>
Subject: [PATCH] Fix something

Author: John Doe <john@example.com>
Signed-off-by: Jane Smith <jane@example.com>
Co-authored-by: Bob Wilson <bob@example.com>
"#;

    let result = extract_from_patch_content(patch_content, false).unwrap();
    assert_eq!(result.contributors.len(), 3);

    let emails: Vec<&str> = result.contributors.iter().map(|c| c.email.as_str()).collect();
    assert!(emails.contains(&"john@example.com"));
    assert!(emails.contains(&"jane@example.com"));
    assert!(emails.contains(&"bob@example.com"));
}

#[test]
fn extracts_reviewed_by() {
    let patch_content = "Reviewed-by: Reviewer Name <reviewer@example.com>\n";

    let result = extract_from_patch_content(patch_content, false).unwrap();
    assert_eq!(result.contributors.len(), 1);
    assert_eq!(result.contributors[0].email, "reviewer@example.com");
}

#[test]
fn extracts_acked_by() {
    let patch_content = "Acked-by: Acker Name <acker@example.com>\n";

    let result = extract_from_patch_content(patch_content, false).unwrap();
    assert_eq!(result.contributors.len(), 1);
    assert_eq!(result.contributors[0].email, "acker@example.com");
}

#[test]
fn handles_empty_content() {
    let result = extract_from_patch_content("", false).unwrap();
    assert!(result.contributors.is_empty());
}

#[test]
fn normalizes_email_to_lowercase() {
    let patch_content = "From: User <USER@EXAMPLE.COM>\n";

    let result = extract_from_patch_content(patch_content, false).unwrap();
    assert_eq!(result.contributors[0].email, "user@example.com");
}

#[test]
fn hides_noreply_emails_by_default() {
    let patch_content = "From: User <12345+user@users.noreply.github.com>\n";

    let result = extract_from_patch_content(patch_content, false).unwrap();
    assert!(result.contributors.is_empty());
    assert_eq!(result.hidden_noreply, 1);
}

#[test]
fn shows_noreply_emails_with_flag() {
    let patch_content = "From: User <12345+user@users.noreply.github.com>\n";

    let result = extract_from_patch_content(patch_content, true).unwrap();
    assert_eq!(result.contributors.len(), 1);
    assert_eq!(result.hidden_noreply, 0);
}
