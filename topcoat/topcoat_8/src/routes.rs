use topcoat::{
    Result,
    context::{Cx, context},
    router::{
        href,
        route,
        content::Form,
        error::{SeeOther, see_other, bad_request},
    },
};
use std::collections::HashMap;

use crate::model::{Comment, NewComment};
use crate::state::{load_issue, AppState};
use crate::pages::issue_id;

#[route(POST "/issues/{issue_id}/comments")]
pub async fn create_comment(
    cx: &Cx,
    Form(input): Form<NewComment>,
) -> Result<SeeOther> {
    let id = *issue_id(cx)?;
    let _issue = load_issue(cx, id).await?;
    let state: &AppState = context(cx); 

    {
        let mut comments = state.comments.lock().unwrap();
        let mut comment_id = comments.len() as u32;
        let map: HashMap<u32, bool> = comments
            .iter()
            .map(|n| (n.id, true))
            .collect();
    
        let mut i: usize = 0;
        while map.contains_key(&comment_id) {
            if i == usize::MAX - 1 {
                panic!("loop became deranged somehow");
            }
            comment_id += 1;
            i += 1;
        }

        
        comments.push(
            Comment {
                id: comment_id,
                issue_id: id,
                author: input.author().to_string(),
                body: input.body().to_string(),
            },
        );
    }
    
    let url = href!(
        crate::pages::issue_detail,
        crate::pages::issue_id: id
    ).resolve(cx);

    Ok(see_other(url))
}
