# Feather Browser v0.3.0

A lightweight, fast, privacy-focused desktop web browser written in Rust (`tao` 0.30 + `wry` 0.47) with OS-native WebView rendering, dedicated stacked browser chrome, Private-Window Tor/DoH anonymity, and **RUSH** Video Mode.

---

## Highlights in `v0.3.0`

### 1. Isolated Browser Chrome Architecture (Zero Website DOM Clutter)
* Replaced page-injected `#feather-chrome` DOM bars with a dedicated `chrome_webview` stacked cleanly above content tabs (`84px` normal, `128px` expanded shelf, `0px` fullscreen) with pixel-accurate GTK `Fixed` layout positioning.
* Eliminates disappearing chrome during page loads, `100vh`/`position: fixed` site overlaps, CSP issues, and site CSS interference.
* Streamlined the toolbar to match a modern desktop browser: Tab strip with middle-click close + Nav bar (`←`, `→`, `↻/✕`, Omnibox with HTTPS icon & Bookmark `★`, plus `RUSH`, `Downloads`, `Private Window`, and `☰ Menu`).

### 2. Core Browser Polish & Productivity
* **Live SPA Omnibox**: Real-time `pushState`/`replaceState` URL updates via `connect_uri_notify` (`UserEvent::UriChanged`).
* **Find in Page (`Ctrl+F`)**: Native `WebKitGTK` `FindController` highlight & Next/Prev search shelf.
* **Reopen Closed Tab (`Ctrl+Shift+T`)**, **Zoom (`Ctrl+` / `Ctrl-` / `Ctrl+0`)**, **Stop Loading (`Esc` / `✕`)**, and **Auto-Focused Omnibox** on New Tab (`Ctrl+T`).
* Dedicated **`feather://history`** (`Ctrl+H`) & **`feather://bookmarks`** (`Ctrl+B`) pages with search filtering and item removal.
* Quieter, faster defaults (`webpattern_hunter_enabled = false`, `block_heavy_animations = false` by default, both user-toggleable in `feather://settings`), expanded popunder/adblock domains, and CLI URL + `--private` launch support.
* **0 `unsafe` blocks**, **0 pedantic clippy warnings** (Linux & Windows targets), **43 unit tests + 6 integration tests passing**, and verified headless Xvfb end-to-end tests.

---

## Release Artifacts

| Artifact | Platform | Architecture | Size | SHA-256 |
| :--- | :--- | :--- | :--- | :--- |
| `feather-linux-amd64` | Linux (`WebKitGTK 4.1`) | `x86_64` | `1.7 MB` | `83d46df0a27cfe86caa608d7501798f8bd1de3969bb9b22884bfb23005b1d174` |
| `feather-windows-amd64.exe` | Windows (`WebView2`) | `x86_64` | `1.6 MB` | `308c34202be460c2ae2ae3a5c8c92bc2f6c38a7cd504717043b51d7fb3e25d8a` |
| `SHA256SUMS` | Checksums | All | `178 B` | Verified SHA-256 digests |

Verify integrity after downloading:
```bash
sha256sum -c SHA256SUMS
```

See [CHANGELOG.md](CHANGELOG.md) for full details and [README.md](README.md) for documentation and shortcuts.
