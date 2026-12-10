use topcoat::{
    router::{Router},
};

use topcoat_2::topcoat_2_model::home;

#[tokio::main]
async fn main() {
    let router = Router::builder()
        .page(home)
        .build();

    topcoat::start(router).await.unwrap();
}

