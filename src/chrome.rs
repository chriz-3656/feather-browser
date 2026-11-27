use crate::bookmarks::Bookmark;
use crate::extension::RequestEntry;
use crate::history::HistoryEntry;
use crate::permissions::PermissionPromptPayload;
use crate::settings::{PermissionsConfig, ThemeMode};
use serde::Serialize;

/// Height in CSS pixels of the combined tab strip (40px) + navigation bar (56px).
pub const CHROME_HEIGHT_PX: u32 = 96;

/// Minimal tab descriptor passed to the injected chrome UI.
#[derive(Debug, Clone, Serialize)]
pub struct TabDescriptor<'a> {
    pub id: u64,
    pub title: &'a str,
    pub active: bool,
}

/// Snapshot of browser chrome state synchronized into the active `WebView`.
#[allow(clippy::struct_excessive_bools)]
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
    pub block_webrtc: bool,
    pub fullscreen: bool,
    pub theme: ThemeMode,
    pub accent_color: &'a str,
    pub active_downloads: usize,
    pub extension_enabled: bool,
    pub extension_alerts: usize,
    pub ext_popup_open: bool,
    pub adblock_enabled: bool,
    pub block_animations: bool,
    pub block_heavy_animations: bool,
    pub extension_logs: &'a [&'a RequestEntry],
    pub history: &'a [HistoryEntry],
    pub bookmarks: &'a [Bookmark],
    pub permissions: PermissionsConfig,
}

/// Build JavaScript that ensures the Feather tab strip, address bar, theme, and panels are mounted and synced.
#[must_use]
pub fn inject_or_update_script(snapshot: &ChromeSnapshot<'_>) -> String {
    let tabs_json = serde_json::to_string(snapshot.tabs).unwrap_or_else(|_| "[]".to_string());
    let url_json = serde_json::to_string(snapshot.url).unwrap_or_else(|_| "\"\"".to_string());
    let history_json =
        serde_json::to_string(snapshot.history).unwrap_or_else(|_| "[]".to_string());
    let bookmarks_json =
        serde_json::to_string(snapshot.bookmarks).unwrap_or_else(|_| "[]".to_string());
    let perms_json =
        serde_json::to_string(&snapshot.permissions).unwrap_or_else(|_| "{}".to_string());
    let theme_json = serde_json::to_string(snapshot.theme.as_str())
        .unwrap_or_else(|_| "\"light\"".to_string());
    let accent_json =
        serde_json::to_string(snapshot.accent_color).unwrap_or_else(|_| "\"#10b981\"".to_string());
    let ext_logs_json =
        serde_json::to_string(snapshot.extension_logs).unwrap_or_else(|_| "[]".to_string());
    let logo_uri_json =
        serde_json::to_string(&crate::official_logo_data_uri()).unwrap_or_else(|_| "\"\"".to_string());
    let priv_badge_json =
        serde_json::to_string(snapshot.private_proxy_badge).unwrap_or_else(|_| "\"\"".to_string());

    CHROME_JS_TEMPLATE
        .replace("{{HEIGHT}}", &CHROME_HEIGHT_PX.to_string())
        .replace("{{LOGO_URI_JSON}}", &logo_uri_json)
        .replace("{{PRIV_BADGE_JSON}}", &priv_badge_json)
        .replace("{{PRIV_ROTATE}}", &snapshot.private_can_rotate.to_string())
        .replace("{{BLOCK_WEBRTC}}", &snapshot.block_webrtc.to_string())
        .replace("{{TABS_JSON}}", &tabs_json)
        .replace("{{ACTIVE_TAB_ID}}", &snapshot.active_tab_id.to_string())
        .replace("{{URL_JSON}}", &url_json)
        .replace("{{LOADING}}", &snapshot.loading.to_string())
        .replace("{{CAN_BACK}}", &snapshot.can_back.to_string())
        .replace("{{CAN_FORWARD}}", &snapshot.can_forward.to_string())
        .replace("{{IS_BOOKMARKED}}", &snapshot.is_bookmarked.to_string())
        .replace("{{INCOGNITO}}", &snapshot.incognito.to_string())
        .replace("{{FULLSCREEN}}", &snapshot.fullscreen.to_string())
        .replace("{{THEME_JSON}}", &theme_json)
        .replace("{{ACCENT_JSON}}", &accent_json)
        .replace(
            "{{ACTIVE_DOWNLOADS}}",
            &snapshot.active_downloads.to_string(),
        )
        .replace("{{EXT_ENABLED}}", &snapshot.extension_enabled.to_string())
        .replace("{{EXT_ALERTS}}", &snapshot.extension_alerts.to_string())
        .replace("{{EXT_POPUP_OPEN}}", &snapshot.ext_popup_open.to_string())
        .replace("{{ADBLOCK}}", &snapshot.adblock_enabled.to_string())
        .replace("{{BLOCK_ANIM}}", &snapshot.block_animations.to_string())
        .replace("{{BLOCK_HEAVY}}", &snapshot.block_heavy_animations.to_string())
        .replace("{{EXT_LOGS_JSON}}", &ext_logs_json)
        .replace("{{HISTORY_JSON}}", &history_json)
        .replace("{{BOOKMARKS_JSON}}", &bookmarks_json)
        .replace("{{PERMS_JSON}}", &perms_json)
}

/// Build JavaScript to focus and select the address bar input.
#[must_use]
pub fn focus_address_bar_script() -> &'static str {
    "window.__featherFocusAddressBar && window.__featherFocusAddressBar();"
}

/// Build JavaScript to display the custom right-click context menu at `(x, y)`.
#[must_use]
pub fn show_context_menu_script(x: i32, y: i32) -> String {
    format!("window.__featherShowContextMenu && window.__featherShowContextMenu({x}, {y});")
}

/// Build JavaScript to display an interactive device/site permission prompt banner.
#[must_use]
pub fn show_permission_prompt_script(prompt: &PermissionPromptPayload) -> String {
    let payload_json = serde_json::to_string(prompt).unwrap_or_else(|_| "null".to_string());
    format!("window.__featherShowPermissionPrompt && window.__featherShowPermissionPrompt({payload_json});")
}

/// Build JavaScript to open the RUSH video picker with captured network stream candidates.
#[must_use]
pub fn open_rush_picker_script(streams: &[crate::rush::RushStreamCandidate]) -> String {
    let json = serde_json::to_string(streams).unwrap_or_else(|_| "[]".to_string());
    format!("window.__featherRushOpenPicker && window.__featherRushOpenPicker({json});")
}

