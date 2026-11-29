use crate::permissions::PermissionPromptPayload;
use crate::settings::ThemeMode;
use serde::Serialize;

/// Height in CSS pixels of the dedicated browser chrome (36px tab strip + 48px nav bar).
pub const CHROME_HEIGHT_PX: u32 = 84;

/// Height in CSS pixels when the 44px chrome shelf (menu drawer, find bar, or permission bar) is open.
pub const CHROME_EXPANDED_HEIGHT_PX: u32 = 128;

/// Minimal tab descriptor synchronized into the dedicated chrome `WebView`.
#[derive(Debug, Clone, Serialize)]
pub struct TabDescriptor<'a> {
    pub id: u64,
    pub title: &'a str,
    pub active: bool,
    pub loading: bool,
}

/// Snapshot of browser chrome state synchronized into the chrome `WebView`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeSnapshot<'a> {
    pub tabs: &'a [TabDescriptor<'a>],
    pub active_tab_id: u64,
    pub url: &'a str,
    pub loading: bool,
    pub can_back: bool,
    pub can_forward: bool,
    pub is_bookmarked: bool,
    pub incognito: bool,
    pub private_proxy_badge: &'a str,
    pub private_can_rotate: bool,
    pub fullscreen: bool,
    pub theme: &'a str,
    pub accent_color: &'a str,
    pub active_downloads: usize,
    pub extension_enabled: bool,
    pub adblock_enabled: bool,
    pub zoom_pct: u32,
}

/// Render the self-contained HTML shell loaded once into the dedicated chrome `WebView`.
#[must_use]
pub fn render_chrome_shell_html(theme: ThemeMode, accent_color: &str, incognito: bool) -> String {
    let theme_class = match theme {
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "",
    };
    let incog_class = if incognito { "incognito" } else { "" };
    let safe_accent = if accent_color.starts_with('#') {
        accent_color
    } else {
        "#10b981"
    };
    let logo_uri_json = serde_json::to_string(&crate::official_logo_data_uri())
        .unwrap_or_else(|_| "\"\"".to_string())
        .replace("</", "<\\/");

    CHROME_SHELL_HTML
        .replace("{{THEME_CLASS}}", theme_class)
        .replace("{{INCOG_CLASS}}", incog_class)
        .replace("{{ACCENT}}", safe_accent)
        .replace("{{LOGO_URI_JSON}}", &logo_uri_json)
        .replace("{{BASE_HEIGHT}}", &CHROME_HEIGHT_PX.to_string())
        .replace("{{EXPANDED_HEIGHT}}", &CHROME_EXPANDED_HEIGHT_PX.to_string())
}

/// Build JavaScript to synchronize the chrome `WebView` with the latest [`ChromeSnapshot`].
#[must_use]
pub fn update_chrome_state_script(snapshot: &ChromeSnapshot<'_>) -> String {
    let json = serde_json::to_string(snapshot)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");
    format!("window.__featherSyncChrome && window.__featherSyncChrome({json});")
}

/// Build JavaScript evaluated on `chrome_webview` to focus and select the omnibox URL input.
#[must_use]
pub fn focus_address_bar_script() -> &'static str {
    "window.__featherFocusAddressBar && window.__featherFocusAddressBar();"
}

/// Build JavaScript evaluated on `chrome_webview` to toggle or focus the Find-in-Page shelf.
#[must_use]
pub fn toggle_find_bar_script() -> &'static str {
    "window.__featherOpenFind && window.__featherOpenFind();"
}

/// Build JavaScript evaluated on `chrome_webview` to close any open shelf (menu or find bar).
#[must_use]
pub fn close_chrome_overlays_script() -> &'static str {
    "window.__featherCloseShelf && window.__featherCloseShelf();"
}

/// Build JavaScript evaluated on `chrome_webview` to display an interactive permission prompt shelf.
#[must_use]
pub fn show_permission_prompt_script(prompt: &PermissionPromptPayload) -> String {
    let payload_json = serde_json::to_string(prompt)
        .unwrap_or_else(|_| "null".to_string())
        .replace("</", "<\\/");
    format!("window.__featherShowPermissionPrompt && window.__featherShowPermissionPrompt({payload_json});")
}

/// Build JavaScript evaluated lazily on the active content tab to show the right-click context menu.
#[must_use]
pub fn show_context_menu_script(x: i32, y: i32, can_back: bool, can_forward: bool) -> String {
    format!(
        "({PAGE_OVERLAY_SCRIPT})({{\"kind\":\"context\",\"x\":{x},\"y\":{y},\"canBack\":{can_back},\"canForward\":{can_forward}}});"
    )
}

/// Build JavaScript evaluated lazily on the active content tab to show the RUSH player/stream picker.
#[must_use]
pub fn open_rush_picker_script(streams: &[crate::rush::RushStreamCandidate]) -> String {
    let json = serde_json::to_string(streams)
        .unwrap_or_else(|_| "[]".to_string())
        .replace("</", "<\\/");
    format!("({PAGE_OVERLAY_SCRIPT})({{\"kind\":\"rush\",\"streams\":{json}}});")
}

