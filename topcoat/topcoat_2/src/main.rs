use topcoat::{
    Result,
    context::Cx,
    router::{module_router, page},
    view::{View, component, view},
};

struct Issue {
    id: u32,
    title: String,
    closed: bool,
}

fn sample_issues() -> Vec<Issue> {
    vec![
        Issue{id:0, title:"issue0".to_string(), closed:false},
        Issue{id:1, title:"issue1".to_string(), closed:true},
        Issue{id:2, title:"issue2".to_string(), closed:false},
    ]

}

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().build())
        .await
        .unwrap();
}

#[component]
async fn app_header(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h1>"Issue Tracker"</h1>
        <p>"A simple issue tracker built with Rust and Topcoat."</p>
    })
}

#[component]
async fn issue_status(cx: &Cx, issue: &Issue) -> Result<impl View> {
    let status = match issue.closed {
        true => "closed",
        _ => "open",
    };
    Ok(view! {
        (status)
    })
}

#[component]
async fn issue_row(cx: &Cx, issue: &Issue) -> Result<impl View> {
    Ok(view!{
        <li>"#" (&issue.id) " - " (&issue.title) " (" issue_status(issue: issue) ")"</li>
    })
}

#[component]
async fn issue_list(cx: &Cx, issues: &[Issue]) -> Result<impl View> {
    Ok(view!{
        <ul>
        for issue in issues {
            issue_row(issue: &issue)
        }
        </ul>
    })
}

#[component]
async fn issue_summary(cx: &Cx, issues: &[Issue]) -> Result<impl View> {
    let open_issues = issues.iter().filter(|x| !x.closed).count();
    Ok(view!{
        <p>"total issues:" (issues.len())</p>
        <p>"open issues:" (open_issues)</p>
        <p>"closed issues:" (issues.len() - open_issues) </p>
    })
} 

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let issues = sample_issues();
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        <title>"Learning Topcoat"</title>
        </head>
        <body>
        app_header()
        issue_summary(issues: &issues)
        <p>
        issue_list(issues: &issues)
        </p>
        </body>
        </html>
    })
}

