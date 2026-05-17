use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Open,
    Closed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: u32,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Issue {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub status: Status,
    pub created_at: DateTime<Utc>,
    pub comments: Vec<Comment>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskStore {
    pub version: String,
    pub issues: Vec<Issue>,
}

impl TaskStore {
    pub fn new() -> Self {
        TaskStore {
            version: "1".to_string(),
            issues: Vec::new(),
        }
    }

    pub fn next_issue_id(&self) -> u32 {
        self.issues.iter().map(|i| i.id).max().unwrap_or(0) + 1
    }

    pub fn find_issue_mut(&mut self, id: u32) -> Option<&mut Issue> {
        self.issues.iter_mut().find(|i| i.id == id)
    }

    pub fn find_issue(&self, id: u32) -> Option<&Issue> {
        self.issues.iter().find(|i| i.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_taskstore_new() {
        let store = TaskStore::new();
        assert_eq!(store.version, "1");
        assert!(store.issues.is_empty());
    }

    #[test]
    fn test_next_issue_id_empty() {
        let store = TaskStore::new();
        assert_eq!(store.next_issue_id(), 1);
    }

    #[test]
    fn test_next_issue_id_with_issues() {
        let mut store = TaskStore::new();
        store.issues.push(Issue {
            id: 5,
            title: "test".to_string(),
            description: String::new(),
            tags: vec![],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        });
        assert_eq!(store.next_issue_id(), 6);
    }

    #[test]
    fn test_find_issue() {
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

        assert!(store.find_issue(1).is_some());
        assert!(store.find_issue(2).is_none());
    }

    #[test]
    fn test_find_issue_mut() {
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

        if let Some(issue) = store.find_issue_mut(1) {
            issue.title = "updated".to_string();
        }

        assert_eq!(store.issues[0].title, "updated");
    }
}