const CHROME_SHELL_HTML: &str = r#"<!DOCTYPE html>
<html lang="en" class="{{THEME_CLASS}} {{INCOG_CLASS}}">
<head>
<meta charset="utf-8">
<style>
  :root {
    --strip-bg: #e8eaed;
    --nav-bg: #ffffff;
    --shelf-bg: #f6f7f9;
    --tab-hover: rgba(0,0,0,0.06);
    --tab-active: #ffffff;
    --input-bg: #f1f3f4;
    --input-focus: #ffffff;
    --border: #d4d4d8;
    --text: #18181b;
    --muted: #5f6368;
    --accent: {{ACCENT}};
    --danger: #ef4444;
  }
  html.dark {
    --strip-bg: #18181d;
    --nav-bg: #26262c;
    --shelf-bg: #202026;
    --tab-hover: rgba(255,255,255,0.08);
    --tab-active: #26262c;
    --input-bg: #19191f;
    --input-focus: #121216;
    --border: #3a3a44;
    --text: #f4f4f5;
    --muted: #a1a1aa;
  }
  html.incognito {
    --strip-bg: #1e1b2e;
    --nav-bg: #28243c;
    --shelf-bg: #221e33;
    --tab-hover: rgba(255,255,255,0.08);
    --tab-active: #28243c;
    --input-bg: #1a1728;
    --input-focus: #12101c;
    --border: #3f385c;
    --text: #f5f3ff;
    --muted: #c4b5fd;
  }
  * { box-sizing: border-box; }
  html, body {
    margin: 0; padding: 0; overflow: hidden; user-select: none;
    background: var(--strip-bg); color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    font-size: 13px;
  }
  #chrome-shell {
    position: relative; display: flex; flex-direction: column; width: 100vw;
  }

  /* Tab strip (36px) */
  #tab-strip {
    height: 36px; display: flex; align-items: flex-end; gap: 3px;
    padding: 5px 8px 0; background: var(--strip-bg);
  }
  #brand-logo {
    width: 18px; height: 18px; border-radius: 4px; margin: 0 4px 6px 2px; flex-shrink: 0;
  }
  #priv-pill {
    display: none; align-items: center; gap: 5px; height: 24px; margin: 0 4px 4px 0;
    padding: 0 8px; border-radius: 999px; background: rgba(167,139,250,0.18);
    color: #ddd6fe; border: 1px solid rgba(167,139,250,0.35);
    font-size: 11px; font-weight: 600; flex-shrink: 0; white-space: nowrap;
  }
  #priv-pill.visible { display: inline-flex; }
  #priv-rotate {
    border: none; background: rgba(255,255,255,0.14); color: inherit;
    border-radius: 999px; padding: 1px 6px; font-size: 10px; font-weight: 700; cursor: pointer;
    display: none;
  }
  #priv-rotate.visible { display: inline-block; }
  #tabs-list {
    display: flex; align-items: flex-end; gap: 2px; flex: 1; min-width: 0; overflow: hidden;
  }
  .tab {
    height: 30px; flex: 1 1 140px; min-width: 64px; max-width: 210px;
    display: flex; align-items: center; gap: 6px; padding: 0 8px 0 10px;
    border-radius: 8px 8px 0 0; color: var(--muted); cursor: pointer;
    transition: background .1s, color .1s; overflow: hidden;
  }
  .tab:hover { background: var(--tab-hover); color: var(--text); }
  .tab.active {
    background: var(--tab-active); color: var(--text); font-weight: 500;
  }
  .tab-dot {
    width: 7px; height: 7px; border-radius: 50%; background: var(--accent);
    flex-shrink: 0; opacity: 0.7; display: none; animation: pulse 1s infinite;
  }
  .tab.loading .tab-dot { display: block; }
  @keyframes pulse { 0%,100%{opacity:0.35;} 50%{opacity:1;} }
  .tab-title {
    flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-size: 12px;
  }
  .tab-close {
    width: 18px; height: 18px; border-radius: 50%; border: none; background: transparent;
    color: var(--muted); font-size: 14px; line-height: 1; cursor: pointer;
    display: flex; align-items: center; justify-content: center; flex-shrink: 0; opacity: 0.7;
  }
  .tab-close:hover { background: var(--tab-hover); color: var(--text); opacity: 1; }
  #new-tab-btn {
    width: 26px; height: 26px; margin: 0 2px 3px 2px; border: none; border-radius: 50%;
    background: transparent; color: var(--muted); font-size: 18px; line-height: 1;
    cursor: pointer; flex-shrink: 0; display: flex; align-items: center; justify-content: center;
  }
  #new-tab-btn:hover { background: var(--tab-hover); color: var(--text); }

  /* Navigation bar (48px) */
  #nav-bar {
    position: relative; height: 48px; display: flex; align-items: center; gap: 6px;
    padding: 0 10px; background: var(--nav-bg); border-bottom: 1px solid var(--border);
  }
  .nav-btn {
    position: relative; width: 32px; height: 32px; border-radius: 50%; border: none;
    background: transparent; color: var(--text); cursor: pointer; flex-shrink: 0;
    display: inline-flex; align-items: center; justify-content: center; padding: 0;
  }
  .nav-btn:hover:not(:disabled) { background: var(--tab-hover); }
  .nav-btn:disabled { opacity: 0.35; cursor: default; }
  .nav-btn.active { background: var(--tab-hover); color: var(--accent); }
  .nav-btn svg { width: 16px; height: 16px; stroke: currentColor; stroke-width: 2; fill: none; stroke-linecap: round; stroke-linejoin: round; }

  #omnibox-wrap {
    flex: 1; min-width: 120px; height: 32px; display: flex; align-items: center; gap: 6px;
    padding: 0 8px 0 10px; border-radius: 999px; background: var(--input-bg);
    border: 1.5px solid transparent; transition: border-color .12s, background .12s;
  }
  #omnibox-wrap:focus-within {
    background: var(--input-focus); border-color: var(--accent);
  }
  #sec-icon {
    width: 14px; height: 14px; color: var(--muted); display: flex; align-items: center;
    justify-content: center; flex-shrink: 0;
  }
  #sec-icon.secure { color: var(--accent); }
  #sec-icon svg { width: 14px; height: 14px; stroke: currentColor; stroke-width: 2; fill: none; stroke-linecap: round; stroke-linejoin: round; }
  #url-input {
    flex: 1; min-width: 0; border: none; outline: none; background: transparent;
    color: var(--text); font-size: 13px; font-family: inherit; user-select: text;
  }
  #bookmark-btn {
    width: 24px; height: 24px; border: none; border-radius: 50%; background: transparent;
    color: var(--muted); cursor: pointer; display: flex; align-items: center; justify-content: center;
    padding: 0; flex-shrink: 0;
  }
  #bookmark-btn:hover { background: var(--tab-hover); color: var(--text); }
  #bookmark-btn.bookmarked { color: #f59e0b; }
  #bookmark-btn svg { width: 14px; height: 14px; stroke: currentColor; stroke-width: 2; }

  .badge-dot {
    position: absolute; top: 3px; right: 3px; min-width: 14px; height: 14px; padding: 0 3px;
    border-radius: 999px; background: var(--accent); color: #fff; font-size: 9px; font-weight: 700;
    line-height: 14px; text-align: center; display: none;
  }
  .badge-dot.visible { display: block; }

  #progress-line {
    position: absolute; left: 0; right: 0; bottom: 0; height: 2px;
    background: var(--accent); transform-origin: left center; transform: scaleX(0);
    opacity: 0; transition: opacity .15s;
  }
  #progress-line.active {
    opacity: 1; animation: prog-slide 1.2s ease-in-out infinite;
  }
  @keyframes prog-slide {
    0% { transform: scaleX(0.05) translateX(0); }
    50% { transform: scaleX(0.55) translateX(35%); }
    100% { transform: scaleX(0.15) translateX(550%); }
  }

  /* Expandable Shelf (44px, shown only for menu / find / permission prompt) */
  #shelf {
    display: none; height: 44px; padding: 0 12px; align-items: center; gap: 6px;
    background: var(--shelf-bg); border-bottom: 1px solid var(--border); overflow: hidden;
  }
  #shelf.open { display: flex; }
  .shelf-pane { display: none; align-items: center; gap: 6px; width: 100%; }
  .shelf-pane.active { display: flex; }

  .pill-btn {
    height: 27px; padding: 0 9px; border-radius: 7px; border: 1px solid var(--border);
    background: var(--nav-bg); color: var(--text); font-size: 11.5px; font-weight: 500;
    cursor: pointer; white-space: nowrap; flex-shrink: 0;
  }
  .pill-btn:hover { background: var(--tab-hover); }
  .pill-btn.primary { background: var(--accent); color: #052e16; border-color: var(--accent); font-weight: 600; }
  .pill-btn.danger { color: var(--danger); }
  .menu-sep { width: 1px; height: 18px; background: var(--border); margin: 0 2px; flex-shrink: 0; }
  .spacer { flex: 1; }

  #find-input {
    width: 240px; max-width: 45vw; height: 28px; padding: 0 10px; border-radius: 7px;
    border: 1px solid var(--border); background: var(--input-focus); color: var(--text);
    font-size: 12.5px; outline: none; user-select: text;
  }
  #find-input:focus { border-color: var(--accent); }
  #perm-text { font-size: 12.5px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .perm-remember { display: inline-flex; align-items: center; gap: 4px; font-size: 12px; color: var(--muted); white-space: nowrap; }
