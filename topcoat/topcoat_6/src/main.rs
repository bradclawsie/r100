use topcoat::router::Router;
use topcoat_6::model::{sample_issues, sample_comments};
use topcoat_6::pages::{home, about, issue_detail};
use topcoat_6::layouts::{root_layout, issues_layout};
use topcoat_6::state::{AppState};

#[tokio::main]
async fn main() {
    let state = AppState {
        issues: sample_issues(),
        comments: sample_comments(),
    };
    
    let router = Router::builder()
        .with(state)
        .layout(root_layout)
        .layout(issues_layout)
        .page(home)
        .page(about)
        .page(issue_detail)
        .build();

    topcoat::start(router).await.unwrap();
}
