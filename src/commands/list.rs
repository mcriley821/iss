use anyhow::Result;
use crate::models::{Status, TaskStore};
use crate::display;

pub fn run(store: &TaskStore, tag: Option<String>, status: String) -> Result<()> {
    let filtered: Vec<_> = store.issues.iter()
        .filter(|issue| {
            let status_match = match status.as_str() {
                "open" => matches!(issue.status, Status::Open),
                "closed" => matches!(issue.status, Status::Closed),
                "all" => true,
                _ => true,
            };

            let tag_match = tag.as_ref()
                .map(|t| issue.tags.iter().any(|tag| tag.eq_ignore_ascii_case(t)))
                .unwrap_or(true);

            status_match && tag_match
        })
        .collect();

    display::print_list(&filtered);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Issue, Status};
    use chrono::Utc;

    fn sample_store() -> TaskStore {
        let mut store = TaskStore::new();
        store.issues.push(Issue {
            id: 1,
            title: "bug 1".to_string(),
            description: String::new(),
            tags: vec!["bug".to_string()],
            status: Status::Open,
            created_at: Utc::now(),
            comments: vec![],
        });
        store.issues.push(Issue {
            id: 2,
            title: "feature 1".to_string(),
            description: String::new(),
            tags: vec!["feature".to_string()],
            status: Status::Closed,
            created_at: Utc::now(),
            comments: vec![],
        });
        store
    }

    #[test]
    fn test_filter_by_status_open() {
        let store = sample_store();
        let open: Vec<_> = store.issues.iter()
            .filter(|i| matches!(i.status, Status::Open))
            .collect();

        assert_eq!(open.len(), 1);
        assert_eq!(open[0].title, "bug 1");
    }

    #[test]
    fn test_filter_by_status_closed() {
        let store = sample_store();
        let closed: Vec<_> = store.issues.iter()
            .filter(|i| matches!(i.status, Status::Closed))
            .collect();

        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].title, "feature 1");
    }

    #[test]
    fn test_filter_by_tag() {
        let store = sample_store();
        let tag_filter = "bug";
        let filtered: Vec<_> = store.issues.iter()
            .filter(|i| i.tags.iter().any(|t| t.eq_ignore_ascii_case(tag_filter)))
            .collect();

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, 1);
    }

    #[test]
    fn test_filter_by_tag_case_insensitive() {
        let store = sample_store();
        let filtered: Vec<_> = store.issues.iter()
            .filter(|i| i.tags.iter().any(|t| t.eq_ignore_ascii_case("BUG")))
            .collect();

        assert_eq!(filtered.len(), 1);
    }
}