const CHROME_JS_TEMPLATE: &str = r##"(function() {
  const HEIGHT = {{HEIGHT}};
  const STATE = window.__featherState || {
    tabs: [],
    activeTabId: 0,
    url: "",
    loading: false,
    canBack: false,
    canForward: false,
    isBookmarked: false,
    incognito: false,
    fullscreen: false,
    theme: "light",
    accentColor: "#10b981",
    activeDownloads: 0,
    extEnabled: true,
    extAlerts: 0,
    extPopupOpen: false,
    extLogs: [],
    extFilter: "",
    extOnlyFiles: false,
    extOnlyAlerts: false,
    extOnlyApi: false,
    extPaused: false,
    extSelectedId: null,
    history: [],
    bookmarks: [],
    openPanel: null,
    historyQuery: ""
  };
  STATE.tabs = {{TABS_JSON}};
  STATE.activeTabId = {{ACTIVE_TAB_ID}};
  STATE.url = {{URL_JSON}};
  STATE.loading = {{LOADING}};
  STATE.canBack = {{CAN_BACK}};
  STATE.canForward = {{CAN_FORWARD}};
  STATE.isBookmarked = {{IS_BOOKMARKED}};
  STATE.incognito = {{INCOGNITO}};
  STATE.privateProxyBadge = {{PRIV_BADGE_JSON}};
  STATE.privateCanRotate = {{PRIV_ROTATE}};
  STATE.fullscreen = {{FULLSCREEN}};
  STATE.theme = {{THEME_JSON}};
  STATE.accentColor = {{ACCENT_JSON}};
  STATE.activeDownloads = {{ACTIVE_DOWNLOADS}};
  STATE.extEnabled = {{EXT_ENABLED}};
  STATE.extAlerts = {{EXT_ALERTS}};
  STATE.extPopupOpen = {{EXT_POPUP_OPEN}};
  if (STATE.extPopupOpen) {
    STATE.extLogs = {{EXT_LOGS_JSON}};
  }
  const incHist = {{HISTORY_JSON}};
  if (incHist && incHist.length > 0) STATE.history = incHist;
  const incBm = {{BOOKMARKS_JSON}};
  if (incBm && incBm.length > 0) STATE.bookmarks = incBm;
  window.__featherState = STATE;
  window.__featherPermissions = {{PERMS_JSON}};
  window.__featherExtEnabled = STATE.extEnabled;
  window.__featherAdblockEnabled = {{ADBLOCK}};
  if (window.__featherApplyWebRtcPolicy) {
    window.__featherApplyWebRtcPolicy({{BLOCK_WEBRTC}});
  } else {
    window.__featherBlockWebRtc = {{BLOCK_WEBRTC}};
  }
  if (window.__featherApplyAnimationPolicies) {
    window.__featherApplyAnimationPolicies({{BLOCK_ANIM}}, {{BLOCK_HEAVY}});
  } else {
    window.__featherBlockAnimations = {{BLOCK_ANIM}};
    window.__featherBlockHeavyAnimations = {{BLOCK_HEAVY}};
  }

  function applyBodyOffset() {
    if (document.body) {
      const topPx = (window.__featherState && window.__featherState.fullscreen) ? "0px" : HEIGHT + "px";
      document.body.style.setProperty("margin-top", topPx, "important");
    }
  }

  function postAction(payload) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  function makeSvg(pathD, size, fillColor) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    const sz = String(size || 16);
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("width", sz);
    svg.setAttribute("height", sz);
    svg.setAttribute("fill", fillColor || "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "2");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    const list = Array.isArray(pathD) ? pathD : [pathD];
    list.forEach(function(d) {
      const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
      path.setAttribute("d", d);
      svg.appendChild(path);
    });
    return svg;
  }

  function setBtnSvg(btn, pathD, size, fillColor) {
    while (btn.firstChild) btn.removeChild(btn.firstChild);
    btn.appendChild(makeSvg(pathD, size, fillColor));
  }

  function ensureChrome() {
    if (!document.documentElement) return null;
    applyBodyOffset();

    let host = document.getElementById("feather-chrome");
    if (!host) {
      host = document.createElement("div");
      host.id = "feather-chrome";
      host.style.cssText = [
        "position: fixed",
        "top: 0",
        "left: 0",
        "right: 0",
        "height: " + HEIGHT + "px",
        "z-index: 2147483647",
        "pointer-events: auto",
        "display: block",
        "overflow: visible",
        "margin: 0",
        "padding: 0"
      ].join(";");

      const shadow = host.attachShadow({ mode: "open" });

      const style = document.createElement("style");
      style.textContent = `
        * { box-sizing: border-box; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
        .root {
          --strip-bg: #e4e4e7;
          --bar-bg: #f4f4f5;
          --tab-inactive: #d4d4d8;
          --tab-hover: #dcdce0;
          --tab-text: #52525b;
          --text: #18181b;
          --muted: #71717a;
          --border: #d4d4d8;
          --btn-bg: #ffffff;
          --btn-hover: #e4e4e7;
          --input-bg: #ffffff;
          --panel-bg: #ffffff;
          --accent: #10b981;
          --shadow: rgba(0, 0, 0, 0.14);
        }
        .root.dark {
          --strip-bg: #09090b;
          --bar-bg: #18181b;
          --tab-inactive: #111114;
          --tab-hover: #1f1f24;
          --tab-text: #a1a1aa;
          --text: #f4f4f5;
          --muted: #a1a1aa;
          --border: #2e2e35;
          --btn-bg: #222226;
          --btn-hover: #2e2e34;
          --input-bg: #0d0d0f;
          --panel-bg: #18181b;
          --accent: #10b981;
          --shadow: rgba(0, 0, 0, 0.55);
        }
        .chrome {
          position: relative;
          display: flex;
          flex-direction: column;
          height: ${HEIGHT}px;
          background: var(--strip-bg);
          border-bottom: 1px solid var(--border);
          color: var(--text);
          transition: background 140ms ease, color 140ms ease, border-color 140ms ease;
        }
        .brand-icon {
          width: 19px;
          height: 19px;
          align-self: center;
          margin: 0 3px 3px 1px;
          flex-shrink: 0;
        }
        .priv-badge {
          align-self: center;
          padding: 3px 9px;
          border-radius: 999px;
          background: #27272a;
          color: #f4f4f5;
          border: 1px solid #3f3f46;
          font-size: 11px;
          font-weight: 600;
          margin-right: 4px;
          flex-shrink: 0;
        }
        .priv-net-badge {
          align-self: center;
          padding: 3px 8px;
          border-radius: 999px;
          background: #ea580c;
          color: #ffffff;
          font-size: 11px;
          font-weight: 600;
          margin-right: 4px;
          flex-shrink: 0;
        }
        .priv-rotate-btn {
          align-self: center;
          height: 22px;
          padding: 0 8px;
          border-radius: 999px;
          border: 1px solid var(--border);
          background: var(--btn-bg);
          color: var(--text);
          font-size: 11px;
          font-weight: 600;
          cursor: pointer;
          margin-right: 4px;
          flex-shrink: 0;
        }
        .priv-rotate-btn:hover { background: var(--btn-hover); }
        .progress-bar {
          position: absolute;
          bottom: 0;
          left: 0;
          height: 2px;
          width: 0%;
          background: var(--accent);
          opacity: 0;
          transition: width 220ms ease, opacity 150ms ease;
          pointer-events: none;
        }
        .progress-bar.active {
          width: 82%;
          opacity: 1;
        }
        .tab-strip {
          display: flex;
          align-items: flex-end;
          gap: 5px;
          height: 40px;
          padding: 5px 10px 0 10px;
          overflow-x: auto;
          scrollbar-width: none;
        }
        .tab {
          display: flex;
          align-items: center;
          gap: 6px;
          height: 33px;
          min-width: 112px;
          max-width: 215px;
          padding: 0 10px;
          border-radius: 9px 9px 0 0;
          background: var(--tab-inactive);
          color: var(--tab-text);
          font-size: 12.5px;
          cursor: pointer;
          user-select: none;
          flex-shrink: 0;
          transition: background 120ms ease, color 120ms ease;
        }
        .tab:hover:not(.active) {
          background: var(--tab-hover);
        }
        .tab.active {
          background: var(--bar-bg);
          color: var(--text);
          font-weight: 600;
        }
        .tab-title {
          flex: 1;
          overflow: hidden;
          text-overflow: ellipsis;
          white-space: nowrap;
        }
        .tab-close {
          width: 18px;
          height: 18px;
          border: none;
          border-radius: 5px;
          background: transparent;
          color: inherit;
          font-size: 14px;
          line-height: 1;
          cursor: pointer;
          display: inline-flex;
          align-items: center;
          justify-content: center;
          padding: 0;
          flex-shrink: 0;
        }
        .tab-close:hover {
          background: rgba(148, 163, 184, 0.25);
        }
        .new-tab-btn {
          width: 28px;
          height: 28px;
          margin-bottom: 3px;
          border: none;
          border-radius: 7px;
          background: transparent;
          color: var(--tab-text);
          font-size: 18px;
          line-height: 1;
          cursor: pointer;
          display: inline-flex;
          align-items: center;
          justify-content: center;
          flex-shrink: 0;
          transition: background 120ms ease;
        }
        .new-tab-btn:hover {
          background: var(--tab-hover);
          color: var(--text);
        }
        .bar {
          display: flex;
          align-items: center;
          gap: 7px;
          height: 56px;
          padding: 0 12px;
          background: var(--bar-bg);
          color: var(--text);
          transition: background 140ms ease;
        }
        .nav-btn {
          position: relative;
          min-width: 34px;
          height: 34px;
          padding: 0 8px;
          border: 1px solid var(--border);
          border-radius: 8px;
          background: var(--btn-bg);
          color: var(--text);
          font-size: 13px;
          line-height: 1;
          cursor: pointer;
          display: inline-flex;
          align-items: center;
          justify-content: center;
          gap: 5px;
          flex-shrink: 0;
          transition: background 120ms ease, border-color 120ms ease, transform 80ms ease;
        }
        .nav-btn:hover:not(:disabled) {
          background: var(--btn-hover);
        }
        .nav-btn:active:not(:disabled) {
          transform: scale(0.96);
        }
        .nav-btn:disabled {
          opacity: 0.38;
          cursor: default;
        }
        .nav-btn.bookmarked {
          color: #eab308;
          border-color: #eab308;
        }
        .dl-badge {
          position: absolute;
          top: -4px;
          right: -4px;
          min-width: 16px;
          height: 16px;
          padding: 0 4px;
          border-radius: 999px;
          background: var(--accent);
          color: #ffffff;
          font-size: 10px;
          font-weight: 700;
          display: none;
          align-items: center;
          justify-content: center;
        }
        .dl-badge.alert { background: #dc2626; }
        .dl-badge.visible {
          display: inline-flex;
        }
        input.url-input {
          flex: 1;
          height: 36px;
          padding: 0 13px;
          border: 1px solid var(--border);
          border-radius: 9px;
          background: var(--input-bg);
          color: var(--text);
          font-size: 13.5px;
          outline: none;
          transition: border-color 120ms ease, box-shadow 120ms ease, background 140ms ease;
        }
        input.url-input:focus {
          border-color: var(--accent);
          box-shadow: 0 0 0 2px rgba(59, 130, 246, 0.25);
        }
        .panel {
          position: fixed;
          top: ${HEIGHT}px;
          right: 12px;
          width: 420px;
          max-height: 460px;
          background: var(--panel-bg);
          color: var(--text);
          border: 1px solid var(--border);
          border-top: none;
          border-radius: 0 0 12px 12px;
          box-shadow: 0 12px 28px var(--shadow);
          display: none;
          flex-direction: column;
          overflow: hidden;
          z-index: 2147483647;
        }
        .panel.open {
          display: flex;
        }
        .panel-header {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 10px 12px;
          border-bottom: 1px solid var(--border);
          font-weight: 600;
          font-size: 13.5px;
        }
        .panel-search {
          margin: 8px 12px;
          height: 33px;
          padding: 0 10px;
          border: 1px solid var(--border);
          border-radius: 7px;
          background: var(--input-bg);
          color: var(--text);
          font-size: 13px;
          outline: none;
        }
        .panel-list {
          overflow-y: auto;
          max-height: 360px;
          padding: 4px 0;
        }
        .panel-item {
          display: flex;
          align-items: center;
          justify-content: space-between;
          gap: 8px;
          padding: 8px 12px;
          cursor: pointer;
          border-bottom: 1px solid var(--border);
        }
        .panel-item:hover {
          background: var(--btn-hover);
        }
        .panel-meta { flex: 1; min-width: 0; }
        .panel-title {
          font-size: 13px;
          font-weight: 500;
          color: var(--text);
          white-space: nowrap;
          overflow: hidden;
          text-overflow: ellipsis;
        }
        .panel-url {
          font-size: 11px;
          color: var(--muted);
          white-space: nowrap;
          overflow: hidden;
          text-overflow: ellipsis;
        }
        .panel-remove {
          border: 1px solid var(--border);
          background: var(--btn-bg);
          color: var(--muted);
          border-radius: 5px;
          padding: 3px 8px;
          font-size: 12px;
          cursor: pointer;
          flex-shrink: 0;
        }
        .panel-remove:hover {
          background: #fee2e2;
          color: #b91c1c;
          border-color: #fecaca;
        }
        .panel-empty {
          padding: 20px 12px;
          text-align: center;
          color: var(--muted);
          font-size: 13px;
        }
        .ctx-menu {
          position: fixed;
          min-width: 210px;
          max-width: 280px;
          background: var(--panel-bg);
          border: 1px solid var(--border);
          border-radius: 10px;
          box-shadow: 0 8px 20px var(--shadow);
          padding: 4px;
          display: none;
          flex-direction: column;
          z-index: 2147483647;
        }
        .ctx-menu.open { display: flex; }
        .ctx-item {
          border: none;
          background: transparent;
          color: var(--text);
          text-align: left;
          padding: 7px 11px;
          border-radius: 6px;
          font-size: 12.5px;
          cursor: pointer;
          white-space: nowrap;
          overflow: hidden;
          text-overflow: ellipsis;
        }
        .ctx-item:hover:not(:disabled) { background: var(--btn-hover); }
        .ctx-item:disabled { opacity: 0.4; cursor: default; }
        .ctx-sep { height: 1px; background: var(--border); margin: 4px 6px; }
        .pip-box {
          position: fixed;
          top: ${HEIGHT + 8}px;
          right: 12px;
          width: 420px;
          height: 460px;
          min-width: 320px;
          min-height: 260px;
          max-width: calc(100vw - 24px);
          max-height: calc(100vh - ${HEIGHT + 18}px);
          background: var(--panel-bg);
          color: var(--text);
          border: 1px solid var(--border);
          border-radius: 12px;
          box-shadow: 0 12px 28px var(--shadow);
          display: none;
          flex-direction: column;
          overflow: hidden;
          resize: both;
          z-index: 2147483646;
        }
        .pip-box.open { display: flex; }
        .pip-head {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 8px 11px;
          background: var(--bar-bg);
          color: var(--text);
          border-bottom: 1px solid var(--border);
          cursor: move;
          user-select: none;
        }
        .pip-close {
          width: 24px;
          height: 24px;
          border: 1px solid var(--border);
          border-radius: 6px;
          background: var(--btn-bg);
          color: var(--text);
          font-size: 15px;
          line-height: 1;
          cursor: pointer;
          display: inline-flex;
          align-items: center;
          justify-content: center;
        }
        .pip-close:hover { background: var(--btn-hover); }
        .pip-title { font-size: 13px; font-weight: 600; color: var(--text); display: flex; align-items: center; gap: 7px; }
        .pip-live {
          font-size: 10.5px;
          padding: 1px 6px;
          border-radius: 999px;
          background: #16a34a;
          color: #ffffff;
          font-weight: 600;
        }
        .pip-stats {
          display: flex;
          gap: 10px;
          padding: 5px 11px;
          font-size: 11px;
          color: var(--muted);
          border-bottom: 1px solid var(--border);
          background: var(--panel-bg);
          flex-wrap: wrap;
        }
        .pip-stats b { color: var(--text); }
        .pip-controls {
          display: flex;
          flex-wrap: wrap;
          gap: 5px;
          padding: 6px 10px;
          border-bottom: 1px solid var(--border);
          align-items: center;
        }
        .pip-btn {
          height: 24px;
          padding: 0 8px;
          border: 1px solid var(--border);
          border-radius: 6px;
          background: var(--btn-bg);
          color: var(--text);
          font-size: 11.5px;
          cursor: pointer;
        }
        .pip-btn:hover { background: var(--btn-hover); }
        .pip-btn.active { background: var(--accent); color: #ffffff; border-color: var(--accent); }
        .pip-filter {
          flex: 1;
          min-width: 110px;
          height: 24px;
          padding: 0 8px;
          border: 1px solid var(--border);
          border-radius: 6px;
          background: var(--input-bg);
          color: var(--text);
          font-size: 11.5px;
          outline: none;
        }
        .pip-list {
          flex: 1;
          overflow-y: auto;
          padding: 4px;
        }
        .pip-row {
          padding: 6px 8px;
          border-radius: 6px;
          border-left: 3px solid transparent;
          color: var(--text);
          font-size: 11.5px;
          cursor: pointer;
          margin-bottom: 2px;
        }
        .pip-row:hover { background: var(--btn-hover); }
        .pip-row.selected { background: var(--btn-hover); outline: 1px solid var(--accent); }
        .pip-row.alert { border-left-color: #dc2626; background: rgba(220, 38, 38, 0.14); }
        .pip-row.file { border-left-color: #2563eb; }
        .pip-row.api { border-left-color: #16a34a; }
        .pip-meta { display: flex; gap: 6px; align-items: center; overflow: hidden; }
        .pip-path { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--text); font-family: monospace; font-size: 11px; }
        .pip-badge { font-size: 10px; padding: 1px 5px; border-radius: 4px; background: var(--btn-bg); color: var(--text); border: 1px solid var(--border); }
        .pip-badge.alert { color: #f87171; border-color: #ef4444; }
        .pip-details {
          max-height: 135px;
          overflow-y: auto;
          padding: 8px 10px;
          border-top: 1px solid var(--border);
          background: var(--bar-bg);
          color: var(--text);
          font-size: 11px;
          display: none;
          word-break: break-all;
        }
        .pip-details.open { display: block; }
        .perm-banner {
          position: fixed;
          top: ${HEIGHT + 8}px;
          left: 16px;
          max-width: 440px;
          background: var(--panel-bg);
          color: var(--text);
          border: 1px solid var(--border);
          border-radius: 12px;
          box-shadow: 0 12px 28px var(--shadow);
          padding: 12px 14px;
          display: none;
          flex-direction: column;
          gap: 10px;
          z-index: 2147483647;
        }
        .perm-banner.open { display: flex; }
        .perm-msg { font-size: 13px; line-height: 1.4; }
        .perm-actions { display: flex; gap: 8px; justify-content: flex-end; }
        .perm-btn {
          height: 30px;
          padding: 0 12px;
          border-radius: 7px;
          border: 1px solid var(--border);
          background: var(--btn-bg);
          color: var(--text);
          font-size: 12.5px;
          font-weight: 500;
          cursor: pointer;
        }
        .perm-btn.allow {
          background: var(--accent);
          border-color: var(--accent);
          color: #ffffff;
        }
        .rush-pop {
          position: fixed;
          top: ${HEIGHT + 8}px;
          right: 68px;
          width: 400px;
          max-width: calc(100vw - 24px);
          max-height: 460px;
          background: var(--panel-bg);
          color: var(--text);
          border: 1px solid var(--border);
          border-radius: 12px;
          box-shadow: 0 12px 28px var(--shadow);
          display: none;
          flex-direction: column;
          overflow: hidden;
          z-index: 2147483647;
        }
        .rush-pop.open { display: flex; }
        .rush-opts {
          display: flex;
          flex-direction: column;
          gap: 6px;
          padding: 8px 12px;
          border-bottom: 1px solid var(--border);
          font-size: 12px;
          color: var(--muted);
        }
        .rush-opts label { display: flex; align-items: center; gap: 7px; cursor: pointer; color: var(--text); }
        .rush-row {
          padding: 9px 11px;
          border-radius: 9px;
          border: 1px solid var(--border);
          background: var(--bar-bg);
          margin-bottom: 7px;
          display: flex;
          flex-direction: column;
          gap: 6px;
        }
        .rush-row-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12.5px; font-weight: 600; }
        .rush-badge {
          font-size: 10.5px; padding: 2px 7px; border-radius: 999px; font-weight: 700;
          background: rgba(16, 185, 129, 0.16); color: #10b981; border: 1px solid rgba(16, 185, 129, 0.4);
        }
        .rush-badge.blob {
          background: rgba(245, 158, 11, 0.16); color: #f59e0b; border-color: rgba(245, 158, 11, 0.45);
        }
        .rush-sub { font-size: 11px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
        .rush-actions { display: flex; gap: 6px; flex-wrap: wrap; }
        .rush-btn {
          height: 27px; padding: 0 10px; border-radius: 7px; border: 1px solid var(--border);
          background: var(--btn-bg); color: var(--text); font-size: 11.5px; font-weight: 600; cursor: pointer;
        }
        .rush-btn:hover { background: var(--btn-hover); }
        .rush-btn.primary { background: var(--accent); border-color: var(--accent); color: #ffffff; }
      `;

      const root = document.createElement("div");
      root.id = "feather-root";
      root.className = "root";

      const chrome = document.createElement("div");
      chrome.className = "chrome";

      const tabStrip = document.createElement("div");
      tabStrip.id = "feather-tab-strip";
      tabStrip.className = "tab-strip";

      const bar = document.createElement("div");
      bar.className = "bar";

      const backBtn = document.createElement("button");
      backBtn.id = "feather-back";
      backBtn.className = "nav-btn";
      backBtn.type = "button";
      backBtn.title = "Back";
      backBtn.appendChild(makeSvg("M19 12H5M12 19l-7-7 7-7"));
      backBtn.addEventListener("click", function() { postAction({ action: "back" }); });

      const fwdBtn = document.createElement("button");
      fwdBtn.id = "feather-forward";
      fwdBtn.className = "nav-btn";
      fwdBtn.type = "button";
      fwdBtn.title = "Forward";
      fwdBtn.appendChild(makeSvg("M5 12h14M12 5l7 7-7 7"));
      fwdBtn.addEventListener("click", function() { postAction({ action: "forward" }); });

      const reloadBtn = document.createElement("button");
      reloadBtn.id = "feather-reload";
      reloadBtn.className = "nav-btn";
      reloadBtn.type = "button";
      reloadBtn.title = "Reload";
      reloadBtn.appendChild(makeSvg("M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6"));
      reloadBtn.addEventListener("click", function() { postAction({ action: "reload" }); });

      const homeBtn = document.createElement("button");
      homeBtn.id = "feather-home";
      homeBtn.className = "nav-btn";
      homeBtn.type = "button";
      homeBtn.title = "Home (Alt+Home)";
      homeBtn.appendChild(makeSvg("M3 10.5L12 3l9 7.5V21a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z"));
      homeBtn.addEventListener("click", function() { postAction({ action: "go_home" }); });

      const input = document.createElement("input");
      input.id = "feather-url-input";
      input.className = "url-input";
      input.type = "text";
      input.placeholder = "Enter URL or search...";
      input.autocomplete = "off";
      input.spellcheck = false;
      input.addEventListener("keydown", function(e) {
        if (e.key === "Enter") {
          e.preventDefault();
          e.stopPropagation();
          const val = input.value;
          input.blur();
          postAction({ action: "navigate", url: val });
        } else if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          input.value = window.__featherState.url || "";
          input.blur();
        }
      });

      const bookmarkToggleBtn = document.createElement("button");
      bookmarkToggleBtn.id = "feather-bookmark-toggle";
      bookmarkToggleBtn.className = "nav-btn";
      bookmarkToggleBtn.type = "button";
      bookmarkToggleBtn.title = "Bookmark current page (Ctrl+D)";
      bookmarkToggleBtn.appendChild(makeSvg("M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z", 15));
      bookmarkToggleBtn.addEventListener("click", function() { postAction({ action: "toggle_bookmark" }); });

      const historyBtn = document.createElement("button");
      historyBtn.id = "feather-history-btn";
      historyBtn.className = "nav-btn";
      historyBtn.type = "button";
      historyBtn.title = "History (Ctrl+H)";
      historyBtn.appendChild(makeSvg(["M3 12a9 9 0 1 0 3-6.7L3 8", "M3 3v5h5", "M12 7v5l3 2"], 15));
      historyBtn.addEventListener("click", function() { postAction({ action: "open_history" }); });

      const bookmarksBtn = document.createElement("button");
      bookmarksBtn.id = "feather-bookmarks-btn";
      bookmarksBtn.className = "nav-btn";
      bookmarksBtn.type = "button";
      bookmarksBtn.title = "Bookmarks (Ctrl+B)";
      bookmarksBtn.appendChild(makeSvg("M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z", 15));
      bookmarksBtn.addEventListener("click", function() { postAction({ action: "open_bookmarks" }); });

      const rushBtn = document.createElement("button");
      rushBtn.id = "feather-rush-btn";
      rushBtn.className = "nav-btn";
      rushBtn.type = "button";
      rushBtn.title = "RUSH Video Player & RAM Saver (Ctrl+Shift+V)";
      rushBtn.appendChild(makeSvg("M13 2L3 14h9l-1 8 10-12h-9l1-8z", 15));
      rushBtn.addEventListener("click", function() {
        const sh = ensureChrome();
        const pop = sh && sh.getElementById("feather-rush-pop");
        if (pop && pop.classList.contains("open")) {
          pop.classList.remove("open");
        } else {
          postAction({ action: "rush_scan" });
        }
      });

      const extBtn = document.createElement("button");
      extBtn.id = "feather-ext-btn";
      extBtn.className = "nav-btn";
      extBtn.type = "button";
      extBtn.title = "WebPattern Hunter PiP (Ctrl+Shift+H)";
      extBtn.appendChild(makeSvg(["M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20z", "M12 8v8", "M8 12h8"], 15));
      const extBadge = document.createElement("span");
      extBadge.id = "feather-ext-badge";
      extBadge.className = "dl-badge alert";
      extBtn.appendChild(extBadge);
      extBtn.addEventListener("click", function() { postAction({ action: "open_extension" }); });

      const downloadsBtn = document.createElement("button");
      downloadsBtn.id = "feather-downloads-btn";
      downloadsBtn.className = "nav-btn";
      downloadsBtn.type = "button";
      downloadsBtn.title = "Downloads (Ctrl+J)";
      downloadsBtn.appendChild(makeSvg(["M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", "M7 10l5 5 5-5", "M12 15V3"], 15));
      const dlBadge = document.createElement("span");
      dlBadge.id = "feather-dl-badge";
      dlBadge.className = "dl-badge";
      downloadsBtn.appendChild(dlBadge);
      downloadsBtn.addEventListener("click", function() { postAction({ action: "open_downloads" }); });

      const themeBtn = document.createElement("button");
      themeBtn.id = "feather-theme-btn";
      themeBtn.className = "nav-btn";
      themeBtn.type = "button";
      themeBtn.title = "Toggle Light/Dark Mode (Ctrl+Shift+D)";
      themeBtn.appendChild(makeSvg("M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z", 15));
      themeBtn.addEventListener("click", function() { postAction({ action: "toggle_theme" }); });

      const privBtn = document.createElement("button");
      privBtn.id = "feather-private-btn";
      privBtn.className = "nav-btn";
      privBtn.type = "button";
      privBtn.title = "New Private Window (Ctrl+Shift+N)";
      privBtn.appendChild(makeSvg(["M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z", "M9 12l2 2 4-4"], 15));
      privBtn.addEventListener("click", function() { postAction({ action: "new_private_window" }); });

      const settingsBtn = document.createElement("button");
      settingsBtn.id = "feather-settings-btn";
      settingsBtn.className = "nav-btn";
      settingsBtn.type = "button";
      settingsBtn.title = "Settings (Ctrl+,)";
      settingsBtn.appendChild(makeSvg(["M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z", "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.78 1 1.44 1.07H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"], 15));
      settingsBtn.addEventListener("click", function() { postAction({ action: "open_settings" }); });

      const progressBar = document.createElement("div");
      progressBar.id = "feather-progress";
      progressBar.className = "progress-bar";

      const panel = document.createElement("div");
      panel.id = "feather-panel";
      panel.className = "panel";

      const ctxMenu = document.createElement("div");
      ctxMenu.id = "feather-context-menu";
      ctxMenu.className = "ctx-menu";

      const permBanner = document.createElement("div");
      permBanner.id = "feather-perm-banner";
      permBanner.className = "perm-banner";

      const rushPop = document.createElement("div");
      rushPop.id = "feather-rush-pop";
      rushPop.className = "rush-pop";
      const rushHead = document.createElement("div");
      rushHead.className = "panel-header";
      const rushTitle = document.createElement("span");
      rushTitle.textContent = "RUSH Video Mode";
      const rushHeaderRight = document.createElement("div");
      rushHeaderRight.style.cssText = "display:flex;gap:6px;align-items:center;";
      const rushRescanBtn = document.createElement("button");
      rushRescanBtn.type = "button";
      rushRescanBtn.className = "rush-btn";
      rushRescanBtn.textContent = "Rescan";
      rushRescanBtn.addEventListener("click", function() { postAction({ action: "rush_scan" }); });
      const rushCloseBtn = document.createElement("button");
      rushCloseBtn.type = "button";
      rushCloseBtn.className = "panel-close";
      rushCloseBtn.textContent = "\u00d7";
      rushCloseBtn.addEventListener("click", function() { rushPop.classList.remove("open"); });
      rushHeaderRight.appendChild(rushRescanBtn);
      rushHeaderRight.appendChild(rushCloseBtn);
      rushHead.appendChild(rushTitle);
      rushHead.appendChild(rushHeaderRight);

      const rushOpts = document.createElement("div");
      rushOpts.className = "rush-opts";
      const rushSuspLbl = document.createElement("label");
      const rushSuspChk = document.createElement("input");
      rushSuspChk.id = "feather-rush-suspend";
      rushSuspChk.type = "checkbox";
      rushSuspChk.checked = true;
      rushSuspLbl.appendChild(rushSuspChk);
      rushSuspLbl.appendChild(document.createTextNode("Suspend original page on Detach (save RAM)"));
      const rushStripLbl = document.createElement("label");
      const rushStripChk = document.createElement("input");
      rushStripChk.id = "feather-rush-strip";
      rushStripChk.type = "checkbox";
      rushStripChk.checked = true;
      rushStripLbl.appendChild(rushStripChk);
      rushStripLbl.appendChild(document.createTextNode("Strip extra images & page UI in Video-Only Focus"));
      rushOpts.appendChild(rushSuspLbl);
      rushOpts.appendChild(rushStripLbl);

      const rushList = document.createElement("div");
      rushList.id = "feather-rush-list";
      rushList.className = "panel-list";
      rushPop.appendChild(rushHead);
      rushPop.appendChild(rushOpts);
      rushPop.appendChild(rushList);

      bar.appendChild(backBtn);
      bar.appendChild(fwdBtn);
      bar.appendChild(reloadBtn);
      bar.appendChild(homeBtn);
      bar.appendChild(input);
      bar.appendChild(bookmarkToggleBtn);
      bar.appendChild(historyBtn);
      bar.appendChild(bookmarksBtn);
      bar.appendChild(rushBtn);
      bar.appendChild(extBtn);
      bar.appendChild(downloadsBtn);
      bar.appendChild(themeBtn);
      bar.appendChild(privBtn);
      bar.appendChild(settingsBtn);

      chrome.appendChild(tabStrip);
      chrome.appendChild(bar);
      chrome.appendChild(progressBar);

      root.appendChild(chrome);
      root.appendChild(panel);
      root.appendChild(ctxMenu);
      root.appendChild(permBanner);
      root.appendChild(rushPop);

      shadow.appendChild(style);
      shadow.appendChild(root);

      document.documentElement.appendChild(host);
    }
    return host.shadowRoot;
  }

  function renderTabs(shadow) {
    const strip = shadow.getElementById("feather-tab-strip");
    if (!strip) return;
    while (strip.firstChild) strip.removeChild(strip.firstChild);

    const brandImg = document.createElement("img");
    brandImg.className = "brand-icon";
    brandImg.alt = "Feather";
    brandImg.src = {{LOGO_URI_JSON}};
    strip.appendChild(brandImg);

    if (window.__featherState.incognito) {
      const pb = document.createElement("span");
      pb.className = "priv-badge";
      pb.textContent = "Private";
      strip.appendChild(pb);
      if (window.__featherState.privateProxyBadge) {
        const nb = document.createElement("span");
        nb.className = "priv-net-badge";
        nb.textContent = window.__featherState.privateProxyBadge;
        strip.appendChild(nb);
      }
      if (window.__featherState.privateCanRotate) {
        const rb = document.createElement("button");
        rb.type = "button";
        rb.className = "priv-rotate-btn";
        rb.title = "Rotate Tor / Proxy exit IP circuit";
        rb.textContent = "Rotate IP";
        rb.addEventListener("click", function() {
          postAction({ action: "rotate_private_ip" });
        });
        strip.appendChild(rb);
      }
    }

    (window.__featherState.tabs || []).forEach(function(tab) {
      const tabEl = document.createElement("div");
      tabEl.className = tab.active ? "tab active" : "tab";
      tabEl.dataset.tabId = String(tab.id);
      tabEl.addEventListener("click", function() {
        postAction({ action: "switch_tab", id: tab.id });
      });

      const titleEl = document.createElement("span");
      titleEl.className = "tab-title";
      titleEl.textContent = tab.title || "New Tab";

      const closeBtn = document.createElement("button");
      closeBtn.className = "tab-close";
      closeBtn.type = "button";
      closeBtn.title = "Close Tab";
      closeBtn.textContent = "\u00d7";
      closeBtn.addEventListener("click", function(e) {
        e.stopPropagation();
        postAction({ action: "close_tab", id: tab.id });
      });

      tabEl.appendChild(titleEl);
      tabEl.appendChild(closeBtn);
      strip.appendChild(tabEl);
    });

    const addBtn = document.createElement("button");
    addBtn.id = "feather-new-tab";
    addBtn.className = "new-tab-btn";
    addBtn.type = "button";
    addBtn.title = "New Tab (Ctrl+T)";
    addBtn.textContent = "+";
    addBtn.addEventListener("click", function() { postAction({ action: "new_tab" }); });
    strip.appendChild(addBtn);
  }

  function renderPanelList(shadow, listEl) {
    while (listEl.firstChild) listEl.removeChild(listEl.firstChild);
    const mode = window.__featherState.openPanel;
    if (mode === "history") {
      const q = (window.__featherState.historyQuery || "").trim().toLowerCase();
      const items = (window.__featherState.history || []).filter(function(item) {
        if (!q) return true;
        return item.url.toLowerCase().includes(q) || item.title.toLowerCase().includes(q);
      });
      if (items.length === 0) {
        const empty = document.createElement("div");
        empty.className = "panel-empty";
        empty.textContent = q ? "No matching history entries." : "No history yet.";
        listEl.appendChild(empty);
        return;
      }
      items.forEach(function(item) {
        const row = document.createElement("div");
        row.className = "panel-item";
        row.addEventListener("click", function() {
          window.__featherState.openPanel = null;
          renderPanel(shadow);
          postAction({ action: "navigate", url: item.url });
        });
        const meta = document.createElement("div");
        meta.className = "panel-meta";
        const t = document.createElement("div");
        t.className = "panel-title";
        t.textContent = item.title || item.url;
        const u = document.createElement("div");
        u.className = "panel-url";
        u.textContent = item.url;
        meta.appendChild(t);
        meta.appendChild(u);

        const rm = document.createElement("button");
        rm.className = "panel-remove";
        rm.type = "button";
        rm.textContent = "\u00d7";
        rm.title = "Delete entry";
        rm.addEventListener("click", function(e) {
          e.stopPropagation();
          window.__featherState.history = (window.__featherState.history || []).filter(function(h) { return h.url !== item.url; });
          renderPanelList(shadow, listEl);
          postAction({ action: "remove_history_url", url: item.url });
        });

        row.appendChild(meta);
        row.appendChild(rm);
        listEl.appendChild(row);
      });
    } else if (mode === "bookmarks") {
      const items = window.__featherState.bookmarks || [];
      if (items.length === 0) {
        const empty = document.createElement("div");
        empty.className = "panel-empty";
        empty.textContent = "No bookmarks yet. Press Ctrl+D to bookmark a page.";
        listEl.appendChild(empty);
        return;
      }
      items.forEach(function(bm) {
        const row = document.createElement("div");
        row.className = "panel-item";
        row.addEventListener("click", function() {
          window.__featherState.openPanel = null;
          renderPanel(shadow);
          postAction({ action: "navigate", url: bm.url });
        });
        const meta = document.createElement("div");
        meta.className = "panel-meta";
        const t = document.createElement("div");
        t.className = "panel-title";
        t.textContent = bm.title || bm.url;
        const u = document.createElement("div");
        u.className = "panel-url";
        u.textContent = bm.url;
        meta.appendChild(t);
        meta.appendChild(u);

        const rm = document.createElement("button");
        rm.className = "panel-remove";
        rm.type = "button";
        rm.textContent = "Remove";
        rm.addEventListener("click", function(e) {
          e.stopPropagation();
          postAction({ action: "remove_bookmark", url: bm.url });
        });

        row.appendChild(meta);
        row.appendChild(rm);
        listEl.appendChild(row);
      });
    }
  }

  function renderPanel(shadow) {
    const panel = shadow.getElementById("feather-panel");
    if (!panel) return;
    const mode = window.__featherState.openPanel;
    if (!mode) {
      panel.classList.remove("open");
      while (panel.firstChild) panel.removeChild(panel.firstChild);
      return;
    }

    panel.classList.add("open");
    while (panel.firstChild) panel.removeChild(panel.firstChild);

    const header = document.createElement("div");
    header.className = "panel-header";
    const heading = document.createElement("span");
    heading.textContent = mode === "history" ? "History" : "Bookmarks";
    const headActions = document.createElement("div");
    headActions.style.display = "flex";
    headActions.style.gap = "6px";
    if (mode === "history") {
      const clearHistBtn = document.createElement("button");
      clearHistBtn.className = "panel-remove";
      clearHistBtn.type = "button";
      clearHistBtn.textContent = "Clear All";
      clearHistBtn.addEventListener("click", function() {
        window.__featherState.history = [];
        renderPanel(shadow);
        postAction({ action: "clear_history" });
      });
      headActions.appendChild(clearHistBtn);
    }
    const closeBtn = document.createElement("button");
    closeBtn.className = "panel-remove";
    closeBtn.type = "button";
    closeBtn.textContent = "\u00d7";
    closeBtn.addEventListener("click", function() {
      window.__featherState.openPanel = null;
      renderPanel(shadow);
    });
    headActions.appendChild(closeBtn);
    header.appendChild(heading);
    header.appendChild(headActions);
    panel.appendChild(header);

    const listEl = document.createElement("div");
    listEl.className = "panel-list";

    if (mode === "history") {
      const search = document.createElement("input");
      search.id = "feather-history-search";
      search.className = "panel-search";
      search.type = "text";
      search.placeholder = "Search history...";
      search.value = window.__featherState.historyQuery || "";
      search.addEventListener("input", function() {
        window.__featherState.historyQuery = search.value;
        renderPanelList(shadow, listEl);
        postAction({ action: "search_history", query: search.value });
      });
      search.addEventListener("keydown", function(e) {
        if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          window.__featherState.openPanel = null;
          renderPanel(shadow);
        }
      });
      panel.appendChild(search);
      setTimeout(function() { search.focus(); }, 0);
    }

    panel.appendChild(listEl);
    renderPanelList(shadow, listEl);
  }

  window.__featherTogglePanel = function(mode) {
    const shadow = ensureChrome();
    if (!shadow) return;
    window.__featherState.openPanel = (window.__featherState.openPanel === mode) ? null : mode;
    if (window.__featherState.openPanel !== "history") {
      window.__featherState.historyQuery = "";
    }
    renderPanel(shadow);
  };

  window.__featherClosePanel = function() {
    const shadow = ensureChrome();
    if (!shadow) return;
    if (window.__featherState.openPanel) {
      window.__featherState.openPanel = null;
      renderPanel(shadow);
    }
  };

  window.__featherSetHistoryEntries = function(entries) {
    window.__featherState.history = entries || [];
    const shadow = ensureChrome();
    if (!shadow || window.__featherState.openPanel !== "history") return;
    const listEl = shadow.querySelector(".panel-list");
    if (listEl) renderPanelList(shadow, listEl);
  };

  window.__featherSetBookmarks = function(items) {
    window.__featherState.bookmarks = items || [];
    const shadow = ensureChrome();
    if (!shadow || window.__featherState.openPanel !== "bookmarks") return;
    const listEl = shadow.querySelector(".panel-list");
    if (listEl) renderPanelList(shadow, listEl);
  };

  window.__featherHideContextMenu = function() {
    const shadow = ensureChrome();
    if (!shadow) return;
    const menu = shadow.getElementById("feather-context-menu");
    if (menu) menu.classList.remove("open");
  };

  function copyTextToClipboard(text) {
    if (!text) return;
    if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
      navigator.clipboard.writeText(text).catch(function() {});
      return;
    }
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch (_) {}
    document.body.removeChild(ta);
  }

  function addCtxButton(menu, label, disabled, onClick) {
    const item = document.createElement("button");
    item.className = "ctx-item";
    item.type = "button";
    item.textContent = label;
    item.disabled = !!disabled;
    item.addEventListener("click", function() {
      window.__featherHideContextMenu();
      onClick();
    });
    menu.appendChild(item);
  }

  function addCtxSep(menu) {
    const sep = document.createElement("div");
    sep.className = "ctx-sep";
    menu.appendChild(sep);
  }

  window.__featherShowContextMenu = function(x, y) {
    const shadow = ensureChrome();
    if (!shadow) return;
    const menu = shadow.getElementById("feather-context-menu");
    if (!menu) return;
    while (menu.firstChild) menu.removeChild(menu.firstChild);

    const target = window.__featherContextTarget || {};
    let hasContextual = false;

    if (target.isEditable) {
      hasContextual = true;
      addCtxButton(menu, "Cut", !target.selection, function() {
        if (window.__featherEditAction) window.__featherEditAction("cut");
      });
      addCtxButton(menu, "Copy", !target.selection, function() {
        copyTextToClipboard(target.selection);
        postAction({ action: "write_clipboard_text", text: target.selection });
      });
      addCtxButton(menu, "Paste", false, function() {
        postAction({ action: "read_clipboard_for_paste" });
      });
      addCtxButton(menu, "Select All", false, function() {
        if (window.__featherEditAction) window.__featherEditAction("select_all");
      });
    }

    if (target.linkUrl) {
      if (hasContextual) addCtxSep(menu);
      hasContextual = true;
      addCtxButton(menu, "Open Link in New Tab", false, function() {
        postAction({ action: "ext_open_tab", url: target.linkUrl });
      });
      addCtxButton(menu, "Open Link in New Window", false, function() {
        postAction({ action: "open_link_new_window", url: target.linkUrl });
      });
      addCtxButton(menu, "Copy Link Address", false, function() {
        copyTextToClipboard(target.linkUrl);
      });
    }

    if (target.selection && !target.isEditable) {
      if (hasContextual) addCtxSep(menu);
      hasContextual = true;
      const preview = target.selection.length > 22 ? target.selection.slice(0, 22) + "..." : target.selection;
      addCtxButton(menu, "Copy", false, function() {
        copyTextToClipboard(target.selection);
      });
      addCtxButton(menu, 'Search Web for "' + preview + '"', false, function() {
        postAction({ action: "ext_open_tab", url: target.selection });
      });
    }

    if (target.imageUrl) {
      if (hasContextual) addCtxSep(menu);
      hasContextual = true;
      addCtxButton(menu, "Open Image in New Tab", false, function() {
        postAction({ action: "ext_open_tab", url: target.imageUrl });
      });
      addCtxButton(menu, "Save Image As...", false, function() {
        const a = document.createElement("a");
        a.href = target.imageUrl;
        a.download = "";
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
      });
      addCtxButton(menu, "Copy Image Address", false, function() {
        copyTextToClipboard(target.imageUrl);
      });
    }

    if (hasContextual) addCtxSep(menu);

    addCtxButton(menu, "Back", !window.__featherState.canBack, function() {
      postAction({ action: "back" });
    });
    addCtxButton(menu, "Forward", !window.__featherState.canForward, function() {
      postAction({ action: "forward" });
    });
    addCtxButton(menu, "Reload", false, function() {
      postAction({ action: "reload" });
    });
    addCtxSep(menu);
    addCtxButton(menu, "Copy Page URL", false, function() {
      copyTextToClipboard(window.location.href);
    });
    addCtxButton(menu, "View Page Source", false, function() {
      const html = document.documentElement ? ("<!DOCTYPE html>\n" + document.documentElement.outerHTML).slice(0, 400000) : "";
      postAction({ action: "open_source_tab", url: window.location.href, html: html });
    });
    addCtxButton(menu, "Inspect Element", false, function() {
      postAction({ action: "open_devtools" });
    });

    menu.classList.add("open");
    const rectW = menu.offsetWidth || 215;
    const rectH = menu.offsetHeight || 220;
    const maxX = Math.max(8, window.innerWidth - rectW - 8);
    const maxY = Math.max(HEIGHT, window.innerHeight - rectH - 8);
    menu.style.left = Math.min(Math.max(8, x), maxX) + "px";
    menu.style.top = Math.min(Math.max(HEIGHT, y), maxY) + "px";
  };

  function ensureWphPip(shadow) {
    let pip = shadow.getElementById("feather-wph-pip");
    if (pip) return pip;
    const root = shadow.getElementById("feather-root");
    if (!root) return null;

    pip = document.createElement("div");
    pip.id = "feather-wph-pip";
    pip.className = "pip-box";

    const head = document.createElement("div");
    head.className = "pip-head";
    const titleWrap = document.createElement("div");
    titleWrap.className = "pip-title";
    const titleTxt = document.createElement("span");
    titleTxt.textContent = "WebPattern Hunter";
    const livePill = document.createElement("span");
    livePill.className = "pip-live";
    livePill.textContent = "Live PiP";
    titleWrap.appendChild(titleTxt);
    titleWrap.appendChild(livePill);

    const closeBtn = document.createElement("button");
    closeBtn.className = "pip-close";
    closeBtn.type = "button";
    closeBtn.title = "Close Popup (Esc)";
    closeBtn.textContent = "\u00d7";
    closeBtn.addEventListener("click", function() {
      window.__featherState.extPopupOpen = false;
      pip.classList.remove("open");
      postAction({ action: "close_extension_popup" });
    });
    head.appendChild(titleWrap);
    head.appendChild(closeBtn);

    let dragStart = null;
    head.addEventListener("mousedown", function(e) {
      if (e.target === closeBtn) return;
      const r = pip.getBoundingClientRect();
      dragStart = { dx: e.clientX - r.left, dy: e.clientY - r.top };
      pip.style.right = "auto";
      pip.style.left = r.left + "px";
      pip.style.top = r.top + "px";
      e.preventDefault();
    });
    window.addEventListener("mousemove", function(e) {
      if (!dragStart) return;
      const maxX = Math.max(8, window.innerWidth - pip.offsetWidth - 8);
      const maxY = Math.max(HEIGHT, window.innerHeight - pip.offsetHeight - 8);
      pip.style.left = Math.min(Math.max(8, e.clientX - dragStart.dx), maxX) + "px";
      pip.style.top = Math.min(Math.max(HEIGHT, e.clientY - dragStart.dy), maxY) + "px";
    });
    window.addEventListener("mouseup", function() { dragStart = null; });

    const stats = document.createElement("div");
    stats.id = "feather-wph-stats";
    stats.className = "pip-stats";

    const controls = document.createElement("div");
    controls.className = "pip-controls";

    const clearBtn = document.createElement("button");
    clearBtn.className = "pip-btn";
    clearBtn.type = "button";
    clearBtn.textContent = "Clear";
    clearBtn.addEventListener("click", function() {
      window.__featherState.extLogs = [];
      window.__featherState.extSelectedId = null;
      postAction({ action: "ext_clear_logs" });
      renderWphPip(shadow);
    });

    const exportBtn = document.createElement("button");
    exportBtn.id = "feather-wph-export";
    exportBtn.className = "pip-btn";
    exportBtn.type = "button";
    exportBtn.textContent = "Export";
    exportBtn.addEventListener("click", function() {
      const logs = window.__featherState.extLogs || [];
      const payload = { exportedAt: new Date().toISOString(), total: logs.length, logs: logs };
      postAction({ action: "ext_export", filename: "webpattern_" + Date.now() + ".json", content: JSON.stringify(payload, null, 2) });
    });

    const pauseBtn = document.createElement("button");
    pauseBtn.className = "pip-btn";
    pauseBtn.type = "button";
    pauseBtn.textContent = "Pause";
    pauseBtn.addEventListener("click", function() {
      window.__featherState.extPaused = !window.__featherState.extPaused;
      pauseBtn.textContent = window.__featherState.extPaused ? "Resume" : "Pause";
      pauseBtn.classList.toggle("active", window.__featherState.extPaused);
    });

    const filterInput = document.createElement("input");
    filterInput.className = "pip-filter";
    filterInput.type = "text";
    filterInput.placeholder = "Filter URL...";
    filterInput.value = window.__featherState.extFilter || "";
    filterInput.addEventListener("input", function() {
      window.__featherState.extFilter = filterInput.value;
      renderWphPip(shadow);
    });

    const alertsBtn = document.createElement("button");
    alertsBtn.className = "pip-btn";
    alertsBtn.type = "button";
    alertsBtn.textContent = "Alerts";
    alertsBtn.addEventListener("click", function() {
      window.__featherState.extOnlyAlerts = !window.__featherState.extOnlyAlerts;
      alertsBtn.classList.toggle("active", window.__featherState.extOnlyAlerts);
      renderWphPip(shadow);
    });

    const filesBtn = document.createElement("button");
    filesBtn.className = "pip-btn";
    filesBtn.type = "button";
    filesBtn.textContent = "Files";
    filesBtn.addEventListener("click", function() {
      window.__featherState.extOnlyFiles = !window.__featherState.extOnlyFiles;
      filesBtn.classList.toggle("active", window.__featherState.extOnlyFiles);
      renderWphPip(shadow);
    });

    const apiBtn = document.createElement("button");
    apiBtn.className = "pip-btn";
    apiBtn.type = "button";
    apiBtn.textContent = "API";
    apiBtn.addEventListener("click", function() {
      window.__featherState.extOnlyApi = !window.__featherState.extOnlyApi;
      apiBtn.classList.toggle("active", window.__featherState.extOnlyApi);
      renderWphPip(shadow);
    });

    controls.appendChild(clearBtn);
    controls.appendChild(exportBtn);
    controls.appendChild(pauseBtn);
    controls.appendChild(alertsBtn);
    controls.appendChild(filesBtn);
    controls.appendChild(apiBtn);
    controls.appendChild(filterInput);

    const list = document.createElement("div");
    list.id = "feather-wph-list";
    list.className = "pip-list";

    const details = document.createElement("div");
    details.id = "feather-wph-details";
    details.className = "pip-details";

    pip.appendChild(head);
    pip.appendChild(stats);
    pip.appendChild(controls);
    pip.appendChild(list);
    pip.appendChild(details);
    root.appendChild(pip);
    return pip;
  }

  function renderWphPip(shadow) {
    const pip = window.__featherState.extPopupOpen ? ensureWphPip(shadow) : shadow.getElementById("feather-wph-pip");
    if (!pip) return;
    pip.classList.toggle("open", !!window.__featherState.extPopupOpen && !!window.__featherState.extEnabled);
    if (!window.__featherState.extPopupOpen) return;

    const logs = window.__featherState.extLogs || [];
    const statsEl = shadow.getElementById("feather-wph-stats");
    const listEl = shadow.getElementById("feather-wph-list");
    const detailsEl = shadow.getElementById("feather-wph-details");
    if (!statsEl || !listEl || !detailsEl) return;

    const fileCnt = logs.filter(function(e) { return e.isFile; }).length;
    const apiCnt = logs.filter(function(e) { return e.isAPI; }).length;
    const alertCnt = logs.filter(function(e) { return !!e.alertType; }).length;
    const secCnt = logs.filter(function(e) { return e.secrets && e.secrets.length > 0; }).length;
    statsEl.textContent = "";
    [
      ["Req", logs.length],
      ["Alerts", alertCnt],
      ["Secrets", secCnt],
      ["Files", fileCnt],
      ["API", apiCnt]
    ].forEach(function(pair) {
      const span = document.createElement("span");
      const b = document.createElement("b");
      b.textContent = String(pair[1]);
      span.appendChild(b);
      span.appendChild(document.createTextNode(" " + pair[0]));
      statsEl.appendChild(span);
    });

    const f = (window.__featherState.extFilter || "").trim().toLowerCase();
    const filtered = logs.filter(function(e) {
      if (f && !(e.url || "").toLowerCase().includes(f) && !(e.pathname || "").toLowerCase().includes(f)) return false;
      if (window.__featherState.extOnlyFiles && !e.isFile) return false;
      if (window.__featherState.extOnlyAlerts && !e.alertType) return false;
      if (window.__featherState.extOnlyApi && !e.isAPI) return false;
      return true;
    });

    while (listEl.firstChild) listEl.removeChild(listEl.firstChild);
    if (filtered.length === 0) {
      const empty = document.createElement("div");
      empty.className = "panel-empty";
      empty.textContent = logs.length === 0 ? "Browse or interact with the page to capture requests..." : "No matching requests";
      listEl.appendChild(empty);
    } else {
      filtered.slice(0, 120).forEach(function(e) {
        const row = document.createElement("div");
        let cls = "pip-row";
        if (e.alertType) cls += " alert";
        else if (e.isFile) cls += " file";
        else if (e.isAPI) cls += " api";
        if (window.__featherState.extSelectedId === e.id) cls += " selected";
        row.className = cls;

        const meta = document.createElement("div");
        meta.className = "pip-meta";
        const st = document.createElement("span");
        st.className = "pip-badge";
        st.textContent = String(e.status || 200);
        const meth = document.createElement("b");
        meth.textContent = e.method || "GET";
        const path = document.createElement("span");
        path.className = "pip-path";
        path.textContent = (e.hostname || "") + (e.pathname || "");
        meta.appendChild(st);
        meta.appendChild(meth);
        meta.appendChild(path);

        if (e.alertType) {
          const ab = document.createElement("span");
          ab.className = "pip-badge alert";
          ab.textContent = "ALERT";
          meta.appendChild(ab);
        } else if (e.isFile) {
          const fb = document.createElement("span");
          fb.className = "pip-badge";
          fb.textContent = "FILE";
          meta.appendChild(fb);
        } else if (e.isAPI) {
          const apb = document.createElement("span");
          apb.className = "pip-badge";
          apb.textContent = "API";
          meta.appendChild(apb);
        }

        row.appendChild(meta);
        row.addEventListener("click", function() {
          window.__featherState.extSelectedId = (window.__featherState.extSelectedId === e.id) ? null : e.id;
          renderWphPip(shadow);
        });
        row.addEventListener("dblclick", function() {
          if (e.url) postAction({ action: "ext_open_tab", url: e.url });
        });
        listEl.appendChild(row);
      });
    }

    const sel = logs.find(function(e) { return e.id === window.__featherState.extSelectedId; });
    while (detailsEl.firstChild) detailsEl.removeChild(detailsEl.firstChild);
    if (sel) {
      detailsEl.classList.add("open");
      const lines = [
        "URL: " + sel.url,
        "Method: " + sel.method + " | Status: " + sel.status,
        sel.alertMessage ? ("Alert: " + sel.alertMessage) : "",
        (sel.secrets && sel.secrets.length) ? ("Secrets: " + sel.secrets.map(function(s) { return s.key + "=" + s.value; }).join(", ")) : "",
        (sel.emails && sel.emails.length) ? ("Emails: " + sel.emails.join(", ")) : ""
      ].filter(Boolean);
      lines.forEach(function(line) {
        const d = document.createElement("div");
        d.textContent = line;
        detailsEl.appendChild(d);
      });
    } else {
      detailsEl.classList.remove("open");
    }
  }

  if (!window.__featherWphShimInstalled) {
    window.__featherExtPushRequest = function(entry, alerts) {
      if (entry && !window.__featherState.extPaused) {
        window.__featherState.extLogs = window.__featherState.extLogs || [];
        window.__featherState.extLogs.unshift(entry);
        if (window.__featherState.extLogs.length > 150) window.__featherState.extLogs.length = 150;
      }
      if (Array.isArray(alerts) && alerts.length > 0) {
        window.__featherState.extAlerts = (window.__featherState.extAlerts || 0) + alerts.length;
      }
      const shadow = ensureChrome();
      if (shadow) {
        const extBadge = shadow.getElementById("feather-ext-badge");
        if (extBadge) {
          extBadge.textContent = String(window.__featherState.extAlerts || 0);
          extBadge.classList.toggle("visible", window.__featherState.extEnabled && (window.__featherState.extAlerts || 0) > 0);
        }
        renderWphPip(shadow);
      }
    };
    window.__featherExtClear = function() {
      window.__featherState.extLogs = [];
      window.__featherState.extAlerts = 0;
      const shadow = ensureChrome();
      if (shadow) renderWphPip(shadow);
    };
  }

  window.__featherRushOpenPicker = function(networkStreams) {
    const shadow = ensureChrome();
    if (!shadow) return;
    const pop = shadow.getElementById("feather-rush-pop");
    const listEl = shadow.getElementById("feather-rush-list");
    const suspChk = shadow.getElementById("feather-rush-suspend");
    const stripChk = shadow.getElementById("feather-rush-strip");
    if (!pop || !listEl) return;
    pop.classList.add("open");
    while (listEl.firstChild) listEl.removeChild(listEl.firstChild);
    const scanning = document.createElement("div");
    scanning.className = "panel-empty";
    scanning.textContent = "Scanning page & embedded frames for video players...";
    listEl.appendChild(scanning);

    function fmtSec(sec) {
      if (!isFinite(sec) || sec <= 0) return "Live";
      sec = Math.floor(sec);
      const m = Math.floor(sec / 60), s = sec % 60;
      return m + ":" + String(s).padStart(2, "0");
    }

    function renderCandidates(domVideos) {
      while (listEl.firstChild) listEl.removeChild(listEl.firstChild);
      if (window.__featherRushFocused) {
        const bannerRow = document.createElement("div");
        bannerRow.className = "rush-row";
        const top = document.createElement("div");
        top.className = "rush-row-top";
        top.textContent = "Video-Only Focus Mode is active";
        const exitBtn = document.createElement("button");
        exitBtn.type = "button";
        exitBtn.className = "rush-btn primary";
        exitBtn.textContent = "Restore Page UI";
        exitBtn.addEventListener("click", function() {
          if (window.__featherRushExitFocus) window.__featherRushExitFocus();
          pop.classList.remove("open");
        });
        bannerRow.appendChild(top);
        bannerRow.appendChild(exitBtn);
        listEl.appendChild(bannerRow);
      }

      const netList = Array.isArray(networkStreams) ? networkStreams : [];
      const seenUrls = new Set();
      (domVideos || []).forEach(function(v, idx) {
        if (v.src && !v.isBlob) seenUrls.add(v.src);
        const row = document.createElement("div");
        row.className = "rush-row";
        const top = document.createElement("div");
        top.className = "rush-row-top";
        const lbl = document.createElement("span");
        lbl.textContent = "Player #" + (idx + 1) + (v.width && v.height ? (" (" + v.width + "x" + v.height + ")") : "");
        const badge = document.createElement("span");
        badge.className = v.isBlob ? "rush-badge blob" : "rush-badge";
        badge.textContent = v.isBlob ? "MSE / Blob" : "Direct Stream";
        top.appendChild(lbl);
        top.appendChild(badge);

        const sub = document.createElement("div");
        sub.className = "rush-sub";
        sub.textContent = (v.isTop ? "Main page" : "Embedded iframe") + " • " + fmtSec(v.currentTime) + " / " + fmtSec(v.duration) + (v.src ? (" • " + v.src) : "");

        const actions = document.createElement("div");
        actions.className = "rush-actions";
        if (!v.isBlob && v.src && v.src.indexOf("http") === 0) {
          const detBtn = document.createElement("button");
          detBtn.type = "button";
          detBtn.className = "rush-btn primary";
          detBtn.textContent = "Detach Window";
          detBtn.addEventListener("click", function() {
            pop.classList.remove("open");
            postAction({
              action: "rush_detach",
              url: v.src,
              source_url: window.location.href || "",
              title: document.title || "Video",
              current_time: v.currentTime || 0,
              playback_rate: v.playbackRate || 1,
              volume: (typeof v.volume === "number") ? v.volume : 1,
              muted: !!v.muted,
              suspend_origin: !!(suspChk && suspChk.checked)
            });
          });
          actions.appendChild(detBtn);
        }

        const focusBtn = document.createElement("button");
        focusBtn.type = "button";
        focusBtn.className = v.isBlob ? "rush-btn primary" : "rush-btn";
        focusBtn.textContent = "Video-Only Focus";
        focusBtn.addEventListener("click", function() {
          pop.classList.remove("open");
          if (window.__featherRushFocusVideo) {
            window.__featherRushFocusVideo(v, !!(stripChk && stripChk.checked));
          }
        });
        actions.appendChild(focusBtn);

        row.appendChild(top);
        row.appendChild(sub);
        row.appendChild(actions);
        listEl.appendChild(row);
      });

      netList.forEach(function(ns) {
        if (!ns || !ns.url || seenUrls.has(ns.url)) return;
        const row = document.createElement("div");
        row.className = "rush-row";
        const top = document.createElement("div");
        top.className = "rush-row-top";
        const lbl = document.createElement("span");
        lbl.textContent = (ns.hostname || "Network") + " (" + (ns.kindLabel || "Stream") + ")";
        const badge = document.createElement("span");
        badge.className = "rush-badge";
        badge.textContent = ns.kindLabel || "Stream";
        top.appendChild(lbl);
        top.appendChild(badge);
        const sub = document.createElement("div");
        sub.className = "rush-sub";
        sub.textContent = ns.url;
        const actions = document.createElement("div");
        actions.className = "rush-actions";
        const detBtn = document.createElement("button");
        detBtn.type = "button";
        detBtn.className = "rush-btn primary";
        detBtn.textContent = "Detach Stream Window";
        detBtn.addEventListener("click", function() {
          pop.classList.remove("open");
          postAction({
            action: "rush_detach",
            url: ns.url,
            source_url: window.location.href || "",
            title: document.title || "Stream",
            current_time: 0,
            playback_rate: 1,
            volume: 1,
            muted: false,
            suspend_origin: !!(suspChk && suspChk.checked)
          });
        });
        actions.appendChild(detBtn);
        row.appendChild(top);
        row.appendChild(sub);
        row.appendChild(actions);
        listEl.appendChild(row);
      });

      if (listEl.childNodes.length === 0) {
        const empty = document.createElement("div");
        empty.className = "panel-empty";
        empty.textContent = "No active <video> players or HLS/MP4 streams detected yet. Start playing a video first.";
        listEl.appendChild(empty);
      }
    }

    if (typeof window.__featherRushScanAll === "function") {
      window.__featherRushScanAll(renderCandidates);
    } else {
      renderCandidates([]);
    }
  };

  window.__featherShowPermissionPrompt = function(prompt) {
    if (!prompt) return;
    const shadow = ensureChrome();
    if (!shadow) return;
    const banner = shadow.getElementById("feather-perm-banner");
    if (!banner) return;
    while (banner.firstChild) banner.removeChild(banner.firstChild);

    const msg = document.createElement("div");
    msg.className = "perm-msg";
    msg.textContent = (prompt.origin || "This site") + " requests access to " + prompt.kind_label + ".";

    const rememberRow = document.createElement("label");
    rememberRow.style.cssText = "display:flex;align-items:center;gap:6px;font-size:12px;color:var(--muted);cursor:pointer;";
    const rememberChk = document.createElement("input");
    rememberChk.type = "checkbox";
    rememberChk.checked = true;
    rememberRow.appendChild(rememberChk);
    rememberRow.appendChild(document.createTextNode("Remember choice for this site"));

    const actions = document.createElement("div");
    actions.className = "perm-actions";

    const denyBtn = document.createElement("button");
    denyBtn.className = "perm-btn";
    denyBtn.type = "button";
    denyBtn.textContent = "Block";
    denyBtn.addEventListener("click", function() {
      banner.classList.remove("open");
      postAction({ action: "resolve_permission", request_id: prompt.request_id, allow: false, origin: prompt.origin || "", kind: prompt.kind || "", remember: rememberChk.checked });
    });

    const allowBtn = document.createElement("button");
    allowBtn.className = "perm-btn allow";
    allowBtn.type = "button";
    allowBtn.textContent = "Allow";
    allowBtn.addEventListener("click", function() {
      banner.classList.remove("open");
      postAction({ action: "resolve_permission", request_id: prompt.request_id, allow: true, origin: prompt.origin || "", kind: prompt.kind || "", remember: rememberChk.checked });
    });

    actions.appendChild(denyBtn);
    actions.appendChild(allowBtn);
    banner.appendChild(msg);
    banner.appendChild(rememberRow);
    banner.appendChild(actions);
    banner.classList.add("open");
  };

  if (!window.__featherGlobalKeysInstalled) {
    window.__featherGlobalKeysInstalled = true;
    window.addEventListener("mousedown", function(e) {
      const host = document.getElementById("feather-chrome");
      if (host && host.shadowRoot) {
        const path = e.composedPath ? e.composedPath() : [];
        const menu = host.shadowRoot.getElementById("feather-context-menu");
        if (menu && !path.includes(menu)) menu.classList.remove("open");
      }
    }, true);
    window.addEventListener("keydown", function(e) {
      if (e.key === "Escape") {
        if (window.__featherHideContextMenu) window.__featherHideContextMenu();
        if (window.__featherState.openPanel) {
          e.preventDefault();
          e.stopPropagation();
          window.__featherClosePanel();
          return;
        }
        if (window.__featherState.extPopupOpen) {
          e.preventDefault();
          e.stopPropagation();
          window.__featherState.extPopupOpen = false;
          const s = ensureChrome();
          if (s) renderWphPip(s);
          postAction({ action: "close_extension_popup" });
          return;
        }
      }
      if (e.key === "F12") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_devtools" });
        return;
      }
      if (e.key === "F11") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "toggle_fullscreen" });
        return;
      }
      if (e.key === "F5") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "reload" });
        return;
      }
      if (e.altKey && !e.ctrlKey && !e.metaKey) {
        if (e.key === "Home") {
          e.preventDefault();
          e.stopPropagation();
          postAction({ action: "go_home" });
          return;
        } else if (e.key === "ArrowLeft") {
          e.preventDefault();
          e.stopPropagation();
          postAction({ action: "back" });
          return;
        } else if (e.key === "ArrowRight") {
          e.preventDefault();
          e.stopPropagation();
          postAction({ action: "forward" });
          return;
        }
      }
      const mod = e.ctrlKey || e.metaKey;
      if (!mod || e.altKey) return;
      const key = e.key.toLowerCase();
      if (e.shiftKey && key === "i") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_devtools" });
      } else if (e.shiftKey && key === "n") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "new_private_window" });
      } else if (e.shiftKey && key === "d") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "toggle_theme" });
      } else if (e.shiftKey && key === "h") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_extension" });
      } else if (e.shiftKey && key === "v") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "rush_scan" });
      } else if (!e.shiftKey && key === "n") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "new_window" });
      } else if (!e.shiftKey && key === "r") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "reload" });
      } else if (!e.shiftKey && key === ",") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_settings" });
      } else if (!e.shiftKey && key === "j") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_downloads" });
      } else if (!e.shiftKey && key === "l") {
        e.preventDefault();
        e.stopPropagation();
        if (window.__featherFocusAddressBar) window.__featherFocusAddressBar();
      } else if (!e.shiftKey && key === "t") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "new_tab" });
      } else if (!e.shiftKey && key === "w") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "close_tab", id: window.__featherState.activeTabId });
      } else if (!e.shiftKey && key === "h") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_history" });
      } else if (!e.shiftKey && key === "b") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "open_bookmarks" });
      } else if (!e.shiftKey && key === "d") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "toggle_bookmark" });
      } else if (!e.shiftKey && key === "q") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "quit" });
      } else if (e.key === "Tab") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: e.shiftKey ? "prev_tab" : "next_tab" });
      } else if (!e.shiftKey && key >= "1" && key <= "9") {
        e.preventDefault();
        e.stopPropagation();
        postAction({ action: "jump_tab", index: parseInt(key, 10) - 1 });
      }
    }, true);
  }

  if (!window.__featherBodyListenerInstalled) {
    window.__featherBodyListenerInstalled = true;
    document.addEventListener("DOMContentLoaded", applyBodyOffset);
  }

  window.__featherFocusAddressBar = function() {
    const shadow = ensureChrome();
    if (!shadow) return;
    const input = shadow.getElementById("feather-url-input");
    if (input) {
      input.focus();
      input.select();
    }
  };

  window.__featherSetAddressBar = function(nextUrl) {
    window.__featherState.url = nextUrl;
    const shadow = ensureChrome();
    if (!shadow) return;
    const input = shadow.getElementById("feather-url-input");
    if (input && shadow.activeElement !== input) {
      input.value = nextUrl;
    }
  };

  window.__featherSetBackEnabled = function(enabled) {
    window.__featherState.canBack = enabled;
    const shadow = ensureChrome();
    if (!shadow) return;
    const backBtn = shadow.getElementById("feather-back");
    if (backBtn) backBtn.disabled = !enabled;
  };

  window.__featherSetForwardEnabled = function(enabled) {
    window.__featherState.canForward = enabled;
    const shadow = ensureChrome();
    if (!shadow) return;
    const fwdBtn = shadow.getElementById("feather-forward");
    if (fwdBtn) fwdBtn.disabled = !enabled;
  };

  const shadow = ensureChrome();
  const hostEl = document.getElementById("feather-chrome");
  if (hostEl) {
    hostEl.style.display = STATE.fullscreen ? "none" : "block";
  }
  applyBodyOffset();
  if (shadow) {
    const root = shadow.getElementById("feather-root");
    if (root) {
      root.classList.toggle("dark", STATE.theme === "dark");
      if (STATE.accentColor) {
        root.style.setProperty("--accent", STATE.accentColor);
      }
    }
    const themeBtn = shadow.getElementById("feather-theme-btn");
    if (themeBtn) {
      if (STATE.theme === "dark") {
        setBtnSvg(themeBtn, ["M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10z", "M12 1v2", "M12 21v2", "M4.22 4.22l1.42 1.42", "M18.36 18.36l1.42 1.42", "M1 12h2", "M21 12h2", "M4.22 19.78l1.42-1.42", "M18.36 5.64l1.42-1.42"], 15);
      } else {
        setBtnSvg(themeBtn, "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z", 15);
      }
    }
    const progress = shadow.getElementById("feather-progress");
    if (progress) {
      progress.classList.toggle("active", !!STATE.loading);
    }
    const dlBadge = shadow.getElementById("feather-dl-badge");
    if (dlBadge) {
      dlBadge.textContent = String(STATE.activeDownloads || 0);
      dlBadge.classList.toggle("visible", (STATE.activeDownloads || 0) > 0);
    }
    const extBtn = shadow.getElementById("feather-ext-btn");
    if (extBtn) {
      extBtn.style.display = STATE.extEnabled ? "inline-flex" : "none";
    }
    const extBadge = shadow.getElementById("feather-ext-badge");
    if (extBadge) {
      extBadge.textContent = String(STATE.extAlerts || 0);
      extBadge.classList.toggle("visible", STATE.extEnabled && (STATE.extAlerts || 0) > 0);
    }
    renderTabs(shadow);
    const bmBtn = shadow.getElementById("feather-bookmark-toggle");
    if (bmBtn) {
      setBtnSvg(bmBtn, "M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z", 15, STATE.isBookmarked ? "currentColor" : "none");
      bmBtn.classList.toggle("bookmarked", !!STATE.isBookmarked);
    }
    if (window.__featherState.openPanel) {
      renderPanel(shadow);
    }
    renderWphPip(shadow);
  }
  window.__featherSetAddressBar(STATE.url);
  window.__featherSetBackEnabled(STATE.canBack);
  window.__featherSetForwardEnabled(STATE.canForward);
})();"##;
