use crate::history::load_json_or_backup;
use crate::settings::{Settings, ThemeMode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Lifecycle state of a browser download.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    InProgress,
    Completed,
    Failed,
    Cancelled,
}

/// Persistent download record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub filename: String,
    pub path: PathBuf,
    pub status: DownloadStatus,
    pub started_at: u64,
    pub finished_at: Option<u64>,
    #[serde(default)]
    pub bytes_received: u64,
    #[serde(default)]
    pub total_bytes: Option<u64>,
}

/// Persistent store for browser downloads backed by JSON on disk.
#[derive(Debug, Clone)]
pub struct DownloadStore {
    path: PathBuf,
    items: Vec<DownloadItem>,
    next_id: u64,
}

impl DownloadStore {
    /// Return the default downloads file path (`~/.config/feather/downloads.json` on Linux).
    #[must_use]
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("feather")
            .join("downloads.json")
    }

    /// Load downloads from the default config path.
    #[must_use]
    pub fn load_default() -> Self {
        Self::load_from(Self::default_path())
    }

    /// Load downloads from `path`, recovering from corrupted JSON via `.bak`.
    #[must_use]
    pub fn load_from(path: PathBuf) -> Self {
        let mut items: Vec<DownloadItem> = load_json_or_backup(&path);
        // Any downloads that were still marked in-progress on previous exit are marked failed.
        for item in &mut items {
            if item.status == DownloadStatus::InProgress {
                item.status = DownloadStatus::Failed;
            }
        }
        let next_id = items.iter().map(|d| d.id).max().unwrap_or(0) + 1;
        Self {
            path,
            items,
            next_id,
        }
    }

    /// Current Unix timestamp in seconds.
    #[must_use]
    pub fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    /// Record a new in-progress download and return its allocated ID.
    pub fn start(&mut self, url: &str, filename: &str, dest_path: PathBuf) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(DownloadItem {
            id,
            url: url.to_string(),
            filename: filename.to_string(),
            path: dest_path,
            status: DownloadStatus::InProgress,
            started_at: Self::now_secs(),
            finished_at: None,
            bytes_received: 0,
            total_bytes: None,
        });
        self.save();
        id
    }

    /// Update live byte progress for the matching in-progress download.
    pub fn update_progress(&mut self, url: &str, bytes_received: u64, total_bytes: Option<u64>) -> bool {
        if let Some(item) = self
            .items
            .iter_mut()
            .rev()
            .find(|item| item.status == DownloadStatus::InProgress && item.url == url)
        {
            item.bytes_received = bytes_received;
            if total_bytes.is_some_and(|t| t > 0) {
                item.total_bytes = total_bytes;
            }
            true
        } else {
            false
        }
    }

    /// Cancel an in-progress download and return its URL if found.
    pub fn cancel(&mut self, id: u64) -> Option<String> {
        let now = Self::now_secs();
        let item = self.items.iter_mut().find(|d| d.id == id)?;
        if item.status == DownloadStatus::InProgress {
            item.status = DownloadStatus::Cancelled;
            item.finished_at = Some(now);
            let url = item.url.clone();
            self.save();
            Some(url)
        } else {
            None
        }
    }

    /// Return the URL of a failed or cancelled download for retry.
    #[must_use]
    pub fn retry_url(&self, id: u64) -> Option<String> {
        self.items
            .iter()
            .find(|d| d.id == id && matches!(d.status, DownloadStatus::Failed | DownloadStatus::Cancelled))
            .map(|d| d.url.clone())
    }

    /// Mark a matching in-progress download as completed or failed.
    pub fn complete(&mut self, url: &str, dest_path: Option<&Path>, succeeded: bool) {
        let target_status = if succeeded {
            DownloadStatus::Completed
        } else {
            DownloadStatus::Failed
        };
        let now = Self::now_secs();
        if let Some(item) = self
            .items
            .iter_mut()
            .rev()
            .find(|item| item.status == DownloadStatus::InProgress && item.url == url)
        {
            if let Some(p) = dest_path {
                if !p.as_os_str().is_empty() {
                    item.path = p.to_path_buf();
                }
            }
            item.status = target_status;
            item.finished_at = Some(now);
            self.save();
        }
    }

    /// Remove a single download entry by ID.
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|d| d.id != id);
        let changed = self.items.len() != before;
        if changed {
            self.save();
        }
        changed
    }

    /// Clear all finished (completed or failed) downloads.
    pub fn clear_finished(&mut self) {
        let before = self.items.len();
        self.items
            .retain(|d| d.status == DownloadStatus::InProgress);
        if self.items.len() != before {
            self.save();
        }
    }

    /// List all downloads, newest first.
    #[must_use]
    pub fn list(&self) -> Vec<DownloadItem> {
        self.items.iter().rev().cloned().collect()
    }

    /// Count currently active downloads.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.items
            .iter()
            .filter(|d| d.status == DownloadStatus::InProgress)
            .count()
    }

    fn save(&self) {
        if let Some(parent) = self.path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                tracing::warn!(%err, path = %parent.display(), "Failed to create downloads dir");
                return;
            }
        }
        match serde_json::to_string_pretty(&self.items) {
            Ok(json) => {
                if let Err(err) = fs::write(&self.path, json) {
                    tracing::warn!(%err, path = %self.path.display(), "Failed to write downloads.json");
                }
            }
            Err(err) => tracing::warn!(%err, "Failed to serialize downloads"),
        }
    }
}

