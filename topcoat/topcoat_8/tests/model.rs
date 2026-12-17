use std::collections::HashSet;
use topcoat_8::model::*;

#[test]
fn test_find_existing_issue() {
    assert!(find_issue(0, &sample_issues()).is_some_and(|x| x.id == 0));
}

#[test]
fn test_find_missing_issue() {
    assert!(find_issue(99, &sample_issues()).is_none());
}

#[test]
fn test_unique_ids() {
    let issues = sample_issues();
    let mut hs: HashSet<u32>= HashSet::new();
    hs.extend(issues.iter().map(|x| x.id));
    assert_eq!(hs.len(), issues.len());
}

#[test]
fn test_find_comments() {
    let comments = sample_comments();
    let found = find_comments(4, &comments);
    assert_eq!(found.len(), 2);
}

#[test]
fn test_issue_without_comments() {
    assert!(find_comments(5, &sample_comments()).is_empty());
}

#[test]
fn test_comment_ids_unique() {
    let comments = sample_comments();
    let mut hs: HashSet<u32>= HashSet::new();
    hs.extend(comments.iter().map(|x| x.id));
    assert_eq!(hs.len(), comments.len());
}
