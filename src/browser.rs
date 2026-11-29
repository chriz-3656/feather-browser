//! Multi-window browser orchestration: tab lifecycle, Chrome synchronization, shortcuts, and IPC.
//!
//! [`BrowserManager`] owns [`SharedServices`] (settings, persistence stores, `WebContext`, and the
//! Private-window [`PrivateProxyRelay`]) together with active [`BrowserWindow`] instances keyed by
//! `tao::window::WindowId`.

use crate::platform::{
    self, ActiveDownloads, HookedContexts, LiveNetPolicies, PageLoadKind, PendingPermissions,
    UserEvent, WebViewContainer,
};
use feather::bookmarks::BookmarkStore;
use feather::downloads::{self, DownloadStore};
use feather::extension::{AlertEntry, RequestEntry, WebPatternHunterStore};
use feather::history::HistoryStore;
use feather::permissions::PermissionKind;
use feather::privacy_net::{PrivateProxyMode, PrivateProxyRelay};
use feather::settings::{PermissionPolicy, Settings, ThemeMode};
use feather::{adblock, app, chrome, devtools, ipc, rush, settings, tab, url};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event_loop::{ControlFlow, EventLoopProxy, EventLoopWindowTarget};
use tao::keyboard::KeyCode;
use tao::window::{Fullscreen, Window, WindowBuilder, WindowId};
use wry::dpi::{LogicalPosition, LogicalSize as WryLogicalSize};
use wry::{PageLoadEvent, Rect, WebContext, WebViewBuilder};

