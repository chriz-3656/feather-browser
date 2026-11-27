//! RUSH video extraction, dedicated playback window rendering, and tab suspension helpers.
//!
//! Supports two complementary playback & memory-saving modes:
//! 1. **Full Detach + Tab Suspend**: extracts direct HTML5/HLS media streams into a dedicated,
//!    lightweight [`render_player_html`] playback window and optionally replaces the heavy origin
//!    page with [`render_suspended_tab_html`] to free JS heap and decoded page assets.
//! 2. **Video-Only Focus Mode**: keeps `blob:` / `MediaSource` (MSE) streams alive inside their
//!    origin context while hiding/stripping nonessential page UI and displaying lightweight controls.

use crate::extension::RequestEntry;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Synthetic internal URL displayed in the address bar of a detached RUSH playback window.
pub const RUSH_PLAYER_URL: &str = "feather://rush-player";

/// Playback parameters passed when detaching a direct/HLS stream into a dedicated RUSH window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RushDetachRequest {
    pub url: String,
    pub source_url: String,
    pub title: String,
    pub current_time: f64,
    pub playback_rate: f64,
    pub volume: f64,
    pub muted: bool,
    pub suspend_origin: bool,
}

/// Metadata for a direct or HLS stream discovered in recent network telemetry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RushStreamCandidate {
    pub url: String,
    pub hostname: String,
    pub kind_label: String,
    pub is_hls: bool,
}

/// Reference back to the source browser tab when a RUSH Player window was detached from it.
#[derive(Debug, Clone)]
pub struct RushOriginRef {
    pub window_id_hash: String,
    pub tab_id: u64,
    pub source_url: String,
}

/// Escape HTML special characters so untrusted URLs/titles cannot break out of text/attribute nodes.
#[must_use]
pub fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Returns `true` if `url` and/or `content_type` points to a direct video file or HLS/DASH manifest.
#[must_use]
pub fn is_media_stream_url(url: &str, content_type: &str) -> bool {
    let low_url = url.to_ascii_lowercase();
    if !low_url.starts_with("http://") && !low_url.starts_with("https://") {
        return false;
    }
    let path_part = low_url.split(['?', '#']).next().unwrap_or("");
    let ext_match = std::path::Path::new(path_part)
        .extension()
        .is_some_and(|ext| {
            ext.eq_ignore_ascii_case("m3u8")
                || ext.eq_ignore_ascii_case("mp4")
                || ext.eq_ignore_ascii_case("webm")
                || ext.eq_ignore_ascii_case("m4v")
                || ext.eq_ignore_ascii_case("mov")
                || ext.eq_ignore_ascii_case("mpd")
        });
    let low_ct = content_type.to_ascii_lowercase();
    let ct_match = low_ct.starts_with("video/")
        || low_ct.contains("mpegurl")
        || low_ct.contains("dash+xml");
    ext_match || ct_match
}

/// Extract up to `limit` unique direct/HLS media stream candidates from captured network logs.
#[must_use]
pub fn collect_network_streams(
    logs: &[&RequestEntry],
    limit: usize,
) -> Vec<RushStreamCandidate> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in logs {
        if out.len() >= limit {
            break;
        }
        if !is_media_stream_url(&entry.url, &entry.content_type) {
            continue;
        }
        if !seen.insert(entry.url.clone()) {
            continue;
        }
        let path_part = entry.url.split(['?', '#']).next().unwrap_or("");
        let ext = std::path::Path::new(path_part).extension();
        let is_hls = ext.is_some_and(|e| e.eq_ignore_ascii_case("m3u8"))
            || entry.content_type.to_ascii_lowercase().contains("mpegurl");
        let kind_label = if is_hls {
            "HLS".to_string()
        } else if ext.is_some_and(|e| e.eq_ignore_ascii_case("webm")) {
            "WebM".to_string()
        } else if ext.is_some_and(|e| e.eq_ignore_ascii_case("mpd")) {
            "DASH".to_string()
        } else {
            "Direct".to_string()
        };
        out.push(RushStreamCandidate {
            url: entry.url.clone(),
            hostname: entry.hostname.clone(),
            kind_label,
            is_hls,
        });
    }
    out
}

