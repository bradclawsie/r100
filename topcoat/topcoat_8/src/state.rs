use topcoat::Result;
use topcoat::context::{Cx, context, memoize};
use topcoat::router::error::RouterErrorExt;

use std::sync::Mutex;

use crate::model::{Issue, find_issue, Comment, find_comments};

pub struct AppState {
    pub issues: Vec<Issue>,
    pub comments: Mutex<Vec<Comment>>,
}

#[memoize(as_ref)]
pub async fn load_issue(cx: &Cx, id: u32) -> Result<Issue> {
    eprintln!("Loading issue {id}");

    let state: &AppState = context(cx);

    let issue = find_issue(id, &state.issues)
        .ok_or_not_found()?;

    Ok(issue.clone())
}

#[memoize(as_ref)]
pub async fn load_comments(cx: &Cx, issue_id: u32) -> Result<Vec<Comment>> {
    eprintln!("Loading comment for issue {issue_id}");
    
    let state: &AppState = context(cx);
    let comments = state.comments.lock().unwrap();

    Ok(find_comments(issue_id, &comments).into_iter().cloned().collect())
}
