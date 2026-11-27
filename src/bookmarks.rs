use crate::history::load_json_or_backup;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// A user-saved bookmark record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
    pub added_at: u64,
}

/// Persistent store for bookmarks backed by JSON on disk.
#[derive(Debug, Clone)]
pub struct BookmarkStore {
    path: PathBuf,
    items: Vec<Bookmark>,
}

impl BookmarkStore {
    /// Return the default bookmarks file path (`~/.config/feather/bookmarks.json` on Linux).
    #[must_use]
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("feather")
            .join("bookmarks.json")
    }

    /// Load bookmarks from the default config path, backing up corrupted JSON to `.bak`.
    #[must_use]
    pub fn load_default() -> Self {
        Self::load_from(Self::default_path())
    }

    /// Load bookmarks from `path`. If JSON parsing fails, back up the file to `<path>.bak`.
    #[must_use]
    pub fn load_from(path: PathBuf) -> Self {
        let items = load_json_or_backup(&path);
        Self { path, items }
    }

    /// Return current Unix timestamp in seconds.
    #[must_use]
    pub fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    /// Return `true` if `url` is currently bookmarked.
    #[must_use]
    pub fn contains(&self, url: &str) -> bool {
        let trimmed = url.trim();
        self.items.iter().any(|b| b.url == trimmed)
    }

    /// Add a bookmark, deduplicating by URL. Returns `true` if newly added.
    pub fn add(&mut self, url: &str, title: &str, added_at: u64) -> bool {
        let trimmed_url = url.trim();
        if trimmed_url.is_empty() || trimmed_url == "about:blank" {
            return false;
        }
        if self.contains(trimmed_url) {
            return false;
        }

        let clean_title = if title.trim().is_empty() {
            trimmed_url.to_string()
        } else {
            title.trim().to_string()
        };

        self.items.push(Bookmark {
            url: trimmed_url.to_string(),
            title: clean_title,
            added_at,
        });
        self.save();
        true
    }

    /// Remove any bookmark matching `url`. Returns `true` if removed.
    pub fn remove(&mut self, url: &str) -> bool {
        let trimmed = url.trim();
        let before = self.items.len();
        self.items.retain(|b| b.url != trimmed);
        let removed = self.items.len() != before;
        if removed {
            self.save();
        }
        removed
    }

    /// List all saved bookmarks (most recently added first).
    #[must_use]
    pub fn list(&self) -> Vec<Bookmark> {
        self.items.iter().rev().cloned().collect()
    }

    fn save(&self) {
        if let Some(parent) = self.path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                tracing::warn!(%err, path = %parent.display(), "Failed to create bookmarks dir");
                return;
            }
        }
        match serde_json::to_string_pretty(&self.items) {
            Ok(json) => {
                if let Err(err) = fs::write(&self.path, json) {
                    tracing::warn!(%err, path = %self.path.display(), "Failed to write bookmarks file");
                }
            }
            Err(err) => tracing::warn!(%err, "Failed to serialize bookmarks"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("feather_test_bookmarks_{name}_{nanos}.json"))
    }

    #[test]
    fn bookmarks_add_remove_dedupe_and_persist() {
        let path = temp_path("basic");
        let mut store = BookmarkStore::load_from(path.clone());

        assert!(store.add("https://example.com/", "Example", 2000));
        // Duplicate URL must be deduped.
        assert!(!store.add("https://example.com/", "Example Again", 2005));
        assert!(store.add("https://www.rust-lang.org/", "Rust", 2010));
        assert_eq!(store.list().len(), 2);

        let reloaded = BookmarkStore::load_from(path.clone());
        assert_eq!(reloaded.list().len(), 2);
        assert!(reloaded.contains("https://example.com/"));

        let mut store2 = reloaded;
        assert!(store2.remove("https://example.com/"));
        assert!(!store2.remove("https://example.com/"));

        let reloaded2 = BookmarkStore::load_from(path.clone());
        assert_eq!(reloaded2.list().len(), 1);
        assert_eq!(reloaded2.list()[0].url, "https://www.rust-lang.org/");

        let _ = fs::remove_file(path);
    }

    #[test]
    fn bookmarks_corrupted_json_creates_bak_and_starts_fresh() {
        let path = temp_path("corrupt");
        fs::write(&path, "corrupted").expect("write corrupt");

        let store = BookmarkStore::load_from(path.clone());
        assert_eq!(store.list(), Vec::<Bookmark>::new());

        let mut bak = path.as_os_str().to_os_string();
        bak.push(".bak");
        let bak_path = PathBuf::from(bak);
        assert!(bak_path.exists());

        let _ = fs::remove_file(path);
        let _ = fs::remove_file(bak_path);
    }
}
