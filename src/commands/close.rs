use anyhow::{anyhow, Result};
use crate::models::{Status, TaskStore};
use crate::store;

pub fn run(store: &mut TaskStore, id: u32) -> Result<()> {
    let issue = store.find_issue_mut(id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    issue.status = Status::Closed;
    store::save(store)?;
    println!("Closed issue #{}", id);
    Ok(())
}
