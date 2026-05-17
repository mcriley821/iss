use anyhow::{anyhow, Result};
use crate::models::TaskStore;
use crate::display;

pub fn run(store: &TaskStore, id: u32) -> Result<()> {
    let issue = store.find_issue(id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    display::print_issue(issue);
    Ok(())
}
