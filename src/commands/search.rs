use anyhow::Result;
use crate::models::TaskStore;
use crate::{search, display};

pub fn run(store: &TaskStore, query: String) -> Result<()> {
    let results: Vec<_> = store.issues.iter()
        .filter(|issue| search::matches(issue, &query))
        .collect();

    display::print_search_results(&results, &query);
    Ok(())
}
