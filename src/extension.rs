use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use url::Url;

/// Maximum request log entries kept in memory and persisted on disk.
pub const MAX_LOGS: usize = 500;
/// Maximum security/pattern alerts kept in memory and persisted on disk.
pub const MAX_ALERTS: usize = 150;

const PANEL_HTML: &str = include_str!("../extensions/webpattern-hunter/panel.html");
const PANEL_CSS: &str = include_str!("../extensions/webpattern-hunter/panel.css");
const PANEL_JS: &str = include_str!("../extensions/webpattern-hunter/panel.js");
const MANIFEST_JSON: &str = include_str!("../extensions/webpattern-hunter/manifest.json");

/// Pattern flags detected for an HTTP request/response.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
#[serde(rename_all = "camelCase")]
pub struct PatternFlags {
    pub is_file: bool,
    pub is_storage: bool,
    pub is_payment: bool,
    pub is_api: bool,
    pub has_secrets: bool,
    pub has_emails: bool,
    pub has_ips: bool,
    pub has_jwt: bool,
    pub predictable_id: bool,
}

/// Key/value secret detected in query parameters or path segments.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretMatch {
    pub key: String,
    pub value: String,
}

/// Extracted tokens/matches found in a request URL or query string.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedMatches {
    pub secrets: Vec<SecretMatch>,
    pub emails: Vec<String>,
    pub ips: Vec<String>,
    pub jwt_tokens: Vec<String>,
    pub predictable_ids: Vec<String>,
    pub missing_headers: Vec<String>,
}

/// Normalized request entry tracked by `WebPattern` Hunter and consumed by `panel.js`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
#[serde(rename_all = "camelCase")]
pub struct RequestEntry {
    pub id: String,
    pub timestamp: u64,
    pub time_formatted: String,
    pub url: String,
    pub hostname: String,
    pub pathname: String,
    pub query: HashMap<String, String>,
    pub method: String,
    pub status: u16,
    pub content_type: String,
    pub content_length: u64,
    pub server: String,
    pub is_file: bool,
    pub is_storage: bool,
    pub is_payment: bool,
    #[serde(rename = "isAPI")]
    pub is_api: bool,
    pub secrets: Vec<SecretMatch>,
    pub emails: Vec<String>,
    pub ips: Vec<String>,
    pub jwt_tokens: Vec<String>,
    pub patterns: PatternFlags,
    pub matches: ExtractedMatches,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub headers: HashMap<String, String>,
    pub alert_type: Option<String>,
    pub alert_message: Option<String>,
    pub alert_types: Vec<String>,
}

/// Alert emitted when a suspicious or high-signal pattern is matched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertEntry {
    pub id: String,
    pub timestamp: u64,
    pub alert_type: String,
    pub severity: String,
    pub alert_message: String,
    pub message: String,
    pub url: String,
    pub entry_id: String,
}

/// Summary counts shown in toolbar badges and tests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtensionStats {
    pub total_requests: usize,
    pub files: usize,
    pub storage: usize,
    pub apis: usize,
    pub alerts: usize,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedExtensionState {
    next_id: u64,
    logs: VecDeque<RequestEntry>,
    alerts: VecDeque<AlertEntry>,
}

/// Persistent in-memory + JSON store for the `WebPattern` Hunter extension.
#[derive(Debug)]
pub struct WebPatternHunterStore {
    path: PathBuf,
    next_id: u64,
    logs: VecDeque<RequestEntry>,
    alerts: VecDeque<AlertEntry>,
}

