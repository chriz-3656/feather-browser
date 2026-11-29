# Changelog

All notable changes to **Feather Browser** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-11-29

### Changed
- **Dedicated Browser Chrome WebView (`src/chrome.rs`, `src/browser.rs`, `src/platform.rs`)**:
  - Moved the entire browser chrome (36px tab strip + 48px nav bar + 44px expandable shelf) out of website DOMs into an isolated `chrome_webview` stacked above content tabs via `gtk::Fixed::move_` + `set_size_request` bounds sync (`84px` normal, `128px` expanded, `0px` fullscreen).
  - Eliminated blank/disappearing toolbar flicker, `100vh` / `position: fixed` overlaps, CSP conflicts, and per-navigation 75 KB DOM re-renders.
  - Decluttered the navigation bar to a real-browser layout (`Back`, `Forward`, `Reload/Stop`, clean Omnibox with inline security shield + bookmark star, and 4 calm action icons: RUSH, Downloads, Private Window, Menu).
  - Changed noisy defaults in `Settings::default()`: `webpattern_hunter_enabled = false` and `block_heavy_animations = false` (still toggleable in Settings), removing the permanent red request-counter badge and passive animation pauses on normal sites.
  - Converted right-click Context Menu and RUSH Picker into lazy Shadow DOM page overlays (`#feather-page-overlay`) mounted only when invoked.

### Added
- **Real-Browser Essentials**:
  - Live SPA URL bar updates via WebKitGTK `connect_uri_notify` (`UserEvent::UriChanged`).
  - Dynamic **Stop Loading (`Esc` / `✕`)** button replacing Reload during active loads (`stop_os_loading`).
  - **Find in Page (`Ctrl+F`)** shelf wired to native WebKitGTK `FindController` (with Next/Prev/Escape close).
  - **Reopen Closed Tab (`Ctrl+Shift+T`)** backed by bounded `AppState::closed_urls`, plus middle-click tab close.
  - **Per-Window Zoom (`Ctrl+=` / `Ctrl+-` / `Ctrl+0`)** reflected in the Menu shelf (`100%`).
  - Dedicated searchable **`feather://history`** (`Ctrl+H`) and **`feather://bookmarks`** (`Ctrl+B`) internal pages (`src/tab.rs`).
  - CLI positional URL & `--private` startup flag support (`feather --private https://example.com`).
  - Expanded ad/popunder domain filter list in `src/adblock.rs` (+14 popunder/ad networks).
  - Symmetric JS + `tao` `ShortcutDedup` preventing dropped or double-fired keyboard shortcuts across WebKitGTK child widgets.

## [0.2.0] - 2026-11-27

### Added
- **RUSH Video Mode (`Ctrl+Shift+V` / RUSH Toolbar Button)** (`src/rush.rs`, `src/ipc.rs`, `src/chrome.rs`, `src/browser.rs`):
  - Multi-frame `<video>` & network media stream (`.m3u8`, `.mp4`, `.webm`, `.mpd`) scanner across top documents and nested `<iframe>` embeds.
  - **Full Detach + Tab Suspend**: Extracts direct/HLS streams into a dedicated `980x620` `feather://rush-player` playback window with Play/Pause, `-10s`/`+10s` seek, Volume/Mute, Speed (`0.5x–2.0x`), Fullscreen, and **Restore Original Tab** — optionally unloading the heavy origin page into a `~2 KB` `RUSH MEMORY SAVER` placeholder.
  - **Video-Only Focus Mode**: Keeps `blob:` / `MediaSource` (MSE) players alive inside their origin context while hiding/stripping nonessential DOM clutter and mounting a floating **RUSH Focus** control HUD.
- **Private Window Anonymity Stack (`Ctrl+Shift+N`)** (`src/privacy_net.rs`, `src/settings.rs`, `src/platform.rs`, `src/chrome.rs`):
  - Private-Window-only routing (`Direct`, **Tor SOCKS5** with `IsolateSOCKSAuth`, custom **SOCKS5**, or **HTTP CONNECT**).
  - Pure-Rust loopback `PrivateProxyRelay` with 1-click **Rotate IP** (`Tor c#N` badge + Tor `ControlPort SIGNAL NEWNYM`), encrypted DNS (**DoH** via Cloudflare, Quad9, or Custom JSON endpoint), and Private-Window WebRTC leak blocking (`RTCPeerConnection` guard + WebKitGTK `set_enable_webrtc(false)`).
- **Privacy, Performance & Productivity Core**:
  - Multi-window & Borderless Fullscreen (`Ctrl+N`, `Ctrl+Shift+N`, `F11`).
  - Built-in Ad/Tracker blocker (`src/adblock.rs`), optional HTTPS-Only upgrades, and Heavy Animation / CSS Animation blockers.
  - Per-origin Device & Site Permissions (`Ask` / `Allow` / `Deny` for Camera, Microphone, Geolocation, Notifications) in `src/permissions.rs` + `src/platform.rs`.
  - Live Downloads Queue (`Ctrl+J`, `feather://downloads`) with progress updates, Cancel/Retry/Remove/Open Folder (`src/downloads.rs`).
  - **WebPattern Hunter PiP** (`Ctrl+Shift+H`, `feather://pattern-hunter`) request analyzer, secret/API/payment alert scanner, and log export (`src/extension.rs`).
  - Clear History, Clear Site Data / Cache / Cookies, and Editable Input Cut/Copy/Paste/Select All context menu.
- **Official Collaborative Rust + Browser Brand Identity**:
  - New `assets/logo.svg` & 256x256 RGBA `assets/icon.png` combining a Rust gear, globe grid, and emerald feather motif embedded across window icons, toolbar strips, Settings, Downloads, and RUSH Player.
- **Documentation & Governance**:
  - Complete MIT `LICENSE`, `CHANGELOG.md`, `RELEASE_NOTES.md`, screenshot showcase in `docs/images/`, and full Rustdoc coverage across modules.

### Fixed
- **Anti-Devtools Getter Trap Wipes/Redirects**: Removed getter-invoking `JSON.stringify(arg)` inside `BRIDGE_INIT_SCRIPT` console forwarding (`src/ipc.rs`), stopping `disable-devtool` (`type = 1`) from falsely triggering and redirecting or blanking pages on streaming directories.
- **Subframe Observer Interference**: Scoped page `MutationObserver`, console forwarding, `PerformanceObserver`, and animation blockers strictly to `window === window.top` so embedded `<iframe>` widgets/players remain clean.
- **Silent Renderer White Screens**: Hooked WebKitGTK `connect_web_process_terminated` & `connect_load_failed` (`src/platform.rs`, `src/tab.rs`) to surface an immediate crash-recovery card with one-click Reload/Back instead of an empty white canvas.
- **GTK Dialog / Popup UI Freezes**: Resolved synchronous JS `script-dialog` blocking and safely rerouted `window.open` / `connect_create` popups without deadlocking WebKitGTK.

### Changed
- **Major Codebase Modularization**: Refactored monolithic `src/main.rs` (`2,376` lines -> `97` lines) cleanly into `src/browser.rs`, `src/platform.rs`, `src/privacy_net.rs`, and `src/rush.rs`, passing `cargo clippy --all-targets -- -D warnings -W clippy::pedantic` and Windows GNU `clippy` with zero warnings and zero `unsafe` blocks.

## [0.1.0] - 2026-11-27

### Added
- Initial Feather release built on `tao 0.30` + `wry 0.47` with Shadow DOM chrome overlay, multi-tab management, persistent JSON history/bookmarks/settings, DuckDuckGo/Brave/Google search fallback, light/dark themes, and Linux/Windows/macOS build scripts.
