use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use relaycat_cli::command::SessionKind;
use relaycat_cli::config;
use relaycat_cli::recent_store::RecentStore;

static INDEX_LOCK: Mutex<()> = Mutex::new(());

fn index_path() -> Result<PathBuf, String> {
    Ok(config::config_file_path()
        .map_err(|error| error.to_string())?
        .with_file_name("paired_projects.json"))
}

fn load(path: &Path) -> Result<Vec<PathBuf>, String> {
    match fs::read_to_string(path) {
        Ok(data) => serde_json::from_str(&data).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

fn save(path: &Path, projects: &[PathBuf]) -> Result<(), String> {
    let parent = path.parent().ok_or("invalid pairing index path")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let temporary = parent.join(format!(
        ".paired_projects-{}-{nonce}.tmp",
        std::process::id()
    ));
    let result = (|| {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&temporary)
            .map_err(|error| error.to_string())?;
        serde_json::to_writer(&mut file, projects).map_err(|error| error.to_string())?;
        file.write_all(b"\n").map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        drop(file);
        #[cfg(windows)]
        if path.exists() {
            fs::remove_file(path).map_err(|error| error.to_string())?;
        }
        fs::rename(&temporary, path).map_err(|error| error.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn insert(path: &Path, projects: impl IntoIterator<Item = PathBuf>) -> Result<(), String> {
    let _guard = INDEX_LOCK.lock().map_err(|error| error.to_string())?;
    let mut existing = load(path)?;
    let mut seen: HashSet<PathBuf> = existing.iter().cloned().collect();
    let mut changed = false;
    for project in projects {
        if seen.insert(project.clone()) {
            existing.push(project);
            changed = true;
        }
    }
    if changed {
        save(path, &existing)
    } else {
        Ok(())
    }
}

pub fn remember(project: &Path) -> Result<(), String> {
    insert(
        &index_path()?,
        [project.canonicalize().map_err(|error| error.to_string())?],
    )
}

pub fn preserve_recents(store: &RecentStore) -> Result<(), String> {
    insert(
        &index_path()?,
        store.records().iter().map(|record| record.project.clone()),
    )
}

pub fn known_projects(store: &RecentStore) -> Result<Vec<PathBuf>, String> {
    let _guard = INDEX_LOCK.lock().map_err(|error| error.to_string())?;
    known_projects_from_path(&index_path()?, store)
}

pub fn known_projects_for_cleanup(
    store: &RecentStore,
    needed: bool,
) -> Result<Vec<PathBuf>, String> {
    if needed {
        known_projects(store)
    } else {
        Ok(Vec::new())
    }
}

fn known_projects_from_path(path: &Path, store: &RecentStore) -> Result<Vec<PathBuf>, String> {
    let mut projects = load(path)?;
    let mut seen: HashSet<PathBuf> = projects.iter().cloned().collect();
    for record in store.records() {
        if seen.insert(record.project.clone()) {
            projects.push(record.project.clone());
        }
    }
    Ok(projects)
}

pub fn paired_kinds(project: &Path) -> Result<Vec<SessionKind>, String> {
    let dir = project.join(relaycat_cli::pairing_store::RELAYCAT_DIR);
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut kinds = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name();
        let Some(kind) = name
            .to_str()
            .and_then(|name| name.strip_prefix("session_"))
            .and_then(|name| name.strip_suffix(".json"))
        else {
            continue;
        };
        if let Ok(kind) = SessionKind::new(kind.to_string()) {
            kinds.push(kind);
        }
    }
    Ok(kinds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unrelated_cleanup_does_not_read_a_corrupt_pairing_index() {
        let root = std::env::temp_dir().join(format!(
            "relaycat-corrupt-index-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let index = root.join("paired_projects.json");
        fs::write(&index, "not json").unwrap();
        let store = RecentStore::new(Vec::new());
        assert!(known_projects_from_path(&index, &store).is_err());
        assert!(
            known_projects_for_cleanup(&store, false)
                .unwrap()
                .is_empty()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stored_projects_survive_independent_recent_removal() {
        let root = std::env::temp_dir().join(format!(
            "relaycat-paired-index-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("project/.relaycat")).unwrap();
        let index = root.join("paired_projects.json");
        insert(&index, [root.join("project")]).unwrap();
        assert_eq!(
            known_projects_from_path(&index, &RecentStore::new(Vec::new())).unwrap(),
            vec![root.join("project")]
        );
        fs::write(root.join("project/.relaycat/session_shell.json"), "{}").unwrap();
        assert_eq!(paired_kinds(&root.join("project")).unwrap().len(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
