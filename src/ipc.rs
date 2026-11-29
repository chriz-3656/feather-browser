use crate::settings::{HomepageConfig, Settings};
use serde::de::{self, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Typed messages sent from JavaScript in the `WebView` to the Rust host.
#[derive(Debug, Clone, PartialEq)]
pub enum InboundMessage {
    Navigate(String),
    Back,
    Forward,
    Reload,
    StopLoading,
    NewTab,
    ReopenClosedTab,
    NewWindow,
    NewPrivateWindow,
    RotatePrivateIp,
    OpenLinkNewWindow(String),
    SwitchTab(u64),
    CloseTab(u64),
    NextTab,
    PrevTab,
    JumpTab(usize),
    ToggleFullscreen,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    OpenFind,
    FocusAddressBar,
    FindQuery { query: String, forward: bool },
    FindClose,
    ToggleAdblock,
    ChromeHeight(u32),
    OpenHistory,
    ClearHistory,
    RemoveHistoryUrl(String),
    OpenBookmarks,
    SearchHistory(String),
    ToggleBookmark,
    RemoveBookmark(String),
    OpenDevtools,
    ContextMenu { x: i32, y: i32 },
    ReadClipboardForPaste,
    WriteClipboardText(String),
    OpenSettings,
    SaveSettings(Settings),
    ResetSettings,
    ClearSiteData,
    ClearSitePermissions(String),
    ToggleTheme,
    SetWallpaper(String),
    UpdateHomepage {
        homepage: HomepageConfig,
        wallpaper: Option<String>,
    },
    OpenDownloads,
    CancelDownload(u64),
    RetryDownload(u64),
    RemoveDownload(u64),
    ClearDownloads,
    OpenDownloadsFolder,
    ResolvePermission {
        request_id: u64,
        allow: bool,
        origin: String,
        kind: String,
        remember: bool,
    },
    OpenExtension,
    CloseExtensionPopup,
    ExtRecordRequest {
        url: String,
        method: String,
        status: u16,
        headers: Vec<(String, String)>,
    },
    ExtClearLogs,
    ExtAnalyze { url: String },
    ExtExport { filename: String, content: String },
    ExtOpenTab(String),
    OpenSourceTab { url: String, html: String },
    RushScan,
    RushDetach {
        url: String,
        source_url: String,
        title: String,
        current_time: f64,
        playback_rate: f64,
        volume: f64,
        muted: bool,
        suspend_origin: bool,
    },
    RushRestoreTab(String),
    GoHome,
    Quit,
    Log { level: String, message: String },
    Command { name: String, args: serde_json::Value },
}

/// Typed messages sent from the Rust host to JavaScript in the `WebView`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutboundMessage {
    SetAddressBar(String),
    SetBackEnabled(bool),
    SetForwardEnabled(bool),
    EvalInPage(String),
}

fn serialize_type_only<S: Serializer>(serializer: S, tag: &str) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(1))?;
    map.serialize_entry("type", tag)?;
    map.end()
}

fn serialize_type_with<S: Serializer, V: Serialize>(
    serializer: S,
    tag: &str,
    field: &str,
    value: &V,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(2))?;
    map.serialize_entry("type", tag)?;
    map.serialize_entry(field, value)?;
    map.end()
}

impl Serialize for InboundMessage {
    #[allow(clippy::too_many_lines)]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Navigate(url) => serialize_type_with(serializer, "Navigate", "url", url),
            Self::Back => serialize_type_only(serializer, "Back"),
            Self::Forward => serialize_type_only(serializer, "Forward"),
            Self::Reload => serialize_type_only(serializer, "Reload"),
            Self::StopLoading => serialize_type_only(serializer, "StopLoading"),
            Self::NewTab => serialize_type_only(serializer, "NewTab"),
            Self::ReopenClosedTab => serialize_type_only(serializer, "ReopenClosedTab"),
            Self::NewWindow => serialize_type_only(serializer, "NewWindow"),
            Self::NewPrivateWindow => serialize_type_only(serializer, "NewPrivateWindow"),
            Self::RotatePrivateIp => serialize_type_only(serializer, "RotatePrivateIp"),
            Self::OpenLinkNewWindow(u) => {
                serialize_type_with(serializer, "OpenLinkNewWindow", "url", u)
            }
            Self::SwitchTab(id) => serialize_type_with(serializer, "SwitchTab", "id", id),
            Self::CloseTab(id) => serialize_type_with(serializer, "CloseTab", "id", id),
            Self::NextTab => serialize_type_only(serializer, "NextTab"),
            Self::PrevTab => serialize_type_only(serializer, "PrevTab"),
            Self::JumpTab(index) => serialize_type_with(serializer, "JumpTab", "index", index),
            Self::ToggleFullscreen => serialize_type_only(serializer, "ToggleFullscreen"),
            Self::ZoomIn => serialize_type_only(serializer, "ZoomIn"),
            Self::ZoomOut => serialize_type_only(serializer, "ZoomOut"),
            Self::ZoomReset => serialize_type_only(serializer, "ZoomReset"),
            Self::OpenFind => serialize_type_only(serializer, "OpenFind"),
            Self::FocusAddressBar => serialize_type_only(serializer, "FocusAddressBar"),
            Self::FindQuery { query, forward } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("type", "FindQuery")?;
                map.serialize_entry("query", query)?;
                map.serialize_entry("forward", forward)?;
                map.end()
            }
            Self::FindClose => serialize_type_only(serializer, "FindClose"),
            Self::ToggleAdblock => serialize_type_only(serializer, "ToggleAdblock"),
            Self::ChromeHeight(h) => serialize_type_with(serializer, "ChromeHeight", "height", h),
            Self::OpenHistory => serialize_type_only(serializer, "OpenHistory"),
            Self::ClearHistory => serialize_type_only(serializer, "ClearHistory"),
            Self::RemoveHistoryUrl(u) => {
                serialize_type_with(serializer, "RemoveHistoryUrl", "url", u)
            }
            Self::OpenBookmarks => serialize_type_only(serializer, "OpenBookmarks"),
            Self::SearchHistory(q) => serialize_type_with(serializer, "SearchHistory", "query", q),
            Self::ToggleBookmark => serialize_type_only(serializer, "ToggleBookmark"),
            Self::RemoveBookmark(u) => serialize_type_with(serializer, "RemoveBookmark", "url", u),
            Self::OpenDevtools => serialize_type_only(serializer, "OpenDevtools"),
            Self::ContextMenu { x, y } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("type", "ContextMenu")?;
                map.serialize_entry("x", x)?;
                map.serialize_entry("y", y)?;
                map.end()
            }
            Self::ReadClipboardForPaste => serialize_type_only(serializer, "ReadClipboardForPaste"),
            Self::WriteClipboardText(t) => {
                serialize_type_with(serializer, "WriteClipboardText", "text", t)
            }
            Self::OpenSettings => serialize_type_only(serializer, "OpenSettings"),
            Self::SaveSettings(s) => serialize_type_with(serializer, "SaveSettings", "settings", s),
            Self::ResetSettings => serialize_type_only(serializer, "ResetSettings"),
            Self::ClearSiteData => serialize_type_only(serializer, "ClearSiteData"),
            Self::ClearSitePermissions(o) => {
                serialize_type_with(serializer, "ClearSitePermissions", "url", o)
            }
            Self::ToggleTheme => serialize_type_only(serializer, "ToggleTheme"),
            Self::SetWallpaper(d) => serialize_type_with(serializer, "SetWallpaper", "data", d),
            Self::UpdateHomepage {
                homepage,
                wallpaper,
            } => {
                let len = if wallpaper.is_some() { 3 } else { 2 };
                let mut map = serializer.serialize_map(Some(len))?;
                map.serialize_entry("type", "UpdateHomepage")?;
                map.serialize_entry("homepage", homepage)?;
                if let Some(wp) = wallpaper {
                    map.serialize_entry("wallpaper", wp)?;
                }
                map.end()
            }
            Self::OpenDownloads => serialize_type_only(serializer, "OpenDownloads"),
            Self::CancelDownload(id) => {
                serialize_type_with(serializer, "CancelDownload", "id", id)
            }
            Self::RetryDownload(id) => serialize_type_with(serializer, "RetryDownload", "id", id),
            Self::RemoveDownload(id) => serialize_type_with(serializer, "RemoveDownload", "id", id),
            Self::ClearDownloads => serialize_type_only(serializer, "ClearDownloads"),
            Self::OpenDownloadsFolder => serialize_type_only(serializer, "OpenDownloadsFolder"),
            Self::ResolvePermission {
                request_id,
                allow,
                origin,
                kind,
                remember,
            } => {
                let mut map = serializer.serialize_map(Some(6))?;
                map.serialize_entry("type", "ResolvePermission")?;
                map.serialize_entry("request_id", request_id)?;
                map.serialize_entry("allow", allow)?;
                map.serialize_entry("origin", origin)?;
                map.serialize_entry("kind", kind)?;
                map.serialize_entry("remember", remember)?;
                map.end()
            }
            Self::OpenExtension => serialize_type_only(serializer, "OpenExtension"),
            Self::CloseExtensionPopup => serialize_type_only(serializer, "CloseExtensionPopup"),
            Self::ExtRecordRequest {
                url,
                method,
                status,
                headers,
            } => {
                let mut map = serializer.serialize_map(Some(5))?;
                map.serialize_entry("type", "ExtRecordRequest")?;
                map.serialize_entry("url", url)?;
                map.serialize_entry("method", method)?;
                map.serialize_entry("status", status)?;
                map.serialize_entry("headers", headers)?;
                map.end()
            }
            Self::ExtClearLogs => serialize_type_only(serializer, "ExtClearLogs"),
            Self::ExtAnalyze { url } => serialize_type_with(serializer, "ExtAnalyze", "url", url),
            Self::ExtExport { filename, content } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("type", "ExtExport")?;
                map.serialize_entry("filename", filename)?;
                map.serialize_entry("content", content)?;
                map.end()
            }
            Self::ExtOpenTab(url) => serialize_type_with(serializer, "ExtOpenTab", "url", url),
            Self::OpenSourceTab { url, html } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("type", "OpenSourceTab")?;
                map.serialize_entry("url", url)?;
                map.serialize_entry("html", html)?;
                map.end()
            }
            Self::RushScan => serialize_type_only(serializer, "RushScan"),
            Self::RushDetach {
                url,
                source_url,
                title,
                current_time,
                playback_rate,
                volume,
                muted,
                suspend_origin,
            } => {
                let mut map = serializer.serialize_map(Some(9))?;
                map.serialize_entry("type", "RushDetach")?;
                map.serialize_entry("url", url)?;
                map.serialize_entry("source_url", source_url)?;
                map.serialize_entry("title", title)?;
                map.serialize_entry("current_time", current_time)?;
                map.serialize_entry("playback_rate", playback_rate)?;
                map.serialize_entry("volume", volume)?;
                map.serialize_entry("muted", muted)?;
                map.serialize_entry("suspend_origin", suspend_origin)?;
                map.end()
            }
            Self::RushRestoreTab(url) => {
                serialize_type_with(serializer, "RushRestoreTab", "url", url)
            }
            Self::GoHome => serialize_type_only(serializer, "GoHome"),
            Self::Quit => serialize_type_only(serializer, "Quit"),
            Self::Log { level, message } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("type", "Log")?;
                map.serialize_entry("level", level)?;
                map.serialize_entry("message", message)?;
                map.end()
            }
            Self::Command { name, args } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("type", "Command")?;
                map.serialize_entry("name", name)?;
                map.serialize_entry("args", args)?;
                map.end()
            }
        }
    }
}

