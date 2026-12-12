use topcoat::router::Router;
use topcoat_3::pages::{home, about, issue_detail};

#[tokio::main]
async fn main() {
    let router = Router::builder()
        .page(home)
        .page(about)
        .page(issue_detail)
        .build();

    topcoat::start(router).await.unwrap();
}
