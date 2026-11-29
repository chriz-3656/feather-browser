use crate::privacy_net::PrivateNetworkConfig;
use crate::url::UrlError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use url::Url;

/// Supported search engines for address-bar search fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SearchEngine {
    #[default]
    DuckDuckGo,
    Brave,
    Google,
}

impl SearchEngine {
    /// Construct a search URL for `query` using this engine.
    ///
    /// # Errors
    ///
    /// Returns [`UrlError::InvalidUrl`] if URL construction fails.
    pub fn search_url(self, query: &str) -> Result<Url, UrlError> {
        let base = match self {
            Self::DuckDuckGo => "https://duckduckgo.com/",
            Self::Brave => "https://search.brave.com/search",
            Self::Google => "https://www.google.com/search",
        };
        Url::parse_with_params(base, &[("q", query)])
            .map_err(|err| UrlError::InvalidUrl(err.to_string()))
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DuckDuckGo => "duckduckgo",
            Self::Brave => "brave",
            Self::Google => "google",
        }
    }
}

/// UI color theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    #[must_use]
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Policy for website device/capability permission requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PermissionPolicy {
    #[default]
    Ask,
    Allow,
    Deny,
}

impl PermissionPolicy {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

/// Configurable site permissions for device hardware and capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PermissionsConfig {
    pub camera: PermissionPolicy,
    pub microphone: PermissionPolicy,
    pub geolocation: PermissionPolicy,
    pub notifications: PermissionPolicy,
}

/// Custom shortcut tile shown on the Feather homepage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomepageShortcut {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub favicon: String,
}

/// Customizable widgets, colors, and shortcuts for the Feather homepage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct HomepageConfig {
    pub show_clock: bool,
    pub clock_24h: bool,
    pub show_weather: bool,
    pub weather_city: String,
    pub show_shortcuts: bool,
    pub accent_color: String,
    pub custom_bg_light: String,
    pub custom_bg_dark: String,
    pub shortcuts: Vec<HomepageShortcut>,
}

impl Default for HomepageConfig {
    fn default() -> Self {
        Self {
            show_clock: true,
            clock_24h: true,
            show_weather: true,
            weather_city: "New York".to_string(),
            show_shortcuts: true,
            accent_color: "#10b981".to_string(),
            custom_bg_light: String::new(),
            custom_bg_dark: String::new(),
            shortcuts: default_shortcuts(),
        }
    }
}

fn default_shortcuts() -> Vec<HomepageShortcut> {
    vec![
        HomepageShortcut {
            name: "DuckDuckGo".to_string(),
            url: "https://duckduckgo.com/".to_string(),
            favicon: "https://duckduckgo.com/favicon.ico".to_string(),
        },
        HomepageShortcut {
            name: "GitHub".to_string(),
            url: "https://github.com/".to_string(),
            favicon: "https://github.com/favicon.ico".to_string(),
        },
        HomepageShortcut {
            name: "Rust".to_string(),
            url: "https://www.rust-lang.org/".to_string(),
            favicon: "https://www.rust-lang.org/favicon.ico".to_string(),
        },
        HomepageShortcut {
            name: "Example".to_string(),
            url: "https://example.com/".to_string(),
            favicon: "https://example.com/favicon.ico".to_string(),
        },
    ]
}

/// Persistent user preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct Settings {
    pub home_url: String,
    pub search_engine: SearchEngine,
    pub default_zoom: f64,
    pub telemetry_enabled: bool,
    pub download_dir: PathBuf,
    pub theme: ThemeMode,
    pub wallpaper: String,
    pub permissions: PermissionsConfig,
    #[serde(default)]
    pub site_permissions: std::collections::BTreeMap<String, PermissionsConfig>,
    pub webpattern_hunter_enabled: bool,
    #[serde(default = "default_true")]
    pub adblock_enabled: bool,
    #[serde(default)]
    pub https_only: bool,
    #[serde(default)]
    pub block_animations: bool,
    #[serde(default)]
    pub block_heavy_animations: bool,
    #[serde(default)]
    pub private_network: PrivateNetworkConfig,
    #[serde(default)]
    pub homepage: HomepageConfig,
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            home_url: "https://duckduckgo.com/".to_string(),
            search_engine: SearchEngine::DuckDuckGo,
            default_zoom: 1.0,
            telemetry_enabled: false,
            download_dir: default_download_dir(),
            theme: ThemeMode::Light,
            wallpaper: "aurora".to_string(),
            permissions: PermissionsConfig::default(),
            site_permissions: std::collections::BTreeMap::new(),
            webpattern_hunter_enabled: false,
            adblock_enabled: true,
            https_only: false,
            block_animations: false,
            block_heavy_animations: false,
            private_network: PrivateNetworkConfig::default(),
            homepage: HomepageConfig::default(),
        }
    }
}

fn default_download_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Downloads")
    })
}

