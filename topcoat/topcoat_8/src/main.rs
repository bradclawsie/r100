use topcoat::router::Router;
use topcoat_8::model::{sample_issues, sample_comments};
use topcoat_8::pages::{home, about, issue_detail};
use topcoat_8::layouts::{root_layout, issues_layout};
use topcoat_8::routes::{create_comment};
use topcoat_8::state::{AppState};

use std::sync::Mutex;

#[tokio::main]
async fn main() {
    let state = AppState {
        issues: sample_issues(),
        comments: Mutex::new(sample_comments()),
    };
    
    let router = Router::builder()
        .with(state)
        .layout(root_layout)
        .layout(issues_layout)
        .page(home)
        .page(about)
        .page(issue_detail)
        .route(create_comment)
        .build();

    topcoat::start(router).await.unwrap();
}
