use topcoat::{
    Result,
    context::{Cx, context},
    router::{
        route,
        content::Form,
        error::{SeeOther, see_other, bad_request},
    },
};

use crate::model::NewComment;

#[route(POST "/issues/{issue_id}/comments")]
pub async fn create_comment(
    cx: &Cx,
    Form(input): Form<NewComment>,
) -> Result<SeeOther> {
    todo!()
}
