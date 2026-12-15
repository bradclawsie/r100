use topcoat::{
    Result,
    context::Cx,
    metadata::{Metadata},
    router::{{error::RouterErrorExt}, href, page, path_param},
    view::{View, view},
};

use crate::model::{find_issue, sample_issues};
use crate::state::{load_issue};

path_param!(pub issue_id: u32 else bad_request);

#[page("/")]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let issues = sample_issues();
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
        let issue = load_issue(cx, id).ok_or_not_found()?;
        Ok(Metadata::new()
            .title(format!("Issue Tracker: Issue #{id} - {}", issue.title)))
    })
))]
pub async fn issue_detail(cx: &Cx) -> Result<impl View> {
    let id = *issue_id(cx)?;
    let issues = sample_issues();
    let issue = find_issue(id, &issues).ok_or_not_found()?;
    let issue_id = issue.id;
    let issue_title = issue.title.clone();
    let issue_description = issue.description.clone();
    let status = issue.status();
    Ok(view! {
        <h1>"Issue #" (issue_id)</h1>
        <h2>(issue_title)</h2>
        <b>(issue_description)</b>
        <p>"Status:" (status)</p>
    })
}
