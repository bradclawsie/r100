#[derive(Clone)]
pub struct Issue {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub closed: bool,
}

impl Issue {
    pub fn status(&self) -> String {
        if self.closed {
            return "Closed".to_string();
        }
        "Open".to_string()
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
    ]
}

pub fn find_issue(id: u32, issues: &[Issue]) -> Option<Issue> {
    match issues.iter().find(|x| x.id == id) {
        Some(issue) => Some(issue.clone()),
        None => None,
    }
}
