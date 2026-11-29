use crate::settings::{Settings, ThemeMode};

/// Render the default HTML loaded into newly opened tabs, styled with solid theme, shortcuts, widgets & customization popup.
#[must_use]
pub fn render_new_tab_html(settings: &Settings, custom_wallpaper: Option<&str>) -> String {
    let theme_class = match settings.theme {
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "",
    };
    let (body_class, bg_css) = wallpaper_style(settings, custom_wallpaper);
    let homepage_json = serde_json::to_string(&settings.homepage)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");
    let wallpaper_json = serde_json::to_string(&settings.wallpaper)
        .unwrap_or_else(|_| "\"aurora\"".to_string())
        .replace("</", "<\\/");
    let accent_css = if settings.homepage.accent_color.starts_with('#') {
        settings.homepage.accent_color.as_str()
    } else {
        "#10b981"
    };

    NEW_TAB_HTML_TEMPLATE
        .replace("{{THEME_CLASS}}", theme_class)
        .replace("{{BODY_CLASS}}", body_class)
        .replace("{{WALLPAPER_CSS}}", &bg_css)
        .replace("{{ACCENT}}", accent_css)
        .replace("{{HOMEPAGE_JSON}}", &homepage_json)
        .replace("{{WALLPAPER_JSON}}", &wallpaper_json)
        .replace("{{LOGO_SVG}}", crate::OFFICIAL_LOGO_SVG)
}

fn wallpaper_style(settings: &Settings, custom_wallpaper: Option<&str>) -> (&'static str, String) {
    let preset = settings.wallpaper.as_str();
    let custom_solid = match settings.theme {
        ThemeMode::Dark => &settings.homepage.custom_bg_dark,
        ThemeMode::Light => &settings.homepage.custom_bg_light,
    };
    if !custom_solid.is_empty() && preset != "custom" {
        let safe = custom_solid.replace('"', "").replace([';', '\n', '\r'], "");
        return ("wp-fixed", format!("background: {safe};"));
    }

    match preset {
        "none" => ("wp-none", String::new()),
        "ocean" => ("wp-fixed", "background: #1c1c21;".to_string()),
        "sunset" => ("wp-fixed", "background: #241c1a;".to_string()),
        "midnight" => ("wp-fixed", "background: #09090b;".to_string()),
        "custom" => {
            if let Some(data) = custom_wallpaper {
                let sanitized = data.replace('"', "%22").replace(['\n', '\r'], "");
                (
                    "wp-fixed",
                    format!(
                        "background-image: url(\"{sanitized}\"); background-size: cover; background-position: center; background-repeat: no-repeat;"
                    ),
                )
            } else {
                ("wp-aurora", String::new())
            }
        }
        _ => {
            if preset.starts_with("http://")
                || preset.starts_with("https://")
                || preset.starts_with("data:image/")
            {
                let sanitized = preset.replace('"', "%22");
                (
                    "wp-fixed",
                    format!(
                        "background-image: url(\"{sanitized}\"); background-size: cover; background-position: center; background-repeat: no-repeat;"
                    ),
                )
            } else {
                ("wp-aurora", String::new())
            }
        }
    }
}