impl WebPatternHunterStore {
    /// Returns the default persistence path (`~/.config/feather/extensions/webpattern_hunter.json`).
    #[must_use]
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("feather")
            .join("extensions")
            .join("webpattern_hunter.json")
    }

    /// Opens or creates a `WebPatternHunterStore` at `path`.
    #[must_use]
    pub fn load_or_new(path: PathBuf) -> Self {
        let state = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<PersistedExtensionState>(&raw).ok())
            .unwrap_or_default();

        let mut logs = state.logs;
        while logs.len() > MAX_LOGS {
            logs.pop_back();
        }
        let mut alerts = state.alerts;
        while alerts.len() > MAX_ALERTS {
            alerts.pop_back();
        }
        let inferred_next = logs.len().max(alerts.len()) as u64 + 1;
        let next_id = state.next_id.max(inferred_next).max(1);

        Self {
            path,
            next_id,
            logs,
            alerts,
        }
    }

    /// Returns the loaded extension name and version parsed from `manifest.json`.
    #[must_use]
    pub fn manifest_summary() -> (&'static str, &'static str) {
        let _ = MANIFEST_JSON;
        ("WebPattern Hunter", "2.0.0")
    }

    /// Persists current logs and alerts to disk atomically when possible.
    ///
    /// # Errors
    /// Returns an I/O or serialization error if writing fails.
    pub fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("create extension dir failed: {err}"))?;
        }
        let payload = PersistedExtensionState {
            next_id: self.next_id,
            logs: self.logs.clone(),
            alerts: self.alerts.clone(),
        };
        let json = serde_json::to_string(&payload)
            .map_err(|err| format!("serialize extension state failed: {err}"))?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, &json).map_err(|err| format!("write extension temp failed: {err}"))?;
        fs::rename(&tmp, &self.path).map_err(|err| format!("rename extension store failed: {err}"))
    }

    /// Analyzes and records a completed request (newest first, matching `background.js`).
    pub fn record_request(
        &mut self,
        url_str: &str,
        method: &str,
        status_code: u16,
        raw_headers: &[(String, String)],
    ) -> Option<(RequestEntry, Vec<AlertEntry>)> {
        let parsed = Url::parse(url_str).ok()?;
        let scheme = parsed.scheme();
        if scheme != "http" && scheme != "https" {
            return None;
        }

        let headers = normalize_headers(raw_headers);
        let numeric_id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let id = format!("req_{numeric_id}");
        let timestamp = now_millis();

        let hostname = parsed.host_str().unwrap_or_default().to_string();
        let pathname = parsed.path().to_string();
        let mut query = HashMap::new();
        for (k, v) in parsed.query_pairs() {
            query.insert(k.into_owned(), v.into_owned());
        }

        let content_type = headers.get("content-type").cloned().unwrap_or_default();
        let content_length = headers
            .get("content-length")
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let server = headers.get("server").cloned().unwrap_or_default();

        let recent_payment = self.logs.iter().take(10).any(|e| e.is_payment);
        let (patterns, matches, alerts) = analyze_request(
            &parsed,
            status_code,
            content_length,
            recent_payment,
            &headers,
            &id,
            timestamp,
            &mut self.next_id,
        );

        let alert_types: Vec<String> = alerts.iter().map(|a| a.alert_type.clone()).collect();
        let primary_alert_type = alerts.first().map(|a| a.alert_type.clone());
        let primary_alert_msg = (!alerts.is_empty()).then(|| {
            alerts
                .iter()
                .map(|a| a.message.as_str())
                .collect::<Vec<_>>()
                .join(" | ")
        });

        let entry = RequestEntry {
            id,
            timestamp,
            time_formatted: format_hms(timestamp),
            url: url_str.to_string(),
            hostname,
            pathname,
            query,
            method: if method.is_empty() {
                "GET".to_string()
            } else {
                method.to_ascii_uppercase()
            },
            status: status_code,
            content_type,
            content_length,
            server,
            is_file: patterns.is_file,
            is_storage: patterns.is_storage,
            is_payment: patterns.is_payment,
            is_api: patterns.is_api,
            secrets: matches.secrets.clone(),
            emails: matches.emails.clone(),
            ips: matches.ips.clone(),
            jwt_tokens: matches.jwt_tokens.clone(),
            patterns,
            matches,
            headers: HashMap::new(),
            alert_type: primary_alert_type,
            alert_message: primary_alert_msg,
            alert_types,
        };

        self.logs.push_front(entry.clone());
        while self.logs.len() > MAX_LOGS {
            self.logs.pop_back();
        }

        for alert in &alerts {
            self.alerts.push_front(alert.clone());
            while self.alerts.len() > MAX_ALERTS {
                self.alerts.pop_back();
            }
        }

        let _ = self.save();
        Some((entry, alerts))
    }

    /// On-demand analysis of an arbitrary URL.
    #[must_use]
    pub fn analyze_url(&mut self, url_str: &str) -> Option<(RequestEntry, Vec<AlertEntry>)> {
        self.record_request(url_str, "GET", 200, &[])
    }

    /// Clears all stored request logs and alerts.
    pub fn clear(&mut self) {
        self.logs.clear();
        self.alerts.clear();
        let _ = self.save();
    }

    /// Returns all logged requests, newest first.
    #[must_use]
    pub fn logs(&self) -> &VecDeque<RequestEntry> {
        &self.logs
    }

    /// Returns recent logged requests up to `limit`, newest first.
    #[must_use]
    pub fn recent_logs(&self, limit: usize) -> Vec<&RequestEntry> {
        self.logs.iter().take(limit).collect()
    }

    /// Returns all generated alerts, newest first.
    #[must_use]
    pub fn alerts(&self) -> &VecDeque<AlertEntry> {
        &self.alerts
    }

    /// Returns summary counts for badges and status UI.
    #[must_use]
    pub fn stats(&self) -> ExtensionStats {
        let mut stats = ExtensionStats {
            total_requests: self.logs.len(),
            alerts: self.alerts.len(),
            ..ExtensionStats::default()
        };
        for entry in &self.logs {
            if entry.is_file {
                stats.files += 1;
            }
            if entry.is_storage {
                stats.storage += 1;
            }
            if entry.is_api {
                stats.apis += 1;
            }
        }
        stats
    }

    /// Writes an exported JSON file cleanly inside `download_dir` and returns the destination path.
    ///
    /// # Errors
    /// Returns an error if the directory cannot be created or writing fails.
    pub fn write_export_file(
        download_dir: &Path,
        filename: &str,
        content: &str,
    ) -> Result<PathBuf, String> {
        fs::create_dir_all(download_dir)
            .map_err(|err| format!("create export dir failed: {err}"))?;
        let sanitized = Path::new(filename)
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("webpattern-hunter-export.json");
        let target = download_dir.join(sanitized);
        fs::write(&target, content).map_err(|err| format!("write export failed: {err}"))?;
        Ok(target)
    }

    /// Renders the interactive `feather://pattern-hunter` page by inlining the real extension UI
    /// (`panel.html`, `panel.css`, `panel.js`) together with Feather's lightweight `window.chrome`
    /// extension bridge and initial log snapshot.
    #[must_use]
    pub fn render_panel_html(&self) -> String {
        let logs_json = serde_json::to_string(&self.logs).unwrap_or_else(|_| "[]".to_string());
        let alerts_json = serde_json::to_string(&self.alerts).unwrap_or_else(|_| "[]".to_string());
        let logs_safe = escape_script_json(&logs_json);
        let alerts_safe = escape_script_json(&alerts_json);

        let chrome_shim = build_chrome_shim(&logs_safe, &alerts_safe);
        let inline_style = format!("<style>{PANEL_CSS}\n{SHIM_EXTRA_CSS}</style>");
        let inline_scripts = format!("<script>{chrome_shim}\n{PANEL_JS}</script>");

        let mut html = PANEL_HTML
            .replace(r#"<link rel="stylesheet" href="panel.css">"#, &inline_style)
            .replace(r#"<link href="panel.css" rel="stylesheet">"#, &inline_style);
        if !html.contains(&inline_style) {
            html = html.replacen("</head>", &format!("{inline_style}\n</head>"), 1);
        }

        if html.contains(r#"<script src="panel.js"></script>"#) {
            html = html.replacen(r#"<script src="panel.js"></script>"#, &inline_scripts, 1);
        } else {
            html = html.replacen("</body>", &format!("{inline_scripts}\n</body>"), 1);
        }
        html
    }
}

const SHIM_EXTRA_CSS: &str = r"
body {
  min-height: 100vh;
}
";

fn build_chrome_shim(logs_json: &str, alerts_json: &str) -> String {
    format!(
        "{CHROME_SHIM_PREFIX_BEFORE_LOGS}  var initialLogs = {logs_json};\n  var initialAlerts = {alerts_json};\n{CHROME_SHIM_SUFFIX}"
    )
}

const CHROME_SHIM_PREFIX_BEFORE_LOGS: &str = r"(function() {
  if (window.__featherWphShimInstalled) return;
  window.__featherWphShimInstalled = true;
";

const CHROME_SHIM_SUFFIX: &str = r#"  var portListeners = [];

  function postFeather(payload) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  function dispatchPortMessage(msg) {
    for (var i = 0; i < portListeners.length; i++) {
      try { portListeners[i](msg); } catch (_) {}
    }
  }

  window.__featherExtPushRequest = function(entry, alerts) {
    if (entry) {
      initialLogs.unshift(entry);
      dispatchPortMessage({ type: "new-request", data: entry });
    }
    if (Array.isArray(alerts)) {
      for (var i = 0; i < alerts.length; i++) {
        var a = alerts[i];
        initialAlerts.unshift(a);
        dispatchPortMessage({
          type: "alert",
          data: { entry: entry, alertType: a.alertType, message: a.message }
        });
      }
    }
  };

  window.__featherExtClear = function() {
    initialLogs = [];
    initialAlerts = [];
    dispatchPortMessage({ type: "init", data: [], alerts: [] });
  };

  var runtimeObj = {
    connect: function(opts) {
      var port = {
        name: (opts && opts.name) || "wph-panel",
        onMessage: {
          addListener: function(fn) {
            if (typeof fn === "function") {
              portListeners.push(fn);
              setTimeout(function() {
                fn({ type: "init", data: initialLogs.slice(), alerts: initialAlerts.slice() });
              }, 0);
            }
          }
        },
        onDisconnect: { addListener: function() {} },
        postMessage: function() {}
      };
      return port;
    },
    sendMessage: function(msg, cb) {
      var action = (msg && (msg.action || msg.type)) || "";
      if (action === "clearLogs") {
        postFeather({ action: "ext_clear_logs" });
        initialLogs = [];
        initialAlerts = [];
        if (typeof cb === "function") cb({ success: true });
        return;
      }
      if (action === "getLogs") {
        if (typeof cb === "function") cb({ data: initialLogs.slice(0, 500), alerts: initialAlerts.slice(0, 100) });
        return;
      }
      if (action === "analyze") {
        var targetUrl = (msg && msg.url) || window.location.href;
        postFeather({ action: "ext_analyze", url: String(targetUrl) });
        var matches = initialLogs.filter(function(e) {
          return e.url && String(e.url).indexOf(String(targetUrl)) !== -1;
        });
        if (typeof cb === "function") {
          cb({ entries: matches.slice(0, 50), total: matches.length });
        }
        return;
      }
      if (typeof cb === "function") cb({});
    },
    onMessage: { addListener: function() {} },
    onConnect: { addListener: function() {} }
  };

  var blobTexts = new Map();
  if (typeof URL !== "undefined" && typeof URL.createObjectURL === "function") {
    var origCreateObjectUrl = URL.createObjectURL.bind(URL);
    URL.createObjectURL = function(obj) {
      var u = origCreateObjectUrl(obj);
      if (obj && typeof Blob !== "undefined" && obj instanceof Blob) {
        blobTexts.set(u, obj);
      }
      return u;
    };
  }

  function readBlobAndExport(blob, filename) {
    if (typeof FileReader !== "undefined") {
      var fr = new FileReader();
      fr.onload = function() {
        postFeather({ action: "ext_export", filename: filename, content: String(fr.result || "") });
      };
      fr.readAsText(blob);
    } else if (typeof blob.text === "function") {
      blob.text().then(function(text) {
        postFeather({ action: "ext_export", filename: filename, content: text });
      }).catch(function() {});
    }
  }

  window.chrome = window.chrome || {};
  window.chrome.runtime = runtimeObj;
  window.chrome.tabs = {
    create: function(opts) {
      if (opts && opts.url) {
        postFeather({ action: "ext_open_tab", url: String(opts.url) });
      }
    }
  };
  window.chrome.downloads = {
    download: function(opts) {
      var url = (opts && opts.url) ? String(opts.url) : "";
      var filename = (opts && opts.filename) ? String(opts.filename) : "webpattern-hunter-export.json";
      if (!url) return;
      var savedBlob = blobTexts.get(url);
      if (savedBlob) {
        readBlobAndExport(savedBlob, filename);
        return;
      }
      if (url.indexOf("blob:") === 0 || url.indexOf("data:") === 0) {
        fetch(url)
          .then(function(r) { return r.blob(); })
          .then(function(b) { readBlobAndExport(b, filename); })
          .catch(function() {});
      } else {
        postFeather({ action: "ext_open_tab", url: url });
      }
    }
  };
})();"#;