</style>
</head>
<body>
<div id="chrome-shell">
  <div id="tab-strip">
    <img id="brand-logo" alt="Feather" />
    <div id="priv-pill">
      <span id="priv-label">Private</span>
      <button id="priv-rotate" type="button" title="Request a new Tor exit IP">New IP</button>
    </div>
    <div id="tabs-list"></div>
    <button id="new-tab-btn" type="button" title="New Tab (Ctrl+T)">+</button>
  </div>

  <div id="nav-bar">
    <button id="back-btn" class="nav-btn" type="button" title="Back (Alt+Left)">
      <svg viewBox="0 0 24 24"><polyline points="15 18 9 12 15 6"/></svg>
    </button>
    <button id="fwd-btn" class="nav-btn" type="button" title="Forward (Alt+Right)">
      <svg viewBox="0 0 24 24"><polyline points="9 18 15 12 9 6"/></svg>
    </button>
    <button id="reload-btn" class="nav-btn" type="button" title="Reload (Ctrl+R)">
      <svg id="reload-svg" viewBox="0 0 24 24"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>
    </button>

    <div id="omnibox-wrap">
      <span id="sec-icon" title="Connection info">
        <svg viewBox="0 0 24 24"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>
      </span>
      <input id="url-input" type="text" spellcheck="false" autocomplete="off" placeholder="Search or enter web address" />
      <button id="bookmark-btn" type="button" title="Bookmark this page (Ctrl+D)">
        <svg viewBox="0 0 24 24" fill="none"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
      </button>
    </div>

    <button id="rush-btn" class="nav-btn" type="button" title="RUSH Video Player">
      <svg viewBox="0 0 24 24"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>
    </button>
    <button id="dl-btn" class="nav-btn" type="button" title="Downloads (Ctrl+J)">
      <svg viewBox="0 0 24 24"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
      <span id="dl-badge" class="badge-dot">0</span>
    </button>
    <button id="priv-win-btn" class="nav-btn" type="button" title="New Private Window (Ctrl+Shift+N)">
      <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
    </button>
    <button id="menu-btn" class="nav-btn" type="button" title="Feather Menu">
      <svg viewBox="0 0 24 24"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="18" x2="21" y2="18"/></svg>
    </button>

    <div id="progress-line"></div>
  </div>

  <div id="shelf">
    <!-- Main Menu Shelf -->
    <div id="pane-menu" class="shelf-pane">
      <button id="m-new-win" class="pill-btn" type="button">New Window</button>
      <button id="m-history" class="pill-btn" type="button">History</button>
      <button id="m-bookmarks" class="pill-btn" type="button">Bookmarks</button>
      <button id="m-downloads" class="pill-btn" type="button">Downloads</button>
      <div class="menu-sep"></div>
      <button id="m-find" class="pill-btn" type="button">Find</button>
      <button id="m-zoom-out" class="pill-btn" type="button">-</button>
      <button id="m-zoom-reset" class="pill-btn" type="button">100%</button>
      <button id="m-zoom-in" class="pill-btn" type="button">+</button>
      <div class="menu-sep"></div>
      <button id="m-adblock" class="pill-btn" type="button">Shield: On</button>
      <button id="m-theme" class="pill-btn" type="button">Theme</button>
      <button id="m-ext" class="pill-btn" type="button" style="display:none;">WebPattern</button>
      <button id="m-devtools" class="pill-btn" type="button">DevTools</button>
      <button id="m-settings" class="pill-btn" type="button">Settings</button>
      <div class="spacer"></div>
      <button id="m-close" class="pill-btn" type="button">Done</button>
    </div>

    <!-- Find in Page Shelf -->
    <div id="pane-find" class="shelf-pane">
      <input id="find-input" type="search" placeholder="Find in page..." />
      <button id="f-prev" class="pill-btn" type="button">Prev</button>
      <button id="f-next" class="pill-btn" type="button">Next</button>
      <div class="spacer"></div>
      <button id="f-close" class="pill-btn" type="button">Close</button>
    </div>

    <!-- Permission Prompt Shelf -->
    <div id="pane-perm" class="shelf-pane">
      <span id="perm-text"></span>
      <div class="spacer"></div>
      <label class="perm-remember"><input id="perm-remember" type="checkbox" checked /> Remember</label>
      <button id="perm-deny" class="pill-btn danger" type="button">Block</button>
      <button id="perm-allow" class="pill-btn primary" type="button">Allow</button>
    </div>
  </div>
