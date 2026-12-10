use topcoat::{
    Result,
    context::Cx,
    router::{page},
    view::{View, view},
};

use crate::topcoat_2_component::*;

#[page("/")]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let issues = vec![
        Issue{id:0, title:"issue0".to_string(), closed:false},
        Issue{id:1, title:"issue1".to_string(), closed:true},
        Issue{id:2, title:"issue2".to_string(), closed:false},
        Issue{id:3, title:"issue3".to_string(), closed:true},
        Issue{id:4, title:"issue4".to_string(), closed:false},
    ];
    Ok(view! {
        <!DOCTYPE html>
        <html>
        <head>
        <title>"Learning Topcoat"</title>
        </head>
        <body>
        app_header()
        issue_summary(issues: &issues)
        issue_list(issues: &issues)
        </body>
        </html>
    })
}
