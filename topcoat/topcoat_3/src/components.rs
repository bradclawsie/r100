use topcoat::{
    Result,
    context::Cx,
    router::{href},
    view::{View, component, view},
};

#[component]
pub async fn header(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <p>
        <a href=(href!(
            crate::pages::home,
        ))>"home"</a>
        " | "
        <a href=(href!(
            crate::pages::about,
        ))>"about"</a>
        </p>
    })
}


