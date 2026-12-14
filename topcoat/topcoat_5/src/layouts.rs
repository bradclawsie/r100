use topcoat::{
    Result,
    context::Cx,
    metadata::{Metadata},
    router::{href, Slot, layout},
    view::{View, view},
};

use crate::components::{header};

#[layout("/", with(
    Metadata::new()
    .title("Issue Tracker")
    .description("An issue tracker built with Rust")
))]
pub async fn root_layout(
    cx: &Cx,
    slot: Slot<'_>,
) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        topcoat::metadata::tags()
        </head>
        <body>
        header()
        <main>
        (slot)
        </main>
        </body>
        </html>
    })
}

#[layout("/issues")]
pub async fn issues_layout(
    cx: &Cx,
    slot: Slot<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section>
        <h2>"Issue Management"</h2>
        (slot)
        </section>
        <p>
        <a href=(href!(
            crate::pages::home,
        ))>"back to issues"</a>
        </p>
    })
} 
