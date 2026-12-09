use topcoat::{
    Result,
    context::Cx,
    router::{module_router, page},
    view::{View, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().build())
        .await
        .unwrap();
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
                <h1>"Welcome to Topcoat"</h1>
                <p>"My first application."</p>
            </body>
        </html>
    })
}

