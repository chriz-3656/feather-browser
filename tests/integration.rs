use feather::adblock::{is_ad_or_tracker, upgrade_https_if_needed};
use feather::app::{AppState, CloseResult};
use feather::bookmarks::BookmarkStore;
use feather::downloads::{DownloadStatus, DownloadStore};
use feather::extension::WebPatternHunterStore;
use feather::history::HistoryStore;
use feather::ipc::{self, InboundMessage, OutboundMessage};
use feather::permissions::PermissionKind;
use feather::rush::{
    collect_network_streams, render_player_html, render_suspended_tab_html, RushDetachRequest,
};
use feather::settings::{
    HomepageConfig, HomepageShortcut, PermissionPolicy, PermissionsConfig, SearchEngine, Settings,
    ThemeMode,
};
use feather::tab::{self, Tab};
use feather::url::{normalize, normalize_with_engine, UrlError};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_file(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("feather_it_{prefix}_{nanos}.json"))
}

#[test]
fn integration_url_and_search_engines() {
    assert_eq!(
        normalize("example.com/path?a=1").unwrap().as_str(),
        "https://example.com/path?a=1"
    );
    assert_eq!(normalize("   "), Err(UrlError::Empty));
    assert_eq!(
        normalize_with_engine("feather browser", SearchEngine::Brave)
            .unwrap()
            .as_str(),
        "https://search.brave.com/search?q=feather+browser"
    );
}

#[test]
fn integration_ipc_round_trip() {
    let inbound = InboundMessage::Command {
        name: "echo".to_string(),
        args: serde_json::json!({"id": 1, "text": "feather"}),
    };
    let raw = serde_json::to_string(&inbound).unwrap();
    assert_eq!(ipc::route_message(&raw).unwrap(), inbound);

    let outbound = OutboundMessage::SetAddressBar("https://example.com/".to_string());
    let out_raw = serde_json::to_string(&outbound).unwrap();
    assert_eq!(
        serde_json::from_str::<OutboundMessage>(&out_raw).unwrap(),
        outbound
    );
}

#[test]
fn integration_tab_lifecycle() {
    let mut app = AppState::new();
    let t1 = app.allocate_tab_id();
    app.open_tab(Tab::new(t1, ()), None);
    let t2 = app.allocate_tab_id();
    app.open_tab(Tab::new(t2, ()), None);

    assert_eq!(app.tabs.len(), 2);
    assert_eq!(app.active().unwrap().id, t2);
    assert_eq!(app.switch_tab_by_id(t1), Some(0));
    assert!(matches!(
        app.close_tab_by_id(t2),
        CloseResult::Closed {
            new_active_index: 0
        }
    ));
    assert_eq!(app.close_tab_by_id(t1), CloseResult::ClosedLast);
}

