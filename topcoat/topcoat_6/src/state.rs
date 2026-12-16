use topcoat::Result;
use topcoat::context::{Cx, context, memoize};
use topcoat::router::error::RouterErrorExt;

use crate::model::{Issue, find_issue};

pub struct AppState {
    pub issues: Vec<Issue>,
}

#[memoize(as_ref)]
pub fn load_issue(cx: &Cx, id: u32) -> Result<Issue> {
    eprintln!("Loading issue {id}");

    let state: &AppState = context(cx);

    let issue = find_issue(id, &state.issues)
        .ok_or_not_found()?;

    Ok(issue.clone())
}
