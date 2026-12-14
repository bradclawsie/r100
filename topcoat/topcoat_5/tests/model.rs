use std::collections::HashSet;
use topcoat_5::model::*;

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
