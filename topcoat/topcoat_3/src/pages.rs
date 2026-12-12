use topcoat::{
    Result,
    context::Cx,
    router::{{error::RouterErrorExt}, href, page, path_param},
    view::{View, view},
};

use crate::components::{header};
use crate::model::{find_issue, sample_issues};

path_param!(pub issue_id: u32 else bad_request);

#[page("/")]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let issues = sample_issues();
    let open_issues = issues.iter().filter(|x| !x.closed).count();
    let closed_issues = issues.len() - open_issues;
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        <title>"Issue Tracker: Home"</title>
        </head>
        <body>
        header()
        <h1>"Issue Tracker"</h1>
        <p>
        "Total issues:" (issues.len()) " - "
        "Open:" (open_issues) " - "
        "Closed:" (closed_issues)
        </p>
        <ul>
        for issue in issues {
            <li>
            "#" (issue.id) " "
            <a href=(href!(
                crate::pages::issue_detail,
                crate::pages::issue_id: issue.id
            ))>
            (&issue.title)
            </a>
            " " (issue.status())</li>
        }
        </ul>
        </body>
        </html>
    })
}

#[page("/about")]
pub async fn about(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        <title>"Issue Tracker: About"</title>
        </head>
        <body>
        header()
        <p>"Built by Brad and Codex."</p>
        </body>
        </html>
    })
}

#[page("/issues/{issue_id}")]
pub async fn issue_detail(cx: &Cx) -> Result<impl View> {
    let id = *issue_id(cx)?;
    let issue = find_issue(id, sample_issues()).ok_or_not_found()?;
    let status = issue.status();
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        <title>"Issue Tracker: Issue " (id)</title>
        </head>
        <body>
        header()
        <h1>"Issue #" (issue.id)</h1>
        <h2>(&issue.title)</h2>
        <b>(&issue.description)</b>
        <p>"Status:" (status)</p>
        </body>
        </html>
    })
}