#[derive(Default)]
struct InboundFields {
    msg_type: Option<String>,
    url: Option<String>,
    query: Option<String>,
    forward: Option<bool>,
    height: Option<u32>,
    data: Option<String>,
    id: Option<u64>,
    request_id: Option<u64>,
    allow: Option<bool>,
    origin: Option<String>,
    kind: Option<String>,
    remember: Option<bool>,
    text: Option<String>,
    method: Option<String>,
    status: Option<u16>,
    headers: Option<Vec<(String, String)>>,
    filename: Option<String>,
    content: Option<String>,
    html: Option<String>,
    source_url: Option<String>,
    title: Option<String>,
    current_time: Option<f64>,
    playback_rate: Option<f64>,
    volume: Option<f64>,
    muted: Option<bool>,
    suspend_origin: Option<bool>,
    index: Option<usize>,
    x: Option<i32>,
    y: Option<i32>,
    settings: Option<Settings>,
    homepage: Option<HomepageConfig>,
    wallpaper: Option<String>,
    level: Option<String>,
    message: Option<String>,
    name: Option<String>,
    args: Option<serde_json::Value>,
}

#[allow(clippy::too_many_lines)]
fn build_inbound_from_fields<E: de::Error>(f: InboundFields) -> Result<InboundMessage, E> {
    let kind = f.msg_type.ok_or_else(|| de::Error::missing_field("type"))?;
    match kind.as_str() {
        "Navigate" | "navigate" => {
            Ok(InboundMessage::Navigate(f.url.ok_or_else(|| de::Error::missing_field("url"))?))
        }
        "Back" | "back" => Ok(InboundMessage::Back),
        "Forward" | "forward" => Ok(InboundMessage::Forward),
        "Reload" | "reload" => Ok(InboundMessage::Reload),
        "StopLoading" | "stop_loading" => Ok(InboundMessage::StopLoading),
        "NewTab" | "new_tab" => Ok(InboundMessage::NewTab),
        "ReopenClosedTab" | "reopen_closed_tab" => Ok(InboundMessage::ReopenClosedTab),
        "NewWindow" | "new_window" => Ok(InboundMessage::NewWindow),
        "NewPrivateWindow" | "new_private_window" => Ok(InboundMessage::NewPrivateWindow),
        "RotatePrivateIp" | "rotate_private_ip" => Ok(InboundMessage::RotatePrivateIp),
        "OpenLinkNewWindow" | "open_link_new_window" => Ok(InboundMessage::OpenLinkNewWindow(
            f.url.ok_or_else(|| de::Error::missing_field("url"))?,
        )),
        "SwitchTab" | "switch_tab" => {
            Ok(InboundMessage::SwitchTab(f.id.ok_or_else(|| de::Error::missing_field("id"))?))
        }
        "CloseTab" | "close_tab" => {
            Ok(InboundMessage::CloseTab(f.id.ok_or_else(|| de::Error::missing_field("id"))?))
        }
        "NextTab" | "next_tab" => Ok(InboundMessage::NextTab),
        "PrevTab" | "prev_tab" => Ok(InboundMessage::PrevTab),
        "JumpTab" | "jump_tab" => {
            Ok(InboundMessage::JumpTab(f.index.ok_or_else(|| de::Error::missing_field("index"))?))
        }
        "ToggleFullscreen" | "toggle_fullscreen" => Ok(InboundMessage::ToggleFullscreen),
        "ZoomIn" | "zoom_in" => Ok(InboundMessage::ZoomIn),
        "ZoomOut" | "zoom_out" => Ok(InboundMessage::ZoomOut),
        "ZoomReset" | "zoom_reset" => Ok(InboundMessage::ZoomReset),
        "OpenFind" | "open_find" => Ok(InboundMessage::OpenFind),
        "FocusAddressBar" | "focus_address_bar" => Ok(InboundMessage::FocusAddressBar),
        "FindQuery" | "find_query" => Ok(InboundMessage::FindQuery {
            query: f.query.unwrap_or_default(),
            forward: f.forward.unwrap_or(true),
        }),
        "FindClose" | "find_close" => Ok(InboundMessage::FindClose),
        "ToggleAdblock" | "toggle_adblock" => Ok(InboundMessage::ToggleAdblock),
        "ChromeHeight" | "chrome_height" => Ok(InboundMessage::ChromeHeight(
            f.height.ok_or_else(|| de::Error::missing_field("height"))?,
        )),
        "OpenHistory" | "open_history" => Ok(InboundMessage::OpenHistory),
        "ClearHistory" | "clear_history" => Ok(InboundMessage::ClearHistory),
        "RemoveHistoryUrl" | "remove_history_url" => Ok(InboundMessage::RemoveHistoryUrl(
            f.url.ok_or_else(|| de::Error::missing_field("url"))?,
        )),
        "OpenBookmarks" | "open_bookmarks" => Ok(InboundMessage::OpenBookmarks),
        "SearchHistory" | "search_history" => {
            Ok(InboundMessage::SearchHistory(f.query.unwrap_or_default()))
        }
        "ToggleBookmark" | "toggle_bookmark" => Ok(InboundMessage::ToggleBookmark),
        "RemoveBookmark" | "remove_bookmark" => Ok(InboundMessage::RemoveBookmark(
            f.url.ok_or_else(|| de::Error::missing_field("url"))?,
        )),
        "OpenDevtools" | "open_devtools" => Ok(InboundMessage::OpenDevtools),
        "ContextMenu" | "context_menu" => Ok(InboundMessage::ContextMenu {
            x: f.x.unwrap_or(0),
            y: f.y.unwrap_or(0),
        }),
        "ReadClipboardForPaste" | "read_clipboard_for_paste" => {
            Ok(InboundMessage::ReadClipboardForPaste)
        }
        "WriteClipboardText" | "write_clipboard_text" => Ok(InboundMessage::WriteClipboardText(
            f.text.unwrap_or_default(),
        )),
        "OpenSettings" | "open_settings" => Ok(InboundMessage::OpenSettings),
        "SaveSettings" | "save_settings" => Ok(InboundMessage::SaveSettings(
            f.settings
                .ok_or_else(|| de::Error::missing_field("settings"))?,
        )),
        "ResetSettings" | "reset_settings" => Ok(InboundMessage::ResetSettings),
        "ClearSiteData" | "clear_site_data" => Ok(InboundMessage::ClearSiteData),
        "ClearSitePermissions" | "clear_site_permissions" => {
            Ok(InboundMessage::ClearSitePermissions(
                f.url.unwrap_or_default(),
            ))
        }
        "ToggleTheme" | "toggle_theme" => Ok(InboundMessage::ToggleTheme),
        "SetWallpaper" | "set_wallpaper" => Ok(InboundMessage::SetWallpaper(
            f.data.ok_or_else(|| de::Error::missing_field("data"))?,
        )),
        "UpdateHomepage" | "update_homepage" => Ok(InboundMessage::UpdateHomepage {
            homepage: f
                .homepage
                .ok_or_else(|| de::Error::missing_field("homepage"))?,
            wallpaper: f.wallpaper,
        }),
        "OpenDownloads" | "open_downloads" => Ok(InboundMessage::OpenDownloads),
        "CancelDownload" | "cancel_download" => Ok(InboundMessage::CancelDownload(
            f.id.ok_or_else(|| de::Error::missing_field("id"))?,
        )),
        "RetryDownload" | "retry_download" => Ok(InboundMessage::RetryDownload(
            f.id.ok_or_else(|| de::Error::missing_field("id"))?,
        )),
        "RemoveDownload" | "remove_download" => Ok(InboundMessage::RemoveDownload(
            f.id.ok_or_else(|| de::Error::missing_field("id"))?,
        )),
        "ClearDownloads" | "clear_downloads" => Ok(InboundMessage::ClearDownloads),
        "OpenDownloadsFolder" | "open_downloads_folder" => Ok(InboundMessage::OpenDownloadsFolder),
        "ResolvePermission" | "resolve_permission" => Ok(InboundMessage::ResolvePermission {
            request_id: f
                .request_id
                .ok_or_else(|| de::Error::missing_field("request_id"))?,
            allow: f.allow.unwrap_or(false),
            origin: f.origin.unwrap_or_default(),
            kind: f.kind.unwrap_or_default(),
            remember: f.remember.unwrap_or(false),
        }),
        "OpenExtension" | "open_extension" => Ok(InboundMessage::OpenExtension),
        "CloseExtensionPopup" | "close_extension_popup" => {
            Ok(InboundMessage::CloseExtensionPopup)
        }
        "ExtRecordRequest" | "ext_record_request" => Ok(InboundMessage::ExtRecordRequest {
            url: f.url.ok_or_else(|| de::Error::missing_field("url"))?,
            method: f.method.unwrap_or_else(|| "GET".to_string()),
            status: f.status.unwrap_or(0),
            headers: f.headers.unwrap_or_default(),
        }),
        "ExtClearLogs" | "ext_clear_logs" => Ok(InboundMessage::ExtClearLogs),
        "ExtAnalyze" | "ext_analyze" => Ok(InboundMessage::ExtAnalyze {
            url: f.url.ok_or_else(|| de::Error::missing_field("url"))?,
        }),
        "ExtExport" | "ext_export" => Ok(InboundMessage::ExtExport {
            filename: f
                .filename
                .unwrap_or_else(|| "webpattern-hunter-export.json".to_string()),
            content: f.content.unwrap_or_default(),
        }),
        "ExtOpenTab" | "ext_open_tab" => Ok(InboundMessage::ExtOpenTab(
            f.url.ok_or_else(|| de::Error::missing_field("url"))?,
        )),
        "OpenSourceTab" | "open_source_tab" => Ok(InboundMessage::OpenSourceTab {
            url: f.url.unwrap_or_default(),
            html: f.html.unwrap_or_default(),
        }),
        "RushScan" | "rush_scan" => Ok(InboundMessage::RushScan),
        "RushDetach" | "rush_detach" => Ok(InboundMessage::RushDetach {
            url: f.url.ok_or_else(|| de::Error::missing_field("url"))?,
            source_url: f.source_url.unwrap_or_default(),
            title: f.title.unwrap_or_default(),
            current_time: f.current_time.unwrap_or(0.0),
            playback_rate: f.playback_rate.unwrap_or(1.0),
            volume: f.volume.unwrap_or(1.0),
            muted: f.muted.unwrap_or(false),
            suspend_origin: f.suspend_origin.unwrap_or(true),
        }),
        "RushRestoreTab" | "rush_restore_tab" => {
            Ok(InboundMessage::RushRestoreTab(f.url.unwrap_or_default()))
        }
        "GoHome" | "go_home" => Ok(InboundMessage::GoHome),
        "Quit" | "quit" => Ok(InboundMessage::Quit),
        "Log" | "log" => Ok(InboundMessage::Log {
            level: f.level.ok_or_else(|| de::Error::missing_field("level"))?,
            message: f
                .message
                .ok_or_else(|| de::Error::missing_field("message"))?,
        }),
        "Command" | "command" => Ok(InboundMessage::Command {
            name: f.name.ok_or_else(|| de::Error::missing_field("name"))?,
            args: f.args.unwrap_or(serde_json::Value::Null),
        }),
        other => Err(de::Error::unknown_variant(other, KNOWN_INBOUND_VARIANTS)),
    }
}