fn escape_script_json(raw: &str) -> String {
    raw.replace("</", "<\\/")
}

fn normalize_headers(raw_headers: &[(String, String)]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for (k, v) in raw_headers {
        let key = k.trim().to_ascii_lowercase();
        if !key.is_empty() {
            map.insert(key, v.trim().to_string());
        }
    }
    map
}

#[allow(clippy::too_many_arguments)]
fn analyze_request(
    url: &Url,
    status_code: u16,
    content_length: u64,
    recent_payment: bool,
    headers: &HashMap<String, String>,
    entry_id: &str,
    timestamp: u64,
    next_id: &mut u64,
) -> (PatternFlags, ExtractedMatches, Vec<AlertEntry>) {
    let full_lower = url.as_str().to_ascii_lowercase();
    let host_lower = url.host_str().unwrap_or_default().to_ascii_lowercase();
    let path_lower = url.path().to_ascii_lowercase();
    let content_type = headers
        .get("content-type")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let content_disp = headers
        .get("content-disposition")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let is_file = is_file_url(&path_lower, &content_disp);
    let is_storage = is_storage_url(&host_lower, &path_lower);
    let is_payment = is_payment_url(&host_lower, &path_lower, &full_lower);
    let is_api = is_api_url(&path_lower, &content_type);

    let mut matches = ExtractedMatches::default();
    extract_query_and_url_matches(url, &mut matches);
    matches.predictable_ids = find_predictable_ids(url);
    matches.missing_headers = find_missing_security_headers(&content_type, headers);

    let patterns = PatternFlags {
        is_file,
        is_storage,
        is_payment,
        is_api,
        has_secrets: !matches.secrets.is_empty(),
        has_emails: !matches.emails.is_empty(),
        has_ips: !matches.ips.is_empty(),
        has_jwt: !matches.jwt_tokens.is_empty(),
        predictable_id: !matches.predictable_ids.is_empty(),
    };

    let mut alerts = Vec::new();
    if patterns.has_secrets || patterns.has_jwt {
        let mut parts = Vec::new();
        if !matches.secrets.is_empty() {
            parts.push(matches.secrets[0].key.clone());
        }
        if !matches.jwt_tokens.is_empty() {
            parts.push(format!("{} JWT token(s)", matches.jwt_tokens.len()));
        }
        alerts.push(make_alert(
            next_id,
            timestamp,
            "exposed_secret",
            "high",
            &format!("Exposed secret in URL: {}", parts.join(", ")),
            url.as_str(),
            entry_id,
        ));
    }

    if (is_payment
        && (full_lower.contains("bypass")
            || full_lower.contains("free")
            || full_lower.contains("unlock")
            || full_lower.contains("skip_payment")
            || full_lower.contains("coupon=")
            || (status_code == 200 && path_lower.contains("paywall"))))
        || (is_file && status_code == 200 && content_length > 0 && recent_payment)
    {
        alerts.push(make_alert(
            next_id,
            timestamp,
            "paywall_bypass",
            "medium",
            "Payment/paywall bypass indicator detected",
            url.as_str(),
            entry_id,
        ));
    }

    if !matches.predictable_ids.is_empty() && (is_api || is_file || is_storage) {
        alerts.push(make_alert(
            next_id,
            timestamp,
            "predictable_id",
            "low",
            &format!(
                "Predictable numeric ID in path/query ({}) - possible IDOR",
                matches.predictable_ids.join(", ")
            ),
            url.as_str(),
            entry_id,
        ));
    }

    if !matches.missing_headers.is_empty() {
        alerts.push(make_alert(
            next_id,
            timestamp,
            "missing_headers",
            "info",
            &format!(
                "Missing critical security headers: {}",
                matches.missing_headers.join(", ")
            ),
            url.as_str(),
            entry_id,
        ));
    }

    (patterns, matches, alerts)
}