const SETTINGS_URL: &str = "feather://settings";
const DOWNLOADS_URL: &str = "feather://downloads";
const EXTENSION_URL: &str = "feather://pattern-hunter";
const HISTORY_URL: &str = "feather://history";
const BOOKMARKS_URL: &str = "feather://bookmarks";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShortcutKind {
    FocusAddressBar,
    NewTab,
    ReopenClosedTab,
    NewWindow,
    NewPrivateWindow,
    CloseTab,
    NextTab,
    PrevTab,
    JumpTab(usize),
    Reload,
    StopLoading,
    ToggleFullscreen,
    FindInPage,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    OpenHistory,
    OpenBookmarks,
    OpenDownloads,
    OpenExtension,
    RushScan,
    ToggleBookmark,
    ToggleTheme,
    OpenDevtools,
    OpenSettings,
    GoHome,
    Back,
    Forward,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShortcutSource {
    Tao,
    Ipc,
}

#[derive(Default)]
struct ShortcutDedup {
    last: Option<(ShortcutKind, ShortcutSource, Instant)>,
}

impl ShortcutDedup {
    fn should_skip(&mut self, kind: ShortcutKind, source: ShortcutSource) -> bool {
        if let Some((prev_kind, prev_src, at)) = self.last {
            if prev_kind == kind
                && prev_src != source
                && at.elapsed() < Duration::from_millis(160)
            {
                self.last = None;
                return true;
            }
        }
        self.last = Some((kind, source, Instant::now()));
        false
    }
}

/// Persistence stores, policy handles, and `WebContext` shared across all open browser windows.
pub struct SharedServices {
    proxy: EventLoopProxy<UserEvent>,
    settings: Settings,
    custom_wallpaper: Option<String>,
    history_store: HistoryStore,
    bookmark_store: BookmarkStore,
    download_store: DownloadStore,
    ext_store: WebPatternHunterStore,
    web_context: WebContext,
    private_relay: PrivateProxyRelay,
    policies: LiveNetPolicies,
    #[allow(dead_code)]
    pending_permissions: PendingPermissions,
    #[allow(dead_code)]
    next_perm_id: Rc<RefCell<u64>>,
    #[allow(dead_code)]
    active_downloads: ActiveDownloads,
    #[allow(dead_code)]
    hooked_contexts: HookedContexts,
}

/// Per-window dedicated chrome bar, tabs, and zoom/overlay state.
pub struct BrowserWindow {
    window: Window,
    container: WebViewContainer,
    chrome_webview: wry::WebView,
    chrome_height: u32,
    incognito: bool,
    fullscreen: bool,
    zoom_level: f64,
    rush_origin: Option<(WindowId, u64, String)>,
    app_state: app::AppState<wry::WebView>,
    shortcut_dedup: ShortcutDedup,
}

/// Top-level coordinator managing every open normal and Private browser window.
pub struct BrowserManager {
    shared: SharedServices,
    pub windows: HashMap<WindowId, BrowserWindow>,
}

impl BrowserManager {
    /// Construct a new [`BrowserManager`] backed by `loaded_settings` and persisted user stores.
    #[must_use]
    pub fn new(proxy: EventLoopProxy<UserEvent>, loaded_settings: Settings) -> Self {
        let custom_wallpaper = Settings::load_custom_wallpaper(&Settings::default_wallpaper_path());
        let policies = LiveNetPolicies {
            download_dir: Rc::new(RefCell::new(loaded_settings.download_dir.clone())),
            permissions: Rc::new(RefCell::new(loaded_settings.permissions)),
            site_permissions: Rc::new(RefCell::new(loaded_settings.site_permissions.clone())),
            adblock_enabled: Rc::new(RefCell::new(loaded_settings.adblock_enabled)),
            https_only: Rc::new(RefCell::new(loaded_settings.https_only)),
        };
        let private_relay = PrivateProxyRelay::new(loaded_settings.private_network.clone());

        Self {
            shared: SharedServices {
                proxy,
                settings: loaded_settings,
                custom_wallpaper,
                history_store: HistoryStore::load_default(),
                bookmark_store: BookmarkStore::load_default(),
                download_store: DownloadStore::load_default(),
                ext_store: WebPatternHunterStore::load_or_new(WebPatternHunterStore::default_path()),
                web_context: WebContext::default(),
                private_relay,
                policies,
                pending_permissions: Rc::new(RefCell::new(HashMap::new())),
                next_perm_id: Rc::new(RefCell::new(1)),
                active_downloads: Rc::new(RefCell::new(HashMap::new())),
                hooked_contexts: Rc::new(RefCell::new(Vec::new())),
            },
            windows: HashMap::new(),
        }
    }

    /// Create a new normal or Private window and open its initial tab.
    ///
    /// # Errors
    ///
    /// Returns an error if native window creation fails.
    pub fn create_window(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        incognito: bool,
        initial_url: Option<&str>,
    ) -> Result<WindowId, Box<dyn std::error::Error>> {
        self.create_window_sized(target, incognito, initial_url, 1200.0, 800.0)
    }

    fn create_window_sized(
        &mut self,
        target: &EventLoopWindowTarget<UserEvent>,
        incognito: bool,
        initial_url: Option<&str>,
        width: f64,
        height: f64,
    ) -> Result<WindowId, Box<dyn std::error::Error>> {
        let title = if incognito {
            "Feather — Private"
        } else {
            "Feather"
        };
        #[allow(unused_mut)]
        let mut builder = WindowBuilder::new()
            .with_title(title)
            .with_inner_size(LogicalSize::new(width, height))
            .with_resizable(true);
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            builder = builder.with_window_icon(platform::load_app_icon());
        }
        let window = builder.build(target)?;
        #[allow(clippy::let_unit_value)]
        let container = platform::setup_container(&window);
        let win_id = window.id();
        let chrome_height = chrome::CHROME_HEIGHT_PX;
        let chrome_wv = build_chrome_webview(
            &window,
            &container,
            incognito,
            chrome_bounds(&window, chrome_height),
            &self.shared,
        )?;

        let bw = BrowserWindow {
            window,
            container,
            chrome_webview: chrome_wv,
            chrome_height,
            incognito,
            fullscreen: false,
            zoom_level: self.shared.settings.default_zoom,
            rush_origin: None,
            app_state: app::AppState::<wry::WebView>::new(),
            shortcut_dedup: ShortcutDedup::default(),
        };
        self.windows.insert(win_id, bw);
        self.open_tab_with_focus(win_id, initial_url.is_none());
        if let Some(url_str) = initial_url {
            if let Some(tab_id) = self
                .windows
                .get(&win_id)
                .and_then(|w| w.app_state.active().map(|t| t.id))
            {
                self.navigate_tab(win_id, tab_id, url_str);
            }
        }
        Ok(win_id)
    }

    /// Resize chrome bar and all tab `WebViews` inside `window_id` to match its new window bounds.
    pub fn resize_window_tabs(&self, window_id: WindowId) {
        if let Some(bw) = self.windows.get(&window_id) {
            relayout_window(bw);
        }
    }

    /// Open a blank New Tab inside `window_id` and focus the omnibox for immediate typing.
    pub fn open_tab(&mut self, window_id: WindowId) {
        self.open_tab_with_focus(window_id, true);
    }

    fn open_tab_with_focus(&mut self, window_id: WindowId, focus_omnibox: bool) {
        let Some(bw) = self.windows.get_mut(&window_id) else {
            return;
        };
        let id = bw.app_state.allocate_tab_id();
        let bounds = tab_bounds(&bw.window, bw.chrome_height, bw.fullscreen);
        let html = tab::render_new_tab_html(
            &self.shared.settings,
            self.shared.custom_wallpaper.as_deref(),
        );
        match build_tab_webview(
            &bw.window,
            &bw.container,
            bw.incognito,
            id,
            bounds,
            &mut self.shared,
            &html,
        ) {
            Ok(webview) => {
                let _ = webview.zoom(bw.zoom_level);
                bw.app_state.open_tab(tab::Tab::new(id, webview), None);
                relayout_window(bw);
                if focus_omnibox && !bw.fullscreen {
                    let _ = bw.chrome_webview.focus();
                    let _ = bw
                        .chrome_webview
                        .evaluate_script(chrome::focus_address_bar_script());
                }
                self.sync_chrome(window_id);
            }
            Err(err) => {
                tracing::error!(%err, "Failed to create webview for new tab");
            }
        }
    }

    fn reopen_closed_tab(&mut self, window_id: WindowId) {
        let Some(url_str) = self
            .windows
            .get_mut(&window_id)
            .and_then(|bw| bw.app_state.pop_closed_url())
        else {
            return;
        };
        self.open_tab_with_focus(window_id, false);
        if let Some(new_id) = self
            .windows
            .get(&window_id)
            .and_then(|w| w.app_state.active().map(|t| t.id))
        {
            self.navigate_tab(window_id, new_id, &url_str);
        }
    }

    /// Close `tab_id` inside `window_id`, spawning a replacement New Tab when closing the last one.
    pub fn close_tab_by_id(&mut self, window_id: WindowId, tab_id: u64) {
        let result = {
            let Some(bw) = self.windows.get_mut(&window_id) else {
                return;
            };
            bw.app_state.close_tab_by_id(tab_id)
        };
        match result {
            app::CloseResult::NotFound => {}
            app::CloseResult::Closed { .. } => {
                if let Some(bw) = self.windows.get(&window_id) {
                    relayout_window(bw);
                }
                self.sync_chrome(window_id);
            }
            app::CloseResult::ClosedLast => {
                self.open_tab(window_id);
            }
        }
    }

    /// Push the current tab strip, navigation state, blockers, and Private proxy badge to `chrome_webview`.
    pub fn sync_chrome(&self, window_id: WindowId) {
        let Some(bw) = self.windows.get(&window_id) else {
            return;
        };
        let Some(active) = bw.app_state.active() else {
            return;
        };
        let descriptors: Vec<chrome::TabDescriptor<'_>> = bw
            .app_state
            .tabs
            .iter()
            .enumerate()
            .map(|(idx, t)| chrome::TabDescriptor {
                id: t.id,
                title: t.display_title(),
                active: idx == bw.app_state.active_tab,
                loading: t.loading,
            })
            .collect();

        let is_bookmarked =
            !active.url.is_empty() && self.shared.bookmark_store.contains(&active.url);
        let gen_num = self.shared.private_relay.generation();
        let priv_badge = if bw.incognito {
            self.shared.settings.private_network.badge_label(gen_num)
        } else {
            String::new()
        };
        let priv_can_rotate = bw.incognito
            && matches!(
                self.shared.settings.private_network.proxy_mode,
                PrivateProxyMode::Tor | PrivateProxyMode::Socks5
            );
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let zoom_pct = (bw.zoom_level * 100.0).round().clamp(30.0, 300.0) as u32;

        let snapshot = chrome::ChromeSnapshot {
            tabs: &descriptors,
            active_tab_id: active.id,
            url: &active.url,
            loading: active.loading,
            can_back: active.can_go_back(),
            can_forward: active.can_go_forward(),
            is_bookmarked,
            incognito: bw.incognito,
            private_proxy_badge: &priv_badge,
            private_can_rotate: priv_can_rotate,
            fullscreen: bw.fullscreen,
            theme: self.shared.settings.theme.as_str(),
            accent_color: &self.shared.settings.homepage.accent_color,
            active_downloads: self.shared.download_store.active_count(),
            extension_enabled: self.shared.settings.webpattern_hunter_enabled,
            adblock_enabled: self.shared.settings.adblock_enabled,
            zoom_pct,
        };
        let script = chrome::update_chrome_state_script(&snapshot);
        if let Err(err) = bw.chrome_webview.evaluate_script(&script) {
            tracing::warn!(%err, tab_id = active.id, "Failed to sync window chrome");
        }
    }

    fn sync_all_windows_chrome(&self) {
        let ids: Vec<WindowId> = self.windows.keys().copied().collect();
        for id in ids {
            self.sync_chrome(id);
        }
    }

    fn sync_theme_to_all_tabs(&self) {
        let theme_json = serde_json::to_string(self.shared.settings.theme.as_str())
            .unwrap_or_else(|_| "\"light\"".to_string());
        let page_js =
            format!("window.__featherSetPageTheme && window.__featherSetPageTheme({theme_json});");
        for bw in self.windows.values() {
            for t in &bw.app_state.tabs {
                let _ = t.webview.evaluate_script(&page_js);
            }
        }
        self.sync_all_windows_chrome();
    }

    fn sync_downloads_to_open_pages(&self) {
        let items = self.shared.download_store.list();
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string());
        let js = format!("window.__featherSetDownloads && window.__featherSetDownloads({json});");
        for bw in self.windows.values() {
            for t in &bw.app_state.tabs {
                if t.url == DOWNLOADS_URL {
                    let _ = t.webview.evaluate_script(&js);
                }
            }
        }
        self.sync_all_windows_chrome();
    }

    fn open_history_page(&mut self, window_id: WindowId) {
        let entries = self.shared.history_store.query_last_n(300);
        let html = tab::render_history_html(
            &entries,
            self.shared.settings.theme,
            &self.shared.settings.homepage.accent_color,
        );
        self.open_internal_page(window_id, HISTORY_URL, "History", &html);
    }

    fn open_bookmarks_page(&mut self, window_id: WindowId) {
        let items = self.shared.bookmark_store.list();
        let html = tab::render_bookmarks_html(
            &items,
            self.shared.settings.theme,
            &self.shared.settings.homepage.accent_color,
        );
        self.open_internal_page(window_id, BOOKMARKS_URL, "Bookmarks", &html);
    }

    fn apply_zoom(&mut self, window_id: WindowId, delta: Option<f64>) {
        let default_zoom = self.shared.settings.default_zoom;
        if let Some(bw) = self.windows.get_mut(&window_id) {
            bw.zoom_level = match delta {
                Some(d) => (bw.zoom_level + d).clamp(0.3, 3.0),
                None => default_zoom,
            };
            if let Some(active) = bw.app_state.active() {
                let _ = active.webview.zoom(bw.zoom_level);
            }
        }
        self.sync_chrome(window_id);
    }

    fn open_internal_page(
        &mut self,
        window_id: WindowId,
        target_url: &str,
        title: &str,
        html: &str,
    ) {
        if let Some(bw) = self.windows.get_mut(&window_id) {
            if let Some(active_id) = bw.app_state.active().map(|t| t.id) {
                if let Some(t) = bw.app_state.tab_mut_by_id(active_id) {
                    t.url = target_url.to_string();
                    t.title = title.to_string();
                    if let Err(err) = t.webview.load_html(html) {
                        tracing::warn!(%err, target_url, "Failed to load internal HTML");
                    }
                    let _ = t.webview.zoom(bw.zoom_level);
                    let _ = t.webview.focus();
                }
            }
            self.sync_chrome(window_id);
        }
    }

    fn open_settings_page(&mut self, window_id: WindowId) {
        let html = settings::render_settings_html(&self.shared.settings);
        self.open_internal_page(window_id, SETTINGS_URL, "Settings", &html);
    }

    fn open_downloads_page(&mut self, window_id: WindowId) {
        let items = self.shared.download_store.list();
        let html = downloads::render_downloads_html(&items, &self.shared.settings);
        self.open_internal_page(window_id, DOWNLOADS_URL, "Downloads", &html);
    }

    fn open_extension_page(&mut self, window_id: WindowId) {
        let html = self.shared.ext_store.render_panel_html();
        self.open_internal_page(window_id, EXTENSION_URL, "WebPattern Hunter", &html);
    }

    fn set_fullscreen(&mut self, window_id: WindowId, fullscreen: bool) {
        if let Some(bw) = self.windows.get_mut(&window_id) {
            if bw.fullscreen == fullscreen {
                return;
            }
            bw.fullscreen = fullscreen;
            let fs = fullscreen.then_some(Fullscreen::Borderless(None));
            bw.window.set_fullscreen(fs);
            relayout_window(bw);
            self.sync_chrome(window_id);
        }
    }

    fn toggle_fullscreen(&mut self, window_id: WindowId) {
        let next = self
            .windows
            .get(&window_id)
            .is_some_and(|bw| !bw.fullscreen);
        self.set_fullscreen(window_id, next);
    }

    fn rotate_private_ip(&self) {
        let next_gen = self.shared.private_relay.rotate_identity();
        tracing::info!(circuit = next_gen, "Rotated Private Window Tor/SOCKS5 IP circuit");
        self.sync_all_windows_chrome();
    }

    fn trigger_rush_scan(&self, window_id: WindowId) {
        let recent = self.shared.ext_store.recent_logs(200);
        let streams = rush::collect_network_streams(&recent, 12);
        let js = chrome::open_rush_picker_script(&streams);
        if let Some(active) = self.windows.get(&window_id).and_then(|w| w.app_state.active()) {
            send_outbound(&active.webview, &ipc::OutboundMessage::EvalInPage(js));
        }
    }

    fn launch_rush_detached_player(
        &mut self,
        origin_win_id: WindowId,
        origin_tab_id: u64,
        req: &rush::RushDetachRequest,
        target: &EventLoopWindowTarget<UserEvent>,
    ) {
        let is_incog = self.windows.get(&origin_win_id).is_some_and(|w| w.incognito);
        let Ok(player_win_id) =
            self.create_window_sized(target, is_incog, None, 980.0, 620.0)
        else {
            tracing::warn!("Failed to create dedicated RUSH Player window");
            return;
        };
        if let Some(pw) = self.windows.get_mut(&player_win_id) {
            let win_title = if req.title.trim().is_empty() {
                "Feather RUSH Player".to_string()
            } else {
                format!("RUSH Player — {}", req.title.trim())
            };
            pw.window.set_title(&win_title);
            pw.rush_origin = Some((origin_win_id, origin_tab_id, req.source_url.clone()));
        }
        let html = rush::render_player_html(req, is_incog);
        let tab_title = if req.title.trim().is_empty() {
            "RUSH Player".to_string()
        } else {
            format!("RUSH: {}", req.title.trim())
        };
        self.open_internal_page(player_win_id, rush::RUSH_PLAYER_URL, &tab_title, &html);

        if req.suspend_origin && !req.source_url.is_empty() {
            let susp_html = rush::render_suspended_tab_html(&req.source_url, &req.title);
            let susp_title = if req.title.trim().is_empty() {
                "[Suspended]".to_string()
            } else {
                format!("[Suspended] {}", req.title.trim())
            };
            if let Some(t) = self
                .windows
                .get_mut(&origin_win_id)
                .and_then(|bw| bw.app_state.tab_mut_by_id(origin_tab_id))
            {
                t.url.clone_from(&req.source_url);
                t.title = susp_title;
                if let Err(err) = t.webview.load_html(&susp_html) {
                    tracing::warn!(%err, "Failed to suspend origin tab");
                }
            }
            self.sync_chrome(origin_win_id);
        }
    }

    fn restore_rush_origin_tab(&mut self, window_id: WindowId, fallback_url: &str) {
        if let Some((orig_win, orig_tab, saved_url)) = self
            .windows
            .get(&window_id)
            .and_then(|bw| bw.rush_origin.clone())
        {
            let target_url = if saved_url.is_empty() {
                fallback_url.to_string()
            } else {
                saved_url
            };
            if let Some(orig_bw) = self.windows.get_mut(&orig_win) {
                orig_bw.app_state.switch_tab_by_id(orig_tab);
                relayout_window(orig_bw);
                orig_bw.window.set_focus();
                self.navigate_tab(orig_win, orig_tab, &target_url);
                return;
            }
        }
        if !fallback_url.is_empty() {
            if let Some(tab_id) = self
                .windows
                .get(&window_id)
                .and_then(|bw| bw.app_state.active().map(|t| t.id))
            {
                self.navigate_tab(window_id, tab_id, fallback_url);
            }
        }
    }

    fn open_source_tab(&mut self, window_id: WindowId, page_url: &str, raw_html: &str) {
        let escaped_url = rush::escape_html(page_url);
        let escaped_html = rush::escape_html(raw_html);
        let (bg, fg, bar_bg) = if self.shared.settings.theme == ThemeMode::Dark {
            ("#111113", "#f4f4f5", "#18181b")
        } else {
            ("#f4f4f5", "#18181b", "#e4e4e7")
        };
        let doc = format!(
            "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Source: {escaped_url}</title>\
            <style>body{{margin:0;background:{bg};color:{fg};font-family:monospace;font-size:12.5px;}}\
            .hdr{{padding:10px 16px;background:{bar_bg};font-family:sans-serif;font-size:13px;font-weight:600;}}\
            pre{{margin:0;padding:16px;white-space:pre-wrap;word-break:break-word;line-height:1.45;}}</style>\
            </head><body><div class=\"hdr\">Page Source: {escaped_url}</div><pre>{escaped_html}</pre></body></html>"
        );
        self.open_tab(window_id);
        let display_url = format!("view-source:{page_url}");
        let display_title = format!("Source: {page_url}");
        self.open_internal_page(window_id, &display_url, &display_title, &doc);
    }

    fn push_extension_event(&self, entry: &RequestEntry, alerts: &[AlertEntry]) {
        let entry_json = serde_json::to_string(entry).unwrap_or_else(|_| "null".to_string());
        let alerts_json = serde_json::to_string(alerts).unwrap_or_else(|_| "[]".to_string());
        let js = format!(
            "window.__featherExtPushRequest && window.__featherExtPushRequest({entry_json}, {alerts_json});"
        );
        for bw in self.windows.values() {
            if let Some(active) = bw.app_state.active() {
                let _ = active.webview.evaluate_script(&js);
            }
            for t in &bw.app_state.tabs {
                if t.url == EXTENSION_URL {
                    let _ = t.webview.evaluate_script(&js);
                }
            }
        }
    }

    fn record_extension_request(
        &mut self,
        window_id: WindowId,
        url: &str,
        method: &str,
        status: u16,
        headers: &[(String, String)],
    ) {
        if !self.shared.settings.webpattern_hunter_enabled {
            return;
        }
        let is_incognito = self.windows.get(&window_id).is_some_and(|w| w.incognito);
        if is_incognito {
            return;
        }
        if let Some((entry, alerts)) =
            self.shared
                .ext_store
                .record_request(url, method, status, headers)
        {
            self.push_extension_event(&entry, &alerts);
        }
    }

    fn export_extension_logs(&mut self, filename: &str, content: &str) {
        match WebPatternHunterStore::write_export_file(
            &self.shared.settings.download_dir,
            filename,
            content,
        ) {
            Ok(dest) => {
                let display_name = dest
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("webpattern-hunter-export.json")
                    .to_string();
                let virtual_url = format!("feather://export/{display_name}");
                self.shared
                    .download_store
                    .start(&virtual_url, &display_name, dest.clone());
                self.shared
                    .download_store
                    .complete(&virtual_url, Some(&dest), true);
                self.sync_downloads_to_open_pages();
                tracing::info!(path = %dest.display(), "Exported WebPattern Hunter logs");
            }
            Err(err) => {
                tracing::warn!(%err, "Failed to export WebPattern Hunter logs");
            }
        }
    }

    fn navigate_tab(&mut self, window_id: WindowId, tab_id: u64, input: &str) {
        let trimmed = input.trim();
        if trimmed.eq_ignore_ascii_case(SETTINGS_URL) {
            self.open_settings_page(window_id);
            return;
        }
        if trimmed.eq_ignore_ascii_case(DOWNLOADS_URL) {
            self.open_downloads_page(window_id);
            return;
        }
        if trimmed.eq_ignore_ascii_case(HISTORY_URL) {
            self.open_history_page(window_id);
            return;
        }
        if trimmed.eq_ignore_ascii_case(BOOKMARKS_URL) {
            self.open_bookmarks_page(window_id);
            return;
        }
        if trimmed.eq_ignore_ascii_case(EXTENSION_URL) {
            self.open_extension_page(window_id);
            return;
        }

        match url::normalize_with_engine(trimmed, self.shared.settings.search_engine) {
            Ok(target) => {
                let final_url = adblock::upgrade_https_if_needed(
                    target.as_str(),
                    self.shared.settings.https_only,
                )
                .unwrap_or_else(|| target.to_string());
                tracing::info!(?window_id, tab_id, target = %final_url, "Navigating");
                if let Some(t) = self
                    .windows
                    .get_mut(&window_id)
                    .and_then(|bw| bw.app_state.tab_mut_by_id(tab_id))
                {
                    if let Err(err) = t.webview.load_url(&final_url) {
                        tracing::warn!(%err, "Failed to load URL");
                    }
                    let _ = t.webview.focus();
                }
            }
            Err(url::UrlError::Empty) => {}
            Err(err) => {
                tracing::warn!(%err, input, "Invalid URL input");
            }
        }
    }

    fn toggle_active_bookmark(&mut self, window_id: WindowId) {
        let Some((url, title)) = self
            .windows
            .get(&window_id)
            .and_then(|bw| bw.app_state.active())
            .and_then(|active| {
                if active.url.is_empty()
                    || active.url == "about:blank"
                    || active.url == SETTINGS_URL
                    || active.url == DOWNLOADS_URL
                    || active.url == HISTORY_URL
                    || active.url == BOOKMARKS_URL
                    || active.url == EXTENSION_URL
                {
                    None
                } else {
                    Some((active.url.clone(), active.display_title().to_string()))
                }
            })
        else {
            return;
        };

        if self.shared.bookmark_store.contains(&url) {
            self.shared.bookmark_store.remove(&url);
        } else {
            self.shared
                .bookmark_store
                .add(&url, &title, BookmarkStore::now_secs());
        }
        self.sync_chrome(window_id);
    }

    fn toggle_theme(&mut self) {
        self.shared.settings.theme = self.shared.settings.theme.toggled();
        self.shared.settings.save_default();
        self.sync_theme_to_all_tabs();
    }

    fn apply_updated_settings(&mut self, mut next: Settings) {
        let wallpaper_changed = next.wallpaper != self.shared.settings.wallpaper;
        next.sanitize();
        self.shared
            .private_relay
            .update_config(next.private_network.clone());
        self.shared.settings = next;
        self.shared.settings.save_default();
        self.sync_live_policies();

        let default_zoom = self.shared.settings.default_zoom;
        let newtab_html = tab::render_new_tab_html(
            &self.shared.settings,
            self.shared.custom_wallpaper.as_deref(),
        );
        let settings_ref = &self.shared.settings;
        let perms_json =
            serde_json::to_string(&settings_ref.permissions).unwrap_or_else(|_| "{}".into());
        for (&win_id, bw) in &mut self.windows {
            bw.zoom_level = default_zoom;
            let block_rtc = bw.incognito && settings_ref.private_network.block_webrtc;
            let flags_js = format!(
                "window.__featherExtEnabled={ext};window.__featherAdblockEnabled={ad};window.__featherBlockAnimations={ba};window.__featherBlockHeavyAnimations={bh};window.__featherPermissions={perms_json};window.__featherApplyWebRtcPolicy&&window.__featherApplyWebRtcPolicy({block_rtc});",
                ext = settings_ref.webpattern_hunter_enabled,
                ad = settings_ref.adblock_enabled,
                ba = settings_ref.block_animations,
                bh = settings_ref.block_heavy_animations,
            );
            for t in &bw.app_state.tabs {
                let _ = t.webview.zoom(bw.zoom_level);
                let _ = t.webview.evaluate_script(&flags_js);
                if wallpaper_changed && t.url.is_empty() {
                    let _ = t.webview.load_html(&newtab_html);
                }
            }
            let _ = win_id;
        }
        self.sync_theme_to_all_tabs();
    }

    fn sync_page_runtime_flags(&self, webview: &wry::WebView, incognito: bool) {
        let s = &self.shared.settings;
        let perms_json = serde_json::to_string(&s.permissions).unwrap_or_else(|_| "{}".into());
        let block_rtc = incognito && s.private_network.block_webrtc;
        let js = format!(
            "window.__featherExtEnabled={ext};window.__featherAdblockEnabled={ad};window.__featherBlockAnimations={ba};window.__featherBlockHeavyAnimations={bh};window.__featherPermissions={perms_json};window.__featherApplyWebRtcPolicy&&window.__featherApplyWebRtcPolicy({block_rtc});",
            ext = s.webpattern_hunter_enabled,
            ad = s.adblock_enabled,
            ba = s.block_animations,
            bh = s.block_heavy_animations,
        );
        let _ = webview.evaluate_script(&js);
    }

    fn sync_live_policies(&self) {
        let s = &self.shared.settings;
        (*self.shared.policies.download_dir.borrow_mut()).clone_from(&s.download_dir);
        *self.shared.policies.permissions.borrow_mut() = s.permissions;
        (*self.shared.policies.site_permissions.borrow_mut()).clone_from(&s.site_permissions);
        *self.shared.policies.adblock_enabled.borrow_mut() = s.adblock_enabled;
        *self.shared.policies.https_only.borrow_mut() = s.https_only;
    }

    fn clear_site_data(&self) {
        for bw in self.windows.values() {
            for t in &bw.app_state.tabs {
                let _ = t.webview.clear_all_browsing_data();
            }
        }
        tracing::info!("Cleared site cache and cookies across open webviews");
    }

    fn handle_nav_key(
        &mut self,
        window_id: WindowId,
        physical_key: KeyCode,
        alt_only: bool,
    ) -> bool {
        let Some(bw) = self.windows.get_mut(&window_id) else {
            return false;
        };
        if !alt_only {
            match physical_key {
                KeyCode::Escape => {
                    if bw.app_state.active().is_some_and(|t| t.loading) {
                        if !bw
                            .shortcut_dedup
                            .should_skip(ShortcutKind::StopLoading, ShortcutSource::Tao)
                        {
                            if let Some(id) = bw.app_state.active().map(|t| t.id) {
                                self.stop_tab_loading(window_id, id);
                            }
                        }
                    } else {
                        let _ = bw
                            .chrome_webview
                            .evaluate_script(chrome::close_chrome_overlays_script());
                    }
                    return true;
                }
                KeyCode::F12 => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::OpenDevtools, ShortcutSource::Tao)
                    {
                        if let Some(active) = bw.app_state.active() {
                            devtools::open_devtools(&active.webview);
                        }
                    }
                    return true;
                }
                KeyCode::F11 => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::ToggleFullscreen, ShortcutSource::Tao)
                    {
                        self.toggle_fullscreen(window_id);
                    }
                    return true;
                }
                KeyCode::F5 => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::Reload, ShortcutSource::Tao)
                    {
                        if let Some(id) = bw.app_state.active().map(|t| t.id) {
                            self.reload_tab(window_id, id);
                        }
                    }
                    return true;
                }
                _ => return false,
            }
        }
        match physical_key {
            KeyCode::Home => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::GoHome, ShortcutSource::Tao)
                {
                    if let Some(id) = bw.app_state.active().map(|t| t.id) {
                        let home = self.shared.settings.home_url.clone();
                        self.navigate_tab(window_id, id, &home);
                    }
                }
                true
            }
            KeyCode::ArrowLeft => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::Back, ShortcutSource::Tao)
                {
                    self.step_history(window_id, -1);
                }
                true
            }
            KeyCode::ArrowRight => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::Forward, ShortcutSource::Tao)
                {
                    self.step_history(window_id, 1);
                }
                true
            }
            _ => false,
        }
    }

    /// Process OS-level keyboard shortcuts caught by `tao`.
    pub fn handle_key(
        &mut self,
        window_id: WindowId,
        physical_key: KeyCode,
        modifiers: tao::keyboard::ModifiersState,
        target: &EventLoopWindowTarget<UserEvent>,
        control_flow: &mut ControlFlow,
    ) {
        if self.handle_nav_key(window_id, physical_key, false) {
            return;
        }
        if modifiers.alt_key()
            && !modifiers.control_key()
            && !modifiers.super_key()
            && self.handle_nav_key(window_id, physical_key, true)
        {
            return;
        }

        let primary_mod = if cfg!(target_os = "macos") {
            modifiers.super_key()
        } else {
            modifiers.control_key()
        };
        if primary_mod {
            self.handle_primary_shortcut(
                window_id,
                physical_key,
                modifiers.shift_key(),
                target,
                control_flow,
            );
        }
    }

    #[allow(clippy::too_many_lines)]
    fn handle_primary_shortcut(
        &mut self,
        window_id: WindowId,
        physical_key: KeyCode,
        shift_key: bool,
        target: &EventLoopWindowTarget<UserEvent>,
        control_flow: &mut ControlFlow,
    ) {
        if shift_key {
            let Some(bw) = self.windows.get_mut(&window_id) else {
                return;
            };
            match physical_key {
                KeyCode::KeyI => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::OpenDevtools, ShortcutSource::Tao)
                    {
                        if let Some(active) = bw.app_state.active() {
                            devtools::open_devtools(&active.webview);
                        }
                    }
                    return;
                }
                KeyCode::KeyD => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::ToggleTheme, ShortcutSource::Tao)
                    {
                        self.toggle_theme();
                    }
                    return;
                }
                KeyCode::KeyH => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::OpenExtension, ShortcutSource::Tao)
                    {
                        self.open_extension_page(window_id);
                    }
                    return;
                }
                KeyCode::KeyV => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::RushScan, ShortcutSource::Tao)
                    {
                        self.trigger_rush_scan(window_id);
                    }
                    return;
                }
                KeyCode::KeyT => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::ReopenClosedTab, ShortcutSource::Tao)
                    {
                        self.reopen_closed_tab(window_id);
                    }
                    return;
                }
                KeyCode::KeyN => {
                    if !bw
                        .shortcut_dedup
                        .should_skip(ShortcutKind::NewPrivateWindow, ShortcutSource::Tao)
                    {
                        let _ = self.create_window(target, true, None);
                    }
                    return;
                }
                _ => {}
            }
        }

        let Some(bw) = self.windows.get_mut(&window_id) else {
            return;
        };
        match physical_key {
            KeyCode::Comma => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::OpenSettings, ShortcutSource::Tao)
                {
                    self.open_settings_page(window_id);
                }
            }
            KeyCode::KeyF => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::FindInPage, ShortcutSource::Tao)
                {
                    let _ = bw.chrome_webview.focus();
                    let _ = bw
                        .chrome_webview
                        .evaluate_script(chrome::toggle_find_bar_script());
                }
            }
            KeyCode::Equal | KeyCode::NumpadAdd => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::ZoomIn, ShortcutSource::Tao)
                {
                    self.apply_zoom(window_id, Some(0.1));
                }
            }
            KeyCode::Minus | KeyCode::NumpadSubtract => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::ZoomOut, ShortcutSource::Tao)
                {
                    self.apply_zoom(window_id, Some(-0.1));
                }
            }
            KeyCode::Digit0 | KeyCode::Numpad0 => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::ZoomReset, ShortcutSource::Tao)
                {
                    self.apply_zoom(window_id, None);
                }
            }
            KeyCode::KeyJ => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::OpenDownloads, ShortcutSource::Tao)
                {
                    self.open_downloads_page(window_id);
                }
            }
            KeyCode::KeyL => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::FocusAddressBar, ShortcutSource::Tao)
                {
                    let _ = bw.chrome_webview.focus();
                    let _ = bw
                        .chrome_webview
                        .evaluate_script(chrome::focus_address_bar_script());
                }
            }
            KeyCode::KeyR => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::Reload, ShortcutSource::Tao)
                {
                    if let Some(id) = bw.app_state.active().map(|t| t.id) {
                        self.reload_tab(window_id, id);
                    }
                }
            }
            KeyCode::KeyN => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::NewWindow, ShortcutSource::Tao)
                {
                    let _ = self.create_window(target, false, None);
                }
            }
            KeyCode::KeyT => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::NewTab, ShortcutSource::Tao)
                {
                    self.open_tab(window_id);
                }
            }
            KeyCode::KeyW => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::CloseTab, ShortcutSource::Tao)
                {
                    if let Some(id) = bw.app_state.active().map(|t| t.id) {
                        self.close_tab_by_id(window_id, id);
                    }
                }
            }
            KeyCode::KeyH => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::OpenHistory, ShortcutSource::Tao)
                {
                    self.open_history_page(window_id);
                }
            }
            KeyCode::KeyB => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::OpenBookmarks, ShortcutSource::Tao)
                {
                    self.open_bookmarks_page(window_id);
                }
            }
            KeyCode::KeyD => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::ToggleBookmark, ShortcutSource::Tao)
                {
                    self.toggle_active_bookmark(window_id);
                }
            }
            KeyCode::KeyQ => {
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::Quit, ShortcutSource::Tao)
                {
                    *control_flow = ControlFlow::Exit;
                }
            }
            KeyCode::Tab => {
                let kind = if shift_key {
                    ShortcutKind::PrevTab
                } else {
                    ShortcutKind::NextTab
                };
                if !bw.shortcut_dedup.should_skip(kind, ShortcutSource::Tao) {
                    if shift_key {
                        bw.app_state.prev_tab();
                    } else {
                        bw.app_state.next_tab();
                    }
                    relayout_window(bw);
                    self.sync_chrome(window_id);
                }
            }
            KeyCode::Digit1
            | KeyCode::Digit2
            | KeyCode::Digit3
            | KeyCode::Digit4
            | KeyCode::Digit5
            | KeyCode::Digit6
            | KeyCode::Digit7
            | KeyCode::Digit8
            | KeyCode::Digit9 => {
                let idx = digit_key_index(physical_key);
                if !bw
                    .shortcut_dedup
                    .should_skip(ShortcutKind::JumpTab(idx), ShortcutSource::Tao)
                    && bw.app_state.switch_tab_index(idx)
                {
                    relayout_window(bw);
                    self.sync_chrome(window_id);
                }
            }
            _ => {}
        }
    }

    fn step_history(&mut self, window_id: WindowId, delta: isize) {
        if let Some(bw) = self.windows.get_mut(&window_id) {
            if let Some(t) = bw.app_state.active().map(|t| t.id) {
                if let Some(tab_mut) = bw.app_state.tab_mut_by_id(t) {
                    if delta < 0 && tab_mut.can_go_back() {
                        tab_mut.begin_history_step(-1);
                        send_outbound(
                            &tab_mut.webview,
                            &ipc::OutboundMessage::EvalInPage("window.history.back();".to_string()),
                        );
                    } else if delta > 0 && tab_mut.can_go_forward() {
                        tab_mut.begin_history_step(1);
                        send_outbound(
                            &tab_mut.webview,
                            &ipc::OutboundMessage::EvalInPage(
                                "window.history.forward();".to_string(),
                            ),
                        );
                    }
                }
            }
        }
    }

    fn handle_page_load(
        &mut self,
        window_id: WindowId,
        tab_id: u64,
        kind: PageLoadKind,
        url: &str,
    ) {
        let Some(bw) = self.windows.get_mut(&window_id) else {
            return;
        };
        let is_incognito = bw.incognito;
        let zoom_level = bw.zoom_level;
        if let Some(t) = bw.app_state.tab_mut_by_id(tab_id) {
            match kind {
                PageLoadKind::Started => t.on_navigation_started(url),
                PageLoadKind::Finished => {
                    t.on_navigation_completed(url);
                    let _ = t.webview.zoom(zoom_level);
                    let title = t.display_title().to_string();
                    if !is_incognito {
                        self.shared
                            .history_store
                            .append(url, &title, HistoryStore::now_secs());
                    }
                }
            }
        }
        if let Some(t) = self
            .windows
            .get(&window_id)
            .and_then(|w| w.app_state.tabs.iter().find(|t| t.id == tab_id))
        {
            self.sync_page_runtime_flags(&t.webview, is_incognito);
        }
        if matches!(kind, PageLoadKind::Finished)
            && (url.starts_with("http://") || url.starts_with("https://"))
        {
            self.record_extension_request(window_id, url, "GET", 200, &[]);
        }
        if self
            .windows
            .get(&window_id)
            .and_then(|w| w.app_state.active())
            .is_some_and(|t| t.id == tab_id)
        {
            self.sync_chrome(window_id);
        }
    }

    fn check_skip_ipc(&mut self, window_id: WindowId, kind: ShortcutKind) -> bool {
        self.windows
            .get_mut(&window_id)
            .is_some_and(|bw| bw.shortcut_dedup.should_skip(kind, ShortcutSource::Ipc))
    }

    #[allow(clippy::too_many_lines)]
    fn handle_ipc(
        &mut self,
        window_id: WindowId,
        tab_id: u64,
        body: &str,
        source_url: String,
        target: &EventLoopWindowTarget<UserEvent>,
        control_flow: &mut ControlFlow,
    ) {
        let eff_tab_id = if tab_id == 0 {
            self.windows
                .get(&window_id)
                .and_then(|bw| bw.app_state.active().map(|t| t.id))
                .unwrap_or(0)
        } else {
            tab_id
        };
        match ipc::route_message(body) {
            Ok(ipc::InboundMessage::Navigate(input)) => {
                self.navigate_tab(window_id, eff_tab_id, &input);
            }
            Ok(ipc::InboundMessage::Back) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::Back) {
                    self.step_history(window_id, -1);
                }
            }
            Ok(ipc::InboundMessage::Forward) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::Forward) {
                    self.step_history(window_id, 1);
                }
            }
            Ok(ipc::InboundMessage::Reload) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::Reload) {
                    self.reload_tab(window_id, eff_tab_id);
                }
            }
            Ok(ipc::InboundMessage::StopLoading) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::StopLoading) {
                    self.stop_tab_loading(window_id, eff_tab_id);
                }
            }
            Ok(ipc::InboundMessage::NewTab) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::NewTab) {
                    self.open_tab(window_id);
                }
            }
            Ok(ipc::InboundMessage::ReopenClosedTab) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ReopenClosedTab) {
                    self.reopen_closed_tab(window_id);
                }
            }
            Ok(ipc::InboundMessage::NewWindow) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::NewWindow) {
                    let _ = self.create_window(target, false, None);
                }
            }
            Ok(ipc::InboundMessage::NewPrivateWindow) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::NewPrivateWindow) {
                    let _ = self.create_window(target, true, None);
                }
            }
            Ok(ipc::InboundMessage::RotatePrivateIp) => self.rotate_private_ip(),
            Ok(ipc::InboundMessage::OpenLinkNewWindow(url_str)) => {
                let is_incog = self.windows.get(&window_id).is_some_and(|w| w.incognito);
                let _ = self.create_window(target, is_incog, Some(&url_str));
            }
            Ok(ipc::InboundMessage::SwitchTab(target_id)) => {
                if let Some(bw) = self.windows.get_mut(&window_id) {
                    if bw.app_state.switch_tab_by_id(target_id).is_some() {
                        relayout_window(bw);
                        self.sync_chrome(window_id);
                    }
                }
            }
            Ok(ipc::InboundMessage::CloseTab(target_id)) => {
                let resolved = if target_id == 0 { eff_tab_id } else { target_id };
                if target_id == 0 {
                    if !self.check_skip_ipc(window_id, ShortcutKind::CloseTab) {
                        self.close_tab_by_id(window_id, resolved);
                    }
                } else {
                    self.close_tab_by_id(window_id, resolved);
                }
            }
            Ok(ipc::InboundMessage::NextTab) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::NextTab) {
                    if let Some(bw) = self.windows.get_mut(&window_id) {
                        bw.app_state.next_tab();
                        relayout_window(bw);
                    }
                    self.sync_chrome(window_id);
                }
            }
            Ok(ipc::InboundMessage::PrevTab) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::PrevTab) {
                    if let Some(bw) = self.windows.get_mut(&window_id) {
                        bw.app_state.prev_tab();
                        relayout_window(bw);
                    }
                    self.sync_chrome(window_id);
                }
            }
            Ok(ipc::InboundMessage::JumpTab(idx)) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::JumpTab(idx)) {
                    if let Some(bw) = self.windows.get_mut(&window_id) {
                        if bw.app_state.switch_tab_index(idx) {
                            relayout_window(bw);
                            self.sync_chrome(window_id);
                        }
                    }
                }
            }
            Ok(ipc::InboundMessage::ToggleFullscreen) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ToggleFullscreen) {
                    self.toggle_fullscreen(window_id);
                }
            }
            Ok(ipc::InboundMessage::ZoomIn) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ZoomIn) {
                    self.apply_zoom(window_id, Some(0.1));
                }
            }
            Ok(ipc::InboundMessage::ZoomOut) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ZoomOut) {
                    self.apply_zoom(window_id, Some(-0.1));
                }
            }
            Ok(ipc::InboundMessage::ZoomReset) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ZoomReset) {
                    self.apply_zoom(window_id, None);
                }
            }
            Ok(ipc::InboundMessage::OpenFind) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::FindInPage) {
                    if let Some(bw) = self.windows.get(&window_id) {
                        let _ = bw.chrome_webview.focus();
                        let _ = bw
                            .chrome_webview
                            .evaluate_script(chrome::toggle_find_bar_script());
                    }
                }
            }
            Ok(ipc::InboundMessage::FocusAddressBar) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::FocusAddressBar) {
                    if let Some(bw) = self.windows.get(&window_id) {
                        let _ = bw.chrome_webview.focus();
                        let _ = bw
                            .chrome_webview
                            .evaluate_script(chrome::focus_address_bar_script());
                    }
                }
            }
            Ok(ipc::InboundMessage::FindQuery { query, forward }) => {
                if let Some(active) = self.windows.get(&window_id).and_then(|w| w.app_state.active())
                {
                    platform::find_in_webview(&active.webview, &query, forward, false);
                }
            }
            Ok(ipc::InboundMessage::FindClose) => {
                if let Some(active) = self.windows.get(&window_id).and_then(|w| w.app_state.active())
                {
                    platform::find_in_webview(&active.webview, "", true, true);
                }
            }
            Ok(ipc::InboundMessage::ToggleAdblock) => {
                self.shared.settings.adblock_enabled = !self.shared.settings.adblock_enabled;
                self.shared.settings.save_default();
                self.sync_live_policies();
                self.sync_all_windows_chrome();
            }
            Ok(ipc::InboundMessage::ChromeHeight(h)) => {
                let clamped = h.clamp(chrome::CHROME_HEIGHT_PX, chrome::CHROME_EXPANDED_HEIGHT_PX);
                if let Some(bw) = self.windows.get_mut(&window_id) {
                    if bw.chrome_height != clamped {
                        bw.chrome_height = clamped;
                        relayout_window(bw);
                        if clamped == chrome::CHROME_HEIGHT_PX {
                            if let Some(active) = bw.app_state.active() {
                                let _ = active.webview.focus();
                            }
                        }
                    }
                }
            }
            Ok(ipc::InboundMessage::OpenHistory) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::OpenHistory) {
                    self.open_history_page(window_id);
                }
            }
            Ok(ipc::InboundMessage::ClearHistory) => {
                self.shared.history_store.clear();
                self.sync_all_windows_chrome();
            }
            Ok(ipc::InboundMessage::RemoveHistoryUrl(url_str)) => {
                self.shared.history_store.remove_url(&url_str);
            }
            Ok(ipc::InboundMessage::OpenBookmarks) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::OpenBookmarks) {
                    self.open_bookmarks_page(window_id);
                }
            }
            Ok(ipc::InboundMessage::SearchHistory(query)) => {
                let matches = self.shared.history_store.search(&query);
                let json = serde_json::to_string(&matches).unwrap_or_else(|_| "[]".into());
                if let Some(active) = self.windows.get(&window_id).and_then(|w| w.app_state.active())
                {
                    let js =
                        format!("window.__featherSetHistoryEntries && window.__featherSetHistoryEntries({json});");
                    send_outbound(&active.webview, &ipc::OutboundMessage::EvalInPage(js));
                }
            }
            Ok(ipc::InboundMessage::ToggleBookmark) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ToggleBookmark) {
                    self.toggle_active_bookmark(window_id);
                }
            }
            Ok(ipc::InboundMessage::RemoveBookmark(url_str)) => {
                if self.shared.bookmark_store.remove(&url_str) {
                    self.sync_chrome(window_id);
                }
            }
            Ok(ipc::InboundMessage::OpenDevtools) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::OpenDevtools) {
                    if let Some(active) =
                        self.windows.get(&window_id).and_then(|w| w.app_state.active())
                    {
                        devtools::open_devtools(&active.webview);
                    }
                }
            }
            Ok(ipc::InboundMessage::ContextMenu { x, y }) => {
                if let Some(active) = self.windows.get(&window_id).and_then(|w| w.app_state.active())
                {
                    let js = chrome::show_context_menu_script(
                        x,
                        y,
                        active.can_go_back(),
                        active.can_go_forward(),
                    );
                    send_outbound(&active.webview, &ipc::OutboundMessage::EvalInPage(js));
                }
            }
            Ok(ipc::InboundMessage::ReadClipboardForPaste) => {
                if let Some(text) = platform::read_os_clipboard() {
                    if let Some(active) =
                        self.windows.get(&window_id).and_then(|w| w.app_state.active())
                    {
                        let encoded = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".into());
                        let js = format!(
                            "window.__featherPasteText && window.__featherPasteText({encoded});"
                        );
                        send_outbound(&active.webview, &ipc::OutboundMessage::EvalInPage(js));
                    }
                }
            }
            Ok(ipc::InboundMessage::WriteClipboardText(text)) => {
                platform::write_os_clipboard(&text);
            }
            Ok(ipc::InboundMessage::OpenSettings) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::OpenSettings) {
                    self.open_settings_page(window_id);
                }
            }
            Ok(ipc::InboundMessage::SaveSettings(next_settings)) => {
                self.apply_updated_settings(next_settings);
            }
            Ok(ipc::InboundMessage::ResetSettings) => {
                self.apply_updated_settings(Settings::default());
                if let Some(active) = self.windows.get(&window_id).and_then(|w| w.app_state.active())
                {
                    let json = serde_json::to_string(&self.shared.settings)
                        .unwrap_or_else(|_| "{}".to_string());
                    let js = format!(
                        "window.__featherApplySettingsForm && window.__featherApplySettingsForm({json});"
                    );
                    send_outbound(&active.webview, &ipc::OutboundMessage::EvalInPage(js));
                }
            }
            Ok(ipc::InboundMessage::ClearSiteData) => self.clear_site_data(),
            Ok(ipc::InboundMessage::ClearSitePermissions(origin)) => {
                self.shared.settings.site_permissions.remove(&origin);
                self.shared.settings.save_default();
                self.sync_live_policies();
            }
            Ok(ipc::InboundMessage::ToggleTheme) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::ToggleTheme) {
                    self.toggle_theme();
                }
            }
            Ok(ipc::InboundMessage::SetWallpaper(data)) => {
                Settings::save_custom_wallpaper(&Settings::default_wallpaper_path(), &data);
                self.shared.custom_wallpaper = Some(data);
                self.shared.settings.wallpaper = "custom".to_string();
                self.shared.settings.save_default();
                self.reload_open_newtabs();
                self.sync_all_windows_chrome();
            }
            Ok(ipc::InboundMessage::UpdateHomepage {
                homepage,
                wallpaper,
            }) => {
                let wallpaper_changed = wallpaper
                    .as_ref()
                    .is_some_and(|w| w != &self.shared.settings.wallpaper);
                self.shared.settings.homepage = homepage;
                if let Some(wp) = wallpaper {
                    if !wp.trim().is_empty() {
                        self.shared.settings.wallpaper = wp;
                    }
                }
                self.shared.settings.sanitize();
                self.shared.settings.save_default();
                if wallpaper_changed {
                    self.reload_open_newtabs();
                }
                self.sync_all_windows_chrome();
            }
            Ok(ipc::InboundMessage::OpenDownloads) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::OpenDownloads) {
                    self.open_downloads_page(window_id);
                }
            }
            Ok(ipc::InboundMessage::CancelDownload(id)) => {
                if let Some(dl_url) = self.shared.download_store.cancel(id) {
                    platform::cancel_os_download(&self.shared.active_downloads, &dl_url);
                    self.sync_downloads_to_open_pages();
                }
            }
            Ok(ipc::InboundMessage::RetryDownload(id)) => {
                if let Some(dl_url) = self.shared.download_store.retry_url(id) {
                    self.navigate_tab(window_id, eff_tab_id, &dl_url);
                }
            }
            Ok(ipc::InboundMessage::RemoveDownload(id)) => {
                if self.shared.download_store.remove(id) {
                    self.sync_downloads_to_open_pages();
                }
            }
            Ok(ipc::InboundMessage::ClearDownloads) => {
                self.shared.download_store.clear_finished();
                self.sync_downloads_to_open_pages();
            }
            Ok(ipc::InboundMessage::OpenDownloadsFolder) => {
                let dir = &self.shared.settings.download_dir;
                let _ = std::fs::create_dir_all(dir);
                platform::open_folder_in_os(dir);
            }
            Ok(ipc::InboundMessage::ResolvePermission {
                request_id,
                allow,
                origin,
                kind,
                remember,
            }) => {
                self.resolve_permission(request_id, allow, &origin, &kind, remember);
            }
            Ok(ipc::InboundMessage::OpenExtension) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::OpenExtension) {
                    self.open_extension_page(window_id);
                }
            }
            Ok(ipc::InboundMessage::CloseExtensionPopup) => {}
            Ok(ipc::InboundMessage::ExtRecordRequest {
                url,
                method,
                status,
                headers,
            }) => {
                self.record_extension_request(window_id, &url, &method, status, &headers);
            }
            Ok(ipc::InboundMessage::ExtClearLogs) => self.clear_extension_logs(),
            Ok(ipc::InboundMessage::ExtAnalyze { url }) => {
                if let Some((entry, alerts)) = self.shared.ext_store.analyze_url(&url) {
                    self.push_extension_event(&entry, &alerts);
                }
            }
            Ok(ipc::InboundMessage::ExtExport { filename, content }) => {
                self.export_extension_logs(&filename, &content);
            }
            Ok(ipc::InboundMessage::ExtOpenTab(target_url)) => {
                self.open_tab(window_id);
                if let Some(new_id) = self
                    .windows
                    .get(&window_id)
                    .and_then(|w| w.app_state.active().map(|t| t.id))
                {
                    self.navigate_tab(window_id, new_id, &target_url);
                }
            }
            Ok(ipc::InboundMessage::OpenSourceTab { url, html }) => {
                self.open_source_tab(window_id, &url, &html);
            }
            Ok(ipc::InboundMessage::RushScan) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::RushScan) {
                    self.trigger_rush_scan(window_id);
                }
            }
            Ok(ipc::InboundMessage::RushDetach {
                url,
                source_url,
                title,
                current_time,
                playback_rate,
                volume,
                muted,
                suspend_origin,
            }) => {
                let req = rush::RushDetachRequest {
                    url,
                    source_url,
                    title,
                    current_time,
                    playback_rate,
                    volume,
                    muted,
                    suspend_origin,
                };
                self.launch_rush_detached_player(window_id, eff_tab_id, &req, target);
            }
            Ok(ipc::InboundMessage::RushRestoreTab(fallback_url)) => {
                self.restore_rush_origin_tab(window_id, &fallback_url);
            }
            Ok(ipc::InboundMessage::GoHome) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::GoHome) {
                    let home = self.shared.settings.home_url.clone();
                    self.navigate_tab(window_id, eff_tab_id, &home);
                }
            }
            Ok(ipc::InboundMessage::Quit) => {
                if !self.check_skip_ipc(window_id, ShortcutKind::Quit) {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Ok(ipc::InboundMessage::Log { level, message }) => {
                let page_url = if source_url.is_empty() {
                    self.windows
                        .get(&window_id)
                        .and_then(|bw| bw.app_state.tabs.iter().find(|t| t.id == tab_id))
                        .and_then(|t| t.webview.url().ok())
                        .unwrap_or_else(|| "about:blank".to_string())
                } else {
                    source_url
                };
                tracing::info!(tab_id, level = %level, message = %message, url = %page_url, "console");
            }
            Ok(ipc::InboundMessage::Command { name, args }) => {
                if let Some(t) = self
                    .windows
                    .get_mut(&window_id)
                    .and_then(|bw| bw.app_state.tab_mut_by_id(tab_id))
                {
                    handle_command(&t.webview, &name, &args);
                }
            }
            Err(err) => {
                tracing::warn!(%err, body, "Ignoring malformed IPC message");
            }
        }
    }

    fn reload_open_newtabs(&self) {
        let newtab_html = tab::render_new_tab_html(
            &self.shared.settings,
            self.shared.custom_wallpaper.as_deref(),
        );
        for bw in self.windows.values() {
            for t in &bw.app_state.tabs {
                if t.url.is_empty() {
                    let _ = t.webview.load_html(&newtab_html);
                }
            }
        }
    }

    fn clear_extension_logs(&mut self) {
        self.shared.ext_store.clear();
        for bw in self.windows.values() {
            if let Some(active) = bw.app_state.active() {
                let _ = active
                    .webview
                    .evaluate_script("window.__featherExtClear && window.__featherExtClear();");
            }
            for t in &bw.app_state.tabs {
                if t.url == EXTENSION_URL {
                    let _ = t.webview.evaluate_script(
                        "window.__featherExtClear && window.__featherExtClear();",
                    );
                }
            }
        }
        self.sync_all_windows_chrome();
    }

    fn resolve_permission(
        &mut self,
        request_id: u64,
        allow: bool,
        origin: &str,
        kind_key: &str,
        remember: bool,
    ) {
        if remember && !origin.is_empty() && !kind_key.is_empty() {
            let kind = PermissionKind::from_key(kind_key);
            if kind != PermissionKind::Other {
                let entry = self
                    .shared
                    .settings
                    .site_permissions
                    .entry(origin.to_string())
                    .or_default();
                let policy = if allow {
                    PermissionPolicy::Allow
                } else {
                    PermissionPolicy::Deny
                };
                kind.apply_to(entry, policy);
                self.shared.settings.save_default();
                self.sync_live_policies();
                tracing::info!(origin, kind_key, allow, "Saved per-origin permission override");
            }
        }
        platform::resolve_os_permission(&self.shared.pending_permissions, request_id, allow);
    }

    /// Dispatch custom [`UserEvent`] items queued from `WebKit` / IPC callbacks.
    #[allow(clippy::too_many_lines)]
    pub fn handle_user_event(
        &mut self,
        event: UserEvent,
        target: &EventLoopWindowTarget<UserEvent>,
        control_flow: &mut ControlFlow,
    ) {
        match event {
            UserEvent::PageLoad {
                window_id,
                tab_id,
                kind,
                url,
            } => self.handle_page_load(window_id, tab_id, kind, &url),
            UserEvent::TitleChanged {
                window_id,
                tab_id,
                title,
            } => {
                let is_active = self
                    .windows
                    .get(&window_id)
                    .and_then(|bw| bw.app_state.active())
                    .is_some_and(|t| t.id == tab_id);
                if let Some(t) = self
                    .windows
                    .get_mut(&window_id)
                    .and_then(|bw| bw.app_state.tab_mut_by_id(tab_id))
                {
                    t.set_title(&title);
                }
                if is_active {
                    self.sync_chrome(window_id);
                }
            }
            UserEvent::OpenUrlInNewTab { window_id, url } => {
                self.open_tab(window_id);
                if let Some(new_id) = self
                    .windows
                    .get(&window_id)
                    .and_then(|w| w.app_state.active().map(|t| t.id))
                {
                    self.navigate_tab(window_id, new_id, &url);
                }
            }
            UserEvent::NavigateUrl {
                window_id,
                tab_id,
                url,
            } => self.navigate_tab(window_id, tab_id, &url),
            UserEvent::SetFullscreen {
                window_id,
                fullscreen,
            } => self.set_fullscreen(window_id, fullscreen),
            UserEvent::DownloadStarted {
                url,
                filename,
                path,
            } => {
                tracing::info!(%url, %filename, dest = %path.display(), "DownloadStarted");
                self.shared.download_store.start(&url, &filename, path);
                self.sync_downloads_to_open_pages();
            }
            UserEvent::DownloadProgress {
                url,
                received,
                total,
            } => {
                if self.shared.download_store.update_progress(&url, received, total) {
                    self.sync_downloads_to_open_pages();
                }
            }
            UserEvent::DownloadCompleted {
                url,
                path,
                succeeded,
            } => {
                tracing::info!(%url, succeeded, "DownloadCompleted");
                self.shared
                    .download_store
                    .complete(&url, path.as_deref(), succeeded);
                self.sync_downloads_to_open_pages();
            }
            #[cfg(any(
                target_os = "linux",
                target_os = "dragonfly",
                target_os = "freebsd",
                target_os = "netbsd",
                target_os = "openbsd"
            ))]
            UserEvent::PermissionPrompt(payload) => {
                if let Some(bw) = self.windows.get(&payload.window_id) {
                    let js = chrome::show_permission_prompt_script(&payload.prompt);
                    let _ = bw.chrome_webview.evaluate_script(&js);
                }
            }
            #[cfg(any(
                target_os = "linux",
                target_os = "dragonfly",
                target_os = "freebsd",
                target_os = "netbsd",
                target_os = "openbsd"
            ))]
            UserEvent::WebViewRenderFailure {
                window_id,
                tab_id,
                url,
                reason,
            } => {
                let target_url = if url.is_empty() {
                    self.windows
                        .get(&window_id)
                        .and_then(|bw| bw.app_state.tabs.iter().find(|t| t.id == tab_id))
                        .map(|t| t.url.clone())
                        .unwrap_or_default()
                } else {
                    url
                };
                if let Some(t) = self
                    .windows
                    .get(&window_id)
                    .and_then(|bw| bw.app_state.tabs.iter().find(|t| t.id == tab_id))
                {
                    let html = tab::render_crash_recovery_html(&target_url, &reason);
                    let _ = t.webview.load_html(&html);
                }
                self.sync_chrome(window_id);
            }
            #[cfg(any(
                target_os = "linux",
                target_os = "dragonfly",
                target_os = "freebsd",
                target_os = "netbsd",
                target_os = "openbsd"
            ))]
            UserEvent::UriChanged {
                window_id,
                tab_id,
                uri,
            } => {
                if !uri.is_empty() && uri != "about:blank" && !uri.starts_with("data:") {
                    let is_active = self
                        .windows
                        .get(&window_id)
                        .and_then(|bw| bw.app_state.active())
                        .is_some_and(|t| t.id == tab_id);
                    let mut changed = false;
                    if let Some(t) = self
                        .windows
                        .get_mut(&window_id)
                        .and_then(|bw| bw.app_state.tab_mut_by_id(tab_id))
                    {
                        if t.url != uri {
                            t.url = uri;
                            changed = true;
                        }
                    }
                    if changed && is_active {
                        self.sync_chrome(window_id);
                    }
                }
            }
            UserEvent::IpcMessage {
                window_id,
                tab_id,
                body,
                source_url,
            } => self.handle_ipc(window_id, tab_id, &body, source_url, target, control_flow),
        }
    }

    fn stop_tab_loading(&mut self, window_id: WindowId, tab_id: u64) {
        if let Some(t) = self
            .windows
            .get_mut(&window_id)
            .and_then(|bw| bw.app_state.tab_mut_by_id(tab_id))
        {
            platform::stop_os_loading(&t.webview);
            t.loading = false;
        }
        self.sync_chrome(window_id);
    }

    fn reload_tab(&mut self, window_id: WindowId, tab_id: u64) {
        let special = self
            .windows
            .get(&window_id)
            .and_then(|bw| bw.app_state.tabs.iter().find(|t| t.id == tab_id))
            .map(|t| t.url.clone());
        let Some(url_str) = special else {
            return;
        };
        if url_str.is_empty() {
            let html = tab::render_new_tab_html(
                &self.shared.settings,
                self.shared.custom_wallpaper.as_deref(),
            );
            if let Some(t) = self
                .windows
                .get(&window_id)
                .and_then(|bw| bw.app_state.tabs.iter().find(|t| t.id == tab_id))
            {
                let _ = t.webview.load_html(&html);
            }
        } else if url_str == SETTINGS_URL {
            self.open_settings_page(window_id);
        } else if url_str == DOWNLOADS_URL {
            self.open_downloads_page(window_id);
        } else if url_str == HISTORY_URL {
            self.open_history_page(window_id);
        } else if url_str == BOOKMARKS_URL {
            self.open_bookmarks_page(window_id);
        } else if url_str == EXTENSION_URL {
            self.open_extension_page(window_id);
        } else if let Some(t) = self
            .windows
            .get(&window_id)
            .and_then(|bw| bw.app_state.tabs.iter().find(|t| t.id == tab_id))
        {
            send_outbound(
                &t.webview,
                &ipc::OutboundMessage::EvalInPage("window.location.reload();".to_string()),
            );
        }
    }
}

