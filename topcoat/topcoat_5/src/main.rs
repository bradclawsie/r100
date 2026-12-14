use topcoat::router::Router;
use topcoat_5::pages::{home, about, issue_detail};
use topcoat_5::layouts::{root_layout, issues_layout};

#[tokio::main]
async fn main() {
    let router = Router::builder()
        .layout(root_layout)
        .layout(issues_layout)
        .page(home)
        .page(about)
        .page(issue_detail)
        .build();

    topcoat::start(router).await.unwrap();
}