#[allow(clippy::too_many_lines)]
#[test]
fn integration_persistence_stores() {
    let hist_path = temp_file("hist");
    let bm_path = temp_file("bm");
    let cfg_path = temp_file("cfg");

    let mut hist = HistoryStore::load_from(hist_path.clone());
    assert!(hist.append("https://example.com/", "Example", 100));
    assert!(!hist.append("https://example.com/", "Example", 102));
    assert_eq!(HistoryStore::load_from(hist_path.clone()).search("example").len(), 1);

    let mut bm = BookmarkStore::load_from(bm_path.clone());
    assert!(bm.add("https://rust-lang.org/", "Rust", 200));
    assert!(BookmarkStore::load_from(bm_path.clone()).contains("https://rust-lang.org/"));

    let mut site_permissions = BTreeMap::new();
    site_permissions.insert(
        "https://meet.example.com".to_string(),
        PermissionsConfig {
            camera: PermissionPolicy::Deny,
            ..PermissionsConfig::default()
        },
    );
    let s = Settings {
        home_url: "https://brave.com/".to_string(),
        search_engine: SearchEngine::Google,
        default_zoom: 1.5,
        telemetry_enabled: true,
        download_dir: PathBuf::from("/tmp/feather-custom-dl"),
        theme: ThemeMode::Dark,
        wallpaper: "midnight".to_string(),
        permissions: PermissionsConfig {
            camera: PermissionPolicy::Allow,
            microphone: PermissionPolicy::Deny,
            geolocation: PermissionPolicy::Ask,
            notifications: PermissionPolicy::Deny,
        },
        site_permissions,
        adblock_enabled: true,
        https_only: true,
        block_animations: false,
        block_heavy_animations: true,
        private_network: feather::privacy_net::PrivateNetworkConfig::default(),
        webpattern_hunter_enabled: false,
        homepage: HomepageConfig {
            show_clock: false,
            clock_24h: false,
            show_weather: true,
            weather_city: "London".to_string(),
            show_shortcuts: true,
            accent_color: "#f59e0b".to_string(),
            custom_bg_light: "#fafafa".to_string(),
            custom_bg_dark: "#09090b".to_string(),
            shortcuts: vec![HomepageShortcut {
                name: "Wikipedia".to_string(),
                url: "https://www.wikipedia.org/".to_string(),
                favicon: "https://www.wikipedia.org/favicon.ico".to_string(),
            }],
        },
    };
    s.save_to(&cfg_path);
    let reloaded = Settings::load_from(&cfg_path);
    assert_eq!(reloaded.home_url, "https://brave.com/");
    assert_eq!(reloaded.search_engine, SearchEngine::Google);
    assert!((reloaded.default_zoom - 1.5).abs() < f64::EPSILON);
    assert!(reloaded.telemetry_enabled);
    assert_eq!(reloaded.download_dir, PathBuf::from("/tmp/feather-custom-dl"));
    assert_eq!(reloaded.theme, ThemeMode::Dark);
    assert_eq!(reloaded.wallpaper, "midnight");
    assert!(reloaded.adblock_enabled);
    assert!(reloaded.https_only);
    assert!(!reloaded.block_animations);
    assert!(reloaded.block_heavy_animations);
    assert!(!reloaded.webpattern_hunter_enabled);
    assert_eq!(reloaded.homepage.weather_city, "London");
    assert_eq!(reloaded.homepage.accent_color, "#f59e0b");
    assert_eq!(reloaded.homepage.shortcuts[0].name, "Wikipedia");
    assert_eq!(
        PermissionKind::Camera.evaluate(reloaded.permissions),
        PermissionPolicy::Allow
    );
    assert_eq!(
        PermissionKind::Camera.evaluate_for_origin(
            "https://meet.example.com",
            reloaded.permissions,
            &reloaded.site_permissions
        ),
        PermissionPolicy::Deny
    );
    assert_eq!(
        PermissionKind::Microphone.evaluate(reloaded.permissions),
        PermissionPolicy::Deny
    );
    assert_eq!(
        PermissionKind::Geolocation.evaluate(reloaded.permissions),
        PermissionPolicy::Ask
    );
    assert_eq!(
        PermissionKind::Notifications.evaluate(reloaded.permissions),
        PermissionPolicy::Deny
    );
    let newtab_html = tab::render_new_tab_html(&reloaded, None);
    assert!(newtab_html.contains("Wikipedia"));
    assert!(newtab_html.contains("London"));
    assert!(!newtab_html.contains("linear-gradient"));

    assert!(is_ad_or_tracker(
        "https://www.google-analytics.com/analytics.js"
    ));
    assert_eq!(
        upgrade_https_if_needed("http://example.com/path", true),
        Some("https://example.com/path".to_string())
    );
    assert_eq!(upgrade_https_if_needed("http://127.0.0.1:8080/", true), None);

    assert!(hist.remove_url("https://example.com/"));
    assert_eq!(hist.search("").len(), 0);
    assert!(hist.append("https://a.com/", "A", 110));
    hist.clear();
    assert_eq!(HistoryStore::load_from(hist_path.clone()).search("").len(), 0);

    let dl_path = temp_file("downloads");
    let mut dl = DownloadStore::load_from(dl_path.clone());
    let dl_id = dl.start(
        "https://example.com/file.bin",
        "file.bin",
        PathBuf::from("/tmp/file.bin"),
    );
    assert_eq!(dl.active_count(), 1);
    dl.update_progress("https://example.com/file.bin", 512, Some(1024));
    assert_eq!(dl.list()[0].bytes_received, 512);
    assert!(dl.cancel(dl_id).is_some());
    assert_eq!(dl.list()[0].status, DownloadStatus::Cancelled);
    assert_eq!(dl.retry_url(dl_id), Some("https://example.com/file.bin".to_string()));
    dl.complete("https://example.com/file.bin", None, false);
    assert_eq!(dl.list()[0].status, DownloadStatus::Cancelled);

    let dl_id2 = dl.start(
        "https://example.com/file2.bin",
        "file2.bin",
        PathBuf::from("/tmp/file2.bin"),
    );
    dl.complete("https://example.com/file2.bin", None, true);
    let dl_reloaded = DownloadStore::load_from(dl_path.clone());
    assert_eq!(dl_reloaded.list()[0].id, dl_id2);
    assert_eq!(dl_reloaded.list()[0].status, DownloadStatus::Completed);
    assert_eq!(dl_reloaded.list()[1].id, dl_id);
    assert_eq!(dl_reloaded.list()[1].status, DownloadStatus::Cancelled);

    let _ = fs::remove_file(hist_path);
    let _ = fs::remove_file(bm_path);
    let _ = fs::remove_file(cfg_path);
    let _ = fs::remove_file(dl_path);
}

