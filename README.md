<div align="center">
  <img src="assets/logo.svg" alt="Feather Browser Logo" width="110" height="110" />
  <h1>Feather Browser</h1>
  <p>
    <strong>A ultra-lightweight (~1.7 MB), privacy-first desktop web browser written in Rust</strong><br/>
    Built on <code>tao 0.30</code> + <code>wry 0.47</code> · Native WebKitGTK / WebView2 / WKWebView · Zero Electron Bloat
  </p>
  <p>
    <a href="CHANGELOG.md">Changelog</a> ·
    <a href="RELEASE_NOTES.md">Release Notes (v0.3.0)</a> ·
    <a href="LICENSE">MIT License</a> ·
    <a href="#rush-video-mode">RUSH Video Mode</a> ·
    <a href="#private-window-anonymity">Private Tor &amp; DoH</a>
  </p>
</div>

---

## Overview

**Feather** renders web pages through the host OS webview engine (`WebKitGTK 4.1` on Linux, `WebView2` on Windows, `WKWebView` on macOS) with an **isolated dedicated browser chrome WebView** stacked cleanly above content tabs (tab strip, omnibox, find bar, menu drawer, downloads, settings, bookmarks, history, Private badges) without injecting toolbars into websites or shipping a second Chromium runtime.

---

## Key Features

### Privacy & Security
* **Private Windows Only Anonymity (`Ctrl+Shift+N`)**: Normal Windows connect fast and direct; Private Windows optionally route through **Tor SOCKS5** (`IsolateSOCKSAuth`), custom **SOCKS5**, **HTTP CONNECT**, or **DNS-over-HTTPS** (Cloudflare, Quad9, Custom JSON DoH), paired with **1-click Rotate IP** (`Tor c#N` circuit isolation + `ControlPort SIGNAL NEWNYM`) and **WebRTC leak blocking**.
* **Ad & Tracker Blocker + HTTPS-Only**: Blocks common ad/tracking domains & scripts and upgrades plain `http://` navigations to `https://` when enabled.
* **Per-Origin Permissions**: Fine-grained `Ask` / `Allow` / `Deny` policies for **Camera**, **Microphone**, **Geolocation**, and **Notifications** persisted per origin.
* **Clear History & Clear Site Data**: One-click clearing for browsing history, site cache, cookies, and per-origin permission overrides.

### RUSH Video Mode (`Ctrl+Shift+V`)
* **Multi-frame Player & Stream Detection**: Scans top pages and nested `<iframe>` embeds for active `<video>` players plus captured `.m3u8` / `.mp4` / `.webm` / `.mpd` streams.
* **Full Detach + Tab Suspend (Direct / HLS)**: Pops direct streams into a dedicated `feather://rush-player` playback window (Play/Pause, `-10s/+10s`, Seek, Volume/Mute, `0.5x–2.0x` Speed, Fullscreen, **Restore Original Tab**) and optionally replaces the heavy source tab with a tiny **`RUSH MEMORY SAVER`** placeholder.
* **Video-Only Focus Mode (`blob:` / MSE)**: Preserves live `MediaSource` playback while stripping sidebars, clutter cards, and non-player images around the `<video>` and mounting a floating **RUSH Focus** HUD.

### Performance & Power Tools
* **Heavy Animation & CSS Animation Blockers**: Automatically pauses infinite/large animations, SVGs, and `autoplay` background videos to reduce GPU/CPU usage.
* **WebPattern Hunter PiP (`Ctrl+Shift+H`)**: Live floating HTTP/API request inspector flagging exposed secrets, payment endpoints, JWTs, missing security headers, and downloadable media streams.
* **Live Downloads Queue (`Ctrl+J`)**: Real-time progress bars, Cancel, Retry, Remove, Clear Finished, and OS folder launcher (`feather://downloads`).
* **Crash Recovery & Anti-Freeze Dialogs**: Asynchronous JS dialog handling + `WebKitWebProcess` crash-recovery cards keep tabs responsive instead of freezing or blanking out.

---

## Screenshots

| RUSH Picker & Stream Detection | Detached RUSH Player Window |
| :---: | :---: |
| ![RUSH Picker](docs/images/rush-picker.png) | ![RUSH Player Window](docs/images/rush-player.png) |

| Suspended Origin Tab (RAM Saver) | Video-Only Focus Mode (`blob:`/MSE) |
| :---: | :---: |
| ![RUSH Suspended Tab](docs/images/rush-suspended.png) | ![RUSH Video-Only Focus Mode](docs/images/rush-focus-mode.png) |

| Private Window (Tor `c#2` + IP Rotation) | Dark Settings UI |
| :---: | :---: |
| ![Private Tor Rotated](docs/images/private-tor-rotated.png) | ![Settings UI](docs/images/settings-dark.png) |

| WebPattern Hunter PiP | Downloads Manager (`feather://downloads`) |
| :---: | :---: |
| ![WebPattern Hunter PiP](docs/images/webpattern-hunter-pip.png) | ![Downloads Manager](docs/images/downloads-panel.png) |

---

## Architecture (`src/`)