fn chrome_bounds(window: &Window, chrome_h: u32) -> Rect {
    let size = window
        .inner_size()
        .to_logical::<u32>(window.scale_factor());
    Rect {
        position: LogicalPosition::new(0, 0).into(),
        size: WryLogicalSize::new(size.width.max(1), chrome_h.max(1)).into(),
    }
}

fn tab_bounds(window: &Window, chrome_h: u32, fullscreen: bool) -> Rect {
    let size = window
        .inner_size()
        .to_logical::<u32>(window.scale_factor());
    let top = if fullscreen { 0 } else { chrome_h };
    Rect {
        position: LogicalPosition::new(0, i32::try_from(top).unwrap_or(0)).into(),
        size: WryLogicalSize::new(size.width.max(1), size.height.saturating_sub(top).max(1)).into(),
    }
}

fn relayout_window(bw: &BrowserWindow) {
    let scale = bw.window.scale_factor();
    if bw.fullscreen {
        let _ = bw.chrome_webview.set_visible(false);
    } else {
        platform::set_webview_bounds(
            &bw.container,
            &bw.chrome_webview,
            chrome_bounds(&bw.window, bw.chrome_height),
            scale,
        );
        let _ = bw.chrome_webview.set_visible(true);
    }
    let bounds = tab_bounds(&bw.window, bw.chrome_height, bw.fullscreen);
    for (idx, t) in bw.app_state.tabs.iter().enumerate() {
        let is_active = idx == bw.app_state.active_tab;
        if is_active {
            platform::set_webview_bounds(&bw.container, &t.webview, bounds, scale);
            let _ = t.webview.set_visible(true);
            let _ = t.webview.focus();
        } else {
            let _ = t.webview.set_visible(false);
        }
    }
}