#[test]
fn integration_webpattern_hunter_store_and_export() {
    let ext_path = temp_file("wph");
    let export_dir = std::env::temp_dir().join("feather_it_wph_export");
    let _ = fs::remove_file(&ext_path);
    let _ = fs::remove_dir_all(&export_dir);

    let mut store = WebPatternHunterStore::load_or_new(ext_path.clone());
    let (entry, alerts) = store
        .record_request(
            "https://example.com/api/v1/paywall/unlock?api_key=sk_live_test999",
            "GET",
            200,
            &[("Content-Type".into(), "application/json".into())],
        )
        .expect("recorded request");
    assert!(entry.is_api);
    assert!(entry.is_payment);
    assert!(entry.patterns.has_secrets);
    assert!(alerts.iter().any(|a| a.alert_type == "exposed_secret"));
    assert!(alerts.iter().any(|a| a.alert_type == "paywall_bypass"));

    let html = store.render_panel_html();
    assert!(html.contains("__featherWphShimInstalled"));
    assert!(html.contains("sk_live_test999"));

    let exported = WebPatternHunterStore::write_export_file(&export_dir, "out.json", r#"{"ok":true}"#)
        .expect("export written");
    assert_eq!(fs::read_to_string(&exported).unwrap(), r#"{"ok":true}"#);

    let _ = fs::remove_file(ext_path);
    let _ = fs::remove_dir_all(export_dir);
}

#[test]
fn integration_rush_detach_and_suspend_flow() {
    let wph_path = temp_file("rush_wph");
    let mut store = WebPatternHunterStore::load_or_new(wph_path.clone());
    let _ = store.record_request(
        "https://video.example.org/hls/master.m3u8?exp=999",
        "GET",
        200,
        &[("Content-Type".into(), "application/vnd.apple.mpegurl".into())],
    );
    let recent = store.recent_logs(20);
    let streams = collect_network_streams(&recent, 5);
    assert_eq!(streams.len(), 1);
    assert!(streams[0].is_hls);

    let req = RushDetachRequest {
        url: streams[0].url.clone(),
        source_url: "https://watch.example.org/movie/1".to_string(),
        title: "Sample Film".to_string(),
        current_time: 95.0,
        playback_rate: 1.5,
        volume: 0.75,
        muted: false,
        suspend_origin: true,
    };
    let player_html = render_player_html(&req, false);
    assert!(player_html.contains("RUSH Player"));
    assert!(player_html.contains("master.m3u8"));
    assert!(player_html.contains("data-start=\"95.000\""));

    let suspended = render_suspended_tab_html(&req.source_url, &req.title);
    assert!(suspended.contains("RUSH MEMORY SAVER"));
    assert!(suspended.contains("Resume Original Page"));

    let raw_detach = serde_json::to_string(&InboundMessage::RushDetach {
        url: req.url,
        source_url: req.source_url,
        title: req.title,
        current_time: 95.0,
        playback_rate: 1.5,
        volume: 0.75,
        muted: false,
        suspend_origin: true,
    })
    .unwrap();
    assert!(matches!(
        ipc::route_message(&raw_detach).unwrap(),
        InboundMessage::RushDetach {
            suspend_origin: true,
            ..
        }
    ));
    let _ = fs::remove_file(wph_path);
}
