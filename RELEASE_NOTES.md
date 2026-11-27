# Feather Browser v0.2.0

A lightweight, fast, privacy-focused desktop web browser written in Rust (`tao` 0.30 + `wry` 0.47) with OS-native WebView rendering, zero Electron/Chromium bloat (~1.6–1.7 MB binaries), Private-Window Tor/DoH anonymity, and **RUSH** Video Mode.

---

## Highlights in `v0.2.0`

### 1. RUSH Video Mode (`Ctrl+Shift+V` / Lightning Toolbar Icon)
* **Full Detach + Tab Suspend (Direct & HLS `.m3u8`/`.mp4`/`.webm` Streams)**: Pop detected HTML5/HLS videos out into a dedicated `feather://rush-player` cinema window with Play/Pause, `-10s`/`+10s`, Seek, Volume/Mute, `0.5x–2.0x` Speed, Fullscreen, and **Restore Original Tab** — optionally unloading heavy origin pages into a lightweight **RUSH MEMORY SAVER** placeholder.
* **Video-Only Focus Mode (`blob:` / MSE & `<iframe>` Embeds)**: Strips sidebars, clutter cards, footers, and nonessential page images around the live `<video>` or nested `<iframe>` player while preserving `MediaSource` pipelines and mounting a floating **RUSH Focus** control HUD.

### 2. Private Window Tor, SOCKS5/HTTP Proxy, Encrypted DNS & WebRTC Guard (`Ctrl+Shift+N`)
* Scoped **strictly to Private Windows** so Normal Windows stay fast and direct.
* Supports local **Tor SOCKS5** with `IsolateSOCKSAuth` + 1-click **Rotate IP** (`Tor c#N` badge + `ControlPort SIGNAL NEWNYM`), custom **SOCKS5**, **HTTP CONNECT**, **DNS-over-HTTPS** (Cloudflare, Quad9, Custom JSON endpoint), and **WebRTC IP-leak protection**.

### 3. Security, Performance & Reliability Fixes
* **Built-in Ad/Tracker Blocker**, optional **HTTPS-Only**, **Website Animation Blocker**, and **Heavy Animated Element Paused Mode**.
* **Per-Origin Device Permissions** (Camera, Microphone, Geolocation, Notifications), **Live Downloads Queue (`Ctrl+J`)**, and **WebPattern Hunter PiP (`Ctrl+Shift+H`)**.
* Fixed getter-invoking `console.log` traps triggering site `disable-devtool` redirects/blanking, scoped top-frame observers away from third-party iframes, and added `WebKitWebProcess` crash-recovery cards.
* Cleanly modularized Rust architecture across 19 source modules (**0 `unsafe` blocks**, **0 pedantic clippy warnings**, **40/40 unit tests + 6/6 integration tests passing**).

---

## Release Artifacts

| Artifact | Platform | Architecture | Size | SHA-256 |
| :--- | :--- | :--- | :--- | :--- |
| `feather-linux-amd64` | Linux (`WebKitGTK 4.1`) | `x86_64` | `1.7 MB` | `fc26dd7d3f313e6078e65384a01c1828351b516cdd773d5deafd1d8c460d1bdb` |
| `feather-windows-amd64.exe` | Windows (`WebView2`) | `x86_64` | `1.6 MB` | `be2e4fd0e8ae17f6685c5922abbe714eeea7264b5604b0ef4f6f10bce0d13aae` |
| `SHA256SUMS` | Checksums | All | `178 B` | Verified SHA-256 digests |

Verify integrity after downloading:
```bash
sha256sum -c SHA256SUMS
```

See [CHANGELOG.md](CHANGELOG.md) for the full list of changes and [README.md](README.md) for documentation and keyboard shortcuts.