fn build_chrome_webview(
    window: &Window,
    #[allow(unused_variables)] container: &WebViewContainer,
    incognito: bool,
    bounds: Rect,
    shared: &SharedServices,
) -> wry::Result<wry::WebView> {
    let window_id = window.id();
    let proxy_ipc = shared.proxy.clone();
    let html = chrome::render_chrome_shell_html(
        shared.settings.theme,
        &shared.settings.homepage.accent_color,
        incognito,
    );
    let builder = WebViewBuilder::new()
        .with_bounds(bounds)
        .with_devtools(true)
        .with_html(&html)
        .with_ipc_handler(move |request| {
            let source_url = request.uri().to_string();
            let body = request.body().clone();
            let _ = proxy_ipc.send_event(UserEvent::IpcMessage {
                window_id,
                tab_id: 0,
                body,
                source_url,
            });
        });

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    let webview = {
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(container)?
    };

    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    let webview = builder.build_as_child(window)?;

    Ok(webview)
}

#[allow(clippy::too_many_lines)]
fn build_tab_webview(
    window: &Window,
    #[allow(unused_variables)] container: &WebViewContainer,
    incognito: bool,
    tab_id: u64,
    bounds: Rect,
    shared: &mut SharedServices,
    initial_html: &str,
) -> wry::Result<wry::WebView> {
    let window_id = window.id();
    let proxy_ipc = shared.proxy.clone();
    let proxy_load = shared.proxy.clone();
    let proxy_title = shared.proxy.clone();
    let proxy_new_win = shared.proxy.clone();
    let proxy_nav = shared.proxy.clone();
    let adblock_new = Rc::clone(&shared.policies.adblock_enabled);
    let adblock_nav = Rc::clone(&shared.policies.adblock_enabled);
    let https_nav = Rc::clone(&shared.policies.https_only);

    let builder = if incognito {
        WebViewBuilder::new().with_incognito(true)
    } else {
        WebViewBuilder::with_web_context(&mut shared.web_context)
    };

    #[allow(unused_mut)]
    let mut builder = builder
        .with_bounds(bounds)
        .with_devtools(true)
        .with_html(initial_html)
        .with_initialization_script(ipc::bridge_init_script())
        .with_ipc_handler(move |request| {
            let source_url = request.uri().to_string();
            let body = request.body().clone();
            let _ = proxy_ipc.send_event(UserEvent::IpcMessage {
                window_id,
                tab_id,
                body,
                source_url,
            });
        })
        .with_on_page_load_handler(move |event, url| {
            let kind = match event {
                PageLoadEvent::Started => PageLoadKind::Started,
                PageLoadEvent::Finished => PageLoadKind::Finished,
            };
            let _ = proxy_load.send_event(UserEvent::PageLoad {
                window_id,
                tab_id,
                kind,
                url,
            });
        })
        .with_document_title_changed_handler(move |title| {
            let _ = proxy_title.send_event(UserEvent::TitleChanged {
                window_id,
                tab_id,
                title,
            });
        })
        .with_new_window_req_handler(move |url| {
            if *adblock_new.borrow() && adblock::is_ad_or_tracker(&url) {
                tracing::info!(%url, "Blocked ad/tracker popup");
                return false;
            }
            if !url.is_empty() && url != "about:blank" {
                let _ = proxy_new_win.send_event(UserEvent::OpenUrlInNewTab { window_id, url });
            }
            false
        })
        .with_navigation_handler(move |url| {
            if *adblock_nav.borrow() && adblock::is_ad_or_tracker(&url) {
                tracing::info!(%url, "Blocked ad/tracker navigation");
                return false;
            }
            if let Some(upgraded) = adblock::upgrade_https_if_needed(&url, *https_nav.borrow()) {
                tracing::info!(from = %url, to = %upgraded, "Upgrading HTTP to HTTPS");
                let _ = proxy_nav.send_event(UserEvent::NavigateUrl {
                    window_id,
                    tab_id,
                    url: upgraded,
                });
                return false;
            }
            true
        });

    // Apply Private-window Tor / SOCKS5 / HTTP / DoH relay only to incognito tabs.
    if incognito {
        if let Some(proxy_cfg) = shared.private_relay.wry_proxy_config() {
            builder = builder.with_proxy_config(proxy_cfg);
        }
    }

    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let proxy_dl_start = shared.proxy.clone();
        let proxy_dl_done = shared.proxy.clone();
        let dl_dir_ref = Rc::clone(&shared.policies.download_dir);
        builder = builder
            .with_download_started_handler(move |url, suggested_path| {
                let target_dir = dl_dir_ref.borrow().clone();
                let _ = std::fs::create_dir_all(&target_dir);
                let (filename, dest) =
                    downloads::resolve_download_target(&target_dir, &url, suggested_path);
                suggested_path.clone_from(&dest);
                let _ = proxy_dl_start.send_event(UserEvent::DownloadStarted {
                    url,
                    filename,
                    path: dest,
                });
                true
            })
            .with_download_completed_handler(move |url, path, succeeded| {
                let _ = proxy_dl_done.send_event(UserEvent::DownloadCompleted {
                    url,
                    path,
                    succeeded,
                });
            });
    }

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    let webview = {
        use wry::WebViewBuilderExtUnix;
        let wv = builder.build_gtk(container)?;
        let ctx_handles = platform::LinuxHookContext {
            proxy: &shared.proxy,
            policies: &shared.policies,
            pending_permissions: &shared.pending_permissions,
            next_perm_id: &shared.next_perm_id,
            active_downloads: &shared.active_downloads,
            hooked_contexts: &shared.hooked_contexts,
        };
        let disable_webrtc = incognito && shared.settings.private_network.block_webrtc;
        platform::attach_linux_webview_hooks(&wv, window_id, tab_id, disable_webrtc, &ctx_handles);
        wv
    };

    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    let webview = builder.build_as_child(window)?;

    Ok(webview)
}

