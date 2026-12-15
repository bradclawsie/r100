use topcoat::router::Router;
use topcoat_5::model::{sample_issues};
use topcoat_5::pages::{home, about, issue_detail};
use topcoat_5::layouts::{root_layout, issues_layout};
use topcoat_5::state::{AppState};

#[tokio::main]
async fn main() {
    let state = AppState {
        issues: sample_issues(),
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