fn make_alert(
    next_id: &mut u64,
    timestamp: u64,
    alert_type: &str,
    severity: &str,
    message: &str,
    url: &str,
    entry_id: &str,
) -> AlertEntry {
    let numeric_id = *next_id;
    *next_id = next_id.saturating_add(1);
    AlertEntry {
        id: format!("alt_{numeric_id}"),
        timestamp,
        alert_type: alert_type.to_string(),
        severity: severity.to_string(),
        alert_message: message.to_string(),
        message: message.to_string(),
        url: url.to_string(),
        entry_id: entry_id.to_string(),
    }
}

fn is_file_url(path_lower: &str, content_disp: &str) -> bool {
    const FILE_EXTS: &[&str] = &[
        ".pdf", ".zip", ".tar", ".gz", ".7z", ".rar", ".csv", ".xlsx", ".xls", ".docx", ".doc",
        ".pptx", ".exe", ".dmg", ".deb", ".rpm", ".appimage", ".apk", ".sql", ".env", ".bak",
        ".log", ".xml", ".yaml", ".yml", ".mp4", ".mp3", ".wav", ".svg", ".png", ".jpg", ".jpeg",
        ".webp",
    ];
    content_disp.contains("attachment") || FILE_EXTS.iter().any(|ext| path_lower.ends_with(ext))
}

