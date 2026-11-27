//! Feather core library: persistence stores, Chrome UI generation, IPC, privacy networking, and RUSH.

/// Lightweight domain/path ad & tracker blocker and HTTPS-only URL upgrade helpers.
pub mod adblock;
/// Multi-tab state model and active-tab lifecycle tracking.
pub mod app;
/// Persistent JSON bookmark storage and lookup helpers.
pub mod bookmarks;
/// In-page Shadow DOM Chrome toolbar, tab strip, panels, and RUSH picker UI.
pub mod chrome;
/// Cross-platform `WebView` `DevTools` opener.
pub mod devtools;
/// Download queue tracking, filename sanitization, and persistent download history.
pub mod downloads;
/// Built-in `WebPattern` Hunter request analyzer, rules engine, and panel renderer.
pub mod extension;
/// Persistent browsing history store with deduplication and corruption backup recovery.
pub mod history;
/// Typed `WebView` <-> Rust JSON IPC schema and page-bridge initialization script.
pub mod ipc;
/// Per-origin device permission evaluation and prompt payloads.
pub mod permissions;
/// Private-Window-only SOCKS5/Tor/HTTP proxy relay, circuit rotation, and DoH lookup.
pub mod privacy_net;
/// RUSH video detector, dedicated playback window renderer, and origin tab suspender.
pub mod rush;
/// Settings schema, validation/sanitization, persistence, and `feather://settings` HTML UI.
pub mod settings;
/// Tab model and HTML renderers for New Tab, History, Bookmarks, Source, and Crash Recovery.
pub mod tab;
/// URL normalization and fallback search query builder.
pub mod url;

/// Official Feather Rust+Browser collaborative SVG brand logo.
pub const OFFICIAL_LOGO_SVG: &str = include_str!("../assets/logo.svg");

/// Build a compact UTF-8 SVG data URI for embedding the official logo inside `<img>` tags.
#[must_use]
pub fn official_logo_data_uri() -> String {
    let encoded = OFFICIAL_LOGO_SVG
        .replace('#', "%23")
        .replace('\n', "")
        .replace('"', "'");
    format!("data:image/svg+xml;charset=utf-8,{encoded}")
}
