use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

pub struct Issue {
    pub id: u32,
    pub title: String,
    pub closed: bool,
}

#[component]
pub async fn app_header(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h1>"Issue Tracker"</h1>
        <p>"A simple issue tracker built with Rust and Topcoat."</p>
    })
}

#[component]
pub async fn issue_status(cx: &Cx, issue: &Issue) -> Result<impl View> {
    let status = match issue.closed {
        true => "closed",
        _ => "open",
    };
    Ok(view! {
        (status)
    })
}

#[component]
pub async fn issue_row(cx: &Cx, issue: &Issue) -> Result<impl View> {
    Ok(view!{
        <li>"#" (&issue.id) " - " (&issue.title) " (" issue_status(issue: issue) ")"</li>
    })
}

#[component]
pub async fn issue_list(cx: &Cx, issues: &[Issue]) -> Result<impl View> {
    Ok(view!{
        <ul>
        for issue in issues {
            issue_row(issue: issue)
        }
        </ul>
    })
}

#[component]
pub async fn issue_summary(cx: &Cx, issues: &[Issue]) -> Result<impl View> {
    let open_issues = issues.iter().filter(|x| !x.closed).count();
    Ok(view!{
        <p>"total issues:" (issues.len())</p>
        <p>"open issues:" (open_issues)</p>
        <p>"closed issues:" (issues.len() - open_issues) </p>
    })
} 