/// Tolerant deserialization helper that falls back per-field on invalid values.
#[derive(Debug, Deserialize)]
struct RawSettings {
    home_url: Option<serde_json::Value>,
    search_engine: Option<serde_json::Value>,
    default_zoom: Option<serde_json::Value>,
    telemetry_enabled: Option<serde_json::Value>,
    download_dir: Option<serde_json::Value>,
    theme: Option<serde_json::Value>,
    wallpaper: Option<serde_json::Value>,
    permissions: Option<serde_json::Value>,
    site_permissions: Option<serde_json::Value>,
    webpattern_hunter_enabled: Option<serde_json::Value>,
    adblock_enabled: Option<serde_json::Value>,
    https_only: Option<serde_json::Value>,
    block_animations: Option<serde_json::Value>,
    block_heavy_animations: Option<serde_json::Value>,
    private_network: Option<serde_json::Value>,
    homepage: Option<serde_json::Value>,
}

impl Settings {
    /// Return the default settings file path (`~/.config/feather/settings.json` on Linux).
    #[must_use]
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("feather")
            .join("settings.json")
    }

    /// Return the path used to store uploaded custom wallpaper data.
    #[must_use]
    pub fn default_wallpaper_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("feather")
            .join("wallpaper.dat")
    }

    /// Load custom wallpaper string (data URL or image URL) from `path`.
    #[must_use]
    pub fn load_custom_wallpaper(path: &Path) -> Option<String> {
        let data = fs::read_to_string(path).ok()?;
        let trimmed = data.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    /// Persist custom wallpaper string (data URL or image URL) to `path`.
    pub fn save_custom_wallpaper(path: &Path, value: &str) {
        if value.trim().is_empty() {
            let _ = fs::remove_file(path);
            return;
        }
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(err) = fs::write(path, value.trim()) {
            tracing::warn!(%err, path = %path.display(), "Failed to save custom wallpaper");
        }
    }

    /// Load settings from `path`, tolerating invalid JSON or invalid field values.
    #[must_use]
    pub fn load_from(path: &Path) -> Self {
        if !path.exists() {
            let defaults = Self::default();
            defaults.save_to(path);
            return defaults;
        }
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        if contents.trim().is_empty() {
            return Self::default();
        }

        match serde_json::from_str::<RawSettings>(&contents) {
            Ok(raw) => Self::from_raw(raw),
            Err(err) => {
                tracing::warn!(%err, path = %path.display(), "Invalid settings.json; using defaults");
                Self::default()
            }
        }
    }

    /// Load settings from the default config path.
    #[must_use]
    pub fn load_default() -> Self {
        Self::load_from(&Self::default_path())
    }

    /// Save settings to `path` with 2-space pretty JSON.
    pub fn save_to(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                tracing::warn!(%err, path = %parent.display(), "Failed to create settings dir");
                return;
            }
        }
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(err) = fs::write(path, json) {
                    tracing::warn!(%err, path = %path.display(), "Failed to write settings.json");
                }
            }
            Err(err) => tracing::warn!(%err, "Failed to serialize settings"),
        }
    }

    /// Save settings to the default config path.
    pub fn save_default(&self) {
        self.save_to(&Self::default_path());
    }

    /// Sanitize values in-place (clamping/defaulting invalid fields).
    pub fn sanitize(&mut self) {
        let defaults = Self::default();
        if self.home_url.trim().is_empty() || crate::url::normalize(&self.home_url).is_err() {
            tracing::warn!(home_url = %self.home_url, "Invalid home_url; reverting to default");
            self.home_url = defaults.home_url;
        } else if let Ok(normalized) = crate::url::normalize(&self.home_url) {
            self.home_url = normalized.to_string();
        }
        if !self.default_zoom.is_finite() || self.default_zoom < 0.25 || self.default_zoom > 5.0 {
            tracing::warn!(
                default_zoom = self.default_zoom,
                "Invalid default_zoom; reverting to default"
            );
            self.default_zoom = defaults.default_zoom;
        }
        if self.download_dir.as_os_str().is_empty() {
            self.download_dir = defaults.download_dir;
        }
        if self.wallpaper.trim().is_empty() {
            self.wallpaper = defaults.wallpaper;
        }
        self.private_network.sanitize();
    }

    #[allow(clippy::too_many_lines)]
    fn from_raw(raw: RawSettings) -> Self {
        let mut settings = Self::default();

        if let Some(val) = raw.home_url {
            match serde_json::from_value::<String>(val) {
                Ok(s) if !s.trim().is_empty() && crate::url::normalize(&s).is_ok() => {
                    settings.home_url = crate::url::normalize(&s)
                        .map_or(s, |u| u.to_string());
                }
                other => {
                    tracing::warn!(?other, "Invalid home_url in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.search_engine {
            match serde_json::from_value::<SearchEngine>(val) {
                Ok(engine) => settings.search_engine = engine,
                Err(err) => {
                    tracing::warn!(%err, "Invalid search_engine in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.default_zoom {
            match serde_json::from_value::<f64>(val) {
                Ok(z) if z.is_finite() && (0.25..=5.0).contains(&z) => settings.default_zoom = z,
                other => {
                    tracing::warn!(?other, "Invalid default_zoom in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.telemetry_enabled {
            match serde_json::from_value::<bool>(val) {
                Ok(b) => settings.telemetry_enabled = b,
                Err(err) => {
                    tracing::warn!(%err, "Invalid telemetry_enabled in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.download_dir {
            match serde_json::from_value::<PathBuf>(val) {
                Ok(p) if !p.as_os_str().is_empty() => settings.download_dir = p,
                other => {
                    tracing::warn!(?other, "Invalid download_dir in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.theme {
            match serde_json::from_value::<ThemeMode>(val) {
                Ok(t) => settings.theme = t,
                Err(err) => {
                    tracing::warn!(%err, "Invalid theme in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.wallpaper {
            match serde_json::from_value::<String>(val) {
                Ok(w) if !w.trim().is_empty() => settings.wallpaper = w,
                other => {
                    tracing::warn!(?other, "Invalid wallpaper in settings.json; using default");
                }
            }
        }

        if let Some(val) = raw.permissions {
            settings.permissions = parse_permissions_tolerant(&val);
        }

        if let Some(serde_json::Value::Object(map)) = raw.site_permissions {
            for (origin, val) in map {
                if !origin.trim().is_empty() {
                    settings
                        .site_permissions
                        .insert(origin, parse_permissions_tolerant(&val));
                }
            }
        }

        if let Some(val) = raw.webpattern_hunter_enabled {
            match serde_json::from_value::<bool>(val) {
                Ok(b) => settings.webpattern_hunter_enabled = b,
                Err(err) => {
                    tracing::warn!(%err, "Invalid webpattern_hunter_enabled in settings.json; using default");
                }
            }
        }

        for (raw_opt, target) in [
            (raw.adblock_enabled, &mut settings.adblock_enabled),
            (raw.https_only, &mut settings.https_only),
            (raw.block_animations, &mut settings.block_animations),
            (
                raw.block_heavy_animations,
                &mut settings.block_heavy_animations,
            ),
        ] {
            if let Some(val) = raw_opt {
                if let Ok(b) = serde_json::from_value::<bool>(val) {
                    *target = b;
                }
            }
        }

        if let Some(val) = raw.private_network {
            if let Ok(mut pn) = serde_json::from_value::<PrivateNetworkConfig>(val) {
                pn.sanitize();
                settings.private_network = pn;
            }
        }

        if let Some(val) = raw.homepage {
            match serde_json::from_value::<HomepageConfig>(val) {
                Ok(mut hp) => {
                    if !is_valid_hex_color(&hp.accent_color) {
                        hp.accent_color = HomepageConfig::default().accent_color;
                    }
                    if !hp.custom_bg_light.is_empty() && !is_valid_hex_color(&hp.custom_bg_light) {
                        hp.custom_bg_light.clear();
                    }
                    if !hp.custom_bg_dark.is_empty() && !is_valid_hex_color(&hp.custom_bg_dark) {
                        hp.custom_bg_dark.clear();
                    }
                    hp.shortcuts.truncate(16);
                    settings.homepage = hp;
                }
                Err(err) => {
                    tracing::warn!(%err, "Invalid homepage config in settings.json; using default");
                }
            }
        }

        settings
    }
}

fn is_valid_hex_color(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(u8::is_ascii_hexdigit)
}

fn parse_permissions_tolerant(val: &serde_json::Value) -> PermissionsConfig {
    let mut perms = PermissionsConfig::default();
    let Some(obj) = val.as_object() else {
        tracing::warn!("Invalid permissions object in settings.json; using defaults");
        return perms;
    };
    if let Some(v) = obj.get("camera") {
        if let Ok(p) = serde_json::from_value::<PermissionPolicy>(v.clone()) {
            perms.camera = p;
        }
    }
    if let Some(v) = obj.get("microphone") {
        if let Ok(p) = serde_json::from_value::<PermissionPolicy>(v.clone()) {
            perms.microphone = p;
        }
    }
    if let Some(v) = obj.get("geolocation") {
        if let Ok(p) = serde_json::from_value::<PermissionPolicy>(v.clone()) {
            perms.geolocation = p;
        }
    }
    if let Some(v) = obj.get("notifications") {
        if let Ok(p) = serde_json::from_value::<PermissionPolicy>(v.clone()) {
            perms.notifications = p;
        }
    }
    perms
}

/// Render the local `feather://settings` HTML page populated with `settings`.
#[must_use]
pub fn render_settings_html(settings: &Settings) -> String {
    let settings_json = serde_json::to_string(settings).unwrap_or_else(|_| "{}".to_string());
    let theme_class = match settings.theme {
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "",
    };
    SETTINGS_HTML_TEMPLATE
        .replace("{{THEME_CLASS}}", theme_class)
        .replace("{{SETTINGS_JSON}}", &settings_json)
        .replace("{{LOGO_SVG}}", crate::OFFICIAL_LOGO_SVG)
}

const SETTINGS_HTML_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en" class="{{THEME_CLASS}}">
<head>
  <meta charset="utf-8">
  <title>Settings</title>
  <style>
    :root {
      --bg: #f4f4f5;
      --card: #ffffff;
      --border: #d4d4d8;
      --input-border: #d4d4d8;
      --text: #18181b;
      --muted: #71717a;
      --hover: #e4e4e7;
      --accent: #10b981;
      --ok: #16a34a;
    }
    html.dark {
      color-scheme: dark;
      --bg: #111113;
      --card: #18181b;
      --border: #2e2e35;
      --input-border: #3f3f46;
      --text: #f4f4f5;
      --muted: #a1a1aa;
      --hover: #27272a;
      --accent: #10b981;
      --ok: #4ade80;
    }
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      background: var(--bg);
      color: var(--text);
      margin: 0;
      padding: 28px 24px 48px;
      transition: background 150ms ease, color 150ms ease;
    }
    .container {
      max-width: 680px;
      margin: 0 auto;
      display: flex;
      flex-direction: column;
      gap: 18px;
    }
    .card {
      background: var(--card);
      border: 1px solid var(--border);
      border-radius: 14px;
      padding: 24px;
      box-shadow: 0 4px 18px rgba(15, 23, 42, 0.06);
    }
    h1 { margin: 0 0 4px 0; font-size: 24px; }
    .brand-head { display: flex; align-items: center; gap: 10px; margin-bottom: 4px; }
    .brand-head svg { width: 28px; height: 28px; display: block; flex-shrink: 0; }
    h2 { margin: 0 0 16px 0; font-size: 16px; color: var(--text); border-bottom: 1px solid var(--border); padding-bottom: 8px; }
    .sub { color: var(--muted); font-size: 13px; margin: 0 0 8px 0; }
    .field { margin-bottom: 16px; }
    .field:last-child { margin-bottom: 0; }
    label { display: block; font-size: 13px; font-weight: 600; margin-bottom: 6px; }
    input[type="text"], select {
      width: 100%;
      box-sizing: border-box;
      height: 38px;
      padding: 0 12px;
      border: 1px solid var(--input-border);
      border-radius: 8px;
      font-size: 14px;
      background-color: var(--card);
      color: var(--text);
      outline: none;
    }
    select {
      -webkit-appearance: none;
      appearance: none;
      padding-right: 32px;
      background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 24 24' fill='none' stroke='%2394a3b8' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M6 9l6 6 6-6'/%3E%3C/svg%3E");
      background-position: right 12px center;
      background-size: 12px 12px;
      background-repeat: no-repeat;
    }
    input[type="text"]:focus, select:focus {
      border-color: var(--accent);
    }
    .grid2 {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 14px;
    }
    .row {
      display: flex;
      gap: 8px;
      align-items: center;
      flex-wrap: wrap;
    }
    .checkbox-row {
      display: flex;
      align-items: center;
      gap: 10px;
      font-size: 14px;
      cursor: pointer;
    }
    .actions {
      display: flex;
      align-items: center;
      justify-content: space-between;
    }
    button, .file-btn {
      height: 36px;
      padding: 0 14px;
      border: 1px solid var(--input-border);
      border-radius: 8px;
      background: var(--card);
      color: var(--text);
      font-size: 13px;
      font-weight: 500;
      cursor: pointer;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      transition: background 120ms ease;
    }
    button:hover, .file-btn:hover { background: var(--hover); }
    button.primary {
      background: var(--accent);
      border-color: var(--accent);
      color: #ffffff;
    }
    button.primary:hover { opacity: 0.92; background: var(--accent); }
    .status { font-size: 13px; color: var(--ok); min-height: 18px; font-weight: 500; }
    input[type="file"] { display: none; }
  </style>
</head>
<body>
  <div class="container">
    <div>
      <div class="brand-head">{{LOGO_SVG}}<h1>Feather Settings</h1></div>
      <p class="sub">Changes apply immediately across all open tabs and persist across restarts.</p>
    </div>

    <div class="card">
      <h2>Appearance &amp; New Tab Wallpaper</h2>
      <div class="grid2">
        <div class="field">
          <label for="theme-mode">Color Theme</label>
          <select id="theme-mode">
            <option value="light">Light Mode</option>
            <option value="dark">Dark Mode</option>
          </select>
        </div>
        <div class="field">
          <label for="wallpaper-preset">New Tab Wallpaper</label>
          <select id="wallpaper-preset">
            <option value="aurora">Charcoal / Neutral (Solid)</option>
            <option value="ocean">Graphite Dark (Solid)</option>
            <option value="sunset">Warm Espresso (Solid)</option>
            <option value="midnight">Obsidian Black (Solid)</option>
            <option value="none">Clean Light / Dark</option>
            <option value="custom">Custom Image / URL</option>
          </select>
        </div>
      </div>
      <div class="field">
        <label for="wallpaper-url">Custom Wallpaper Image (Upload or Paste Image URL)</label>
        <div class="row">
          <input id="wallpaper-url" type="text" placeholder="https://example.com/wallpaper.jpg or upload an image" style="flex:1;">
          <label class="file-btn" for="wallpaper-file">Upload Image</label>
          <input id="wallpaper-file" type="file" accept="image/*">
          <button id="wallpaper-apply" class="primary" type="button">Apply</button>
        </div>
      </div>
    </div>

    <div class="card">
      <h2>General &amp; Search</h2>
      <div class="field">
        <label for="home-url">Home Page URL</label>
        <input id="home-url" type="text" autofocus>
      </div>
      <div class="grid2">
        <div class="field">
          <label for="search-engine">Search Engine</label>
          <select id="search-engine">
            <option value="duckduckgo">DuckDuckGo</option>
            <option value="brave">Brave Search</option>
            <option value="google">Google</option>
          </select>
        </div>
        <div class="field">
          <label for="default-zoom">Default Zoom Level</label>
          <select id="default-zoom">
            <option value="0.75">75%</option>
            <option value="0.9">90%</option>
            <option value="1">100%</option>
            <option value="1.1">110%</option>
            <option value="1.25">125%</option>
            <option value="1.5">150%</option>
            <option value="2">200%</option>
          </select>
        </div>
      </div>
      <div class="field">
        <label for="download-dir">Download Directory</label>
        <input id="download-dir" type="text">
      </div>
      <div class="field">
        <label class="checkbox-row">
          <input id="telemetry-enabled" type="checkbox">
          <span>Enable anonymous telemetry (off by default)</span>
        </label>
      </div>
      <div class="field">
        <label class="checkbox-row">
          <input id="wph-enabled" type="checkbox">
          <span>Enable WebPattern Hunter extension (Ctrl+Shift+H)</span>
        </label>
      </div>
    </div>

    <div class="card">
      <h2>Privacy, Security &amp; Animation Blockers</h2>
      <div class="field">
        <label class="checkbox-row">
          <input id="adblock-enabled" type="checkbox">
          <span>Block ads &amp; trackers (Saves RAM &amp; bandwidth)</span>
        </label>
      </div>
      <div class="field">
        <label class="checkbox-row">
          <input id="https-only" type="checkbox">
          <span>HTTPS-Only Mode (Automatically upgrade HTTP to HTTPS)</span>
        </label>
      </div>
      <div class="field">
        <label class="checkbox-row">
          <input id="block-animations" type="checkbox">
          <span>Website Animation Blocker (Disable CSS &amp; Web animations)</span>
        </label>
      </div>
      <div class="field">
        <label class="checkbox-row">
          <input id="block-heavy-animations" type="checkbox">
          <span>Heavy Animated Element Blocker (Pause autoplay looping videos, infinite animations &amp; heavy canvases)</span>
        </label>
      </div>
      <div class="row" style="margin-top: 12px;">
        <button id="clear-history-btn" type="button">Clear Browsing History</button>
        <button id="clear-site-data-btn" type="button">Clear Site Cache &amp; Cookies</button>
      </div>
    </div>

    <div class="card">
      <h2>Private Window Anonymity, Tor Proxy &amp; Encrypted DNS</h2>
      <p class="sub">Applies exclusively to Private Windows (Ctrl+Shift+N). Normal windows always stay direct for maximum speed.</p>
      <div class="grid2">
        <div class="field">
          <label for="priv-proxy-mode">Private Network Routing</label>
          <select id="priv-proxy-mode">
            <option value="direct">Direct (Local Incognito only)</option>
            <option value="tor">Tor SOCKS5 (127.0.0.1:9050)</option>
            <option value="socks5">Custom SOCKS5 Proxy</option>
            <option value="http">Custom HTTP Proxy</option>
          </select>
        </div>
        <div class="field">
          <label for="priv-doh-provider">Encrypted DNS (DoH)</label>
          <select id="priv-doh-provider">
            <option value="off">Off / Handled by Tor or System</option>
            <option value="cloudflare">Cloudflare DoH (1.1.1.1)</option>
            <option value="quad9">Quad9 DoH (9.9.9.9)</option>
            <option value="custom">Custom DoH Endpoint</option>
          </select>
        </div>
        <div class="field">
          <label for="priv-proxy-host">Proxy / Tor Host</label>
          <input id="priv-proxy-host" type="text" placeholder="127.0.0.1">
        </div>
        <div class="field">
          <label for="priv-proxy-port">Proxy / Tor Port</label>
          <input id="priv-proxy-port" type="text" placeholder="9050">
        </div>
        <div class="field">
          <label for="priv-tor-ctrl-port">Tor ControlPort (NEWNYM Rotation)</label>
          <input id="priv-tor-ctrl-port" type="text" placeholder="9051">
        </div>
        <div class="field">
          <label for="priv-doh-url">Custom DoH URL (HTTPS DNS-JSON)</label>
          <input id="priv-doh-url" type="text" placeholder="https://1.1.1.1/dns-query">
        </div>
      </div>
      <div class="field" style="margin-top: 12px;">
        <label class="checkbox-row">
          <input id="priv-block-webrtc" type="checkbox">
          <span>Block WebRTC IP leaks in Private Windows (recommended)</span>
        </label>
      </div>
    </div>

    <div class="card">
      <h2>Device &amp; Site Permissions</h2>
      <div class="grid2">
        <div class="field">
          <label for="perm-camera">Camera</label>
          <select id="perm-camera">
            <option value="ask">Ask every time</option>
            <option value="allow">Allow</option>
            <option value="deny">Block (Disable)</option>
          </select>
        </div>
        <div class="field">
          <label for="perm-microphone">Microphone (Audio)</label>
          <select id="perm-microphone">
            <option value="ask">Ask every time</option>
            <option value="allow">Allow</option>
            <option value="deny">Block (Disable)</option>
          </select>
        </div>
        <div class="field">
          <label for="perm-geolocation">Location (Geolocation)</label>
          <select id="perm-geolocation">
            <option value="ask">Ask every time</option>
            <option value="allow">Allow</option>
            <option value="deny">Block (Disable)</option>
          </select>
        </div>
        <div class="field">
          <label for="perm-notifications">Notifications</label>
          <select id="perm-notifications">
            <option value="ask">Ask every time</option>
            <option value="allow">Allow</option>
            <option value="deny">Block (Disable)</option>
          </select>
        </div>
      </div>
      <div class="field" style="margin-top: 16px;">
        <label>Per-Origin Saved Overrides</label>
        <div id="site-perms-list" class="sub">No per-site overrides saved yet.</div>
      </div>
    </div>

    <div class="card actions">
      <button id="reset-defaults" type="button">Reset to Defaults</button>
      <span id="save-status" class="status"></span>
    </div>
  </div>
  <script>
    (function() {
      const initial = {{SETTINGS_JSON}};
      const themeEl = document.getElementById("theme-mode");
      const wpPresetEl = document.getElementById("wallpaper-preset");
      const wpUrlEl = document.getElementById("wallpaper-url");
      const wpFileEl = document.getElementById("wallpaper-file");
      const homeEl = document.getElementById("home-url");
      const engineEl = document.getElementById("search-engine");
      const zoomEl = document.getElementById("default-zoom");
      const dlEl = document.getElementById("download-dir");
      const telEl = document.getElementById("telemetry-enabled");
      const wphEl = document.getElementById("wph-enabled");
      const adblockEl = document.getElementById("adblock-enabled");
      const httpsOnlyEl = document.getElementById("https-only");
      const blockAnimEl = document.getElementById("block-animations");
      const blockHeavyEl = document.getElementById("block-heavy-animations");
      const sitePermsEl = document.getElementById("site-perms-list");
      const permCamEl = document.getElementById("perm-camera");
      const permMicEl = document.getElementById("perm-microphone");
      const permGeoEl = document.getElementById("perm-geolocation");
      const permNotifEl = document.getElementById("perm-notifications");
      const privModeEl = document.getElementById("priv-proxy-mode");
      const privHostEl = document.getElementById("priv-proxy-host");
      const privPortEl = document.getElementById("priv-proxy-port");
      const privCtrlEl = document.getElementById("priv-tor-ctrl-port");
      const privDohEl = document.getElementById("priv-doh-provider");
      const privDohUrlEl = document.getElementById("priv-doh-url");
      const privRtcEl = document.getElementById("priv-block-webrtc");
      const statusEl = document.getElementById("save-status");

      function send(payload) {
        if (window.ipc && typeof window.ipc.postMessage === "function") {
          window.ipc.postMessage(JSON.stringify(payload));
        }
      }

      function renderSitePerms(sitePerms) {
        window.__featherSavedSitePerms = sitePerms || {};
        while (sitePermsEl.firstChild) sitePermsEl.removeChild(sitePermsEl.firstChild);
        const origins = Object.keys(window.__featherSavedSitePerms);
        if (origins.length === 0) {
          sitePermsEl.textContent = "No per-site overrides saved yet.";
          return;
        }
        origins.forEach(function(origin) {
          const cfg = window.__featherSavedSitePerms[origin] || {};
          const row = document.createElement("div");
          row.className = "row";
          row.style.justifyContent = "space-between";
          row.style.padding = "6px 0";
          const txt = document.createElement("span");
          txt.textContent = origin + " (Cam:" + (cfg.camera||"ask") + ", Mic:" + (cfg.microphone||"ask") + ", Loc:" + (cfg.geolocation||"ask") + ", Notif:" + (cfg.notifications||"ask") + ")";
          const btn = document.createElement("button");
          btn.type = "button";
          btn.textContent = "Reset";
          btn.addEventListener("click", function() {
            delete window.__featherSavedSitePerms[origin];
            renderSitePerms(window.__featherSavedSitePerms);
            send({ action: "clear_site_permissions", url: origin });
            statusEl.textContent = "Site override cleared";
          });
          row.appendChild(txt);
          row.appendChild(btn);
          sitePermsEl.appendChild(row);
        });
      }

      function applyValues(s) {
        window.__featherSavedHomepage = s.homepage || initial.homepage;
        renderSitePerms(s.site_permissions || initial.site_permissions || {});
        themeEl.value = s.theme || "light";
        document.documentElement.classList.toggle("dark", themeEl.value === "dark");
        const wp = s.wallpaper || "aurora";
        if (["aurora", "ocean", "sunset", "midnight", "none", "custom"].includes(wp)) {
          wpPresetEl.value = wp;
        } else {
          wpPresetEl.value = "custom";
          wpUrlEl.value = wp;
        }
        homeEl.value = s.home_url || "";
        engineEl.value = s.search_engine || "duckduckgo";
        zoomEl.value = String(s.default_zoom || 1);
        dlEl.value = s.download_dir || "";
        telEl.checked = !!s.telemetry_enabled;
        wphEl.checked = s.webpattern_hunter_enabled !== false;
        adblockEl.checked = s.adblock_enabled !== false;
        httpsOnlyEl.checked = !!s.https_only;
        blockAnimEl.checked = !!s.block_animations;
        blockHeavyEl.checked = s.block_heavy_animations !== false;
        const perms = s.permissions || {};
        permCamEl.value = perms.camera || "ask";
        permMicEl.value = perms.microphone || "ask";
        permGeoEl.value = perms.geolocation || "ask";
        permNotifEl.value = perms.notifications || "ask";
        const pn = s.private_network || {};
        privModeEl.value = pn.proxy_mode || "direct";
        privHostEl.value = pn.proxy_host || "127.0.0.1";
        privPortEl.value = String(pn.proxy_port || 9050);
        privCtrlEl.value = String(pn.tor_control_port || 9051);
        privDohEl.value = pn.doh_provider || "off";
        privDohUrlEl.value = pn.doh_custom_url || "";
        privRtcEl.checked = pn.block_webrtc !== false;
      }

      function saveNow() {
        document.documentElement.classList.toggle("dark", themeEl.value === "dark");
        const payload = {
          home_url: homeEl.value,
          search_engine: engineEl.value,
          default_zoom: parseFloat(zoomEl.value) || 1.0,
          telemetry_enabled: telEl.checked,
          webpattern_hunter_enabled: wphEl.checked,
          adblock_enabled: adblockEl.checked,
          https_only: httpsOnlyEl.checked,
          block_animations: blockAnimEl.checked,
          block_heavy_animations: blockHeavyEl.checked,
          download_dir: dlEl.value,
          theme: themeEl.value,
          wallpaper: wpPresetEl.value === "custom" ? (wpUrlEl.value.trim() || "custom") : wpPresetEl.value,
          permissions: {
            camera: permCamEl.value,
            microphone: permMicEl.value,
            geolocation: permGeoEl.value,
            notifications: permNotifEl.value
          },
          site_permissions: window.__featherSavedSitePerms || {},
          private_network: {
            proxy_mode: privModeEl.value,
            proxy_host: privHostEl.value.trim() || "127.0.0.1",
            proxy_port: parseInt(privPortEl.value, 10) || 9050,
            tor_control_port: parseInt(privCtrlEl.value, 10) || 9051,
            doh_provider: privDohEl.value,
            doh_custom_url: privDohUrlEl.value.trim(),
            block_webrtc: privRtcEl.checked
          },
          homepage: window.__featherSavedHomepage || initial.homepage
        };
        send({ action: "save_settings", settings: payload });
        statusEl.textContent = "Saved";
      }

      applyValues(initial);
      window.__featherApplySettingsForm = function(s) {
        applyValues(s);
        statusEl.textContent = "Defaults restored";
      };
      window.__featherSetPageTheme = function(theme) {
        themeEl.value = theme || "light";
        document.documentElement.classList.toggle("dark", themeEl.value === "dark");
      };

      [themeEl, wpPresetEl, homeEl, engineEl, zoomEl, dlEl, telEl, wphEl, adblockEl, httpsOnlyEl, blockAnimEl, blockHeavyEl, permCamEl, permMicEl, permGeoEl, permNotifEl, privModeEl, privHostEl, privPortEl, privCtrlEl, privDohEl, privDohUrlEl, privRtcEl]
        .forEach(function(el) { el.addEventListener("change", saveNow); });
      document.getElementById("clear-history-btn").addEventListener("click", function() {
        send({ action: "clear_history" });
        statusEl.textContent = "Browsing history cleared";
      });
      document.getElementById("clear-site-data-btn").addEventListener("click", function() {
        send({ action: "clear_site_data" });
        statusEl.textContent = "Site cache & cookies cleared";
      });
      homeEl.addEventListener("keydown", function(e) {
        if (e.key === "Enter") saveNow();
      });

      document.getElementById("wallpaper-apply").addEventListener("click", function() {
        const val = wpUrlEl.value.trim();
        if (val) {
          wpPresetEl.value = "custom";
          send({ action: "set_wallpaper", data: val });
          statusEl.textContent = "Wallpaper updated";
        } else {
          saveNow();
        }
      });

      wpFileEl.addEventListener("change", function() {
        const file = wpFileEl.files && wpFileEl.files[0];
        if (!file) return;
        const reader = new FileReader();
        reader.onload = function(ev) {
          const img = new Image();
          img.onload = function() {
            const maxDim = 1920;
            let w = img.width;
            let h = img.height;
            if (w > maxDim || h > maxDim) {
              const scale = maxDim / Math.max(w, h);
              w = Math.round(w * scale);
              h = Math.round(h * scale);
            }
            const canvas = document.createElement("canvas");
            canvas.width = w;
            canvas.height = h;
            const ctx = canvas.getContext("2d");
            ctx.drawImage(img, 0, 0, w, h);
            const dataUrl = canvas.toDataURL("image/jpeg", 0.85);
            wpPresetEl.value = "custom";
            wpUrlEl.value = "Uploaded: " + file.name;
            send({ action: "set_wallpaper", data: dataUrl });
            statusEl.textContent = "Wallpaper saved";
          };
          img.src = String(ev.target.result || "");
        };
        reader.readAsDataURL(file);
      });

      document.getElementById("reset-defaults").addEventListener("click", function() {
        send({ action: "reset_settings" });
      });
    })();
  </script>
</body>
</html>"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("feather_test_settings_{name}_{nanos}.json"))
    }

    #[test]
    fn settings_defaults_are_correct() {
        let s = Settings::default();
        assert_eq!(s.home_url, "https://duckduckgo.com/");
        assert_eq!(s.search_engine, SearchEngine::DuckDuckGo);
        assert!((s.default_zoom - 1.0).abs() < f64::EPSILON);
        assert!(!s.telemetry_enabled);
        assert_eq!(s.theme, ThemeMode::Light);
        assert_eq!(s.wallpaper, "aurora");
        assert_eq!(s.permissions.camera, PermissionPolicy::Ask);
        assert!(!s.download_dir.as_os_str().is_empty());
        assert!(!s.webpattern_hunter_enabled);
        assert!(!s.block_heavy_animations);
    }

    #[test]
    fn settings_persist_and_reload_round_trip() {
        let path = temp_path("roundtrip");
        let custom = Settings {
            home_url: "https://github.com/".to_string(),
            search_engine: SearchEngine::Brave,
            default_zoom: 1.25,
            telemetry_enabled: true,
            download_dir: PathBuf::from("/tmp/feather-dl"),
            theme: ThemeMode::Dark,
            wallpaper: "sunset".to_string(),
            permissions: PermissionsConfig {
                camera: PermissionPolicy::Allow,
                microphone: PermissionPolicy::Deny,
                geolocation: PermissionPolicy::Ask,
                notifications: PermissionPolicy::Deny,
            },
            site_permissions: std::collections::BTreeMap::from([(
                "https://example.com".to_string(),
                PermissionsConfig {
                    camera: PermissionPolicy::Deny,
                    ..PermissionsConfig::default()
                },
            )]),
            webpattern_hunter_enabled: false,
            adblock_enabled: false,
            https_only: true,
            block_animations: true,
            block_heavy_animations: false,
            private_network: PrivateNetworkConfig::default(),
            homepage: HomepageConfig {
                show_clock: false,
                clock_24h: false,
                show_weather: true,
                weather_city: "Tokyo".to_string(),
                show_shortcuts: true,
                accent_color: "#f59e0b".to_string(),
                custom_bg_light: "#fafafa".to_string(),
                custom_bg_dark: "#09090b".to_string(),
                shortcuts: vec![HomepageShortcut {
                    name: "Docs".to_string(),
                    url: "https://docs.rs/".to_string(),
                    favicon: "https://docs.rs/favicon.ico".to_string(),
                }],
            },
        };
        custom.save_to(&path);

        let loaded = Settings::load_from(&path);
        assert_eq!(loaded, custom);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn settings_search_engine_url_construction() {
        assert_eq!(
            SearchEngine::DuckDuckGo
                .search_url("rust programming")
                .unwrap()
                .as_str(),
            "https://duckduckgo.com/?q=rust+programming"
        );
        assert_eq!(
            SearchEngine::Brave
                .search_url("rust programming")
                .unwrap()
                .as_str(),
            "https://search.brave.com/search?q=rust+programming"
        );
        assert_eq!(
            SearchEngine::Google
                .search_url("rust programming")
                .unwrap()
                .as_str(),
            "https://www.google.com/search?q=rust+programming"
        );
    }

    #[test]
    fn settings_invalid_values_fall_back_to_defaults() {
        let path = temp_path("invalid_fields");
        fs::write(
            &path,
            r#"{
  "home_url": "",
  "search_engine": "nonexistent_engine",
  "default_zoom": -4.0,
  "telemetry_enabled": "not_a_bool",
  "download_dir": "",
  "theme": "neon",
  "wallpaper": "",
  "permissions": { "camera": "always", "microphone": "deny" },
  "webpattern_hunter_enabled": "yes",
  "homepage": { "accent_color": "not_hex", "custom_bg_dark": "bad", "show_clock": false }
}"#,
        )
        .expect("write invalid settings");

        let loaded = Settings::load_from(&path);
        let defaults = Settings::default();
        assert_eq!(loaded.home_url, defaults.home_url);
        assert_eq!(loaded.search_engine, defaults.search_engine);
        assert!((loaded.default_zoom - defaults.default_zoom).abs() < f64::EPSILON);
        assert_eq!(loaded.telemetry_enabled, defaults.telemetry_enabled);
        assert_eq!(loaded.download_dir, defaults.download_dir);
        assert_eq!(loaded.theme, defaults.theme);
        assert_eq!(loaded.wallpaper, defaults.wallpaper);
        assert_eq!(loaded.permissions.camera, PermissionPolicy::Ask);
        assert_eq!(loaded.permissions.microphone, PermissionPolicy::Deny);
        assert_eq!(loaded.webpattern_hunter_enabled, defaults.webpattern_hunter_enabled);
        assert_eq!(loaded.homepage.accent_color, defaults.homepage.accent_color);
        assert_eq!(loaded.homepage.custom_bg_dark, "");
        assert!(!loaded.homepage.show_clock);

        let _ = fs::remove_file(path);
    }
}
