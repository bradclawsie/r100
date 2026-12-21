use topcoat::{
    Result,
    context::{Cx, context},
    metadata::{Metadata},
    router::{href, page, path_param},
    view::{error_boundary, suspense, View, view},
};

use crate::components::{issue_content, issue_comments, comment_form};
use crate::state::{load_issue, AppState};

path_param!(pub issue_id: u32 else bad_request);

#[page("/")]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let state: &AppState = context(cx);
    let issues = &state.issues;
    let open_issues = issues.iter().filter(|x| !x.closed).count();
    let closed_issues = issues.len() - open_issues;
    Ok(view! {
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
    })
}

#[page("/about", with(
    Metadata::new().title("Issue Tracker: About")
))]
pub async fn about(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <p>"Built by Brad and Codex."</p>
    })
}

#[page("/issues/{issue_id}", with(
    Metadata::from_fn(async |cx| {
        let id = *issue_id(cx)?;
        let issue = load_issue(cx, id).await?;
        Ok(Metadata::new()
            .title(format!("Issue Tracker: Issue #{id} - {}", issue.title)))
    })
))]
pub async fn issue_detail(cx: &Cx) -> Result<impl View> {
    let id = *issue_id(cx)?;
    Ok(view! {
        issue_content(id: id)
    
        error_boundary(
            fallback: |error| {
                eprintln!("Failed to load comments: {error}");

                Ok(view! {
                    <p>"Comments are temporarily unavailable."</p>
                })
            },
            
            suspense(
                fallback: view! {
                    <p>"loading comments..."</p>
                },
                issue_comments(issue_id: id)
            )
        )

        comment_form(id: id)
    })
}