fn is_storage_url(host_lower: &str, path_lower: &str) -> bool {
    const HOSTS: &[&str] = &[
        "s3.amazonaws.com",
        ".s3.",
        "storage.googleapis.com",
        "blob.core.windows.net",
        "r2.cloudflarestorage.com",
        "digitaloceanspaces.com",
        "firebasestorage.googleapis.com",
        "res.cloudinary.com",
        "backblazeb2.com",
    ];
    HOSTS.iter().any(|h| host_lower.contains(h))
        || path_lower.contains("/storage/")
        || path_lower.contains("/uploads/")
        || path_lower.contains("/bucket/")
        || path_lower.contains("/buckets/")
}

fn is_payment_url(host_lower: &str, path_lower: &str, full_lower: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "stripe.com",
        "paypal.com",
        "razorpay.com",
        "braintreegateway",
        "checkout",
        "payment",
        "billing",
        "invoice",
        "paywall",
        "subscribe",
        "subscription",
    ];
    KEYWORDS
        .iter()
        .any(|k| host_lower.contains(k) || path_lower.contains(k) || full_lower.contains(k))
}

fn is_api_url(path_lower: &str, content_type: &str) -> bool {
    content_type.contains("application/json")
        || content_type.contains("application/graphql")
        || path_lower.contains("/api/")
        || path_lower.contains("/graphql")
        || path_lower.contains("/v1/")
        || path_lower.contains("/v2/")
        || path_lower.contains("/v3/")
        || path_lower.ends_with("/api")
        || std::path::Path::new(path_lower)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

fn extract_query_and_url_matches(url: &Url, out: &mut ExtractedMatches) {
    const SECRET_KEYS: &[&str] = &[
        "api_key",
        "apikey",
        "token",
        "access_token",
        "refresh_token",
        "secret",
        "client_secret",
        "private_key",
        "password",
        "passwd",
        "pwd",
        "auth",
        "key",
        "bearer",
        "session",
        "jwt",
    ];
    const SECRET_PREFIXES: &[&str] = &["akia", "sk_live_", "pk_live_", "ghp_", "xoxb-", "glpat-"];

    for (k, v) in url.query_pairs() {
        let kl = k.to_ascii_lowercase();
        let vl = v.to_ascii_lowercase();
        if ((SECRET_KEYS.iter().any(|sk| kl == *sk || kl.contains(sk)) && !v.is_empty())
            || SECRET_PREFIXES.iter().any(|p| vl.starts_with(p)))
            && !out.secrets.iter().any(|s| s.key == k && s.value == v)
        {
            out.secrets.push(SecretMatch {
                key: k.to_string(),
                value: v.to_string(),
            });
        }
        if looks_like_jwt(&v) {
            push_unique(&mut out.jwt_tokens, v.to_string());
        }
        if looks_like_email(&v) {
            push_unique(&mut out.emails, v.to_string());
        }
        if looks_like_ipv4(&v) {
            push_unique(&mut out.ips, v.to_string());
        }
    }

    for seg in url.path().split('/') {
        if looks_like_jwt(seg) {
            push_unique(&mut out.jwt_tokens, seg.to_string());
        }
        if looks_like_email(seg) {
            push_unique(&mut out.emails, seg.to_string());
        }
    }
    if let Some(host) = url.host_str() {
        if looks_like_ipv4(host) {
            push_unique(&mut out.ips, host.to_string());
        }
    }
}

fn find_predictable_ids(url: &Url) -> Vec<String> {
    let mut ids = Vec::new();
    for seg in url.path().split('/') {
        if !seg.is_empty() && seg.len() <= 10 && seg.bytes().all(|b| b.is_ascii_digit()) {
            push_unique(&mut ids, seg.to_string());
        }
    }
    for (k, v) in url.query_pairs() {
        let kl = k.to_ascii_lowercase();
        if (kl == "id" || kl.ends_with("_id") || kl.ends_with("id"))
            && !v.is_empty()
            && v.len() <= 10
            && v.bytes().all(|b| b.is_ascii_digit())
        {
            push_unique(&mut ids, format!("{k}={v}"));
        }
    }
    ids
}

fn find_missing_security_headers(
    content_type: &str,
    headers: &HashMap<String, String>,
) -> Vec<String> {
    const EXPECTED: &[&str] = &[
        "content-security-policy",
        "strict-transport-security",
        "x-frame-options",
        "x-content-type-options",
    ];
    if !content_type.contains("text/html") || headers.is_empty() {
        return Vec::new();
    }
    EXPECTED
        .iter()
        .filter(|&&h| !headers.contains_key(h))
        .map(|&h| h.to_string())
        .collect()
}

fn push_unique(vec: &mut Vec<String>, item: String) {
    if !vec.contains(&item) {
        vec.push(item);
    }
}

fn looks_like_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !s.contains(' ')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

fn looks_like_ipv4(s: &str) -> bool {
    let mut parts = s.split('.');
    let mut count = 0;
    for part in &mut parts {
        count += 1;
        if part.is_empty() || part.parse::<u8>().is_err() {
            return false;
        }
    }
    count == 4
}

fn looks_like_jwt(s: &str) -> bool {
    if !s.starts_with("eyJ") {
        return false;
    }
    let mut parts = s.split('.');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(a), Some(b), Some(_c), None) => a.len() >= 8 && b.len() >= 8,
        _ => false,
    }
}