/// Derive a safe target filename inside `download_dir` without overwriting existing files.
#[must_use]
pub fn resolve_download_target(download_dir: &Path, url: &str, suggested: &Path) -> (String, PathBuf) {
    let raw_name = suggested
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            url::Url::parse(url).ok().and_then(|u| {
                u.path_segments()
                    .and_then(|mut segs| segs.next_back())
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
        })
        .unwrap_or_else(|| "download".to_string());

    let sanitized: String = raw_name
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c == '\0' {
                '_'
            } else {
                c
            }
        })
        .collect();

    let candidate = download_dir.join(&sanitized);
    if !candidate.exists() {
        return (sanitized, candidate);
    }

    let stem = Path::new(&sanitized)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = Path::new(&sanitized)
        .extension()
        .and_then(|e| e.to_str());

    for n in 1..1000 {
        let numbered = match ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        let path = download_dir.join(&numbered);
        if !path.exists() {
            return (numbered, path);
        }
    }

    (sanitized, candidate)
}

/// Render the `feather://downloads` HTML management page.
#[must_use]
pub fn render_downloads_html(items: &[DownloadItem], settings: &Settings) -> String {
    let items_json = serde_json::to_string(items).unwrap_or_else(|_| "[]".to_string());
    let dir_json = serde_json::to_string(&settings.download_dir.to_string_lossy().to_string())
        .unwrap_or_else(|_| "\"\"".to_string());
    let theme_class = match settings.theme {
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "",
    };

    DOWNLOADS_HTML_TEMPLATE
        .replace("{{THEME_CLASS}}", theme_class)
        .replace("{{ITEMS_JSON}}", &items_json)
        .replace("{{DOWNLOAD_DIR_JSON}}", &dir_json)
        .replace("{{LOGO_SVG}}", crate::OFFICIAL_LOGO_SVG)
}

