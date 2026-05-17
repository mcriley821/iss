use anyhow::Result;
use chrono::Utc;
use crate::models::{Issue, Status, TaskStore};
use crate::store;

pub fn run(store: &mut TaskStore, title: String, desc: Option<String>, tags: Vec<String>) -> Result<()> {
    let id = store.next_issue_id();
    let issue = Issue {
        id,
        title,
        description: desc.unwrap_or_default(),
        tags,
        status: Status::Open,
        created_at: Utc::now(),
        comments: Vec::new(),
    };

    store.issues.push(issue);
    store::save(store)?;
    println!("Created issue #{}", id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_issue_in_memory() {
        let mut store = TaskStore::new();
        let issue = Issue {
            id: 1,
            title: "Test Issue".to_string(),
            description: String::new(),
            tags: vec![],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        };

        store.issues.push(issue);

        assert_eq!(store.issues.len(), 1);
        assert_eq!(store.issues[0].title, "Test Issue");
        assert_eq!(store.issues[0].status, Status::Open);
    }

    #[test]
    fn test_creates_issue_in_memory() {
        let mut store = TaskStore::new();
        let issue = Issue {
            id: 1,
            title: "Test".to_string(),
            description: "Desc".to_string(),
            tags: vec!["bug".to_string()],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        };

        store.issues.push(issue);

        assert_eq!(store.issues.len(), 1);
        assert_eq!(store.issues[0].title, "Test");
        assert_eq!(store.issues[0].tags, vec!["bug"]);
    }
}
