use anyhow::{anyhow, Result};
use crate::models::TaskStore;
use crate::store;

pub fn run(store: &mut TaskStore, id: u32) -> Result<()> {
    let pos = store.issues.iter().position(|i| i.id == id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    store.issues.remove(pos);
    store::save(store)?;
    println!("Deleted issue #{}", id);
    Ok(())
}