</div>

<script>
(() => {
  const BASE_H = {{BASE_HEIGHT}};
  const EXPANDED_H = {{EXPANDED_HEIGHT}};
  const STATE = {
    tabs: [],
    activeTabId: 0,
    url: "",
    loading: false,
    canBack: false,
    canForward: false,
    isBookmarked: false,
    incognito: false,
    privateProxyBadge: "",
    privateCanRotate: false,
    theme: "light",
    accentColor: "{{ACCENT}}",
    activeDownloads: 0,
    extensionEnabled: false,
    adblockEnabled: true,
    zoomPct: 100
  };
  let activeShelf = null; // null | "menu" | "find" | "perm"
  let activePerm = null;

  function send(msg) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }

  const brandLogo = document.getElementById("brand-logo");
  brandLogo.src = {{LOGO_URI_JSON}};
  brandLogo.onclick = () => send({ type: "GoHome" });

  const tabsList = document.getElementById("tabs-list");
  const backBtn = document.getElementById("back-btn");
  const fwdBtn = document.getElementById("fwd-btn");
  const reloadBtn = document.getElementById("reload-btn");
  const urlInput = document.getElementById("url-input");
  const secIcon = document.getElementById("sec-icon");
  const bmBtn = document.getElementById("bookmark-btn");
  const dlBadge = document.getElementById("dl-badge");
  const menuBtn = document.getElementById("menu-btn");
  const shelf = document.getElementById("shelf");
  const findInput = document.getElementById("find-input");
  const privPill = document.getElementById("priv-pill");
  const privLabel = document.getElementById("priv-label");
  const privRotate = document.getElementById("priv-rotate");
  const progressLine = document.getElementById("progress-line");

  let lastSyncedUrl = "";
  let lastActiveTabId = 0;

  function setShelf(kind) {
    activeShelf = kind;
    shelf.classList.toggle("open", !!kind);
    menuBtn.classList.toggle("active", kind === "menu");
    ["menu", "find", "perm"].forEach(k => {
      const el = document.getElementById("pane-" + k);
      if (el) el.classList.toggle("active", kind === k);
    });
    send({ type: "ChromeHeight", height: kind ? EXPANDED_H : BASE_H });
    if (kind === "find") {
      setTimeout(() => { findInput.focus(); findInput.select(); }, 20);
    }
  }

  document.getElementById("new-tab-btn").onclick = () => send({ type: "NewTab" });
  backBtn.onclick = () => send({ type: "Back" });
  fwdBtn.onclick = () => send({ type: "Forward" });
  reloadBtn.onclick = () => send({ type: STATE.loading ? "StopLoading" : "Reload" });
  bmBtn.onclick = () => send({ type: "ToggleBookmark" });
  document.getElementById("rush-btn").onclick = () => send({ type: "RushScan" });
  document.getElementById("dl-btn").onclick = () => send({ type: "OpenDownloads" });
  document.getElementById("priv-win-btn").onclick = () => send({ type: "NewPrivateWindow" });
  privRotate.onclick = () => send({ type: "RotatePrivateIp" });
  menuBtn.onclick = () => setShelf(activeShelf === "menu" ? null : "menu");

  // Menu shelf actions
  function menuAction(id, msg) {
    document.getElementById(id).onclick = () => {
      setShelf(null);
      send(msg);
    };
  }
  menuAction("m-new-win", { type: "NewWindow" });
  menuAction("m-history", { type: "OpenHistory" });
  menuAction("m-bookmarks", { type: "OpenBookmarks" });
  menuAction("m-downloads", { type: "OpenDownloads" });
  menuAction("m-theme", { type: "ToggleTheme" });
  menuAction("m-ext", { type: "OpenExtension" });
  menuAction("m-devtools", { type: "OpenDevtools" });
  menuAction("m-settings", { type: "OpenSettings" });
  document.getElementById("m-find").onclick = () => setShelf("find");
  document.getElementById("m-zoom-out").onclick = () => send({ type: "ZoomOut" });
  document.getElementById("m-zoom-reset").onclick = () => send({ type: "ZoomReset" });
  document.getElementById("m-zoom-in").onclick = () => send({ type: "ZoomIn" });
  document.getElementById("m-adblock").onclick = () => send({ type: "ToggleAdblock" });
  document.getElementById("m-close").onclick = () => setShelf(null);

  // Find shelf actions
  findInput.addEventListener("input", () => {
    send({ type: "FindQuery", query: findInput.value, forward: true });
  });
  findInput.addEventListener("keydown", e => {
    if (e.key === "Enter") {
      e.preventDefault();
      send({ type: "FindQuery", query: findInput.value, forward: !e.shiftKey });
    } else if (e.key === "Escape") {
      e.preventDefault();
      send({ type: "FindClose" });
      setShelf(null);
    }
  });
  document.getElementById("f-prev").onclick = () => send({ type: "FindQuery", query: findInput.value, forward: false });
  document.getElementById("f-next").onclick = () => send({ type: "FindQuery", query: findInput.value, forward: true });
  document.getElementById("f-close").onclick = () => {
    send({ type: "FindClose" });
    setShelf(null);
  };

  // Permission shelf actions
  function resolvePerm(allow) {
    if (!activePerm) return;
    const remember = !!document.getElementById("perm-remember").checked;
    send({
      type: "ResolvePermission",
      request_id: activePerm.request_id,
      allow,
      origin: activePerm.origin || "",
      kind: activePerm.kind || "",
      remember
    });
    activePerm = null;
    setShelf(null);
  }
  document.getElementById("perm-allow").onclick = () => resolvePerm(true);
  document.getElementById("perm-deny").onclick = () => resolvePerm(false);

  // Omnibox interactions
  urlInput.addEventListener("focus", () => {
    setTimeout(() => { try { urlInput.select(); } catch (_) {} }, 0);
  });
  urlInput.addEventListener("keydown", e => {
    if (e.key === "Enter") {
      e.preventDefault();
      const val = urlInput.value.trim();
      urlInput.blur();
      if (val) send({ type: "Navigate", url: val });
    } else if (e.key === "Escape") {
      e.preventDefault();
      urlInput.value = STATE.url || "";
      urlInput.blur();
    }
  });

  function renderTabs() {
    tabsList.innerHTML = "";
    (STATE.tabs || []).forEach(t => {
      const el = document.createElement("div");
      el.className = "tab" + (t.active ? " active" : "") + (t.loading ? " loading" : "");
      el.title = t.title || "New Tab";
      el.onclick = () => send({ type: "SwitchTab", id: t.id });
      el.onauxclick = e => {
        if (e.button === 1) {
          e.preventDefault();
          send({ type: "CloseTab", id: t.id });
        }
      };

      const dot = document.createElement("span");
      dot.className = "tab-dot";
      const title = document.createElement("span");
      title.className = "tab-title";
      title.textContent = t.title || "New Tab";
      const close = document.createElement("button");
      close.className = "tab-close";
      close.type = "button";
      close.title = "Close Tab (Ctrl+W)";
      close.textContent = "×";
      close.onclick = e => {
        e.stopPropagation();
        send({ type: "CloseTab", id: t.id });
      };

      el.appendChild(dot);
      el.appendChild(title);
      el.appendChild(close);
      tabsList.appendChild(el);
    });
  }

  function renderState() {
    document.documentElement.classList.toggle("dark", STATE.theme === "dark");
    document.documentElement.classList.toggle("incognito", !!STATE.incognito);
    if (STATE.accentColor) {
      document.documentElement.style.setProperty("--accent", STATE.accentColor);
    }

    privPill.classList.toggle("visible", !!STATE.incognito);
    privLabel.textContent = STATE.privateProxyBadge || "Private";
    privRotate.classList.toggle("visible", !!STATE.privateCanRotate);

    backBtn.disabled = !STATE.canBack;
    fwdBtn.disabled = !STATE.canForward;

    reloadBtn.title = STATE.loading ? "Stop loading (Esc)" : "Reload (Ctrl+R)";
    reloadBtn.innerHTML = STATE.loading
      ? '<svg viewBox="0 0 24 24"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>'
      : '<svg viewBox="0 0 24 24"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>';
    progressLine.classList.toggle("active", !!STATE.loading);

    const u = STATE.url || "";
    const isSecure = u.startsWith("https://") || u.startsWith("feather://");
    secIcon.classList.toggle("secure", isSecure);
    secIcon.title = isSecure ? "Secure connection" : "Not secure / Local";
    const urlChanged = (u !== lastSyncedUrl) || (STATE.activeTabId !== lastActiveTabId);
    if (document.activeElement !== urlInput || urlChanged) {
      urlInput.value = u.startsWith("feather://newtab") ? "" : u;
    }
    lastSyncedUrl = u;
    lastActiveTabId = STATE.activeTabId || 0;

    bmBtn.classList.toggle("bookmarked", !!STATE.isBookmarked);
    const poly = bmBtn.querySelector("polygon");
    if (poly) poly.setAttribute("fill", STATE.isBookmarked ? "currentColor" : "none");

    dlBadge.textContent = String(STATE.activeDownloads || 0);
    dlBadge.classList.toggle("visible", (STATE.activeDownloads || 0) > 0);

    document.getElementById("m-zoom-reset").textContent = (STATE.zoomPct || 100) + "%";
    document.getElementById("m-adblock").textContent = "Shield: " + (STATE.adblockEnabled ? "On" : "Off");
    document.getElementById("m-ext").style.display = STATE.extensionEnabled ? "inline-block" : "none";

    renderTabs();
  }

  window.__featherSyncChrome = patch => {
    Object.assign(STATE, patch || {});
    renderState();
  };
  window.__featherFocusAddressBar = () => {
    urlInput.focus();
    urlInput.select();
  };
  window.__featherOpenFind = () => {
    setShelf("find");
  };
  window.__featherCloseShelf = () => {
    if (activeShelf === "find") send({ type: "FindClose" });
    setShelf(null);
  };
  window.__featherShowPermissionPrompt = prompt => {
    if (!prompt) return;
    activePerm = prompt;
    document.getElementById("perm-text").textContent =
      (prompt.origin || "This site") + " requests access to " + (prompt.kind || "permission");
    setShelf("perm");
  };

  window.addEventListener("keydown", e => {
    if (e.defaultPrevented) return;
    if (e.key === "Escape" && activeShelf) {
      e.preventDefault();
      window.__featherCloseShelf();
      return;
    }
    const mod = e.ctrlKey || e.metaKey;
    if (!mod || e.altKey) return;
    const k = (e.key || "").toLowerCase();
    if (e.shiftKey) {
      if (k === "t") { e.preventDefault(); send({ type: "ReopenClosedTab" }); }
      else if (k === "n") { e.preventDefault(); send({ type: "NewPrivateWindow" }); }
      else if (k === "d") { e.preventDefault(); send({ type: "ToggleTheme" }); }
      else if (k === "h") { e.preventDefault(); send({ type: "OpenExtension" }); }
      else if (k === "v") { e.preventDefault(); send({ type: "RushScan" }); }
      else if (k === "i") { e.preventDefault(); send({ type: "OpenDevtools" }); }
      return;
    }
    if (k === "t") { e.preventDefault(); send({ type: "NewTab" }); }
    else if (k === "w") { e.preventDefault(); send({ type: "CloseTab", id: 0 }); }
    else if (k === "n") { e.preventDefault(); send({ type: "NewWindow" }); }
    else if (k === "l") { e.preventDefault(); window.__featherFocusAddressBar(); }
    else if (k === "f") { e.preventDefault(); setShelf("find"); }
    else if (k === "d") { e.preventDefault(); send({ type: "ToggleBookmark" }); }
    else if (k === "h") { e.preventDefault(); setShelf(null); send({ type: "OpenHistory" }); }
    else if (k === "b") { e.preventDefault(); setShelf(null); send({ type: "OpenBookmarks" }); }
    else if (k === "j") { e.preventDefault(); setShelf(null); send({ type: "OpenDownloads" }); }
    else if (k === ",") { e.preventDefault(); setShelf(null); send({ type: "OpenSettings" }); }
    else if (k === "r") { e.preventDefault(); send({ type: "Reload" }); }
    else if (k === "=" || k === "+") { e.preventDefault(); send({ type: "ZoomIn" }); }
    else if (k === "-") { e.preventDefault(); send({ type: "ZoomOut" }); }
    else if (k === "0") { e.preventDefault(); send({ type: "ZoomReset" }); }
    else if (k === "q") { e.preventDefault(); send({ type: "Quit" }); }
  }, true);
})();
</script>
</body>
</html>"#;

