use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Deduplication window in seconds for consecutive visits to the same URL.
pub const DEDUPE_WINDOW_SECS: u64 = 5;

/// A single visited-page record stored in browsing history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visited_at: u64,
}

/// Persistent store for browsing history backed by JSON on disk.
#[derive(Debug, Clone)]
pub struct HistoryStore {
    path: PathBuf,
    entries: Vec<HistoryEntry>,
}

impl HistoryStore {
    /// Return the default history file path (`~/.config/feather/history.json` on Linux).
    #[must_use]
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("feather")
            .join("history.json")
    }

    /// Load history from the default config path, backing up corrupted JSON to `.bak`.
    #[must_use]
    pub fn load_default() -> Self {
        Self::load_from(Self::default_path())
    }

    /// Load history from `path`. If JSON parsing fails, back up the file to `<path>.bak`.
    #[must_use]
    pub fn load_from(path: PathBuf) -> Self {
        let entries = load_json_or_backup(&path);
        Self { path, entries }
    }

    /// Return current Unix timestamp in seconds.
    #[must_use]
    pub fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    /// Append a history entry unless `url` was recorded within the last 5 seconds.
    ///
    /// Returns `true` if the entry was appended and persisted, `false` if skipped.
    pub fn append(&mut self, url: &str, title: &str, visited_at: u64) -> bool {
        let trimmed_url = url.trim();
        if trimmed_url.is_empty() || trimmed_url == "about:blank" {
            return false;
        }

        let recently_visited = self.entries.iter().rev().any(|entry| {
            entry.url == trimmed_url
                && visited_at.saturating_sub(entry.visited_at) < DEDUPE_WINDOW_SECS
        });
        if recently_visited {
            return false;
        }

        let clean_title = if title.trim().is_empty() {
            trimmed_url.to_string()
        } else {
            title.trim().to_string()
        };

        self.entries.push(HistoryEntry {
            url: trimmed_url.to_string(),
            title: clean_title,
            visited_at,
        });
        self.save();
        true
    }

    /// Return up to `limit` most recent entries, ordered newest-first.
    #[must_use]
    pub fn query_last_n(&self, limit: usize) -> Vec<HistoryEntry> {
        self.entries.iter().rev().take(limit).cloned().collect()
    }

    /// Case-insensitive substring search across URL and title, newest-first.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<HistoryEntry> {
        let needle = query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return self.entries.iter().rev().cloned().collect();
        }
        self.entries
            .iter()
            .rev()
            .filter(|entry| {
                entry.url.to_ascii_lowercase().contains(&needle)
                    || entry.title.to_ascii_lowercase().contains(&needle)
            })
            .cloned()
            .collect()
    }

    /// Remove all history entries matching `url`. Returns `true` if any were removed.
    pub fn remove_url(&mut self, url: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.url != url);
        if self.entries.len() == before {
            false
        } else {
            self.save();
            true
        }
    }

    /// Clear all stored history entries and persist.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.save();
    }

    fn save(&self) {
        if let Some(parent) = self.path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                tracing::warn!(%err, path = %parent.display(), "Failed to create history dir");
                return;
            }
        }
        match serde_json::to_string_pretty(&self.entries) {
            Ok(json) => {
                if let Err(err) = fs::write(&self.path, json) {
                    tracing::warn!(%err, path = %self.path.display(), "Failed to write history file");
                }
            }
            Err(err) => tracing::warn!(%err, "Failed to serialize history"),
        }
    }
}

/// Load a JSON array from `path`, backing up any corrupted payload to `<path>.bak`.
pub(crate) fn load_json_or_backup<T: for<'de> Deserialize<'de>>(path: &Path) -> Vec<T> {
    if !path.exists() {
        return Vec::new();
    }
    let Ok(contents) = fs::read_to_string(path) else {
        return Vec::new();
    };
    if contents.trim().is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Vec<T>>(&contents) {
        Ok(items) => items,
        Err(err) => {
            let mut backup = path.as_os_str().to_os_string();
            backup.push(".bak");
            let backup_path = PathBuf::from(backup);
            tracing::warn!(
                %err,
                path = %path.display(),
                backup = %backup_path.display(),
                "Corrupted JSON file; backing up and starting fresh"
            );
            let _ = fs::rename(path, backup_path);
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("feather_test_history_{name}_{nanos}.json"))
    }

    #[test]
    fn history_append_query_search_and_dedupe() {
        let path = temp_path("basic");
        let mut store = HistoryStore::load_from(path.clone());

        assert!(store.append("https://example.com/", "Example", 1000));
        // Duplicate within 5 seconds should be skipped.
        assert!(!store.append("https://example.com/", "Example", 1004));
        // After 5 seconds, should record again.
        assert!(store.append("https://www.rust-lang.org/", "Rust Language", 1005));
        assert!(store.append("https://github.com/", "GitHub", 1010));

        let last2 = store.query_last_n(2);
        assert_eq!(last2.len(), 2);
        assert_eq!(last2[0].url, "https://github.com/");
        assert_eq!(last2[1].url, "https://www.rust-lang.org/");

        let found = store.search("RUST");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].url, "https://www.rust-lang.org/");

        // Persistence round-trip.
        let reloaded = HistoryStore::load_from(path.clone());
        assert_eq!(reloaded.query_last_n(10).len(), 3);

        assert!(store.remove_url("https://example.com/"));
        assert!(!store.remove_url("https://nonexistent.example/"));
        assert_eq!(store.query_last_n(10).len(), 2);

        store.clear();
        assert_eq!(store.query_last_n(10).len(), 0);
        assert_eq!(HistoryStore::load_from(path.clone()).query_last_n(10).len(), 0);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn history_corrupted_json_creates_bak_and_starts_fresh() {
        let path = temp_path("corrupt");
        fs::write(&path, "{not valid json!!!").expect("write corrupt");

        let store = HistoryStore::load_from(path.clone());
        assert_eq!(store.query_last_n(10), Vec::<HistoryEntry>::new());

        let mut bak = path.as_os_str().to_os_string();
        bak.push(".bak");
        let bak_path = PathBuf::from(bak);
        assert!(bak_path.exists());

        let _ = fs::remove_file(path);
        let _ = fs::remove_file(bak_path);
    }
}
