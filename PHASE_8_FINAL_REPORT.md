# Phase 8 Final Report — Feather Browser

## Release Artifacts (`dist/`)

Built via `make release` with `[profile.release]` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`):

| Artifact | Target | Size | SHA-256 (`dist/SHA256SUMS`) | Status |
| --- | --- | --- | --- | --- |
| `dist/feather-linux-amd64` | `x86_64-unknown-linux-gnu` | 1.2 MB | `c7477cc31f9a23beb4b8af412deaaa6b8fffda58f30d77bfc27b19a11a19ee73` | Built & verified on Linux |
| `dist/feather-windows-amd64.exe` | `x86_64-pc-windows-gnu` | 1.1 MB | `ce752790b3411d49cb54e4c729c98cbcaa45123c90c554c84cd237c013589d83` | Cross-compiled via MinGW-w64; runtime not executed on Linux host |
| `dist/feather-linux-arm64` | `aarch64-unknown-linux-gnu` | — | — | Deferred: requires `aarch64` `libwebkit2gtk-4.1-dev` sysroot (`pkg-config` cross-sysroot not installed on host) |
| `dist/feather-darwin-amd64` | `x86_64-apple-darwin` | — | — | Deferred: requires macOS host / Apple Xcode SDK (`WKWebView` frameworks unavailable on Linux) |
| `dist/feather-darwin-arm64` | `aarch64-apple-darwin` | — | — | Deferred: requires macOS host / Apple Xcode SDK (`WKWebView` frameworks unavailable on Linux) |

Idempotency check: running `make release` twice produced an identical `dist/SHA256SUMS` (`diff -u` returned exit code 0).

## Measured Runtime Metrics (`./dist/feather-linux-amd64`)

Measured headless under `xvfb-run` on Debian Trixie (`x86_64`) with a clean `XDG_CONFIG_HOME` directory:

- **Binary size**: `1.2 MB` (`feather-linux-amd64`), `1.1 MB` (`feather-windows-amd64.exe`) — well under the `< 10 MB` target.
- **Cold start to mapped 1200x800 window**: `115 ms` (`< 400 ms` target). First WebKitGTK `NavigationCompleted` for the new-tab HTML fired ~`589 ms` after `Starting Feather` under software rendering.
- **Idle RAM (`ps -o rss=`)**: `172320 KB` (~`168.3 MB`) under `xvfb-run` (WebKitGTK + Mesa `llvmpipe` software GL mapped into the UI process). This exceeds the `< 50 MB` Linux target under Xvfb software compositing; on a native GPU desktop compositor or without software GL, WebKitGTK baseline RSS differs, and reducing baseline RSS further would require disabling compositing or switching away from WebKitGTK.
- **Fresh user config creation**: `./dist/feather-linux-amd64` created `$XDG_CONFIG_HOME/feather/settings.json` (`257 bytes`) automatically on first launch and exited with code `0`.
- **Multi-tab & 50-tab loop RSS (debug build in Phase 4)**:
  - 10 concurrent tabs RSS: `220756 KB` (~`215.6 MB`, `< 300 MB` target).
  - After 50-tab open/close loop RSS: `166992 KB` (~`163.1 MB`, down from 10-tab peak; ~`16 MB` above 150 MB due to WebKitGTK/Mesa baseline + glibc arena retention).

## Verification Summary

- `./dist/feather-linux-amd64 --version` -> `feather 0.1.0 (target: x86_64-unknown-linux-gnu, platform: linux/x86_64)`.
- `cargo clippy --release --all-targets -- -D warnings -W clippy::pedantic` -> exited `0` with zero warnings.
- `cargo test --release` -> `24` unit tests (`src/lib.rs`) + `4` integration tests (`tests/integration.rs`) = `28 passed; 0 failed`.
- `docker build -f Dockerfile.test -t feather-test . && docker run --rm feather-test` -> `28 passed; 0 failed`.
  - Note on `Dockerfile.test`: uses `FROM rust:slim` instead of `rust:1.80-slim` because transitive dependency `icu_properties_data v2.4.0` requires `edition = "2024"` (Cargo >= 1.85), and starts `Xvfb :99` directly because `xvfb-run` hangs on `RLIMIT_NOFILE` / `SIGUSR1` inside unprivileged Docker containers.

## Deferred / Host-Blocked Items

1. **`linux-arm64`, `darwin-amd64`, `darwin-arm64` artifacts**: `Makefile` targets (`linux-arm64` via `cargo-zigbuild`, `darwin-amd64`, `darwin-arm64`) and `build.rs` `.icns` generation are implemented, but actual binary compilation for those 3 targets requires an `aarch64` WebKitGTK sysroot and a macOS Xcode SDK respectively.
2. **Code signing & auto-updater**: Explicitly out of scope per specification; signing commands are documented in `README.md`.
