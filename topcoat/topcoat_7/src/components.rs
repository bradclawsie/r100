use topcoat::{
    Result,
    context::Cx,
    router::{href},
    view::{View, component, view},
};

use crate::state::{load_issue, load_comments};

#[component]
pub async fn header(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <p>
        <a href=(href!(
            crate::pages::home,
        ))>"home"</a>
        " | "
        <a href=(href!(
            crate::pages::about,
        ))>"about"</a>
        </p>
    })
}

#[component]
pub async fn issue_content(
    cx: &Cx,
    id: u32,
) -> Result<impl View> {
    let issue = load_issue(cx, id).await?;

    Ok(view! {
        <h1>"Issue #" (issue.id)</h1>
        <h2>(&issue.title)</h2>
        <p>(&issue.description)</p>
        <p>"Status: " (issue.status())</p>
    })
}

#[component]
pub async fn issue_comments(
    cx: &Cx,
    issue_id: u32,
) -> Result<impl View> {
    let comments= load_comments(cx, issue_id).await?;
    Ok(view!{
        if comments.is_empty() {
            <p>"no comments for this issue"</p>
        } else {
            <ul>
            for comment in comments {
                <li>
                <b>(&comment.author)</b> ":" (&comment.body)
                </li>
            }
            </ul>
        }
    })
}