const KNOWN_INBOUND_VARIANTS: &[&str] = &[
    "Navigate",
    "Back",
    "Forward",
    "Reload",
    "StopLoading",
    "NewTab",
    "ReopenClosedTab",
    "NewWindow",
    "NewPrivateWindow",
    "RotatePrivateIp",
    "OpenLinkNewWindow",
    "SwitchTab",
    "CloseTab",
    "NextTab",
    "PrevTab",
    "JumpTab",
    "ToggleFullscreen",
    "ZoomIn",
    "ZoomOut",
    "ZoomReset",
    "OpenFind",
    "FocusAddressBar",
    "FindQuery",
    "FindClose",
    "ToggleAdblock",
    "ChromeHeight",
    "OpenHistory",
    "ClearHistory",
    "RemoveHistoryUrl",
    "OpenBookmarks",
    "SearchHistory",
    "ToggleBookmark",
    "RemoveBookmark",
    "OpenDevtools",
    "ContextMenu",
    "ReadClipboardForPaste",
    "WriteClipboardText",
    "OpenSettings",
    "SaveSettings",
    "ResetSettings",
    "ClearSiteData",
    "ClearSitePermissions",
    "ToggleTheme",
    "SetWallpaper",
    "UpdateHomepage",
    "OpenDownloads",
    "CancelDownload",
    "RetryDownload",
    "RemoveDownload",
    "ClearDownloads",
    "OpenDownloadsFolder",
    "ResolvePermission",
    "OpenExtension",
    "CloseExtensionPopup",
    "ExtRecordRequest",
    "ExtClearLogs",
    "ExtAnalyze",
    "ExtExport",
    "ExtOpenTab",
    "OpenSourceTab",
    "RushScan",
    "RushDetach",
    "RushRestoreTab",
    "GoHome",
    "Quit",
    "Log",
    "Command",
];

impl<'de> Deserialize<'de> for InboundMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct InboundVisitor;

        impl<'de> Visitor<'de> for InboundVisitor {
            type Value = InboundMessage;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object with a 'type' (or 'action') field")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<InboundMessage, M::Error> {
                let mut fields = InboundFields::default();
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "type" | "action" => {
                            if fields.msg_type.is_some() {
                                return Err(de::Error::duplicate_field("type"));
                            }
                            fields.msg_type = Some(map.next_value()?);
                        }
                        "url" => fields.url = Some(map.next_value()?),
                        "query" => fields.query = Some(map.next_value()?),
                        "forward" => fields.forward = Some(map.next_value()?),
                        "height" => fields.height = Some(map.next_value()?),
                        "data" => fields.data = Some(map.next_value()?),
                        "id" => fields.id = Some(map.next_value()?),
                        "request_id" => fields.request_id = Some(map.next_value()?),
                        "allow" => fields.allow = Some(map.next_value()?),
                        "origin" => fields.origin = Some(map.next_value()?),
                        "kind" => fields.kind = Some(map.next_value()?),
                        "remember" => fields.remember = Some(map.next_value()?),
                        "text" => fields.text = Some(map.next_value()?),
                        "method" => fields.method = Some(map.next_value()?),
                        "status" => fields.status = Some(map.next_value()?),
                        "headers" => fields.headers = Some(map.next_value()?),
                        "filename" => fields.filename = Some(map.next_value()?),
                        "content" => fields.content = Some(map.next_value()?),
                        "html" => fields.html = Some(map.next_value()?),
                        "source_url" => fields.source_url = Some(map.next_value()?),
                        "title" => fields.title = Some(map.next_value()?),
                        "current_time" => fields.current_time = Some(map.next_value()?),
                        "playback_rate" => fields.playback_rate = Some(map.next_value()?),
                        "volume" => fields.volume = Some(map.next_value()?),
                        "muted" => fields.muted = Some(map.next_value()?),
                        "suspend_origin" => fields.suspend_origin = Some(map.next_value()?),
                        "index" => fields.index = Some(map.next_value()?),
                        "x" => fields.x = Some(map.next_value()?),
                        "y" => fields.y = Some(map.next_value()?),
                        "settings" => fields.settings = Some(map.next_value()?),
                        "homepage" => fields.homepage = Some(map.next_value()?),
                        "wallpaper" => fields.wallpaper = map.next_value::<Option<String>>()?,
                        "level" => fields.level = Some(map.next_value()?),
                        "message" => fields.message = Some(map.next_value()?),
                        "name" => fields.name = Some(map.next_value()?),
                        "args" => fields.args = Some(map.next_value()?),
                        _ => {
                            let _: serde_json::Value = map.next_value()?;
                        }
                    }
                }
                build_inbound_from_fields(fields)
            }
        }

        deserializer.deserialize_map(InboundVisitor)
    }
}

