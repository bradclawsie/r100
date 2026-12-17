use topcoat::Result;
use topcoat::context::{Cx, context, memoize};
use topcoat::router::error::RouterErrorExt;

use std::time::Duration;
use tokio::time::sleep;

use crate::model::{Issue, find_issue, Comment, find_comments};

pub struct AppState {
    pub issues: Vec<Issue>,
    pub comments: Vec<Comment>,
}

#[memoize(as_ref)]
pub async fn load_issue(cx: &Cx, id: u32) -> Result<Issue> {
    eprintln!("Loading issue {id}");

    sleep(Duration::from_secs(1)).await;
    
    let state: &AppState = context(cx);

    let issue = find_issue(id, &state.issues)
        .ok_or_not_found()?;

    Ok(issue.clone())
}

#[memoize(as_ref)]
pub async fn load_comments(cx: &Cx, issue_id: u32) -> Result<Vec<Comment>> {
    eprintln!("Loading comment for issue {issue_id}");
    
    sleep(Duration::from_millis(1500)).await;

    if issue_id == 3 {
        return Err(
            topcoat::router::error::service_unavailable(2).into()
        );
    }
    
    let state: &AppState = context(cx);

    Ok(find_comments(issue_id, &state.comments).into_iter().cloned().collect())
}