const NEW_TAB_HTML_TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="en" class="{{THEME_CLASS}}">
<head>
  <meta charset="utf-8">
  <title>New Tab</title>
  <style>
    :root {
      --surface: #ffffff;
      --surface-soft: #e4e4e7;
      --border: #d4d4d8;
      --text: #18181b;
      --muted: #71717a;
      --input-bg: #ffffff;
      --accent: {{ACCENT}};
      --shadow: rgba(0, 0, 0, 0.12);
    }
    html.dark {
      color-scheme: dark;
      --surface: #18181b;
      --surface-soft: #222226;
      --border: #2e2e35;
      --text: #f4f4f5;
      --muted: #a1a1aa;
      --input-bg: #18181b;
      --shadow: rgba(0, 0, 0, 0.55);
    }
    * { box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      color: var(--text);
      {{WALLPAPER_CSS}}
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      min-height: calc(100vh - 104px);
      margin: 0;
      padding: 28px 20px 64px;
    }
    body.wp-none { background: #f4f4f5; }
    html.dark body.wp-none { background: #111113; }
    body.wp-aurora { background: #f4f4f5; }
    html.dark body.wp-aurora { background: #111113; }

    .top-widgets {
      display: flex;
      align-items: center;
      justify-content: center;
      gap: 18px;
      margin-bottom: 24px;
      flex-wrap: wrap;
    }
    .widget-pill {
      display: flex;
      align-items: center;
      gap: 10px;
      padding: 8px 16px;
      border-radius: 999px;
      background: var(--surface);
      border: 1px solid var(--border);
      font-size: 13px;
    }
    .widget-clock-time { font-size: 20px; font-weight: 700; letter-spacing: 0.02em; }
    .widget-muted { color: var(--muted); font-size: 12px; }
    .hidden { display: none !important; }

    .brand-row {
      display: flex;
      align-items: center;
      gap: 12px;
      margin-bottom: 22px;
    }
    .brand-row svg { width: 44px; height: 44px; display: block; flex-shrink: 0; }
    .brand-row h1 { font-size: 34px; font-weight: 700; margin: 0; letter-spacing: -0.02em; }

    .search-form {
      display: flex;
      align-items: center;
      gap: 8px;
      width: 100%;
      max-width: 580px;
      margin-bottom: 28px;
      background: var(--input-bg);
      border: 1px solid var(--border);
      border-radius: 999px;
      padding: 5px 6px 5px 16px;
      box-shadow: 0 4px 14px var(--shadow);
    }
    .search-form:focus-within { border-color: var(--accent); }
    .search-form svg { color: var(--muted); flex-shrink: 0; }
    .search-form input {
      flex: 1;
      height: 36px;
      border: none;
      background: transparent;
      color: var(--text);
      font-size: 15px;
      outline: none;
      min-width: 0;
    }
    .search-form button.go {
      height: 36px;
      padding: 0 20px;
      border: none;
      border-radius: 999px;
      background: var(--accent);
      color: #ffffff;
      font-size: 13.5px;
      font-weight: 600;
      cursor: pointer;
    }

    .shortcuts-grid {
      display: flex;
      flex-wrap: wrap;
      justify-content: center;
      gap: 14px;
      max-width: 660px;
    }
    .sc-tile {
      position: relative;
      width: 84px;
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 7px;
      padding: 10px 6px;
      border-radius: 12px;
      text-decoration: none;
      color: var(--text);
      cursor: pointer;
      background: transparent;
      border: 1px solid transparent;
    }
    .sc-tile:hover {
      background: var(--surface);
      border-color: var(--border);
    }
    .sc-icon-box {
      width: 44px;
      height: 44px;
      border-radius: 12px;
      background: var(--surface);
      border: 1px solid var(--border);
      display: flex;
      align-items: center;
      justify-content: center;
      overflow: hidden;
    }
    .sc-icon-box img { width: 24px; height: 24px; object-fit: contain; }
    .sc-fallback {
      width: 26px;
      height: 26px;
      border-radius: 7px;
      background: var(--accent);
      color: #ffffff;
      font-weight: 700;
      font-size: 13px;
      display: flex;
      align-items: center;
      justify-content: center;
    }
    .sc-name {
      font-size: 12px;
      color: var(--text);
      max-width: 76px;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
      text-align: center;
    }
    .sc-del {
      position: absolute;
      top: 3px;
      right: 3px;
      width: 18px;
      height: 18px;
      border: 1px solid var(--border);
      border-radius: 50%;
      background: var(--surface);
      color: var(--muted);
      font-size: 11px;
      line-height: 1;
      display: none;
      align-items: center;
      justify-content: center;
      cursor: pointer;
      padding: 0;
    }
    .sc-tile:hover .sc-del { display: inline-flex; }
    .sc-del:hover { color: #ef4444; border-color: #ef4444; }

    .pencil-fab {
      position: fixed;
      right: 18px;
      bottom: 18px;
      width: 40px;
      height: 40px;
      border-radius: 50%;
      border: 1px solid var(--border);
      background: var(--surface);
      color: var(--text);
      display: inline-flex;
      align-items: center;
      justify-content: center;
      cursor: pointer;
      box-shadow: 0 4px 12px var(--shadow);
      z-index: 40;
    }
    .pencil-fab:hover { border-color: var(--accent); color: var(--accent); }

    .popup-win {
      position: fixed;
      right: 18px;
      bottom: 66px;
      width: 332px;
      max-height: calc(100vh - 180px);
      overflow-y: auto;
      background: var(--surface);
      color: var(--text);
      border: 1px solid var(--border);
      border-radius: 14px;
      padding: 14px 15px;
      box-shadow: 0 10px 26px var(--shadow);
      z-index: 41;
      display: none;
      flex-direction: column;
      gap: 12px;
    }
    .popup-win.open { display: flex; }
    .popup-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      border-bottom: 1px solid var(--border);
      padding-bottom: 8px;
    }
    .popup-head h2 { margin: 0; font-size: 14px; }
    .icon-btn {
      width: 24px;
      height: 24px;
      border: 1px solid var(--border);
      border-radius: 6px;
      background: var(--surface-soft);
      color: var(--text);
      cursor: pointer;
      display: inline-flex;
      align-items: center;
      justify-content: center;
    }
    .cust-section { display: flex; flex-direction: column; gap: 7px; }
    .cust-label { font-size: 11.5px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
    .cust-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12.5px; }
    .swatches { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
    .swatch {
      width: 22px;
      height: 22px;
      border-radius: 50%;
      border: 2px solid var(--border);
      cursor: pointer;
      padding: 0;
    }
    .swatch.active { border-color: var(--text); transform: scale(1.08); }
    .mini-input, .mini-select {
      height: 30px;
      padding: 0 9px;
      border-radius: 7px;
      border: 1px solid var(--border);
      background: var(--input-bg);
      color: var(--text);
      font-size: 12.5px;
      outline: none;
    }
    .mini-btn {
      height: 30px;
      padding: 0 11px;
      border-radius: 7px;
      border: 1px solid var(--border);
      background: var(--surface-soft);
      color: var(--text);
      font-size: 12px;
      cursor: pointer;
    }
    .mini-btn.primary { background: var(--accent); border-color: var(--accent); color: #ffffff; }
    input[type="file"] { display: none; }

    .modal-backdrop {
      position: fixed;
      inset: 0;
      background: rgba(0, 0, 0, 0.5);
      display: none;
      align-items: center;
      justify-content: center;
      z-index: 50;
    }
    .modal-backdrop.open { display: flex; }
    .modal-box {
      width: 340px;
      background: var(--surface);
      border: 1px solid var(--border);
      border-radius: 14px;
      padding: 16px;
      display: flex;
      flex-direction: column;
      gap: 11px;
      box-shadow: 0 12px 30px var(--shadow);
    }
    .modal-box h3 { margin: 0; font-size: 15px; }
    .preview-row { display: flex; align-items: center; gap: 10px; font-size: 12px; color: var(--muted); }
  </style>
</head>
<body class="{{BODY_CLASS}}">
  <div id="top-widgets" class="top-widgets">
    <div id="clock-widget" class="widget-pill">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>
      <span id="clock-time" class="widget-clock-time">--:--</span>
      <span id="clock-date" class="widget-muted"></span>
    </div>
    <div id="weather-widget" class="widget-pill">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 19a4.5 4.5 0 0 0 .5-8.97A6 6 0 0 0 6.2 8.7 4 4 0 0 0 6 16.6"/><path d="M12 19v2"/><path d="M8 19v2"/><path d="M16 19v2"/></svg>
      <span id="weather-text">Loading weather...</span>
    </div>
  </div>

  <div class="brand-row">
    {{LOGO_SVG}}
    <h1>Feather</h1>
  </div>

  <form id="newtab-search" class="search-form">
    <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
    <input id="newtab-query" type="text" placeholder="Search the web or enter URL..." autofocus>
    <button class="go" type="submit">Go</button>
  </form>

  <div id="shortcuts-grid" class="shortcuts-grid"></div>

  <button id="customize-pencil-btn" class="pencil-fab" type="button" title="Customize Homepage">
    <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path d="M12 20h9"/>
      <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z"/>
    </svg>
  </button>

  <div id="customize-popup" class="popup-win">
    <div class="popup-head">
      <h2>Customize Homepage</h2>
      <button id="customize-close" class="icon-btn" type="button">&times;</button>
    </div>

    <div class="cust-section">
      <div class="cust-label">Color Adjuster</div>
      <div class="cust-row">
        <span>Accent Color</span>
        <input id="hp-accent-picker" type="color" value="#10b981">
      </div>
      <div class="swatches" id="accent-swatches">
        <button class="swatch" type="button" data-color="#10b981" style="background:#10b981" title="Emerald"></button>
        <button class="swatch" type="button" data-color="#f59e0b" style="background:#f59e0b" title="Amber"></button>
        <button class="swatch" type="button" data-color="#ef4444" style="background:#ef4444" title="Crimson"></button>
        <button class="swatch" type="button" data-color="#a855f7" style="background:#a855f7" title="Violet"></button>
        <button class="swatch" type="button" data-color="#ec4899" style="background:#ec4899" title="Rose"></button>
        <button class="swatch" type="button" data-color="#71717a" style="background:#71717a" title="Monochrome"></button>
      </div>
      <div class="cust-row">
        <span>Solid Background</span>
        <div style="display:flex;gap:6px;align-items:center;">
          <input id="hp-bg-picker" type="color" value="#111113">
          <button id="hp-bg-reset" class="mini-btn" type="button">Auto</button>
        </div>
      </div>
    </div>

    <div class="cust-section">
      <div class="cust-label">Background &amp; Wallpaper</div>
      <select id="hp-wp-preset" class="mini-select" style="width:100%;">
        <option value="aurora">Neutral Solid</option>
        <option value="ocean">Graphite Dark</option>
        <option value="sunset">Warm Espresso</option>
        <option value="midnight">Obsidian Black</option>
        <option value="custom">Custom Image / URL</option>
      </select>
      <div style="display:flex;gap:6px;">
        <input id="hp-wp-url" class="mini-input" type="text" placeholder="Image URL..." style="flex:1;">
        <label class="mini-btn" for="hp-wp-file" style="display:inline-flex;align-items:center;">Upload</label>
        <input id="hp-wp-file" type="file" accept="image/*">
        <button id="hp-wp-apply" class="mini-btn primary" type="button">Set</button>
      </div>
    </div>

    <div class="cust-section">
      <div class="cust-label">Widgets</div>
      <label class="cust-row"><span>Time &amp; Date Clock</span><input id="hp-show-clock" type="checkbox"></label>
      <label class="cust-row"><span>24-Hour Format</span><input id="hp-clock-24h" type="checkbox"></label>
      <label class="cust-row"><span>Weather Widget</span><input id="hp-show-weather" type="checkbox"></label>
      <div style="display:flex;gap:6px;">
        <input id="hp-weather-city" class="mini-input" type="text" placeholder="City (e.g. London)" style="flex:1;">
        <button id="hp-weather-save" class="mini-btn" type="button">Update</button>
      </div>
      <label class="cust-row"><span>Website Shortcuts</span><input id="hp-show-shortcuts" type="checkbox"></label>
    </div>
  </div>

  <div id="shortcut-modal" class="modal-backdrop">
    <div class="modal-box">
      <h3>Add Website Shortcut</h3>
      <input id="sc-name" class="mini-input" type="text" placeholder="Name (e.g. Wikipedia)">
      <input id="sc-url" class="mini-input" type="text" placeholder="URL (e.g. wikipedia.org)">
      <div class="preview-row">
        <div class="sc-icon-box" style="width:32px;height:32px;border-radius:8px;">
          <img id="sc-favicon-preview" alt="" style="width:18px;height:18px;display:none;">
          <span id="sc-favicon-letter" class="sc-fallback" style="width:20px;height:20px;font-size:11px;">?</span>
        </div>
        <span id="sc-favicon-label">Favicon auto-extracted from site</span>
      </div>
      <div style="display:flex;gap:8px;justify-content:flex-end;">
        <button id="sc-cancel" class="mini-btn" type="button">Cancel</button>
        <button id="sc-save" class="mini-btn primary" type="button">Add Shortcut</button>
      </div>
    </div>
  </div>

  <script>
    (function() {
      const hp = {{HOMEPAGE_JSON}};
      let currentWp = {{WALLPAPER_JSON}} || "aurora";

      function send(payload) {
        if (window.ipc && typeof window.ipc.postMessage === "function") {
          window.ipc.postMessage(JSON.stringify(payload));
        }
      }

      function normalizeShortcutUrl(raw) {
        const t = String(raw || "").trim();
        if (!t) return "";
        if (t.startsWith("http://") || t.startsWith("https://")) return t;
        return "https://" + t;
      }

      function extractFaviconUrl(targetUrl) {
        try {
          const u = new URL(targetUrl);
          return u.origin + "/favicon.ico";
        } catch (_) {
          return "";
        }
      }

      function fallbackDdgFavicon(targetUrl) {
        try {
          const u = new URL(targetUrl);
          return "https://icons.duckduckgo.com/ip3/" + u.hostname + ".ico";
        } catch (_) {
          return "";
        }
      }

      function applySolidColors() {
        const isDark = document.documentElement.classList.contains("dark");
        const customBg = isDark ? hp.custom_bg_dark : hp.custom_bg_light;
        document.documentElement.style.setProperty("--accent", hp.accent_color || "#10b981");
        if (customBg && currentWp !== "custom") {
          document.body.style.backgroundImage = "none";
          document.body.style.background = customBg;
        } else if (currentWp === "aurora" || currentWp === "none") {
          document.body.style.background = "";
        }
      }

      function persistHomepage(nextWallpaper) {
        send({
          action: "update_homepage",
          homepage: hp,
          wallpaper: nextWallpaper || null
        });
      }

      // ---- Clock widget ----
      const clockEl = document.getElementById("clock-widget");
      const clockTimeEl = document.getElementById("clock-time");
      const clockDateEl = document.getElementById("clock-date");
      function tickClock() {
        clockEl.classList.toggle("hidden", !hp.show_clock);
        if (!hp.show_clock) return;
        const now = new Date();
        let h = now.getHours();
        const m = String(now.getMinutes()).padStart(2, "0");
        let suffix = "";
        if (!hp.clock_24h) {
          suffix = h >= 12 ? " PM" : " AM";
          h = h % 12 || 12;
        }
        clockTimeEl.textContent = String(h).padStart(2, "0") + ":" + m + suffix;
        clockDateEl.textContent = now.toLocaleDateString(undefined, { weekday: "short", month: "short", day: "numeric" });
      }
      tickClock();
      setInterval(function() { if (!document.hidden) tickClock(); }, 1000);

      // ---- Weather widget ----
      const weatherEl = document.getElementById("weather-widget");
      const weatherTextEl = document.getElementById("weather-text");
      function loadWeather() {
        weatherEl.classList.toggle("hidden", !hp.show_weather);
        if (!hp.show_weather) return;
        const city = (hp.weather_city || "New York").trim();
        weatherTextEl.textContent = city + ": updating...";
        const cacheKey = "feather_weather_" + city.toLowerCase();
        try {
          const cached = JSON.parse(localStorage.getItem(cacheKey) || "null");
          if (cached && Date.now() - cached.at < 900000) {
            weatherTextEl.textContent = cached.text;
            return;
          }
        } catch (_) {}

        fetch("https://geocoding-api.open-meteo.com/v1/search?count=1&name=" + encodeURIComponent(city))
          .then(function(r) { return r.json(); })
          .then(function(geo) {
            const loc = geo && geo.results && geo.results[0];
            if (!loc) throw new Error("city not found");
            return fetch("https://api.open-meteo.com/v1/forecast?latitude=" + loc.latitude + "&longitude=" + loc.longitude + "&current_weather=true")
              .then(function(r) { return r.json(); })
              .then(function(w) {
                const cur = w && w.current_weather;
                if (!cur) throw new Error("no weather");
                const txt = loc.name + " " + Math.round(cur.temperature) + "°C · Wind " + Math.round(cur.windspeed) + " km/h";
                weatherTextEl.textContent = txt;
                try { localStorage.setItem(cacheKey, JSON.stringify({ at: Date.now(), text: txt })); } catch (_) {}
              });
          })
          .catch(function() {
            weatherTextEl.textContent = city + " · Offline";
          });
      }
      loadWeather();

      // ---- Shortcuts Grid ----
      const gridEl = document.getElementById("shortcuts-grid");
      function renderShortcuts() {
        gridEl.classList.toggle("hidden", hp.show_shortcuts === false);
        while (gridEl.firstChild) gridEl.removeChild(gridEl.firstChild);
        if (hp.show_shortcuts === false) return;

        (hp.shortcuts || []).forEach(function(sc, idx) {
          const tile = document.createElement("a");
          tile.className = "sc-tile";
          tile.href = sc.url;
          tile.title = sc.name + " (" + sc.url + ")";

          const delBtn = document.createElement("button");
          delBtn.className = "sc-del";
          delBtn.type = "button";
          delBtn.title = "Remove shortcut";
          delBtn.textContent = "\u00d7";
          delBtn.addEventListener("click", function(e) {
            e.preventDefault();
            e.stopPropagation();
            hp.shortcuts.splice(idx, 1);
            renderShortcuts();
            persistHomepage();
          });

          const box = document.createElement("div");
          box.className = "sc-icon-box";
          const img = document.createElement("img");
          img.alt = "";
          const primaryFav = sc.favicon || extractFaviconUrl(sc.url);
          let triedDdg = false;
          const fallbackBadge = document.createElement("span");
          fallbackBadge.className = "sc-fallback";
          fallbackBadge.textContent = (sc.name || sc.url || "?").trim().charAt(0).toUpperCase() || "?";
          fallbackBadge.style.display = primaryFav ? "none" : "flex";

          img.onerror = function() {
            if (!triedDdg) {
              triedDdg = true;
              const ddg = fallbackDdgFavicon(sc.url);
              if (ddg && img.src !== ddg) { img.src = ddg; return; }
            }
            img.style.display = "none";
            fallbackBadge.style.display = "flex";
          };
          if (primaryFav) img.src = primaryFav;
          else img.style.display = "none";

          box.appendChild(img);
          box.appendChild(fallbackBadge);

          const nameEl = document.createElement("span");
          nameEl.className = "sc-name";
          nameEl.textContent = sc.name || sc.url;

          tile.appendChild(delBtn);
          tile.appendChild(box);
          tile.appendChild(nameEl);
          gridEl.appendChild(tile);
        });

        const addTile = document.createElement("button");
        addTile.id = "add-shortcut-btn";
        addTile.className = "sc-tile";
        addTile.type = "button";
        const addBox = document.createElement("div");
        addBox.className = "sc-icon-box";
        addBox.innerHTML = '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>';
        const addLabel = document.createElement("span");
        addLabel.className = "sc-name";
        addLabel.textContent = "Add";
        addTile.appendChild(addBox);
        addTile.appendChild(addLabel);
        addTile.addEventListener("click", openShortcutModal);
        gridEl.appendChild(addTile);
      }

      // ---- Add Shortcut Modal ----
      const modal = document.getElementById("shortcut-modal");
      const scNameEl = document.getElementById("sc-name");
      const scUrlEl = document.getElementById("sc-url");
      const scPrevImg = document.getElementById("sc-favicon-preview");
      const scPrevLet = document.getElementById("sc-favicon-letter");
      function updateShortcutPreview() {
        const norm = normalizeShortcutUrl(scUrlEl.value);
        const fav = extractFaviconUrl(norm);
        const letter = (scNameEl.value.trim() || norm.replace(/^https?:\/\//, "") || "?").charAt(0).toUpperCase();
        scPrevLet.textContent = letter || "?";
        if (fav) {
          scPrevImg.style.display = "block";
          scPrevLet.style.display = "none";
          scPrevImg.onerror = function() { scPrevImg.style.display = "none"; scPrevLet.style.display = "flex"; };
          scPrevImg.src = fav;
        } else {
          scPrevImg.style.display = "none";
          scPrevLet.style.display = "flex";
        }
      }
      function openShortcutModal() {
        scNameEl.value = "";
        scUrlEl.value = "";
        updateShortcutPreview();
        modal.classList.add("open");
        setTimeout(function() { scNameEl.focus(); }, 0);
      }
      scNameEl.addEventListener("input", updateShortcutPreview);
      scUrlEl.addEventListener("input", updateShortcutPreview);
      [scNameEl, scUrlEl].forEach(function(inp) {
        inp.addEventListener("keydown", function(e) {
          if (e.key === "Enter") {
            e.preventDefault();
            document.getElementById("sc-save").click();
          } else if (e.key === "Escape") {
            e.preventDefault();
            modal.classList.remove("open");
          }
        });
      });
      document.getElementById("sc-cancel").addEventListener("click", function() { modal.classList.remove("open"); });
      document.getElementById("sc-save").addEventListener("click", function() {
        const url = normalizeShortcutUrl(scUrlEl.value);
        if (!url) return;
        let name = scNameEl.value.trim();
        if (!name) {
          try { name = new URL(url).hostname; } catch (_) { name = url; }
        }
        hp.shortcuts = hp.shortcuts || [];
        hp.shortcuts.push({ name: name, url: url, favicon: extractFaviconUrl(url) });
        modal.classList.remove("open");
        renderShortcuts();
        persistHomepage();
      });

      // ---- Pencil Customizer Popup ----
      const pencilBtn = document.getElementById("customize-pencil-btn");
      const custPopup = document.getElementById("customize-popup");
      const accentPicker = document.getElementById("hp-accent-picker");
      const bgPicker = document.getElementById("hp-bg-picker");
      const wpPreset = document.getElementById("hp-wp-preset");
      const wpUrl = document.getElementById("hp-wp-url");
      const wpFile = document.getElementById("hp-wp-file");
      const chkClock = document.getElementById("hp-show-clock");
      const chkClock24 = document.getElementById("hp-clock-24h");
      const chkWeather = document.getElementById("hp-show-weather");
      const weatherCity = document.getElementById("hp-weather-city");
      const chkShortcuts = document.getElementById("hp-show-shortcuts");

      function syncCustomizerInputs() {
        accentPicker.value = hp.accent_color || "#10b981";
        const isDark = document.documentElement.classList.contains("dark");
        bgPicker.value = (isDark ? hp.custom_bg_dark : hp.custom_bg_light) || (isDark ? "#111113" : "#f4f4f5");
        wpPreset.value = ["aurora", "ocean", "sunset", "midnight", "custom"].includes(currentWp) ? currentWp : "aurora";
        chkClock.checked = hp.show_clock !== false;
        chkClock24.checked = hp.clock_24h !== false;
        chkWeather.checked = hp.show_weather !== false;
        weatherCity.value = hp.weather_city || "New York";
        chkShortcuts.checked = hp.show_shortcuts !== false;
      }

      pencilBtn.addEventListener("click", function() {
        syncCustomizerInputs();
        custPopup.classList.toggle("open");
      });
      document.getElementById("customize-close").addEventListener("click", function() {
        custPopup.classList.remove("open");
      });

      accentPicker.addEventListener("input", function() {
        hp.accent_color = accentPicker.value;
        applySolidColors();
      });
      accentPicker.addEventListener("change", function() { persistHomepage(); });

      document.querySelectorAll("#accent-swatches .swatch").forEach(function(btn) {
        btn.addEventListener("click", function() {
          hp.accent_color = btn.dataset.color;
          accentPicker.value = hp.accent_color;
          applySolidColors();
          persistHomepage();
        });
      });

      bgPicker.addEventListener("input", function() {
        const isDark = document.documentElement.classList.contains("dark");
        if (isDark) hp.custom_bg_dark = bgPicker.value;
        else hp.custom_bg_light = bgPicker.value;
        currentWp = "aurora";
        applySolidColors();
      });
      bgPicker.addEventListener("change", function() { persistHomepage("aurora"); });
      document.getElementById("hp-bg-reset").addEventListener("click", function() {
        const isDark = document.documentElement.classList.contains("dark");
        if (isDark) hp.custom_bg_dark = "";
        else hp.custom_bg_light = "";
        currentWp = "aurora";
        applySolidColors();
        syncCustomizerInputs();
        persistHomepage("aurora");
      });

      wpPreset.addEventListener("change", function() {
        currentWp = wpPreset.value;
        hp.custom_bg_dark = "";
        hp.custom_bg_light = "";
        persistHomepage(currentWp);
      });
      document.getElementById("hp-wp-apply").addEventListener("click", function() {
        const val = wpUrl.value.trim();
        if (val) {
          currentWp = "custom";
          send({ action: "set_wallpaper", data: val });
        }
      });
      wpFile.addEventListener("change", function() {
        const file = wpFile.files && wpFile.files[0];
        if (!file) return;
        const reader = new FileReader();
        reader.onload = function(ev) {
          const img = new Image();
          img.onload = function() {
            const maxDim = 1920;
            let w = img.width, h = img.height;
            if (w > maxDim || h > maxDim) {
              const s = maxDim / Math.max(w, h);
              w = Math.round(w * s);
              h = Math.round(h * s);
            }
            const c = document.createElement("canvas");
            c.width = w; c.height = h;
            c.getContext("2d").drawImage(img, 0, 0, w, h);
            const dataUrl = c.toDataURL("image/jpeg", 0.85);
            document.body.style.backgroundImage = 'url("' + dataUrl + '")';
            document.body.style.backgroundSize = "cover";
            document.body.style.backgroundPosition = "center";
            send({ action: "set_wallpaper", data: dataUrl });
          };
          img.src = String(ev.target.result || "");
        };
        reader.readAsDataURL(file);
      });

      chkClock.addEventListener("change", function() { hp.show_clock = chkClock.checked; tickClock(); persistHomepage(); });
      chkClock24.addEventListener("change", function() { hp.clock_24h = chkClock24.checked; tickClock(); persistHomepage(); });
      chkWeather.addEventListener("change", function() { hp.show_weather = chkWeather.checked; loadWeather(); persistHomepage(); });
      document.getElementById("hp-weather-save").addEventListener("click", function() {
        hp.weather_city = weatherCity.value.trim() || "New York";
        loadWeather();
        persistHomepage();
      });
      chkShortcuts.addEventListener("change", function() { hp.show_shortcuts = chkShortcuts.checked; renderShortcuts(); persistHomepage(); });

      window.__featherSetPageTheme = function(theme) {
        document.documentElement.classList.toggle("dark", theme === "dark");
        applySolidColors();
        syncCustomizerInputs();
      };

      document.getElementById("newtab-search").addEventListener("submit", function(e) {
        e.preventDefault();
        send({ type: "Navigate", url: document.getElementById("newtab-query").value });
      });

      applySolidColors();
      renderShortcuts();
      syncCustomizerInputs();
    })();
  </script>
</body>
</html>"##;

/// Per-tab state encapsulating the wrapped `wry::WebView` and navigation history.
#[derive(Debug)]
pub struct Tab<V> {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub loading: bool,
    pub webview: V,
    history: Vec<String>,
    history_index: Option<usize>,
    pending_step: Option<isize>,
}

impl<V> Tab<V> {
    /// Create a new tab wrapping `webview`.
    #[must_use]
    pub fn new(id: u64, webview: V) -> Self {
        Self {
            id,
            url: String::new(),
            title: "New Tab".to_string(),
            loading: false,
            webview,
            history: Vec::new(),
            history_index: None,
            pending_step: None,
        }
    }

    /// Whether backward navigation is available for this tab.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.history_index.is_some_and(|idx| idx > 0)
    }

    /// Whether forward navigation is available for this tab.
    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        self.history_index
            .is_some_and(|idx| idx + 1 < self.history.len())
    }

    /// Record an upcoming back (`-1`) or forward (`1`) navigation step.
    pub fn begin_history_step(&mut self, delta: isize) {
        self.pending_step = Some(delta);
    }

    /// Update URL state when a navigation begins.
    pub fn on_navigation_started(&mut self, url: &str) {
        if !is_blank_url(url) {
            self.loading = true;
            if self.url != url {
                self.title.clear();
            }
            self.url = url.to_string();
        }
    }

    /// Update URL and per-tab history stack when a navigation finishes.
    pub fn on_navigation_completed(&mut self, url: &str) {
        self.loading = false;
        if is_blank_url(url) {
            self.pending_step = None;
            return;
        }

        self.url = url.to_string();
        if self.title.is_empty() || self.title == "New Tab" {
            self.title = url.to_string();
        }

        match self.pending_step.take() {
            Some(-1) => {
                if let Some(idx) = self.history_index {
                    if idx > 0 {
                        self.history_index = Some(idx - 1);
                    }
                }
            }
            Some(1) => {
                if let Some(idx) = self.history_index {
                    if idx + 1 < self.history.len() {
                        self.history_index = Some(idx + 1);
                    }
                }
            }
            _ => {
                let already_at_current = self
                    .history_index
                    .and_then(|idx| self.history.get(idx))
                    .is_some_and(|existing| existing == url);

                if !already_at_current {
                    if let Some(idx) = self.history_index {
                        self.history.truncate(idx + 1);
                    }
                    self.history.push(url.to_string());
                    self.history_index = Some(self.history.len() - 1);
                }
            }
        }
    }

    /// Update the tab's document title.
    pub fn set_title(&mut self, title: &str) {
        let trimmed = title.trim();
        if !trimmed.is_empty() {
            self.title = trimmed.to_string();
        }
    }

    /// Return a non-empty label suitable for the tab strip.
    #[must_use]
    pub fn display_title(&self) -> &str {
        if !self.title.is_empty() {
            &self.title
        } else if !self.url.is_empty() {
            &self.url
        } else {
            "New Tab"
        }
    }
}

fn is_blank_url(url: &str) -> bool {
    url.is_empty() || url == "about:blank"
}

fn escape_html_text(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Render a clean recovery page when the renderer process terminates so the tab never stays blank white.
#[must_use]
pub fn render_crash_recovery_html(url: &str, reason: &str) -> String {
    let safe_url = escape_html_text(if url.is_empty() { "current page" } else { url });
    let raw_nav_url = escape_html_text(url);
    let safe_reason = escape_html_text(reason);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Page Stopped Responding</title>
<style>
  html, body {{
    margin: 0; padding: 0; min-height: 100vh;
    background: #141418; color: #f4f4f5;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    display: flex; align-items: center; justify-content: center;
  }}
  .card {{
    max-width: 520px; width: 90%; padding: 28px;
    background: #1c1c22; border: 1px solid #2e2e38; border-radius: 14px;
    box-shadow: 0 12px 32px rgba(0,0,0,0.45);
  }}
  h1 {{ margin: 0 0 10px; font-size: 20px; }}
  p {{ margin: 0 0 12px; color: #a1a1aa; font-size: 14px; line-height: 1.5; word-break: break-word; }}
  code {{ background: #27272f; padding: 2px 6px; border-radius: 5px; color: #e4e4e7; font-size: 12.5px; }}
  .actions {{ display: flex; gap: 10px; margin-top: 18px; }}
  button {{
    height: 36px; padding: 0 16px; border-radius: 8px; font-size: 13.5px; font-weight: 600;
    cursor: pointer; border: 1px solid #3f3f4a; background: #27272f; color: #f4f4f5;
  }}
  button.primary {{ background: #10b981; border-color: #10b981; color: #052e16; }}
</style>
</head>
<body>
  <div class="card">
    <h1>Page renderer stopped</h1>
    <p>WebKit stopped while displaying <code>{safe_url}</code> ({safe_reason}), which would otherwise show a blank screen.</p>
    <div class="actions">
      <button class="primary" data-url="{raw_nav_url}" onclick="if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify({{ type: 'Navigate', url: this.dataset.url || '' }}));">Reload Page</button>
      <button onclick="if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify({{ type: 'Back' }}));">Go Back</button>
    </div>
  </div>
</body>
</html>"#
    )
}

fn render_collection_page_html(
    page_title: &str,
    subtitle: &str,
    search_placeholder: &str,
    items_json: &str,
    theme: ThemeMode,
    accent: &str,
    is_history: bool,
) -> String {
    let is_dark = theme == ThemeMode::Dark;
    let (bg, surface, border, text, muted, hover_bg) = if is_dark {
        ("#141417", "#1e1e24", "#2e2e36", "#f4f4f5", "#a1a1aa", "#27272f")
    } else {
        ("#f6f7f9", "#ffffff", "#e4e4e7", "#18181b", "#71717a", "#f4f4f5")
    };
    let safe_accent = if accent.starts_with('#') { accent } else { "#10b981" };
    let clear_btn = if is_history {
        r#"<button id="clear-btn" class="danger-btn" title="Clear all history">Clear History</button>"#
    } else {
        ""
    };
    let remove_msg_type = if is_history { "RemoveHistoryUrl" } else { "RemoveBookmark" };

    COLLECTION_PAGE_TEMPLATE
        .replace("{{TITLE}}", page_title)
        .replace("{{SUBTITLE}}", subtitle)
        .replace("{{PLACEHOLDER}}", search_placeholder)
        .replace("{{ITEMS_JSON}}", items_json)
        .replace("{{BG}}", bg)
        .replace("{{SURFACE}}", surface)
        .replace("{{BORDER}}", border)
        .replace("{{TEXT}}", text)
        .replace("{{MUTED}}", muted)
        .replace("{{HOVER}}", hover_bg)
        .replace("{{ACCENT}}", safe_accent)
        .replace("{{CLEAR_BTN}}", clear_btn)
        .replace("{{REMOVE_MSG_TYPE}}", remove_msg_type)
}

const COLLECTION_PAGE_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{{TITLE}}</title>
<style>
  * { box-sizing: border-box; }
  body {
    margin: 0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    background: {{BG}}; color: {{TEXT}}; min-height: 100vh;
  }
  .wrap { max-width: 820px; margin: 0 auto; padding: 36px 24px 64px; }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 20px; flex-wrap: wrap; }
  h1 { margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  .sub { color: {{MUTED}}; font-size: 13px; margin-top: 4px; }
  .toolbar { display: flex; gap: 10px; align-items: center; margin-bottom: 18px; }
  #filter-input {
    flex: 1; padding: 10px 14px; border-radius: 10px; border: 1px solid {{BORDER}};
    background: {{SURFACE}}; color: {{TEXT}}; font-size: 14px; outline: none;
  }
  #filter-input:focus { border-color: {{ACCENT}}; }
  .danger-btn {
    padding: 9px 14px; border-radius: 10px; border: 1px solid {{BORDER}};
    background: {{SURFACE}}; color: #ef4444; font-weight: 600; font-size: 13px; cursor: pointer;
  }
  .danger-btn:hover { background: {{HOVER}}; }
  .list {
    background: {{SURFACE}}; border: 1px solid {{BORDER}}; border-radius: 12px; overflow: hidden;
  }
  .row {
    display: flex; align-items: center; gap: 12px; padding: 12px 16px;
    border-bottom: 1px solid {{BORDER}}; transition: background .12s;
  }
  .row:last-child { border-bottom: none; }
  .row:hover { background: {{HOVER}}; }
  .meta { flex: 1; min-width: 0; cursor: pointer; }
  .title { font-size: 14px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .url { font-size: 12px; color: {{MUTED}}; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 2px; }
  .ts { font-size: 12px; color: {{MUTED}}; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .del {
    border: none; background: transparent; color: {{MUTED}}; cursor: pointer;
    width: 28px; height: 28px; border-radius: 6px; font-size: 15px; flex-shrink: 0;
  }
  .del:hover { background: {{BORDER}}; color: #ef4444; }
  .empty { padding: 48px 24px; text-align: center; color: {{MUTED}}; font-size: 14px; }
</style>
</head>
<body>
  <div class="wrap">
    <div class="head">
      <div>
        <h1>{{TITLE}}</h1>
        <div class="sub">{{SUBTITLE}}</div>
      </div>
      {{CLEAR_BTN}}
    </div>
    <div class="toolbar">
      <input id="filter-input" type="search" placeholder="{{PLACEHOLDER}}" autofocus />
    </div>
    <div id="list" class="list"></div>
  </div>
<script>
(() => {
  const ITEMS = {{ITEMS_JSON}};
  const listEl = document.getElementById("list");
  const filterEl = document.getElementById("filter-input");
  const clearBtn = document.getElementById("clear-btn");

  function post(msg) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }
  function fmtTs(sec) {
    if (!sec) return "";
    try { return new Date(sec * 1000).toLocaleString(); } catch (_) { return ""; }
  }
  function render() {
    const q = (filterEl.value || "").trim().toLowerCase();
    const filtered = ITEMS.filter(it => !q || (it.title || "").toLowerCase().includes(q) || (it.url || "").toLowerCase().includes(q));
    listEl.innerHTML = "";
    if (!filtered.length) {
      const empty = document.createElement("div");
      empty.className = "empty";
      empty.textContent = q ? "No matching items." : "Nothing here yet.";
      listEl.appendChild(empty);
      return;
    }
    filtered.forEach(it => {
      const row = document.createElement("div");
      row.className = "row";
      const meta = document.createElement("div");
      meta.className = "meta";
      meta.onclick = () => post({ type: "Navigate", url: it.url });
      const t = document.createElement("div");
      t.className = "title";
      t.textContent = it.title || it.url;
      const u = document.createElement("div");
      u.className = "url";
      u.textContent = it.url;
      meta.appendChild(t);
      meta.appendChild(u);

      const ts = document.createElement("div");
      ts.className = "ts";
      ts.textContent = fmtTs(it.ts);

      const del = document.createElement("button");
      del.className = "del";
      del.title = "Remove";
      del.textContent = "×";
      del.onclick = (e) => {
        e.stopPropagation();
        post({ type: "{{REMOVE_MSG_TYPE}}", url: it.url });
        const idx = ITEMS.indexOf(it);
        if (idx >= 0) ITEMS.splice(idx, 1);
        render();
      };

      row.appendChild(meta);
      row.appendChild(ts);
      row.appendChild(del);
      listEl.appendChild(row);
    });
  }
  filterEl.addEventListener("input", render);
  if (clearBtn) {
    clearBtn.onclick = () => {
      post({ type: "ClearHistory" });
      ITEMS.length = 0;
      render();
    };
  }
  render();
})();
</script>
</body>
</html>"#;

/// Render the built-in `feather://history` management page.
#[must_use]
pub fn render_history_html(
    entries: &[crate::history::HistoryEntry],
    theme: ThemeMode,
    accent: &str,
) -> String {
    let rows: Vec<serde_json::Value> = entries
        .iter()
        .rev()
        .map(|e| {
            serde_json::json!({
                "url": e.url,
                "title": if e.title.trim().is_empty() { e.url.as_str() } else { e.title.as_str() },
                "ts": e.visited_at,
            })
        })
        .collect();
    let json = serde_json::to_string(&rows)
        .unwrap_or_else(|_| "[]".to_string())
        .replace("</", "<\\/");
    render_collection_page_html(
        "History",
        "Pages you visited in normal windows (private windows are never recorded).",
        "Search history by title or URL...",
        &json,
        theme,
        accent,
        true,
    )
}

/// Render the built-in `feather://bookmarks` management page.
#[must_use]
pub fn render_bookmarks_html(
    items: &[crate::bookmarks::Bookmark],
    theme: ThemeMode,
    accent: &str,
) -> String {
    let rows: Vec<serde_json::Value> = items
        .iter()
        .rev()
        .map(|b| {
            serde_json::json!({
                "url": b.url,
                "title": if b.title.trim().is_empty() { b.url.as_str() } else { b.title.as_str() },
                "ts": b.added_at,
            })
        })
        .collect();
    let json = serde_json::to_string(&rows)
        .unwrap_or_else(|_| "[]".to_string())
        .replace("</", "<\\/");
    render_collection_page_html(
        "Bookmarks",
        "Saved pages synced to your local profile.",
        "Search bookmarks by title or URL...",
        &json,
        theme,
        accent,
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::HomepageShortcut;

    #[test]
    fn new_tab_renders_solid_theme_without_card_box_or_gradients() {
        let mut s = Settings {
            theme: ThemeMode::Dark,
            ..Settings::default()
        };
        s.homepage.shortcuts.push(HomepageShortcut {
            name: "CustomSite".to_string(),
            url: "https://custom.example.org/".to_string(),
            favicon: "https://custom.example.org/favicon.ico".to_string(),
        });
        let html = render_new_tab_html(&s, None);
        assert!(!html.contains("linear-gradient"));
        assert!(!html.contains("backdrop-filter"));
        assert!(!html.contains("glass-card"));
        assert!(html.contains("customize-pencil-btn"));
        assert!(html.contains("CustomSite"));
        assert!(html.contains("custom.example.org/favicon.ico"));
    }

    #[test]
    fn crash_recovery_html_escapes_url_and_reason() {
        let html = render_crash_recovery_html("https://example.com/?a=1&b=<script>", "process <crashed>");
        assert!(html.contains("https://example.com/?a=1&amp;b=&lt;script&gt;"));
        assert!(html.contains("process &lt;crashed&gt;"));
        assert!(!html.contains("<script>"));
    }
}