fn send_outbound(webview: &wry::WebView, msg: &ipc::OutboundMessage) {
    let js = ipc::outbound_to_js(msg);
    if let Err(err) = webview.evaluate_script(&js) {
        tracing::warn!(%err, "Failed to evaluate outbound JS message");
    }
}

fn handle_command(webview: &wry::WebView, name: &str, args: &serde_json::Value) {
    match name {
        "echo" => {
            if let (Some(id), Some(text)) = (
                args.get("id").and_then(serde_json::Value::as_u64),
                args.get("text").and_then(serde_json::Value::as_str),
            ) {
                let encoded = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string());
                let js = format!("window.feather && window.feather.__resolveEcho({id}, {encoded});");
                send_outbound(webview, &ipc::OutboundMessage::EvalInPage(js));
            }
        }
        other => {
            tracing::warn!(command = other, "Unknown JS bridge command");
        }
    }
}

fn digit_key_index(physical_key: KeyCode) -> usize {
    match physical_key {
        KeyCode::Digit1 => 0,
        KeyCode::Digit2 => 1,
        KeyCode::Digit3 => 2,
        KeyCode::Digit4 => 3,
        KeyCode::Digit5 => 4,
        KeyCode::Digit6 => 5,
        KeyCode::Digit7 => 6,
        KeyCode::Digit8 => 7,
        _ => 8,
    }
}
