use anyhow::{anyhow, Result};
use std::process::Command;
use crate::models::TaskStore;
use crate::store;

pub fn run(store: &mut TaskStore, id: u32, title: Option<String>, desc: Option<String>) -> Result<()> {
    let issue = store.find_issue_mut(id)
        .ok_or_else(|| anyhow!("Issue #{} not found", id))?;

    if let Some(new_title) = title {
        issue.title = new_title;
    } else if let Some(new_desc) = desc {
        issue.description = new_desc;
    } else {
        let json = serde_json::json!({
            "title": issue.title,
            "description": issue.description,
        });

        let edited = open_editor(&json.to_string())?;
        let new_data: serde_json::Value = serde_json::from_str(&edited)?;

        issue.title = new_data["title"].as_str()
            .ok_or_else(|| anyhow!("Invalid JSON: missing title"))?
            .to_string();
        issue.description = new_data["description"].as_str()
            .ok_or_else(|| anyhow!("Invalid JSON: missing description"))?
            .to_string();
    }

    store::save(store)?;
    println!("Updated issue #{}", id);
    Ok(())
}

fn open_editor(content: &str) -> Result<String> {
    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .unwrap_or_else(|_| "vi".to_string());

    let tmp_file = std::env::temp_dir().join(format!("iss-edit-{}.json", std::process::id()));
    std::fs::write(&tmp_file, content)?;

    let status = Command::new(&editor)
        .arg(&tmp_file)
        .status()?;

    if !status.success() {
        return Err(anyhow!("Editor exited with non-zero status"));
    }

    let result = std::fs::read_to_string(&tmp_file)?;
    let _ = std::fs::remove_file(&tmp_file);

    Ok(result)
}