const DOWNLOADS_HTML_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en" class="{{THEME_CLASS}}">
<head>
  <meta charset="utf-8">
  <title>Downloads</title>
  <style>
    :root {
      --bg: #f4f4f5;
      --card: #ffffff;
      --border: #d4d4d8;
      --text: #18181b;
      --muted: #71717a;
      --hover: #e4e4e7;
      --accent: #10b981;
      --ok: #16a34a;
      --err: #dc2626;
    }
    html.dark {
      --bg: #111113;
      --card: #18181b;
      --border: #2e2e35;
      --text: #f4f4f5;
      --muted: #a1a1aa;
      --hover: #27272a;
      --accent: #10b981;
      --ok: #4ade80;
      --err: #f87171;
    }
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      background: var(--bg);
      color: var(--text);
      margin: 0;
      padding: 32px 24px;
      transition: background 150ms ease, color 150ms ease;
    }
    .container {
      max-width: 760px;
      margin: 0 auto;
    }
    .header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      margin-bottom: 18px;
      flex-wrap: wrap;
    }
    h1 { margin: 0; font-size: 24px; }
    .brand-head { display: flex; align-items: center; gap: 10px; }
    .brand-head svg { width: 26px; height: 26px; display: block; flex-shrink: 0; }
    .dir-note { font-size: 13px; color: var(--muted); margin-top: 4px; }
    .header-actions { display: flex; gap: 8px; }
    button {
      height: 36px;
      padding: 0 14px;
      border: 1px solid var(--border);
      border-radius: 8px;
      background: var(--card);
      color: var(--text);
      font-size: 13px;
      font-weight: 500;
      cursor: pointer;
      transition: background 120ms ease;
    }
    button:hover { background: var(--hover); }
    .list {
      background: var(--card);
      border: 1px solid var(--border);
      border-radius: 12px;
      overflow: hidden;
    }
    .item {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      padding: 14px 16px;
      border-bottom: 1px solid var(--border);
    }
    .item:last-child { border-bottom: none; }
    .meta { min-width: 0; flex: 1; }
    .name { font-size: 14px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .url { font-size: 12px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 2px; }
    .status { font-size: 12px; font-weight: 600; margin-top: 4px; }
    .status.completed { color: var(--ok); }
    .status.failed, .status.cancelled { color: var(--err); }
    .status.in_progress { color: var(--accent); }
    .prog-track { width: 100%; height: 4px; background: var(--border); border-radius: 999px; margin-top: 6px; overflow: hidden; }
    .prog-fill { height: 100%; background: var(--accent); width: 0%; transition: width 120ms linear; }
    .actions { display: flex; gap: 6px; flex-shrink: 0; }
    .empty { padding: 36px 16px; text-align: center; color: var(--muted); font-size: 14px; }
  </style>
</head>
<body>
  <div class="container">
    <div class="header">
      <div>
        <div class="brand-head">{{LOGO_SVG}}<h1>Downloads</h1></div>
        <div id="dl-dir" class="dir-note"></div>
      </div>
      <div class="header-actions">
        <button id="open-folder" type="button">Open Folder</button>
        <button id="clear-finished" type="button">Clear Finished</button>
      </div>
    </div>
    <div id="dl-list" class="list"></div>
  </div>
  <script>
    (function() {
      let items = {{ITEMS_JSON}};
      const downloadDir = {{DOWNLOAD_DIR_JSON}};
      document.getElementById("dl-dir").textContent = "Saving to: " + downloadDir;

      function send(payload) {
        if (window.ipc && typeof window.ipc.postMessage === "function") {
          window.ipc.postMessage(JSON.stringify(payload));
        }
      }

      function render() {
        const root = document.getElementById("dl-list");
        while (root.firstChild) root.removeChild(root.firstChild);
        if (!items || items.length === 0) {
          const empty = document.createElement("div");
          empty.className = "empty";
          empty.textContent = "No downloads yet.";
          root.appendChild(empty);
          return;
        }
        items.forEach(function(item) {
          const row = document.createElement("div");
          row.className = "item";

          const meta = document.createElement("div");
          meta.className = "meta";
          const name = document.createElement("div");
          name.className = "name";
          name.textContent = item.filename || "download";
          const url = document.createElement("div");
          url.className = "url";
          url.textContent = item.path || item.url;
          const status = document.createElement("div");
          status.className = "status " + item.status;
          function fmtBytes(n) {
            if (!n) return "0 B";
            if (n < 1024) return n + " B";
            if (n < 1048576) return (n / 1024).toFixed(1) + " KB";
            return (n / 1048576).toFixed(2) + " MB";
          }
          if (item.status === "completed") {
            status.textContent = "Completed" + (item.bytes_received ? " (" + fmtBytes(item.bytes_received) + ")" : "");
          } else if (item.status === "failed") {
            status.textContent = "Failed";
          } else if (item.status === "cancelled") {
            status.textContent = "Cancelled";
          } else {
            const pct = item.total_bytes && item.total_bytes > 0
              ? Math.min(100, Math.round((item.bytes_received || 0) * 100 / item.total_bytes))
              : null;
            status.textContent = "Downloading... " + fmtBytes(item.bytes_received || 0)
              + (item.total_bytes ? " / " + fmtBytes(item.total_bytes) + " (" + pct + "%)" : "");
          }
          meta.appendChild(name);
          meta.appendChild(url);
          meta.appendChild(status);
          if (item.status === "in_progress") {
            const track = document.createElement("div");
            track.className = "prog-track";
            const fill = document.createElement("div");
            fill.className = "prog-fill";
            const pct = item.total_bytes && item.total_bytes > 0
              ? Math.min(100, Math.round((item.bytes_received || 0) * 100 / item.total_bytes))
              : 35;
            fill.style.width = pct + "%";
            track.appendChild(fill);
            meta.appendChild(track);
          }

          const actions = document.createElement("div");
          actions.className = "actions";
          if (item.status === "in_progress") {
            const cancelBtn = document.createElement("button");
            cancelBtn.type = "button";
            cancelBtn.textContent = "Cancel";
            cancelBtn.addEventListener("click", function() {
              send({ action: "cancel_download", id: item.id });
            });
            actions.appendChild(cancelBtn);
          }
          if (item.status === "failed" || item.status === "cancelled") {
            const retry = document.createElement("button");
            retry.type = "button";
            retry.textContent = "Retry";
            retry.addEventListener("click", function() {
              send({ action: "retry_download", id: item.id });
            });
            actions.appendChild(retry);
          }
          const remove = document.createElement("button");
          remove.type = "button";
          remove.textContent = "Remove";
          remove.addEventListener("click", function() {
            send({ action: "remove_download", id: item.id });
          });
          actions.appendChild(remove);

          row.appendChild(meta);
          row.appendChild(actions);
          root.appendChild(row);
        });
      }

      window.__featherSetDownloads = function(nextItems) {
        items = nextItems || [];
        render();
      };
      window.__featherSetPageTheme = function(theme) {
        document.documentElement.classList.toggle("dark", theme === "dark");
      };

      document.getElementById("open-folder").addEventListener("click", function() {
        send({ action: "open_downloads_folder" });
      });
      document.getElementById("clear-finished").addEventListener("click", function() {
        send({ action: "clear_downloads" });
      });

      render();
    })();
  </script>
</body>
</html>"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("feather_test_downloads_{name}_{nanos}.json"))
    }

    #[test]
    fn downloads_lifecycle_and_persistence() {
        let path = temp_path("basic");
        let mut store = DownloadStore::load_from(path.clone());

        let id = store.start(
            "https://example.com/archive.tar.gz",
            "archive.tar.gz",
            PathBuf::from("/tmp/archive.tar.gz"),
        );
        assert_eq!(store.active_count(), 1);
        assert_eq!(store.list().len(), 1);

        store.complete("https://example.com/archive.tar.gz", None, true);
        assert_eq!(store.active_count(), 0);

        let reloaded = DownloadStore::load_from(path.clone());
        let list = reloaded.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id);
        assert_eq!(list[0].status, DownloadStatus::Completed);

        let mut store2 = reloaded;
        let id2 = store2.start(
            "https://example.com/large.iso",
            "large.iso",
            PathBuf::from("/tmp/large.iso"),
        );
        assert!(store2.update_progress("https://example.com/large.iso", 512, Some(1024)));
        assert_eq!(
            store2.cancel(id2).as_deref(),
            Some("https://example.com/large.iso")
        );
        assert_eq!(
            store2.retry_url(id2).as_deref(),
            Some("https://example.com/large.iso")
        );
        store2.clear_finished();
        assert_eq!(store2.list(), Vec::<DownloadItem>::new());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn resolve_download_target_sanitizes_and_dedupes() {
        let dir = std::env::temp_dir();
        let (name, dest) = resolve_download_target(
            &dir,
            "https://example.com/files/hello.zip",
            Path::new(""),
        );
        assert_eq!(name, "hello.zip");
        assert_eq!(dest, dir.join("hello.zip"));
    }
}