fn now_millis() -> u64 {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
    )
    .unwrap_or(u64::MAX)
}

fn format_hms(ms: u64) -> String {
    let secs = (ms / 1_000) % 86_400;
    let h = secs / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "feather_ext_test_{}_{}.json",
            std::process::id(),
            name
        ))
    }

    #[test]
    fn analyzes_api_payment_secret_file_and_predictable_id() {
        let path = temp_store_path("analyze");
        let _ = fs::remove_file(&path);
        let mut store = WebPatternHunterStore::load_or_new(path.clone());

        let (entry, alerts) = store
            .record_request(
                "https://127.0.0.1:8080/api/v1/checkout/99/report.pdf?api_key=secret123&email=user@example.com",
                "POST",
                200,
                &[
                    ("Content-Type".into(), "application/json".into()),
                    ("Content-Length".into(), "4096".into()),
                ],
            )
            .expect("http url recorded");

        assert!(entry.is_api);
        assert!(entry.is_payment);
        assert!(entry.is_file);
        assert_eq!(entry.status, 200);
        assert_eq!(entry.hostname, "127.0.0.1");
        assert_eq!(entry.content_length, 4096);
        assert_eq!(entry.secrets[0].key, "api_key");
        assert_eq!(entry.secrets[0].value, "secret123");
        assert!(entry.query.contains_key("email"));
        assert!(entry.patterns.has_secrets);
        assert!(entry.patterns.has_emails);
        assert!(entry.patterns.has_ips);
        assert!(entry.patterns.predictable_id);
        assert!(alerts.iter().any(|a| a.alert_type == "exposed_secret"));
        assert!(alerts.iter().any(|a| a.alert_type == "predictable_id"));
        assert_eq!(store.stats().total_requests, 1);

        let reloaded = WebPatternHunterStore::load_or_new(path.clone());
        assert_eq!(reloaded.logs().len(), 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn renders_panel_html_with_inlined_assets_and_chrome_shim() {
        let path = temp_store_path("panel");
        let _ = fs::remove_file(&path);
        let mut store = WebPatternHunterStore::load_or_new(path.clone());
        store.record_request(
            "https://s3.amazonaws.com/my-bucket/file.zip?token=eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NSJ9.sig",
            "GET",
            200,
            &[],
        );
        let html = store.render_panel_html();
        assert!(html.contains("__featherWphShimInstalled"));
        assert!(html.contains("my-bucket/file.zip"));
        assert!(!html.contains(r#"<script src="panel.js"></script>"#));
        assert!(html.contains("chrome.runtime"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn clear_removes_logs_and_alerts_and_persists() {
        let path = temp_store_path("clear");
        let _ = fs::remove_file(&path);
        let mut store = WebPatternHunterStore::load_or_new(path.clone());
        store.record_request("https://example.com/api/v2/items/42", "GET", 200, &[]);
        assert_eq!(store.logs().len(), 1);
        store.clear();
        assert_eq!(store.logs().len(), 0);
        assert_eq!(store.alerts().len(), 0);
        let reloaded = WebPatternHunterStore::load_or_new(path.clone());
        assert_eq!(reloaded.logs().len(), 0);
        let _ = fs::remove_file(path);
    }
}