| Module | Purpose |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | CLI `--version` check, `tracing_subscriber` logging setup, and `tao` event-loop entrypoint. |
| [`src/browser.rs`](src/browser.rs) | `BrowserManager` & `BrowserWindow`: multi-window lifecycle, tab orchestration, IPC dispatch, shortcuts, RUSH windows, and chrome sync. |
| [`src/platform.rs`](src/platform.rs) | Isolated OS integrations: Linux GTK/WebKitGTK downloads, WebRTC settings, async JS dialogs, crash recovery, clipboard, folder open, and window icon decoding. |
| [`src/chrome.rs`](src/chrome.rs) | Shadow DOM browser UI: tab strip, Private Tor badge & `Rotate IP`, toolbar, omnibox, History/Bookmarks panels, RUSH picker, and WPH PiP HUD. |
| [`src/ipc.rs`](src/ipc.rs) | Typed `InboundMessage`/`OutboundMessage` serde bridge, getter-safe console forwarding, multi-frame RUSH scanner/focus runtime, and WebRTC/adblock init bridge. |
| [`src/rush.rs`](src/rush.rs) | RUSH stream candidate extractor, standalone `feather://rush-player` renderer, and `RUSH MEMORY SAVER` suspended tab HTML builder. |
| [`src/privacy_net.rs`](src/privacy_net.rs) | Private-Window-only pure-Rust `PrivateProxyRelay` (SOCKS5 `IsolateSOCKSAuth`, Tor `SIGNAL NEWNYM`, HTTP `CONNECT`, cached DoH JSON resolution). |
| [`src/settings.rs`](src/settings.rs) | Tolerant persisted settings store (`~/.config/feather/settings.json`) and `feather://settings` HTML configuration UI. |
| [`src/extension.rs`](src/extension.rs) | Built-in WebPattern Hunter HTTP analyzer, alert detector, log persistence, JSON exporter, and `feather://pattern-hunter` renderer. |
| [`src/downloads.rs`](src/downloads.rs) | Persistent download state (`Downloading`, `Completed`, `Cancelled`, `Failed`), filename sanitization, and `feather://downloads` UI. |
| [`src/tab.rs`](src/tab.rs) | `Tab` state model, back/forward history tracking, New Tab HTML renderer, and `WebKitWebProcess` crash recovery card renderer. |
| [`src/adblock.rs`](src/adblock.rs) | Lightweight ad/tracker suffix & token filter + HTTP-to-HTTPS upgrade logic. |
| [`src/permissions.rs`](src/permissions.rs) | Per-origin permission evaluation (`Ask`/`Allow`/`Deny`) for Camera, Microphone, Geolocation, and Notifications. |
| [`src/history.rs`](src/history.rs) | Deduplicated browsing history JSON persistence (`5s` window) with `.bak` corruption recovery. |
| [`src/bookmarks.rs`](src/bookmarks.rs) | Persistent bookmark store with `.bak` corruption recovery. |
| [`src/app.rs`](src/app.rs) | Generic `AppState<T>` tab collection, cycling, switching, and close semantics. |
| [`src/url.rs`](src/url.rs) | URL normalizer and DuckDuckGo/Brave/Google search fallback query builder. |
| [`src/devtools.rs`](src/devtools.rs) | Cross-platform WebView DevTools launcher. |
| [`src/lib.rs`](src/lib.rs) | Crate exports, `OFFICIAL_LOGO_SVG`, and `official_logo_data_uri()`. |

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+L` (`Cmd+L`) | Focus & select address bar |
| `Ctrl+T` (`Cmd+T`) | Open new tab & focus address bar |
| `Ctrl+Shift+T` (`Cmd+Shift+T`) | Reopen last closed tab |
| `Ctrl+W` (`Cmd+W`) / Middle-Click | Close active / clicked tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Switch next / previous tab |
| `Ctrl+1`..`Ctrl+9` (`Cmd+1`..`9`) | Jump directly to tab `1..9` |
| `Ctrl+F` (`Cmd+F`) | Find in page |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset (`100%`) |
| `Ctrl+N` (`Cmd+N`) | Open new normal window |
| `Ctrl+Shift+N` (`Cmd+Shift+N`) | Open new Private Window (Tor / Proxy / DoH scoped) |
| `Ctrl+Shift+V` | Open **RUSH Video Mode** picker (scan page & iframes) |
| `Ctrl+Shift+H` | Open `feather://pattern-hunter` (**WebPattern Hunter**) |
| `Ctrl+Shift+D` | Toggle Light / Dark mode |
| `Ctrl+H` / `Ctrl+B` / `Ctrl+J` | Open History / Bookmarks / Downloads |
| `Ctrl+D` (`Cmd+D`) | Toggle bookmark on current page |
| `Ctrl+,` (`Cmd+,`) | Open `feather://settings` |
| `F11` / `F5` / `Esc` / `F12` | Fullscreen / Reload / Stop Loading or Close Shelf / DevTools |
| `Alt+Home` / `Alt+Left` / `Alt+Right` | Go Home / Back / Forward |
| `Ctrl+Q` (`Cmd+Q`) | Quit Feather |

---

## Build, Lint & Test

```bash
# Development check & tests
cargo build
cargo test

# Strict release lint (Linux pedantic + Windows GNU cross-check)
cargo clippy --release --target x86_64-pc-windows-gnu -- -D warnings
cargo clippy --release --all-targets -- -D warnings -W clippy::pedantic

# Release test suite (43 unit + 6 integration tests)
cargo test --release

# Build release artifacts + dist/SHA256SUMS
make release
```

---

## Release Artifacts & Checksums

Prebuilt binaries for Linux (`x86_64`, GTK + WebKitGTK 4.1) and Windows (`x86_64`, Edge WebView2) are published on the [GitHub Releases](https://github.com/chriz-3656/feather-browser/releases) page alongside `SHA256SUMS`:

```bash
sha256sum -c SHA256SUMS
chmod +x feather-linux-amd64 && ./feather-linux-amd64
```

## License

Released under the [MIT License](LICENSE). Copyright © 2026 [chriz-3656](https://github.com/chriz-3656).
