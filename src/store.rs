use crate::models::TaskStore;
use anyhow::{anyhow, Result};

fn find_root() -> Result<std::path::PathBuf> {
    let cwd = std::env::current_dir()?;

    let root = cwd.ancestors()
        .find(|p| {
            p.read_dir().ok().is_some_and(|mut entries| {
                entries.any(
                    |e| matches!(e, Ok(entry) if entry.file_name().eq_ignore_ascii_case(".git")),
                )
            })
        })
        .map(|p| p.to_path_buf());

    root.ok_or(anyhow!(".git root not found"))
}

pub fn load() -> Result<TaskStore> {
    let root = find_root()?;
    let path = root.join(".tasks.json");

    match std::fs::File::open(&path) {
        Ok(file) => {
            let reader = std::io::BufReader::new(file);
            Ok(serde_json::from_reader::<_, TaskStore>(reader)?)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Ok(TaskStore::new())
        }
        Err(e) => Err(anyhow::anyhow!(e)),
    }
}

pub fn save(store: &TaskStore) -> Result<()> {
    let root = find_root()?;
    let path = root.join(".tasks.json");
    let tmp_path = root.join(".tasks.json.tmp");

    let json = serde_json::to_string_pretty(store)?;
    std::fs::write(&tmp_path, json)?;
    std::fs::rename(&tmp_path, &path)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_missing_file() -> Result<()> {
        let tmpdir = TempDir::new()?;
        std::env::set_current_dir(tmpdir.path())?;

        let git_dir = tmpdir.path().join(".git");
        fs::create_dir_all(&git_dir)?;

        let store = load()?;
        assert_eq!(store.version, "1");
        assert!(store.issues.is_empty());

        Ok(())
    }

    #[test]
    fn test_save_creates_file() -> Result<()> {
        let tmpdir = TempDir::new()?;
        std::env::set_current_dir(tmpdir.path())?;

        let git_dir = tmpdir.path().join(".git");
        fs::create_dir_all(&git_dir)?;

        let mut store = TaskStore::new();
        store.issues.push(crate::models::Issue {
            id: 1,
            title: "test".to_string(),
            description: "test".to_string(),
            tags: vec![],
            status: crate::models::Status::Open,
            created_at: chrono::Utc::now(),
            comments: vec![],
        });

        save(&store)?;

        let loaded = load()?;
        assert_eq!(loaded.issues.len(), 1);
        assert_eq!(loaded.issues[0].title, "test");

        Ok(())
    }

    #[test]
    fn test_atomic_write() -> Result<()> {
        let tmpdir = TempDir::new()?;
        std::env::set_current_dir(tmpdir.path())?;

        let git_dir = tmpdir.path().join(".git");
        fs::create_dir_all(&git_dir)?;

        let store = TaskStore::new();
        save(&store)?;

        let json_path = tmpdir.path().join(".tasks.json");
        assert!(json_path.exists());

        let tmp_path = tmpdir.path().join(".tasks.json.tmp");
        assert!(!tmp_path.exists(), "Temp file should be cleaned up after save");

        Ok(())
    }
}
