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
        <h1>"Welcome to Topcoat"</h1>
        <p>"My first application."</p>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        <title>"Learning Topcoat"</title>
        </head>
        <body>
        app_header()
        let issues = sample_issues();
        let open_issues = issues.iter().filter(|x| !x.closed).count();
        <p>"total issues:" (issues.len())</p>
        <p>"open issues:" (open_issues)</p>
        <ul>
        for issue in issues {
            <li>(issue.id) "-" (issue.title) "(" (issue.closed.to_string()) ")"</li>
        }
        </ul>
        </body>
        </html>
    })
}

