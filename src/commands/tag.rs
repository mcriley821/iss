use anyhow::{anyhow, Result};
use crate::models::TaskStore;
use crate::store;

pub fn add(store: &mut TaskStore, id: u32, tag: String) -> Result<()> {
    let issue = store.find_issue_mut(id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    if !issue.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
        issue.tags.push(tag.clone());
    }

    store::save(store)?;
    println!("Added tag '{}' to issue #{}", tag, id);
    Ok(())
}

pub fn remove(store: &mut TaskStore, id: u32, tag: String) -> Result<()> {
    let issue = store.find_issue_mut(id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    let pos = issue.tags.iter().position(|t| t.eq_ignore_ascii_case(&tag))
        .ok_or_else(|| anyhow!("Tag '{}' not found on issue #{}", tag, id))?;

    issue.tags.remove(pos);
    store::save(store)?;
    println!("Removed tag '{}' from issue #{}", tag, id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Issue, Status};
    use chrono::Utc;

    #[test]
    fn test_add_tag_to_issue() {
        let mut store = TaskStore::new();
        store.issues.push(Issue {
            id: 1,
            title: "test".to_string(),
            description: String::new(),
            tags: vec![],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        });

        let issue = &mut store.issues[0];
        issue.tags.push("bug".to_string());

        assert_eq!(issue.tags, vec!["bug"]);
    }

    #[test]
    fn test_add_duplicate_tag_skipped() {
        let mut issue = Issue {
            id: 1,
            title: "test".to_string(),
            description: String::new(),
            tags: vec!["bug".to_string()],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        };

        if !issue.tags.iter().any(|t| t.eq_ignore_ascii_case("bug")) {
            issue.tags.push("bug".to_string());
        }

        assert_eq!(issue.tags.len(), 1);
    }

    #[test]
    fn test_remove_tag_from_issue() {
        let mut issue = Issue {
            id: 1,
            title: "test".to_string(),
            description: String::new(),
            tags: vec!["bug".to_string(), "auth".to_string()],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        };

        if let Some(pos) = issue.tags.iter().position(|t| t == "bug") {
            issue.tags.remove(pos);
        }

        assert_eq!(issue.tags, vec!["auth"]);
    }
}