impl Serialize for OutboundMessage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SetAddressBar(url) => {
                serialize_type_with(serializer, "SetAddressBar", "value", url)
            }
            Self::SetBackEnabled(enabled) => {
                serialize_type_with(serializer, "SetBackEnabled", "value", enabled)
            }
            Self::SetForwardEnabled(enabled) => {
                serialize_type_with(serializer, "SetForwardEnabled", "value", enabled)
            }
            Self::EvalInPage(js) => serialize_type_with(serializer, "EvalInPage", "value", js),
        }
    }
}

impl<'de> Deserialize<'de> for OutboundMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OutboundVisitor;

        impl<'de> Visitor<'de> for OutboundVisitor {
            type Value = OutboundMessage;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object with 'type' and 'value' fields")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<OutboundMessage, M::Error> {
                let mut msg_type: Option<String> = None;
                let mut value: Option<serde_json::Value> = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "type" => msg_type = Some(map.next_value()?),
                        "value" => value = Some(map.next_value()?),
                        _ => {
                            let _: serde_json::Value = map.next_value()?;
                        }
                    }
                }

                let kind = msg_type.ok_or_else(|| de::Error::missing_field("type"))?;
                let val = value.ok_or_else(|| de::Error::missing_field("value"))?;
                match kind.as_str() {
                    "SetAddressBar" => serde_json::from_value::<String>(val)
                        .map(OutboundMessage::SetAddressBar)
                        .map_err(de::Error::custom),
                    "SetBackEnabled" => serde_json::from_value::<bool>(val)
                        .map(OutboundMessage::SetBackEnabled)
                        .map_err(de::Error::custom),
                    "SetForwardEnabled" => serde_json::from_value::<bool>(val)
                        .map(OutboundMessage::SetForwardEnabled)
                        .map_err(de::Error::custom),
                    "EvalInPage" => serde_json::from_value::<String>(val)
                        .map(OutboundMessage::EvalInPage)
                        .map_err(de::Error::custom),
                    other => Err(de::Error::unknown_variant(
                        other,
                        &[
                            "SetAddressBar",
                            "SetBackEnabled",
                            "SetForwardEnabled",
                            "EvalInPage",
                        ],
                    )),
                }
            }
        }

        deserializer.deserialize_map(OutboundVisitor)
    }
}

/// Route an incoming IPC JSON payload string into a typed [`InboundMessage`].
///
/// # Errors
///
/// Returns a [`serde_json::Error`] if `raw` is not valid JSON or does not match an [`InboundMessage`] variant.
pub fn route_message(raw: &str) -> Result<InboundMessage, serde_json::Error> {
    serde_json::from_str(raw)
}

/// Convert an [`OutboundMessage`] into executable JavaScript for the `WebView`.
#[must_use]
pub fn outbound_to_js(msg: &OutboundMessage) -> String {
    match msg {
        OutboundMessage::SetAddressBar(url) => {
            let url_json = serde_json::to_string(url).unwrap_or_else(|_| "\"\"".to_string());
            format!("window.__featherSetAddressBar && window.__featherSetAddressBar({url_json});")
        }
        OutboundMessage::SetBackEnabled(enabled) => {
            format!("window.__featherSetBackEnabled && window.__featherSetBackEnabled({enabled});")
        }
        OutboundMessage::SetForwardEnabled(enabled) => {
            format!(
                "window.__featherSetForwardEnabled && window.__featherSetForwardEnabled({enabled});"
            )
        }
        OutboundMessage::EvalInPage(js) => js.clone(),
    }
}

/// Initialization script injected into every frame for console forwarding, permission policy, and `window.feather`.
#[must_use]
pub fn bridge_init_script() -> &'static str {
    BRIDGE_INIT_SCRIPT
}

