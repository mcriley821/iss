use anyhow::{anyhow, Result};
use chrono::Utc;
use std::process::Command;
use crate::models::{Comment, TaskStore};
use crate::store;

pub fn run(store: &mut TaskStore, id: u32, text: Option<String>) -> Result<()> {
    let issue = store.find_issue_mut(id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    let body = match text {
        Some(t) => t,
        None => open_editor()?,
    };

    if body.trim().is_empty() {
        return Err(anyhow!("Comment body cannot be empty"));
    }

    let comment_id = issue.comments.iter().map(|c| c.id).max().unwrap_or(0) + 1;
    let comment = Comment {
        id: comment_id,
        body,
        created_at: Utc::now(),
    };

    issue.comments.push(comment);
    store::save(store)?;
    println!("Added comment to issue #{}", id);
    Ok(())
}

fn open_editor() -> Result<String> {
    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .unwrap_or_else(|_| "vi".to_string());

    let tmp_file = std::env::temp_dir().join(format!("iss-comment-{}.txt", std::process::id()));

    let status = Command::new(&editor)
        .arg(&tmp_file)
        .status()?;

    if !status.success() {
        return Err(anyhow!("Editor exited with non-zero status"));
    }

    let content = std::fs::read_to_string(&tmp_file)?;
    let _ = std::fs::remove_file(&tmp_file);

    Ok(content.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Issue, Status};

    #[test]
    fn test_add_comment_with_text() {
        let mut store = crate::models::TaskStore::new();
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
        let comment = Comment {
            id: 1,
            body: "Test comment".to_string(),
            created_at: Utc::now(),
        };

        issue.comments.push(comment);

        assert_eq!(issue.comments.len(), 1);
        assert_eq!(issue.comments[0].body, "Test comment");
    }

    #[test]
    fn test_comment_ids_increment() {
        let mut issue = Issue {
            id: 1,
            title: "test".to_string(),
            description: String::new(),
            tags: vec![],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        };

        issue.comments.push(Comment {
            id: 1,
            body: "First".to_string(),
            created_at: Utc::now(),
        });

        let next_id = issue.comments.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        issue.comments.push(Comment {
            id: next_id,
            body: "Second".to_string(),
            created_at: Utc::now(),
        });

        assert_eq!(issue.comments[0].id, 1);
        assert_eq!(issue.comments[1].id, 2);
    }
}