const PAGE_OVERLAY_SCRIPT: &str = r#"function(cfg) {
  function send(msg) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }
  function copyText(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).catch(() => {});
    }
    send({ action: "write_clipboard_text", text: String(text || "") });
  }
  let host = document.getElementById("feather-page-overlay");
  if (!host) {
    host = document.createElement("div");
    host.id = "feather-page-overlay";
    host.style.cssText = "position:fixed;inset:0;z-index:2147483647;pointer-events:none;";
    (document.body || document.documentElement).appendChild(host);
  }
  const shadow = host.shadowRoot || host.attachShadow({ mode: "open" });
  shadow.innerHTML = "";

  const style = document.createElement("style");
  style.textContent = `
    .backdrop { position:fixed; inset:0; pointer-events:auto; background:transparent; }
    .ctx-menu {
      position:fixed; pointer-events:auto; min-width:210px; max-width:280px;
      background:#1e1e24; color:#f4f4f5; border:1px solid #3a3a44; border-radius:10px;
      box-shadow:0 12px 32px rgba(0,0,0,0.45); padding:5px;
      font:500 12.5px/1.3 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;
    }
    .ctx-item {
      display:block; width:100%; text-align:left; padding:7px 10px; border:none; border-radius:6px;
      background:transparent; color:inherit; font:inherit; cursor:pointer;
    }
    .ctx-item:hover:not(:disabled) { background:rgba(255,255,255,0.1); }
    .ctx-item:disabled { opacity:0.4; cursor:default; }
    .ctx-sep { height:1px; background:#3a3a44; margin:4px 6px; }
    .rush-card {
      position:fixed; top:12px; right:16px; width:360px; max-width:calc(100vw - 32px);
      max-height:calc(100vh - 24px); overflow:auto; pointer-events:auto;
      background:#18181d; color:#f4f4f5; border:1px solid #3a3a44; border-radius:12px;
      box-shadow:0 16px 40px rgba(0,0,0,0.55); padding:14px;
      font:500 12.5px/1.4 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;
    }
    .rush-head { display:flex; align-items:center; justify-content:space-between; margin-bottom:10px; font-weight:700; font-size:13.5px; }
    .rush-opts { display:flex; gap:12px; font-size:11.5px; color:#a1a1aa; margin-bottom:10px; flex-wrap:wrap; }
    .rush-row { border:1px solid #2e2e36; border-radius:8px; padding:10px; margin-bottom:8px; background:#202026; }
    .rush-row-top { display:flex; align-items:center; justify-content:space-between; gap:8px; font-weight:600; margin-bottom:4px; }
    .rush-sub { font-size:11px; color:#a1a1aa; word-break:break-all; margin-bottom:8px; }
    .rush-actions { display:flex; gap:6px; flex-wrap:wrap; }
    .rush-btn { height:26px; padding:0 10px; border-radius:6px; border:1px solid #3a3a44; background:#2b2b33; color:#f4f4f5; font-size:11.5px; font-weight:600; cursor:pointer; }
    .rush-btn.primary { background:#10b981; border-color:#10b981; color:#052e16; }
    .rush-badge { font-size:10px; padding:2px 6px; border-radius:999px; background:#27272f; color:#a1a1aa; }
    .rush-badge.blob { background:rgba(16,185,129,0.18); color:#34d399; }
    .rush-empty { padding:18px 8px; text-align:center; color:#a1a1aa; font-size:12px; }
  `;
  shadow.appendChild(style);

  function close() {
    if (host.parentNode) host.parentNode.removeChild(host);
    window.removeEventListener("keydown", onEsc, true);
  }
  function onEsc(e) {
    if (e.key === "Escape") close();
  }
  window.addEventListener("keydown", onEsc, true);

  const backdrop = document.createElement("div");
  backdrop.className = "backdrop";
  backdrop.onclick = close;
  backdrop.oncontextmenu = e => { e.preventDefault(); close(); };
  shadow.appendChild(backdrop);

  if (cfg.kind === "context") {
    const menu = document.createElement("div");
    menu.className = "ctx-menu";
    const t = window.__featherContextTarget || {};
    let hasCtx = false;
    function addBtn(label, disabled, fn) {
      const b = document.createElement("button");
      b.type = "button"; b.className = "ctx-item"; b.textContent = label; b.disabled = !!disabled;
      b.onclick = () => { close(); fn(); };
      menu.appendChild(b);
    }
    function addSep() {
      const s = document.createElement("div"); s.className = "ctx-sep"; menu.appendChild(s);
    }
    if (t.isEditable) {
      hasCtx = true;
      addBtn("Cut", !t.selection, () => window.__featherEditAction && window.__featherEditAction("cut"));
      addBtn("Copy", !t.selection, () => copyText(t.selection));
      addBtn("Paste", false, () => send({ action: "read_clipboard_for_paste" }));
      addBtn("Select All", false, () => window.__featherEditAction && window.__featherEditAction("select_all"));
    }
    if (t.linkUrl) {
      if (hasCtx) addSep();
      hasCtx = true;
      addBtn("Open Link in New Tab", false, () => send({ action: "ext_open_tab", url: t.linkUrl }));
      addBtn("Open Link in New Window", false, () => send({ action: "open_link_new_window", url: t.linkUrl }));
      addBtn("Copy Link Address", false, () => copyText(t.linkUrl));
    }
    if (t.selection && !t.isEditable) {
      if (hasCtx) addSep();
      hasCtx = true;
      const pv = t.selection.length > 22 ? t.selection.slice(0, 22) + "..." : t.selection;
      addBtn("Copy", false, () => copyText(t.selection));
      addBtn('Search Web for "' + pv + '"', false, () => send({ action: "ext_open_tab", url: t.selection }));
    }
    if (t.imageUrl) {
      if (hasCtx) addSep();
      hasCtx = true;
      addBtn("Open Image in New Tab", false, () => send({ action: "ext_open_tab", url: t.imageUrl }));
      addBtn("Copy Image Address", false, () => copyText(t.imageUrl));
    }
    if (hasCtx) addSep();
    addBtn("Back", !cfg.canBack, () => send({ action: "back" }));
    addBtn("Forward", !cfg.canForward, () => send({ action: "forward" }));
    addBtn("Reload", false, () => send({ action: "reload" }));
    addSep();
    addBtn("Copy Page URL", false, () => copyText(window.location.href));
    addBtn("View Page Source", false, () => {
      const html = document.documentElement ? ("<!DOCTYPE html>\n" + document.documentElement.outerHTML).slice(0, 400000) : "";
      send({ action: "open_source_tab", url: window.location.href, html });
    });
    addBtn("Inspect Element", false, () => send({ action: "open_devtools" }));
    shadow.appendChild(menu);
    const mw = menu.offsetWidth || 220;
    const mh = menu.offsetHeight || 240;
    const px = Math.min(Math.max(8, cfg.x || 12), Math.max(8, window.innerWidth - mw - 8));
    const py = Math.min(Math.max(8, cfg.y || 12), Math.max(8, window.innerHeight - mh - 8));
    menu.style.left = px + "px";
    menu.style.top = py + "px";
    return;
  }

  if (cfg.kind === "rush") {
    const card = document.createElement("div");
    card.className = "rush-card";
    card.innerHTML = `
      <div class="rush-head"><span>RUSH Video Mode</span><button id="r-close" class="rush-btn" type="button">Close</button></div>
      <div class="rush-opts">
        <label><input id="r-susp" type="checkbox" checked /> Suspend page on detach</label>
        <label><input id="r-strip" type="checkbox" /> Strip sidebars/images</label>
      </div>
      <div id="r-list"><div class="rush-empty">Scanning video players...</div></div>
    `;
    shadow.appendChild(card);
    shadow.getElementById("r-close").onclick = close;
    const listEl = shadow.getElementById("r-list");
    const suspChk = shadow.getElementById("r-susp");
    const stripChk = shadow.getElementById("r-strip");
    const fmt = s => {
      if (!isFinite(s) || s <= 0) return "0:00";
      const m = Math.floor(s / 60), sec = Math.floor(s % 60);
      return m + ":" + (sec < 10 ? "0" : "") + sec;
    };
    const finish = domVideos => {
      listEl.innerHTML = "";
      if (window.__featherRushFocused) {
        const b = document.createElement("div"); b.className = "rush-row";
        b.innerHTML = '<div class="rush-row-top"><span>Video-Only Focus Active</span><button class="rush-btn primary" type="button">Restore Page UI</button></div>';
        b.querySelector("button").onclick = () => { if (window.__featherRushExitFocus) window.__featherRushExitFocus(); close(); };
        listEl.appendChild(b);
      }
      const seen = new Set();
      (domVideos || []).forEach((v, idx) => {
        if (v.src && !v.isBlob) seen.add(v.src);
        const row = document.createElement("div"); row.className = "rush-row";
        const top = document.createElement("div"); top.className = "rush-row-top";
        top.innerHTML = `<span>Player #${idx + 1}${v.width && v.height ? ` (${v.width}x${v.height})` : ""}</span><span class="rush-badge ${v.isBlob ? "blob" : ""}">${v.isBlob ? "MSE / Blob" : "Direct"}</span>`;
        const sub = document.createElement("div"); sub.className = "rush-sub";
        sub.textContent = (v.isTop ? "Main page" : "Iframe") + " · " + fmt(v.currentTime) + " / " + fmt(v.duration) + (v.src ? (" · " + v.src) : "");
        const acts = document.createElement("div"); acts.className = "rush-actions";
        if (!v.isBlob && v.src && v.src.indexOf("http") === 0) {
          const d = document.createElement("button"); d.type = "button"; d.className = "rush-btn primary"; d.textContent = "Detach Window";
          d.onclick = () => {
            close();
            send({ action: "rush_detach", url: v.src, source_url: window.location.href || "", title: document.title || "Video", current_time: v.currentTime || 0, playback_rate: v.playbackRate || 1, volume: typeof v.volume === "number" ? v.volume : 1, muted: !!v.muted, suspend_origin: !!suspChk.checked });
          };
          acts.appendChild(d);
        }
        const f = document.createElement("button"); f.type = "button"; f.className = v.isBlob ? "rush-btn primary" : "rush-btn"; f.textContent = "Video-Only Focus";
        f.onclick = () => { close(); if (window.__featherRushFocusVideo) window.__featherRushFocusVideo(v, !!stripChk.checked); };
        acts.appendChild(f);
        row.appendChild(top); row.appendChild(sub); row.appendChild(acts);
        listEl.appendChild(row);
      });
      (cfg.streams || []).forEach(ns => {
        if (!ns || !ns.url || seen.has(ns.url)) return;
        const row = document.createElement("div"); row.className = "rush-row";
        const top = document.createElement("div"); top.className = "rush-row-top";
        top.textContent = (ns.hostname || "Network") + " (" + (ns.kindLabel || "Stream") + ")";
        const sub = document.createElement("div"); sub.className = "rush-sub"; sub.textContent = ns.url;
        const acts = document.createElement("div"); acts.className = "rush-actions";
        const d = document.createElement("button"); d.type = "button"; d.className = "rush-btn primary"; d.textContent = "Detach Stream";
        d.onclick = () => {
          close();
          send({ action: "rush_detach", url: ns.url, source_url: window.location.href || "", title: document.title || "Stream", current_time: 0, playback_rate: 1, volume: 1, muted: false, suspend_origin: !!suspChk.checked });
        };
        acts.appendChild(d);
        row.appendChild(top); row.appendChild(sub); row.appendChild(acts);
        listEl.appendChild(row);
      });
      if (!listEl.childNodes.length) {
        const empty = document.createElement("div"); empty.className = "rush-empty";
        empty.textContent = "No active video players or HLS/MP4 streams detected yet. Start playing a video first.";
        listEl.appendChild(empty);
      }
    };
    if (window.__featherRushScanAll) window.__featherRushScanAll(finish); else finish([]);
  }
}"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrome_heights_are_compact_and_consistent() {
        assert_eq!(CHROME_HEIGHT_PX, 84);
        assert_eq!(CHROME_EXPANDED_HEIGHT_PX, 128);
    }

    #[test]
    fn chrome_shell_renders_theme_and_clean_controls() {
        let html = render_chrome_shell_html(ThemeMode::Dark, "#10b981", true);
        assert!(html.contains("class=\"dark incognito\""));
        assert!(html.contains("__featherSyncChrome"));
        assert!(html.contains("Find in page"));
        assert!(html.contains("New IP"));
    }

    #[test]
    fn context_and_rush_scripts_use_lazy_page_overlay() {
        let ctx = show_context_menu_script(40, 80, true, false);
        assert!(ctx.contains("feather-page-overlay"));
        assert!(ctx.contains("\"canBack\":true"));
        let rush = open_rush_picker_script(&[]);
        assert!(rush.contains("feather-page-overlay"));
        assert!(rush.contains("\"kind\":\"rush\""));
    }
}