const RUSH_PLAYER_CSS: &str = r#"
  * { box-sizing: border-box; }
  html, body {
    margin: 0; padding: 0; width: 100%; height: 100%;
    background: #09090b; color: #f4f4f5; overflow: hidden;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: flex; flex-direction: column;
  }
  .top-hud {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 8px 14px; background: #121217; border-bottom: 1px solid #24242c;
    font-size: 13px; flex-shrink: 0;
  }
  .brand { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .brand img { width: 20px; height: 20px; flex-shrink: 0; }
  .badge {
    padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 700;
    background: #10b981; color: #052e16; flex-shrink: 0;
  }
  .title { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: #e4e4e7; font-weight: 600; }
  .hud-actions { display: flex; gap: 8px; align-items: center; flex-shrink: 0; }
  .btn {
    height: 30px; padding: 0 11px; border-radius: 7px; border: 1px solid #30303a;
    background: #1c1c23; color: #f4f4f5; font-size: 12px; font-weight: 600; cursor: pointer;
  }
  .btn:hover { background: #272730; }
  .btn.primary { background: #10b981; border-color: #10b981; color: #052e16; }
  .stage {
    position: relative; flex: 1; display: flex; align-items: center; justify-content: center;
    background: #000000; min-height: 0;
  }
  video { width: 100%; height: 100%; max-height: 100%; object-fit: contain; outline: none; }
  .status-banner {
    position: absolute; bottom: 72px; left: 50%; transform: translateX(-50%);
    padding: 8px 14px; border-radius: 8px; background: rgba(24,24,27,0.92);
    border: 1px solid #3f3f46; font-size: 12.5px; color: #fca5a5; display: none;
    max-width: 85%; text-align: center;
  }
  .status-banner.show { display: block; }
  .controls {
    display: flex; align-items: center; gap: 8px; padding: 8px 14px;
    background: #121217; border-top: 1px solid #24242c; flex-shrink: 0;
  }
  .seek { flex: 1; accent-color: #10b981; cursor: pointer; }
  .vol { width: 80px; accent-color: #10b981; cursor: pointer; }
  .time { font-variant-numeric: tabular-nums; font-size: 12px; color: #a1a1aa; min-width: 95px; text-align: center; }
  select {
    height: 28px; border-radius: 6px; border: 1px solid #30303a;
    background: #1c1c23; color: #f4f4f5; font-size: 12px; font-weight: 600;
    padding: 0 10px; -webkit-appearance: none; appearance: none; color-scheme: dark; cursor: pointer;
  }
  select option { background: #1c1c23; color: #f4f4f5; }
"#;

const RUSH_PLAYER_JS: &str = r#"
  (function() {
    var b = document.body;
    var v = document.getElementById("rush-video");
    var playBtn = document.getElementById("rush-play");
    var seekEl = document.getElementById("rush-seek");
    var timeEl = document.getElementById("rush-time");
    var muteBtn = document.getElementById("rush-mute");
    var volEl = document.getElementById("rush-vol");
    var speedEl = document.getElementById("rush-speed");
    var statusEl = document.getElementById("rush-status");
    var streamUrl = b.dataset.stream || "";
    var sourceUrl = b.dataset.source || "";
    var startAt = parseFloat(b.dataset.start || "0") || 0;
    var initRate = parseFloat(b.dataset.rate || "1") || 1;
    var initVol = parseFloat(b.dataset.vol || "1");
    var initMuted = (b.dataset.muted === "true");
    function fmt(sec) {
      if (!isFinite(sec) || sec < 0) return "0:00";
      sec = Math.floor(sec);
      var m = Math.floor(sec / 60), s = sec % 60;
      var h = Math.floor(m / 60); m = m % 60;
      if (h > 0) return h + ":" + String(m).padStart(2, "0") + ":" + String(s).padStart(2, "0");
      return m + ":" + String(s).padStart(2, "0");
    }
    function syncLayoutHeight() {
      var mt = parseInt(window.getComputedStyle(b).marginTop || "0", 10) || 0;
      b.style.height = mt > 0 ? ("calc(100vh - " + mt + "px)") : "100vh";
    }
    function syncUi() {
      syncLayoutHeight();
      playBtn.textContent = v.paused ? "Play" : "Pause";
      muteBtn.textContent = (v.muted || v.volume === 0) ? "Unmute" : "Mute";
      volEl.value = String(v.muted ? 0 : v.volume);
      var dur = isFinite(v.duration) && v.duration > 0 ? v.duration : 0;
      seekEl.max = String(dur || 100);
      seekEl.value = String(dur ? v.currentTime : 0);
      timeEl.textContent = fmt(v.currentTime) + " / " + (dur ? fmt(dur) : "Live");
    }
    v.src = streamUrl;
    v.playbackRate = initRate;
    speedEl.value = String(initRate);
    if (isFinite(initVol)) v.volume = Math.max(0, Math.min(1, initVol));
    v.muted = initMuted;
    v.addEventListener("loadedmetadata", function() {
      if (startAt > 0.5 && isFinite(v.duration) && startAt < v.duration) {
        try { v.currentTime = startAt; } catch (_) {}
      }
      v.playbackRate = initRate;
      v.play().catch(function() {});
      syncUi();
    });
    v.addEventListener("timeupdate", syncUi);
    v.addEventListener("play", syncUi);
    v.addEventListener("pause", syncUi);
    v.addEventListener("volumechange", syncUi);
    v.addEventListener("error", function() {
      statusEl.textContent = "Stream blocked or token-locked outside original tab. Click Restore Original Tab or use Video-Only Focus Mode.";
      statusEl.classList.add("show");
      v.controls = true;
    });
    playBtn.addEventListener("click", function() {
      if (v.paused) v.play().catch(function() {}); else v.pause();
    });
    document.getElementById("rush-back10").addEventListener("click", function() {
      v.currentTime = Math.max(0, (v.currentTime || 0) - 10);
    });
    document.getElementById("rush-fwd10").addEventListener("click", function() {
      v.currentTime = (v.currentTime || 0) + 10;
    });
    seekEl.addEventListener("input", function() {
      var t = parseFloat(seekEl.value);
      if (isFinite(t)) v.currentTime = t;
    });
    muteBtn.addEventListener("click", function() { v.muted = !v.muted; });
    volEl.addEventListener("input", function() {
      v.muted = false;
      v.volume = parseFloat(volEl.value) || 0;
    });
    speedEl.addEventListener("change", function() {
      v.playbackRate = parseFloat(speedEl.value) || 1;
    });
    document.getElementById("rush-fs").addEventListener("click", function() {
      if (document.fullscreenElement) document.exitFullscreen().catch(function() {});
      else if (v.requestFullscreen) v.requestFullscreen().catch(function() {});
    });
    document.getElementById("rush-restore-btn").addEventListener("click", function() {
      if (window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(JSON.stringify({ type: "RushRestoreTab", url: sourceUrl }));
      }
    });
    window.addEventListener("resize", syncLayoutHeight);
    syncUi();
  })();
"#;

/// Render the lightweight standalone RUSH playback window HTML for a detached stream.
#[must_use]
pub fn render_player_html(req: &RushDetachRequest, incognito: bool) -> String {
    let display_title = if req.title.trim().is_empty() {
        "Feather RUSH Player"
    } else {
        req.title.trim()
    };
    let safe_title = escape_html(display_title);
    let safe_stream = escape_html(&req.url);
    let safe_source = escape_html(&req.source_url);
    let mode_tag = if incognito { "Private RUSH" } else { "RUSH Player" };
    let safe_rate = if req.playback_rate.is_finite() && (0.25..=4.0).contains(&req.playback_rate) {
        req.playback_rate
    } else {
        1.0
    };
    let safe_vol = if req.volume.is_finite() && (0.0..=1.0).contains(&req.volume) {
        req.volume
    } else {
        1.0
    };
    let safe_time = if req.current_time.is_finite() && req.current_time >= 0.0 {
        req.current_time
    } else {
        0.0
    };
    let muted_str = if req.muted { "true" } else { "false" };
    let logo_uri = escape_html(&crate::official_logo_data_uri());

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{safe_title} — RUSH Player</title>
<style>{RUSH_PLAYER_CSS}</style>
</head>
<body data-stream="{safe_stream}" data-source="{safe_source}" data-start="{safe_time:.3}" data-rate="{safe_rate:.2}" data-vol="{safe_vol:.2}" data-muted="{muted_str}">
  <div class="top-hud">
    <div class="brand">
      <img src="{logo_uri}" alt="Feather">
      <span class="badge">{mode_tag}</span>
      <span class="title">{safe_title}</span>
    </div>
    <div class="hud-actions">
      <button id="rush-restore-btn" class="btn" type="button">Restore Original Tab</button>
    </div>
  </div>
  <div class="stage">
    <video id="rush-video" playsinline autoplay preload="auto"></video>
    <div id="rush-status" class="status-banner"></div>
  </div>
  <div class="controls">
    <button id="rush-play" class="btn primary" type="button">Pause</button>
    <button id="rush-back10" class="btn" type="button">-10s</button>
    <button id="rush-fwd10" class="btn" type="button">+10s</button>
    <input id="rush-seek" class="seek" type="range" min="0" max="100" step="0.1" value="0">
    <span id="rush-time" class="time">0:00 / 0:00</span>
    <button id="rush-mute" class="btn" type="button">Mute</button>
    <input id="rush-vol" class="vol" type="range" min="0" max="1" step="0.05" value="1">
    <select id="rush-speed" title="Playback Speed">
      <option value="0.5">0.5x</option>
      <option value="0.75">0.75x</option>
      <option value="1">1.0x</option>
      <option value="1.25">1.25x</option>
      <option value="1.5">1.5x</option>
      <option value="2">2.0x</option>
    </select>
    <button id="rush-fs" class="btn" type="button">Fullscreen</button>
  </div>
  <script>{RUSH_PLAYER_JS}</script>
</body>
</html>"#
    )
}

/// Render an ultra-lightweight placeholder replacing a suspended origin tab to reclaim RAM.
#[must_use]
pub fn render_suspended_tab_html(url: &str, title: &str) -> String {
    let safe_url = escape_html(url);
    let safe_title = escape_html(if title.trim().is_empty() {
        url
    } else {
        title.trim()
    });
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>[Suspended] {safe_title}</title>
<style>
  html, body {{
    margin: 0; padding: 0; min-height: 100vh;
    background: #101014; color: #f4f4f5;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: flex; align-items: center; justify-content: center;
  }}
  .card {{
    max-width: 500px; width: 90%; padding: 28px;
    background: #18181f; border: 1px solid #2b2b36; border-radius: 14px;
    box-shadow: 0 12px 30px rgba(0,0,0,0.45);
  }}
  .pill {{
    display: inline-block; padding: 3px 9px; border-radius: 999px;
    background: rgba(16,185,129,0.16); color: #34d399; border: 1px solid #10b981;
    font-size: 11px; font-weight: 700; margin-bottom: 10px;
  }}
  h1 {{ margin: 0 0 8px; font-size: 19px; }}
  p {{ margin: 0 0 14px; color: #a1a1aa; font-size: 13.5px; line-height: 1.5; word-break: break-word; }}
  code {{ background: #24242d; padding: 2px 6px; border-radius: 5px; color: #e4e4e7; font-size: 12px; }}
  button {{
    height: 36px; padding: 0 16px; border-radius: 8px; border: none;
    background: #10b981; color: #052e16; font-size: 13.5px; font-weight: 700; cursor: pointer;
  }}
</style>
</head>
<body>
  <div class="card">
    <span class="pill">RUSH MEMORY SAVER</span>
    <h1>Origin page suspended</h1>
    <p>Video playback was moved to the dedicated RUSH Player window. Heavy page scripts, layout DOM, and decoded images for <code>{safe_url}</code> have been unloaded to save RAM.</p>
    <button id="rush-resume-btn" type="button" data-url="{safe_url}" onclick="if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify({{ type: 'Navigate', value: this.dataset.url || '' }}));">Resume Original Page</button>
  </div>
</body>
</html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::RequestEntry;

    fn mock_entry(url: &str, ct: &str) -> RequestEntry {
        RequestEntry {
            id: "1".to_string(),
            timestamp: 1,
            time_formatted: "00:00:01".to_string(),
            url: url.to_string(),
            hostname: "cdn.example.com".to_string(),
            pathname: "/video.mp4".to_string(),
            query: std::collections::HashMap::new(),
            method: "GET".to_string(),
            status: 200,
            content_type: ct.to_string(),
            content_length: 0,
            server: String::new(),
            is_file: true,
            is_storage: false,
            is_payment: false,
            is_api: false,
            secrets: Vec::new(),
            emails: Vec::new(),
            ips: Vec::new(),
            jwt_tokens: Vec::new(),
            patterns: crate::extension::PatternFlags::default(),
            matches: crate::extension::ExtractedMatches::default(),
            headers: std::collections::HashMap::new(),
            alert_type: None,
            alert_message: None,
            alert_types: Vec::new(),
        }
    }

    #[test]
    fn detects_direct_and_hls_streams_only() {
        assert!(is_media_stream_url("https://cdn.example.com/master.m3u8?token=1", ""));
        assert!(is_media_stream_url("https://cdn.example.com/movie.mp4", ""));
        assert!(is_media_stream_url("https://cdn.example.com/play", "video/mp4"));
        assert!(is_media_stream_url(
            "https://cdn.example.com/live",
            "application/vnd.apple.mpegurl"
        ));
        assert!(!is_media_stream_url("blob:https://example.com/123", "video/mp4"));
        assert!(!is_media_stream_url("https://example.com/app.js", "application/javascript"));
    }

    #[test]
    fn collect_network_streams_deduplicates_and_labels() {
        let e1 = mock_entry("https://cdn.example.com/a.m3u8?k=1", "");
        let e2 = mock_entry("https://cdn.example.com/a.m3u8?k=1", "");
        let e3 = mock_entry("https://cdn.example.com/b.mp4", "video/mp4");
        let e4 = mock_entry("https://cdn.example.com/style.css", "text/css");
        let refs = vec![&e1, &e2, &e3, &e4];
        let streams = collect_network_streams(&refs, 10);
        assert_eq!(streams.len(), 2);
        assert_eq!(streams[0].kind_label, "HLS");
        assert!(streams[0].is_hls);
        assert_eq!(streams[1].kind_label, "Direct");
        assert!(!streams[1].is_hls);
    }

    #[test]
    fn player_and_suspended_pages_escape_untrusted_inputs() {
        let req = RushDetachRequest {
            url: "https://cdn.example.com/v.mp4?a=1&b=<script>".to_string(),
            source_url: "https://site.example.com/?x=\"quoted\"".to_string(),
            title: "My <Show>".to_string(),
            current_time: 42.5,
            playback_rate: 1.25,
            volume: 0.8,
            muted: false,
            suspend_origin: true,
        };
        let player = render_player_html(&req, true);
        assert!(player.contains("Private RUSH"));
        assert!(player.contains("data-start=\"42.500\""));
        assert!(player.contains("data-rate=\"1.25\""));
        assert!(player.contains("&lt;script&gt;"));
        assert!(player.contains("&quot;quoted&quot;"));

        let susp = render_suspended_tab_html(&req.source_url, "Site <Title>");
        assert!(susp.contains("RUSH MEMORY SAVER"));
        assert!(susp.contains("Site &lt;Title&gt;"));
        assert!(susp.contains("Resume Original Page"));
    }
}
