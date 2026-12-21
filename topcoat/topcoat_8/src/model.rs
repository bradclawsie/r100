use serde::Deserialize;
use strum::Display;

#[derive(Clone)]
pub struct Issue {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub closed: bool,
}

impl Issue {
    pub fn status(&self) -> &'static str {
        if self.closed {
            "Closed"
        } else {
            "Open"
        }
    }
}

pub fn sample_issues() -> Vec<Issue> {
    vec![
        Issue{
            id: 0,
            title: "issue 0".to_string(),
            description: "descrption 0".to_string(),
            closed: false,
        },
        Issue{
            id: 1,
            title: "issue 1".to_string(),
            description: "descrption 1".to_string(),
            closed: true,
        },
        Issue{
            id: 2,
            title: "issue 2".to_string(),
            description: "descrption 2".to_string(),
            closed: true,
        },
        Issue{
            id: 3,
            title: "issue 3".to_string(),
            description: "descrption 3".to_string(),
            closed: false,
        },
        Issue{
            id: 4,
            title: "issue 4".to_string(),
            description: "descrption 4".to_string(),
            closed: false,
        },
        Issue{
            id: 5,
            title: "issue 5".to_string(),
            description: "descrption 5".to_string(),
            closed: true,
        },
    ]
}

pub fn find_issue(id: u32, issues: &[Issue]) -> Option<&Issue> {
    issues.iter().find(|issue| issue.id == id)
}

#[derive(Clone)]
pub struct Comment {
    pub id: u32,
    pub issue_id: u32,
    pub author: String,
    pub body: String,
}

pub fn sample_comments() -> Vec<Comment> {
    vec![
        Comment{
            id: 0,
            issue_id: 0,
            author: "author0".to_string(),
            body: "body0".to_string(),
        },
        Comment{
            id: 1,
            issue_id: 1,
            author: "author1".to_string(),
            body: "body1".to_string(),
                },
        Comment{
            id: 2,
            issue_id: 2,
            author: "author2".to_string(),
            body: "body2".to_string(),
        },
        Comment{
            id: 3,
            issue_id: 3,
            author: "author3".to_string(),
            body: "body3".to_string(),
        },
        Comment{
            id: 4,
            issue_id: 4,
            author: "author4".to_string(),
            body: "body4".to_string(),
        },
        Comment{
            id: 5,
            issue_id: 4,
            author: "author5".to_string(),
            body: "body5".to_string(),
        },
    ]
}

pub fn find_comments(issue_id: u32, comments: &[Comment]) -> Vec<&Comment> {
    comments.iter().filter(|x| x.issue_id == issue_id).collect()
}

#[derive(Debug, Display, PartialEq, Eq)]
pub enum CommentValidationError {
    #[strum(serialize = "Malformed author")]
    MalformedAuthor,
    #[strum(serialize = "Malformed body")]
    MalformedBody,
}

#[derive(Deserialize)]
pub struct RawNewComment {
    author: String,
    body: String,
}

impl RawNewComment {
    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "RawNewComment")]
pub struct NewComment {
    author: String,
    body: String,
}

impl NewComment {
    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}

impl TryFrom<RawNewComment> for NewComment {
    type Error = CommentValidationError;

    fn try_from(raw: RawNewComment) -> Result<NewComment, Self::Error> {
        let author = raw.author().trim();
        let body = raw.body().trim();

        if author.is_empty() || author.chars().count() > 80 {
            return Err(CommentValidationError::MalformedAuthor)
        }
        if body.is_empty() || body.chars().count() > 2000 {
            return Err(CommentValidationError::MalformedBody)
        }

        Ok(NewComment{author: author.to_string(), body: body.to_string()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid() {
        let raw_min = RawNewComment{
            author:"a".to_string(),
            body:"b".to_string(),
        };
        let comment_min = NewComment::try_from(raw_min).unwrap();
        assert_eq!(&comment_min.author(), &"a");
        assert_eq!(&comment_min.body(), &"b");

        let raw_max = RawNewComment{
            author:"a".repeat(80).to_string(),
            body:"b".repeat(2000).to_string(),
        };
        let comment_max = NewComment::try_from(raw_max).unwrap();
        assert_eq!(&comment_max.author(), &"a".repeat(80));
        assert_eq!(&comment_max.body(), &"b".repeat(2000));
    }

    #[test]
    fn test_trimmed() {
        let raw_trimmed = RawNewComment{
            author:" a ".to_string(),
            body:" b ".to_string(),
        };
        let comment_trimmed = NewComment::try_from(raw_trimmed).unwrap();
        assert_eq!(&comment_trimmed.author(), &"a");
        assert_eq!(&comment_trimmed.body(), &"b");
    }

    #[test]
    fn test_empty() {
        let empty_author = RawNewComment{
            author:"".to_string(),
            body:"b".to_string(),
        };
        assert_eq!(
            NewComment::try_from(empty_author).unwrap_err(),
            CommentValidationError::MalformedAuthor
        );

        let empty_body = RawNewComment{
            author:"a".to_string(),
            body:"".to_string(),
        };
        assert_eq!(
            NewComment::try_from(empty_body).unwrap_err(),
            CommentValidationError::MalformedBody
        );
    }

    #[test]
    fn test_exceeds() {
        let exceeds_author = RawNewComment{
            author:"a".repeat(81).to_string(),
            body:"b".to_string(),
        };
        assert_eq!(
            NewComment::try_from(exceeds_author).unwrap_err(),
            CommentValidationError::MalformedAuthor
        );

        let exceeds_body = RawNewComment{
            author:"a".to_string(),
            body:"b".repeat(2001).to_string(),
        };
        assert_eq!(
            NewComment::try_from(exceeds_body).unwrap_err(),
            CommentValidationError::MalformedBody
        );
    }
}