const BRIDGE_INIT_SCRIPT: &str = r##"(function() {
  if (window.__featherBridgeInstalled) {
    return;
  }
  window.__featherBridgeInstalled = true;

  var isTop = false;
  try { isTop = (window === window.top); } catch (_) { isTop = false; }

  function sendIpc(payload) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  // Never invoke getters, custom toString(), or JSON.stringify on arbitrary objects inside console
  // forwarding—anti-devtools traps pass getter/RegExp probes to console.log expecting no evaluation.
  function formatArg(arg) {
    if (arg === null) return "null";
    var t = typeof arg;
    if (t === "string") return arg.length > 512 ? arg.slice(0, 512) + "…" : arg;
    if (t === "number" || t === "boolean" || t === "undefined" || t === "bigint" || t === "symbol") {
      return String(arg);
    }
    if (arg instanceof Error) {
      var msg = typeof arg.message === "string" ? arg.message : "Error";
      return msg.length > 512 ? msg.slice(0, 512) + "…" : msg;
    }
    try {
      return Object.prototype.toString.call(arg);
    } catch (_) {
      return "[Object]";
    }
  }

  if (isTop) {
    ["log", "warn", "error"].forEach(function(level) {
      const original = console[level] ? console[level].bind(console) : function() {};
      console[level] = function() {
        const args = Array.prototype.slice.call(arguments);
        if (args.length > 0) {
          var message = args.slice(0, 6).map(formatArg).join(" ");
          if (message.length > 600) message = message.slice(0, 600) + "…";
          sendIpc({ type: "Log", level: level, message: message });
        }
        return original.apply(console, args);
      };
    });
  }

  window.__featherPermissions = window.__featherPermissions || {
    camera: "ask",
    microphone: "ask",
    geolocation: "ask",
    notifications: "ask"
  };

  window.__featherBlockWebRtc = !!window.__featherBlockWebRtc;

  window.__featherApplyWebRtcPolicy = function(blockRtc) {
    window.__featherBlockWebRtc = !!blockRtc;
    if (!window.__featherBlockWebRtc) return;
    ["RTCPeerConnection", "webkitRTCPeerConnection", "mozRTCPeerConnection"].forEach(function(ctor) {
      if (typeof window[ctor] === "function" && !window[ctor].__featherGuarded) {
        var blocked = function() {
          if (window.__featherBlockWebRtc) {
            throw new DOMException("WebRTC disabled in Private Window to prevent IP leaks", "NotAllowedError");
          }
          return null;
        };
        blocked.__featherGuarded = true;
        try { window[ctor] = blocked; } catch (_) {}
      }
    });
  };
  window.__featherApplyWebRtcPolicy(window.__featherBlockWebRtc);

  if (navigator.mediaDevices && typeof navigator.mediaDevices.getUserMedia === "function") {
    const origGetUserMedia = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
    navigator.mediaDevices.getUserMedia = function(constraints) {
      const p = window.__featherPermissions || {};
      const c = constraints || {};
      if (c.video && p.camera === "deny") {
        return Promise.reject(new DOMException("Camera permission disabled in Feather settings", "NotAllowedError"));
      }
      if (c.audio && p.microphone === "deny") {
        return Promise.reject(new DOMException("Microphone permission disabled in Feather settings", "NotAllowedError"));
      }
      return origGetUserMedia(constraints);
    };
  }

  if (navigator.geolocation) {
    const origGetCurrent = navigator.geolocation.getCurrentPosition.bind(navigator.geolocation);
    const origWatch = navigator.geolocation.watchPosition.bind(navigator.geolocation);
    navigator.geolocation.getCurrentPosition = function(ok, err, opts) {
      if ((window.__featherPermissions || {}).geolocation === "deny") {
        if (typeof err === "function") err({ code: 1, message: "Geolocation disabled in Feather settings" });
        return;
      }
      return origGetCurrent(ok, err, opts);
    };
    navigator.geolocation.watchPosition = function(ok, err, opts) {
      if ((window.__featherPermissions || {}).geolocation === "deny") {
        if (typeof err === "function") err({ code: 1, message: "Geolocation disabled in Feather settings" });
        return 0;
      }
      return origWatch(ok, err, opts);
    };
  }

  if (typeof window.Notification === "function" && typeof window.Notification.requestPermission === "function") {
    const origNotifReq = window.Notification.requestPermission.bind(window.Notification);
    window.Notification.requestPermission = function(cb) {
      if ((window.__featherPermissions || {}).notifications === "deny") {
        if (typeof cb === "function") cb("denied");
        return Promise.resolve("denied");
      }
      return origNotifReq(cb);
    };
  }

  const pendingEchoes = new Map();
  let nextEchoId = 1;

  window.addEventListener("contextmenu", function(e) {
    e.preventDefault();
    var target = e.target;
    var link = target && target.closest ? target.closest("a[href]") : null;
    var img = (target && target.tagName === "IMG" && target.src) ? target : null;
    var editable = null;
    var el = target;
    while (el && el.nodeType === 1) {
      var tag = el.tagName;
      if (tag === "TEXTAREA" || el.isContentEditable || (tag === "INPUT" && !/^(button|submit|reset|checkbox|radio|file|color|range|image|hidden)$/i.test(el.type || "text"))) {
        editable = el;
        break;
      }
      el = el.parentElement;
    }
    window.__featherLastEditableEl = editable;
    var sel = "";
    try { sel = String(window.getSelection ? window.getSelection().toString() : "").trim(); } catch (_) {}
    if (!sel && editable && typeof editable.selectionStart === "number" && typeof editable.value === "string") {
      sel = editable.value.slice(editable.selectionStart, editable.selectionEnd);
    }
    window.__featherContextTarget = {
      linkUrl: link && link.href ? String(link.href) : "",
      imageUrl: img ? String(img.src) : "",
      selection: sel.slice(0, 500),
      isEditable: !!editable
    };
    sendIpc({
      action: "context_menu",
      x: Math.round(e.clientX),
      y: Math.round(e.clientY)
    });
  }, true);

  function setNativeValue(el, val) {
    var proto = el.tagName === "TEXTAREA" ? window.HTMLTextAreaElement.prototype : window.HTMLInputElement.prototype;
    var desc = Object.getOwnPropertyDescriptor(proto, "value");
    if (desc && desc.set) desc.set.call(el, val);
    else el.value = val;
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
  }

  window.__featherEditAction = function(op) {
    var el = window.__featherLastEditableEl || document.activeElement;
    if (!el) return;
    el.focus();
    if (op === "select_all") {
      if (typeof el.select === "function") el.select();
      else try { document.execCommand("selectAll"); } catch (_) {}
      return;
    }
    if (op === "cut") {
      if (typeof el.selectionStart === "number" && typeof el.value === "string") {
        var s = el.selectionStart, end = el.selectionEnd;
        if (end > s) {
          var selected = el.value.slice(s, end);
          if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(selected).catch(function() {});
          sendIpc({ action: "write_clipboard_text", text: selected });
          setNativeValue(el, el.value.slice(0, s) + el.value.slice(end));
          el.setSelectionRange(s, s);
        }
      } else {
        try { document.execCommand("cut"); } catch (_) {}
      }
    }
  };

  window.__featherPasteText = function(text) {
    var el = window.__featherLastEditableEl || document.activeElement;
    if (!el || typeof text !== "string") return;
    el.focus();
    if (typeof el.selectionStart === "number" && typeof el.value === "string") {
      var s = el.selectionStart, end = el.selectionEnd;
      var nextVal = el.value.slice(0, s) + text + el.value.slice(end);
      setNativeValue(el, nextVal);
      var caret = s + text.length;
      try { el.setSelectionRange(caret, caret); } catch (_) {}
    } else if (el.isContentEditable) {
      try { document.execCommand("insertText", false, text); } catch (_) {}
    }
  };

  window.addEventListener("click", function(e) {
    if (e.button === 0 && (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey) {
      var link = e.target && e.target.closest ? e.target.closest("a[href]") : null;
      if (link && link.href && link.href.indexOf("javascript:") !== 0) {
        e.preventDefault();
        sendIpc({ action: "ext_open_tab", url: String(link.href) });
      }
    }
  }, true);

  window.feather = {
    echo: function(s) {
      return new Promise(function(resolve) {
        const id = nextEchoId++;
        pendingEchoes.set(id, resolve);
        sendIpc({
          type: "Command",
          name: "echo",
          args: { id: id, text: String(s) }
        });
      });
    },
    __resolveEcho: function(id, value) {
      const resolve = pendingEchoes.get(id);
      if (resolve) {
        pendingEchoes.delete(id);
        resolve(value);
      }
    }
  };

  if (typeof window.__featherExtEnabled === "undefined") {
    window.__featherExtEnabled = false;
  }
  if (typeof window.__featherAdblockEnabled === "undefined") {
    window.__featherAdblockEnabled = true;
  }
  if (typeof window.__featherBlockAnimations === "undefined") {
    window.__featherBlockAnimations = false;
  }
  if (typeof window.__featherBlockHeavyAnimations === "undefined") {
    window.__featherBlockHeavyAnimations = true;
  }
  window.__featherBlockedCount = window.__featherBlockedCount || 0;

  var AD_PATTERNS = [
    "doubleclick.net", "googlesyndication.com", "google-analytics.com",
    "googletagmanager.com", "adservice.google.com", "connect.facebook.net",
    "pixel.facebook.com", "ads-twitter.com", "taboola.com", "outbrain.com",
    "criteo.com", "pubmatic.com", "rubiconproject.com", "quantserve.com",
    "hotjar.com", "mixpanel.com", "amplitude.com", "segment.io",
    "moatads.com", "amazon-adsystem.com", "/pagead/", "/ads.js",
    "/fbevents.js", "/gtag/js", "/analytics.js"
  ];

  function isBlockedAdUrl(urlStr) {
    if (!window.__featherAdblockEnabled || typeof urlStr !== "string") return false;
    var low = urlStr.toLowerCase();
    if (low.indexOf("http://") !== 0 && low.indexOf("https://") !== 0) return false;
    if (low.indexOf("//127.0.0.1") !== -1 || low.indexOf("//localhost") !== -1) return false;
    for (var i = 0; i < AD_PATTERNS.length; i++) {
      if (low.indexOf(AD_PATTERNS[i]) !== -1) return true;
    }
    return false;
  }

  function scanHeavyElements() {
    if (!window.__featherBlockHeavyAnimations || !document.documentElement) return;
    document.querySelectorAll("video[autoplay], video[loop]").forEach(function(v) {
      if (!v.dataset.featherUserPlay && !v.paused) {
        try { v.pause(); v.removeAttribute("autoplay"); } catch (_) {}
      }
    });
    document.querySelectorAll("svg").forEach(function(s) {
      try {
        var r = s.getBoundingClientRect();
        if (r.width >= 100 && r.height >= 100 && typeof s.pauseAnimations === "function") {
          s.pauseAnimations();
        }
      } catch (_) {}
    });
    document.querySelectorAll("div, section, img, svg, span").forEach(function(el) {
      if (el.id === "feather-page-overlay" || (el.closest && el.closest("#feather-page-overlay"))) return;
      try {
        var cs = window.getComputedStyle(el);
        if (cs && cs.animationIterationCount === "infinite") {
          var r = el.getBoundingClientRect();
          if (r.width >= 120 && r.height >= 120) {
            el.classList.add("feather-heavy-paused");
          }
        }
      } catch (_) {}
    });
  }

  window.__featherApplyAnimationPolicies = function(blockAll, blockHeavy) {
    window.__featherBlockAnimations = !!blockAll;
    window.__featherBlockHeavyAnimations = !!blockHeavy;
    if (!document.head && !document.documentElement) return;
    var parent = document.head || document.documentElement;
    var sAll = document.getElementById("__feather-anim-block");
    if (window.__featherBlockAnimations) {
      if (!sAll) {
        sAll = document.createElement("style");
        sAll.id = "__feather-anim-block";
        sAll.textContent = "*, *::before, *::after { animation-duration: 0.001ms !important; animation-iteration-count: 1 !important; transition-duration: 0.001ms !important; scroll-behavior: auto !important; } marquee { display: none !important; }";
        parent.appendChild(sAll);
      }
      if (typeof document.getAnimations === "function") {
        try { document.getAnimations().forEach(function(a) { a.pause(); }); } catch (_) {}
      }
    } else if (sAll) {
      sAll.remove();
    }

    var sHeavy = document.getElementById("__feather-heavy-block");
    if (window.__featherBlockHeavyAnimations) {
      if (!sHeavy) {
        sHeavy = document.createElement("style");
        sHeavy.id = "__feather-heavy-block";
        sHeavy.textContent = ".feather-heavy-paused { animation-play-state: paused !important; transition: none !important; }";
        parent.appendChild(sHeavy);
      }
      scanHeavyElements();
    } else {
      if (sHeavy) sHeavy.remove();
      document.querySelectorAll(".feather-heavy-paused").forEach(function(el) {
        el.classList.remove("feather-heavy-paused");
      });
    }
  };

  if (typeof navigator.sendBeacon === "function") {
    var origBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function(url, data) {
      if (isBlockedAdUrl(extAbsUrl(url))) {
        window.__featherBlockedCount++;
        return true;
      }
      return origBeacon(url, data);
    };
  }

  var heavyScanTimer = null;
  if (isTop) {
    document.addEventListener("DOMContentLoaded", function() {
      window.__featherApplyAnimationPolicies(window.__featherBlockAnimations, window.__featherBlockHeavyAnimations);
      if (typeof MutationObserver === "function" && document.body) {
        var obs = new MutationObserver(function(muts) {
          if (window.__featherAdblockEnabled) {
            muts.forEach(function(m) {
              m.addedNodes.forEach(function(n) {
                if (n && n.nodeType === 1 && n.tagName === "SCRIPT" && n.src && isBlockedAdUrl(n.src)) {
                  window.__featherBlockedCount++;
                  n.type = "javascript/blocked";
                  n.remove();
                }
              });
            });
          }
          if ((window.__featherBlockAnimations || window.__featherBlockHeavyAnimations) && !heavyScanTimer) {
            heavyScanTimer = setTimeout(function() {
              heavyScanTimer = null;
              window.__featherApplyAnimationPolicies(window.__featherBlockAnimations, window.__featherBlockHeavyAnimations);
            }, 250);
          }
        });
        obs.observe(document.body, { childList: true, subtree: true });
      }
    });
  }

  function extIsHttp(urlStr) {
    return typeof urlStr === "string" && (urlStr.indexOf("http://") === 0 || urlStr.indexOf("https://") === 0);
  }

  function extAbsUrl(raw) {
    try { return new URL(String(raw), window.location.href).href; } catch (_) { return ""; }
  }

  function extSend(url, method, status, headers) {
    if (!window.__featherExtEnabled || !extIsHttp(url)) return;
    sendIpc({
      action: "ext_record_request",
      url: url,
      method: method || "GET",
      status: Number(status) || 0,
      headers: headers || []
    });
  }

  const extRecordedResources = new Set();
  function extTrackUrl(u) {
    if (extRecordedResources.size >= 500) extRecordedResources.clear();
    extRecordedResources.add(u);
  }
  if (typeof window.fetch === "function") {
    const origFetch = window.fetch.bind(window);
    window.fetch = function(input, init) {
      const rawUrl = typeof input === "string" ? input : (input && input.url) || "";
      const method = ((init && init.method) || (input && input.method) || "GET").toUpperCase();
      const abs = extAbsUrl(rawUrl);
      if (isBlockedAdUrl(abs)) {
        window.__featherBlockedCount++;
        return Promise.resolve(new Response(null, { status: 204, statusText: "Blocked by Feather" }));
      }
      return origFetch(input, init).then(function(res) {
        const hdrs = [];
        try {
          if (res && res.headers && typeof res.headers.forEach === "function") {
            res.headers.forEach(function(v, k) {
              if (hdrs.length < 16) hdrs.push([String(k), String(v)]);
            });
          }
        } catch (_) {}
        const finalUrl = extAbsUrl((res && res.url) || abs);
        extTrackUrl(finalUrl);
        extSend(finalUrl, method, res ? res.status : 0, hdrs);
        return res;
      });
    };
  }

  if (typeof window.XMLHttpRequest === "function") {
    const origOpen = window.XMLHttpRequest.prototype.open;
    const origSend = window.XMLHttpRequest.prototype.send;
    window.XMLHttpRequest.prototype.open = function(method, url) {
      this.__featherMethod = String(method || "GET").toUpperCase();
      this.__featherUrl = extAbsUrl(url);
      this.__featherBlocked = isBlockedAdUrl(this.__featherUrl);
      return origOpen.apply(this, arguments);
    };
    window.XMLHttpRequest.prototype.send = function() {
      if (this.__featherBlocked) {
        window.__featherBlockedCount++;
        try { this.abort(); } catch (_) {}
        return;
      }
      this.addEventListener("loadend", function() {
        const finalUrl = extAbsUrl(this.responseURL || this.__featherUrl);
        if (!finalUrl) return;
        const hdrs = [];
        try {
          const raw = this.getAllResponseHeaders() || "";
          raw.trim().split(/[\r\n]+/).forEach(function(line) {
            const idx = line.indexOf(":");
            if (idx > 0 && hdrs.length < 16) {
              hdrs.push([line.slice(0, idx).trim(), line.slice(idx + 1).trim()]);
            }
          });
        } catch (_) {}
        extTrackUrl(finalUrl);
        extSend(finalUrl, this.__featherMethod || "GET", this.status || 0, hdrs);
      }, { once: true });
      return origSend.apply(this, arguments);
    };
  }

  if (typeof window.PerformanceObserver === "function") {
    try {
      const perfObs = new PerformanceObserver(function(list) {
        list.getEntries().forEach(function(entry) {
          if (!entry || !entry.name || entry.initiatorType === "fetch" || entry.initiatorType === "xmlhttprequest") return;
          if (!extRecordedResources.has(entry.name) && extIsHttp(entry.name)) {
            extTrackUrl(entry.name);
            extSend(entry.name, "GET", entry.responseStatus || 200, []);
          }
        });
      });
      perfObs.observe({ type: "resource", buffered: true });
    } catch (_) {}
  }
  // RUSH multi-frame video detector & Video-Only Focus Mode (passive until triggered)
  var rushFrameId = Math.random().toString(36).slice(2, 10);
  var rushPendingCb = null;
  var rushPendingReqId = 0;
  var rushCollected = [];
  var rushActiveTarget = null;

  function rushMarkAncestors(targetEl) {
    var cur = targetEl;
    while (cur && cur !== document.documentElement) {
      if (cur.classList) cur.classList.add("feather-rush-keep");
      cur = cur.parentElement;
    }
    if (document.body) document.body.classList.add("feather-rush-active");
    if (document.documentElement) document.documentElement.classList.add("feather-rush-active");
  }

  function rushEnsureStyle() {
    var st = document.getElementById("__feather-rush-style");
    if (!st && (document.head || document.documentElement)) {
      st = document.createElement("style");
      st.id = "__feather-rush-style";
      st.textContent = [
        "html.feather-rush-active, body.feather-rush-active { overflow: hidden !important; background: #000 !important; }",
        "body.feather-rush-active > :not(.feather-rush-keep):not(#feather-page-overlay):not(#feather-rush-hud) { display: none !important; }",
        ".feather-rush-keep > :not(.feather-rush-keep):not(#feather-page-overlay):not(#feather-rush-hud) { display: none !important; }",
        "video[data-rush-target='1'] { position: fixed !important; top: 0 !important; left: 0 !important; width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important; z-index: 2147483640 !important; background: #000 !important; object-fit: contain !important; display: block !important; }",
        "iframe[data-rush-frame='1'] { position: fixed !important; top: 0 !important; left: 0 !important; width: 100vw !important; height: 100vh !important; max-width: none !important; max-height: none !important; border: none !important; z-index: 2147483640 !important; display: block !important; }",
        "#feather-rush-hud { position: fixed; top: 16px; right: 16px; z-index: 2147483646; display: flex; align-items: center; gap: 6px; padding: 6px 10px; border-radius: 999px; background: rgba(18,18,23,0.92); color: #f4f4f5; border: 1px solid #3f3f46; box-shadow: 0 8px 24px rgba(0,0,0,0.45); font: 600 12px/1 -apple-system, BlinkMacSystemFont, sans-serif; }",
        "#feather-rush-hud button { height: 24px; padding: 0 9px; border-radius: 999px; border: 1px solid #3f3f46; background: #27272a; color: #f4f4f5; font-size: 11.5px; font-weight: 600; cursor: pointer; }",
        "#feather-rush-hud button.exit { background: #10b981; border-color: #10b981; color: #052e16; }"
      ].join("\n");
      (document.head || document.documentElement).appendChild(st);
    }
  }

  function rushStripNonEssential() {
    document.querySelectorAll("img, picture, aside, footer, nav, [role='complementary']").forEach(function(n) {
      if (!n || n.id === "feather-page-overlay" || n.id === "feather-rush-hud") return;
      if (n.closest && (n.closest("#feather-page-overlay") || n.closest("#feather-rush-hud"))) return;
      if (n.classList && n.classList.contains("feather-rush-keep")) return;
      if (n.querySelector && n.querySelector(".feather-rush-keep, [data-rush-target='1'], [data-rush-frame='1']")) return;
      try { n.remove(); } catch (_) {}
    });
  }

  function rushClearFocusHere() {
    var st = document.getElementById("__feather-rush-style");
    if (st) st.remove();
    var hud = document.getElementById("feather-rush-hud");
    if (hud) hud.remove();
    document.querySelectorAll(".feather-rush-keep").forEach(function(el) {
      el.classList.remove("feather-rush-keep");
    });
    document.querySelectorAll("video[data-rush-target='1']").forEach(function(v) {
      v.removeAttribute("data-rush-target");
      if (typeof v.__rushOrigControls === "boolean") v.controls = v.__rushOrigControls;
    });
    document.querySelectorAll("iframe[data-rush-frame='1']").forEach(function(fr) {
      fr.removeAttribute("data-rush-frame");
    });
    if (document.body) document.body.classList.remove("feather-rush-active");
    if (document.documentElement) document.documentElement.classList.remove("feather-rush-active");
    document.querySelectorAll("iframe").forEach(function(fr) {
      try {
        if (fr.contentWindow) fr.contentWindow.postMessage({ __featherRushCmd: "unfocus" }, "*");
      } catch (_) {}
    });
  }

  function rushMountTopHud(target) {
    if (!isTop || !document.body) return;
    var old = document.getElementById("feather-rush-hud");
    if (old) old.remove();
    var hud = document.createElement("div");
    hud.id = "feather-rush-hud";
    var badge = document.createElement("span");
    badge.textContent = "RUSH Focus";
    badge.style.color = "#34d399";
    var pp = document.createElement("button");
    pp.type = "button";
    pp.textContent = "Play / Pause";
    pp.addEventListener("click", function() { rushDispatchControl(target, "togglePlay"); });
    var spd = document.createElement("button");
    spd.type = "button";
    spd.textContent = "1.5x";
    spd.addEventListener("click", function() {
      var next = (spd.textContent === "1.5x") ? 1.5 : 1.0;
      spd.textContent = (next === 1.5) ? "1.0x" : "1.5x";
      rushDispatchControl(target, "rate", next);
    });
    var exitBtn = document.createElement("button");
    exitBtn.type = "button";
    exitBtn.className = "exit";
    exitBtn.textContent = "Restore Page";
    exitBtn.addEventListener("click", function() { window.__featherRushExitFocus(); });
    hud.appendChild(badge);
    hud.appendChild(pp);
    hud.appendChild(spd);
    hud.appendChild(exitBtn);
    document.body.appendChild(hud);
  }

  function rushDispatchControl(target, op, val) {
    if (!target) return;
    window.postMessage({
      __featherRushCmd: "control",
      frameId: target.frameId,
      videoIndex: target.videoIndex,
      iframePath: target.iframePath || [],
      op: op,
      val: val
    }, "*");
  }

  function rushHandleFocusMsg(d) {
    if (d.frameId === rushFrameId) {
      var vids = document.querySelectorAll("video");
      var v = vids[d.videoIndex || 0];
      if (!v) return;
      rushClearFocusHere();
      rushEnsureStyle();
      v.__rushOrigControls = !!v.controls;
      v.controls = true;
      v.setAttribute("data-rush-target", "1");
      rushMarkAncestors(v);
      if (d.stripDom) rushStripNonEssential();
    } else if (Array.isArray(d.iframePath) && d.iframePath.length > 0) {
      var frames = document.querySelectorAll("iframe");
      var fr = frames[d.iframePath[0]];
      if (!fr) return;
      rushClearFocusHere();
      rushEnsureStyle();
      fr.setAttribute("data-rush-frame", "1");
      rushMarkAncestors(fr);
      if (d.stripDom) rushStripNonEssential();
      try {
        if (fr.contentWindow) {
          fr.contentWindow.postMessage({
            __featherRushCmd: "focus",
            frameId: d.frameId,
            videoIndex: d.videoIndex,
            stripDom: !!d.stripDom,
            iframePath: d.iframePath.slice(1)
          }, "*");
        }
      } catch (_) {}
    }
  }

  function rushCollectOwnVideos() {
    var out = [];
    document.querySelectorAll("video").forEach(function(v, idx) {
      var r = { width: 0, height: 0 };
      try { r = v.getBoundingClientRect(); } catch (_) {}
      var src = "";
      try { src = String(v.currentSrc || v.src || ""); } catch (_) {}
      if (!src) {
        var sourceEl = v.querySelector("source[src]");
        if (sourceEl) src = String(sourceEl.src || "");
      }
      if ((v.readyState || 0) < 1 && !src && (r.width < 40 || r.height < 40)) return;
      out.push({
        frameId: rushFrameId,
        iframePath: [],
        videoIndex: idx,
        width: Math.round(r.width || 0),
        height: Math.round(r.height || 0),
        currentTime: Number(v.currentTime) || 0,
        duration: (isFinite(v.duration) && v.duration > 0) ? v.duration : 0,
        paused: !!v.paused,
        playbackRate: Number(v.playbackRate) || 1,
        volume: isFinite(v.volume) ? v.volume : 1,
        muted: !!v.muted,
        src: src,
        isBlob: src.indexOf("blob:") === 0 || src.indexOf("mediasource:") === 0 || !src,
        readyState: v.readyState || 0,
        trackCount: v.textTracks ? v.textTracks.length : 0,
        isTop: isTop,
        frameUrl: String(location.href || "")
      });
    });
    return out;
  }

  window.addEventListener("message", function(e) {
    var d = e && e.data;
    if (!d || typeof d !== "object") return;
    if (d.__featherRushCmd === "scan") {
      var own = rushCollectOwnVideos();
      if (own.length > 0 && window.parent && window.parent !== window) {
        try { window.parent.postMessage({ __featherRushUp: { reqId: d.reqId, entries: own } }, "*"); } catch (_) {}
      }
      if (isTop && d.reqId === rushPendingReqId && own.length > 0) {
        rushCollected = rushCollected.concat(own);
      }
      document.querySelectorAll("iframe").forEach(function(fr) {
        try {
          if (fr.contentWindow) fr.contentWindow.postMessage({ __featherRushCmd: "scan", reqId: d.reqId }, "*");
        } catch (_) {}
      });
    } else if (d.__featherRushUp && Array.isArray(d.__featherRushUp.entries)) {
      var childIdx = -1;
      var frames = document.querySelectorAll("iframe");
      for (var i = 0; i < frames.length; i++) {
        try {
          if (frames[i].contentWindow === e.source) { childIdx = i; break; }
        } catch (_) {}
      }
      var wrapped = d.__featherRushUp.entries.map(function(item) {
        var copy = Object.assign({}, item);
        copy.iframePath = (childIdx >= 0 ? [childIdx] : []).concat(item.iframePath || []);
        return copy;
      });
      if (isTop) {
        if (d.__featherRushUp.reqId === rushPendingReqId) {
          rushCollected = rushCollected.concat(wrapped);
        }
      } else if (window.parent && window.parent !== window) {
        try { window.parent.postMessage({ __featherRushUp: { reqId: d.__featherRushUp.reqId, entries: wrapped } }, "*"); } catch (_) {}
      }
    } else if (d.__featherRushCmd === "focus") {
      rushHandleFocusMsg(d);
    } else if (d.__featherRushCmd === "unfocus") {
      rushClearFocusHere();
    } else if (d.__featherRushCmd === "control") {
      if (d.frameId === rushFrameId) {
        var v = document.querySelectorAll("video")[d.videoIndex || 0];
        if (v) {
          if (d.op === "togglePlay") { if (v.paused) v.play().catch(function() {}); else v.pause(); }
          else if (d.op === "rate") { v.playbackRate = Number(d.val) || 1; }
        }
      } else if (Array.isArray(d.iframePath) && d.iframePath.length > 0) {
        var fr = document.querySelectorAll("iframe")[d.iframePath[0]];
        try {
          if (fr && fr.contentWindow) {
            fr.contentWindow.postMessage(Object.assign({}, d, { iframePath: d.iframePath.slice(1) }), "*");
          }
        } catch (_) {}
      }
    }
  });

  if (isTop) {
    window.__featherRushScanAll = function(cb) {
      rushPendingReqId++;
      var myId = rushPendingReqId;
      rushCollected = [];
      rushPendingCb = cb;
      var own = rushCollectOwnVideos();
      rushCollected = rushCollected.concat(own);
      document.querySelectorAll("iframe").forEach(function(fr) {
        try {
          if (fr.contentWindow) fr.contentWindow.postMessage({ __featherRushCmd: "scan", reqId: myId }, "*");
        } catch (_) {}
      });
      setTimeout(function() {
        if (myId === rushPendingReqId && typeof rushPendingCb === "function") {
          var fn = rushPendingCb;
          rushPendingCb = null;
          fn(rushCollected.slice());
        }
      }, 220);
    };
    window.__featherRushFocusVideo = function(item, stripDom) {
      if (!item) return;
      rushActiveTarget = item;
      window.__featherRushFocused = true;
      rushHandleFocusMsg({
        frameId: item.frameId,
        videoIndex: item.videoIndex || 0,
        iframePath: item.iframePath || [],
        stripDom: !!stripDom
      });
      rushMountTopHud(item);
    };
    window.__featherRushExitFocus = function() {
      window.__featherRushFocused = false;
      rushActiveTarget = null;
      rushClearFocusHere();
    };

    window.addEventListener("keydown", function(e) {
      if (e.defaultPrevented) return;
      var mod = e.ctrlKey || e.metaKey;
      if (e.key === "F5") { e.preventDefault(); sendIpc({ type: "Reload" }); return; }
      if (e.key === "F11") { e.preventDefault(); sendIpc({ type: "ToggleFullscreen" }); return; }
      if (e.key === "F12") { e.preventDefault(); sendIpc({ type: "OpenDevtools" }); return; }
      if (e.altKey && !mod) {
        if (e.key === "ArrowLeft") { e.preventDefault(); sendIpc({ type: "Back" }); return; }
        if (e.key === "ArrowRight") { e.preventDefault(); sendIpc({ type: "Forward" }); return; }
        if (e.key === "Home") { e.preventDefault(); sendIpc({ type: "GoHome" }); return; }
      }
      if (!mod || e.altKey) return;
      var k = (e.key || "").toLowerCase();
      if (e.shiftKey) {
        if (k === "t") { e.preventDefault(); sendIpc({ type: "ReopenClosedTab" }); }
        else if (k === "n") { e.preventDefault(); sendIpc({ type: "NewPrivateWindow" }); }
        else if (k === "d") { e.preventDefault(); sendIpc({ type: "ToggleTheme" }); }
        else if (k === "h") { e.preventDefault(); sendIpc({ type: "OpenExtension" }); }
        else if (k === "v") { e.preventDefault(); sendIpc({ type: "RushScan" }); }
        else if (k === "i") { e.preventDefault(); sendIpc({ type: "OpenDevtools" }); }
        return;
      }
      if (k === "t") { e.preventDefault(); sendIpc({ type: "NewTab" }); }
      else if (k === "w") { e.preventDefault(); sendIpc({ type: "CloseTab", id: 0 }); }
      else if (k === "n") { e.preventDefault(); sendIpc({ type: "NewWindow" }); }
      else if (k === "l") { e.preventDefault(); sendIpc({ type: "FocusAddressBar" }); }
      else if (k === "f") { e.preventDefault(); sendIpc({ type: "OpenFind" }); }
      else if (k === "d") { e.preventDefault(); sendIpc({ type: "ToggleBookmark" }); }
      else if (k === "h") { e.preventDefault(); sendIpc({ type: "OpenHistory" }); }
      else if (k === "b") { e.preventDefault(); sendIpc({ type: "OpenBookmarks" }); }
      else if (k === "j") { e.preventDefault(); sendIpc({ type: "OpenDownloads" }); }
      else if (k === ",") { e.preventDefault(); sendIpc({ type: "OpenSettings" }); }
      else if (k === "r") { e.preventDefault(); sendIpc({ type: "Reload" }); }
      else if (k === "=" || k === "+") { e.preventDefault(); sendIpc({ type: "ZoomIn" }); }
      else if (k === "-") { e.preventDefault(); sendIpc({ type: "ZoomOut" }); }
      else if (k === "0") { e.preventDefault(); sendIpc({ type: "ZoomReset" }); }
      else if (k === "q") { e.preventDefault(); sendIpc({ type: "Quit" }); }
    }, true);
  }
})();"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::too_many_lines)]
    fn inbound_round_trip_all_variants() {
        let cases = vec![
            InboundMessage::Navigate("https://example.com/".to_string()),
            InboundMessage::Back,
            InboundMessage::Forward,
            InboundMessage::Reload,
            InboundMessage::StopLoading,
            InboundMessage::NewTab,
            InboundMessage::ReopenClosedTab,
            InboundMessage::NewWindow,
            InboundMessage::NewPrivateWindow,
            InboundMessage::RotatePrivateIp,
            InboundMessage::OpenLinkNewWindow("https://example.com/win".to_string()),
            InboundMessage::SwitchTab(3),
            InboundMessage::CloseTab(4),
            InboundMessage::NextTab,
            InboundMessage::PrevTab,
            InboundMessage::JumpTab(2),
            InboundMessage::ToggleFullscreen,
            InboundMessage::ZoomIn,
            InboundMessage::ZoomOut,
            InboundMessage::ZoomReset,
            InboundMessage::OpenFind,
            InboundMessage::FocusAddressBar,
            InboundMessage::FindQuery {
                query: "feather".to_string(),
                forward: false,
            },
            InboundMessage::FindClose,
            InboundMessage::ToggleAdblock,
            InboundMessage::ChromeHeight(128),
            InboundMessage::OpenHistory,
            InboundMessage::ClearHistory,
            InboundMessage::RemoveHistoryUrl("https://example.com/old".to_string()),
            InboundMessage::OpenBookmarks,
            InboundMessage::SearchHistory("rust".to_string()),
            InboundMessage::ToggleBookmark,
            InboundMessage::RemoveBookmark("https://example.com/".to_string()),
            InboundMessage::OpenDevtools,
            InboundMessage::ContextMenu { x: 120, y: 240 },
            InboundMessage::ReadClipboardForPaste,
            InboundMessage::WriteClipboardText("pasted".to_string()),
            InboundMessage::OpenSettings,
            InboundMessage::SaveSettings(Settings::default()),
            InboundMessage::ResetSettings,
            InboundMessage::ClearSiteData,
            InboundMessage::ClearSitePermissions("https://example.com".to_string()),
            InboundMessage::ToggleTheme,
            InboundMessage::SetWallpaper("aurora".to_string()),
            InboundMessage::UpdateHomepage {
                homepage: HomepageConfig::default(),
                wallpaper: Some("midnight".to_string()),
            },
            InboundMessage::OpenDownloads,
            InboundMessage::CancelDownload(2),
            InboundMessage::RetryDownload(3),
            InboundMessage::RemoveDownload(5),
            InboundMessage::ClearDownloads,
            InboundMessage::OpenDownloadsFolder,
            InboundMessage::ResolvePermission {
                request_id: 9,
                allow: true,
                origin: "https://example.com".to_string(),
                kind: "camera".to_string(),
                remember: true,
            },
            InboundMessage::OpenExtension,
            InboundMessage::CloseExtensionPopup,
            InboundMessage::ExtRecordRequest {
                url: "https://example.com/api/v1/items/42?api_key=abc".to_string(),
                method: "POST".to_string(),
                status: 200,
                headers: vec![("content-type".to_string(), "application/json".to_string())],
            },
            InboundMessage::ExtClearLogs,
            InboundMessage::ExtAnalyze {
                url: "https://example.com/paywall".to_string(),
            },
            InboundMessage::ExtExport {
                filename: "report.json".to_string(),
                content: "{}".to_string(),
            },
            InboundMessage::ExtOpenTab("https://example.com/".to_string()),
            InboundMessage::OpenSourceTab {
                url: "https://example.com/".to_string(),
                html: "<html></html>".to_string(),
            },
            InboundMessage::RushScan,
            InboundMessage::RushDetach {
                url: "https://cdn.example.com/stream.m3u8".to_string(),
                source_url: "https://example.com/watch".to_string(),
                title: "Movie Title".to_string(),
                current_time: 12.5,
                playback_rate: 1.5,
                volume: 0.9,
                muted: false,
                suspend_origin: true,
            },
            InboundMessage::RushRestoreTab("https://example.com/watch".to_string()),
            InboundMessage::GoHome,
            InboundMessage::Quit,
            InboundMessage::Log {
                level: "info".to_string(),
                message: "hello world".to_string(),
            },
            InboundMessage::Command {
                name: "echo".to_string(),
                args: serde_json::json!({"id": 1, "text": "abc"}),
            },
        ];

        for msg in cases {
            let json = serde_json::to_string(&msg).expect("serialize inbound");
            let parsed: InboundMessage = serde_json::from_str(&json).expect("deserialize inbound");
            assert_eq!(parsed, msg);
        }
    }

    #[test]
    fn outbound_round_trip_all_variants() {
        let cases = vec![
            OutboundMessage::SetAddressBar("https://rust-lang.org/".to_string()),
            OutboundMessage::SetBackEnabled(true),
            OutboundMessage::SetForwardEnabled(false),
            OutboundMessage::EvalInPage("console.log('hi')".to_string()),
        ];

        for msg in cases {
            let json = serde_json::to_string(&msg).expect("serialize outbound");
            let parsed: OutboundMessage =
                serde_json::from_str(&json).expect("deserialize outbound");
            assert_eq!(parsed, msg);
        }
    }

    #[test]
    fn accepts_legacy_chrome_action_format() {
        let nav = route_message(r#"{"action":"navigate","url":"https://example.com"}"#)
            .expect("action navigate");
        assert_eq!(
            nav,
            InboundMessage::Navigate("https://example.com".to_string())
        );

        let switch = route_message(r#"{"action":"switch_tab","id":7}"#).expect("switch_tab");
        assert_eq!(switch, InboundMessage::SwitchTab(7));

        let close = route_message(r#"{"action":"close_tab","id":9}"#).expect("close_tab");
        assert_eq!(close, InboundMessage::CloseTab(9));

        let upd = route_message(
            r##"{"action":"update_homepage","homepage":{"show_clock":true,"clock_24h":true,"show_weather":true,"weather_city":"Tokyo","show_shortcuts":true,"accent_color":"#f59e0b","custom_bg_light":"","custom_bg_dark":"","shortcuts":[]},"wallpaper":null}"##,
        )
        .expect("update_homepage with null wallpaper");
        assert!(matches!(
            upd,
            InboundMessage::UpdateHomepage {
                wallpaper: None,
                ..
            }
        ));
    }

    #[test]
    fn rejects_malformed_json_without_panic() {
        assert!(route_message("{not valid json").is_err());
        assert!(route_message(r#"{"type":"Unknown"}"#).is_err());
    }
}
