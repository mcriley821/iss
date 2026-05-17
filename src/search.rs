use crate::models::Issue;

pub fn matches(issue: &Issue, query: &str) -> bool {
    let q = query.to_lowercase();
    issue.title.to_lowercase().contains(&q)
        || issue.description.to_lowercase().contains(&q)
        || issue
            .comments
            .iter()
            .any(|c| c.body.to_lowercase().contains(&q))
        || issue.tags.iter().any(|t| t.to_lowercase().contains(&q))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Comment, Status};
    use chrono::Utc;

    fn sample_issue() -> Issue {
        Issue {
            id: 1,
            title: "Fix Login Bug".to_string(),
            description: "OAuth is broken".to_string(),
            tags: vec!["bug".to_string(), "auth".to_string()],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        }
    }

    #[test]
    fn test_matches_title() {
        let issue = sample_issue();
        assert!(matches(&issue, "login"));
        assert!(matches(&issue, "LOGIN"));
        assert!(!matches(&issue, "xyz"));
    }

    #[test]
    fn test_matches_description() {
        let issue = sample_issue();
        assert!(matches(&issue, "oauth"));
        assert!(matches(&issue, "broken"));
    }

    #[test]
    fn test_matches_tags() {
        let issue = sample_issue();
        assert!(matches(&issue, "bug"));
        assert!(matches(&issue, "auth"));
    }

    #[test]
    fn test_matches_comments() {
        let mut issue = sample_issue();
        issue.comments.push(Comment {
            id: 1,
            body: "Reproduced on v1.2".to_string(),
            created_at: Utc::now(),
        });

        assert!(matches(&issue, "reproduced"));
        assert!(matches(&issue, "v1.2"));
    }

    #[test]
    fn test_matches_case_insensitive() {
        let issue = sample_issue();
        assert!(matches(&issue, "FIX"));
        assert!(matches(&issue, "LOGIN"));
        assert!(matches(&issue, "Bug"));
    }
}
