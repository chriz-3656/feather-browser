//! OS-specific integrations for Feather: Linux GTK/WebKitGTK hooks, clipboard, icons, and folders.
//!
//! Keeping platform bindings isolated in this module prevents event-loop and browser-orchestration
//! code in [`crate::browser`] from being cluttered with `#[cfg(...)]` boilerplate.

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use feather::permissions::{PermissionKind, PermissionPromptPayload};
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use feather::settings::PermissionPolicy;
use feather::settings::PermissionsConfig;
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use feather::{adblock, downloads, url};
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use tao::event_loop::EventLoopProxy;
use tao::window::{Window, WindowId};

/// Navigation progress event kind emitted by `wry` page-load callbacks.
#[derive(Debug, Clone, Copy)]
pub enum PageLoadKind {
    Started,
    Finished,
}

/// Custom application events dispatched into `tao`'s main event loop.
#[derive(Debug)]
pub enum UserEvent {
    IpcMessage {
        window_id: WindowId,
        tab_id: u64,
        body: String,
        source_url: String,
    },
    PageLoad {
        window_id: WindowId,
        tab_id: u64,
        kind: PageLoadKind,
        url: String,
    },
    TitleChanged {
        window_id: WindowId,
        tab_id: u64,
        title: String,
    },
    OpenUrlInNewTab {
        window_id: WindowId,
        url: String,
    },
    NavigateUrl {
        window_id: WindowId,
        tab_id: u64,
        url: String,
    },
    #[allow(dead_code)]
    SetFullscreen {
        window_id: WindowId,
        fullscreen: bool,
    },
    DownloadStarted {
        url: String,
        filename: String,
        path: PathBuf,
    },
    #[allow(dead_code)]
    DownloadProgress {
        url: String,
        received: u64,
        total: Option<u64>,
    },
    DownloadCompleted {
        url: String,
        path: Option<PathBuf>,
        succeeded: bool,
    },
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    PermissionPrompt(PermissionPromptWindowPayload),
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    WebViewRenderFailure {
        window_id: WindowId,
        tab_id: u64,
        url: String,
        reason: String,
    },
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    UriChanged {
        window_id: WindowId,
        tab_id: u64,
        uri: String,
    },
}

/// Permission request payload tagged with its owning browser window.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
#[derive(Debug)]
pub struct PermissionPromptWindowPayload {
    pub window_id: WindowId,
    pub prompt: PermissionPromptPayload,
}

/// Shared interior-mutable network and permission state read by `WebView` callbacks.
#[derive(Clone)]
pub struct LiveNetPolicies {
    pub download_dir: Rc<RefCell<PathBuf>>,
    pub permissions: Rc<RefCell<PermissionsConfig>>,
    pub site_permissions: Rc<RefCell<BTreeMap<String, PermissionsConfig>>>,
    pub adblock_enabled: Rc<RefCell<bool>>,
    pub https_only: Rc<RefCell<bool>>,
}

/// Parent GTK widget container holding child `WebView` widgets on Unix targets.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub type WebViewContainer = gtk::Fixed;
/// Placeholder container type on non-Unix platforms where `WebView` attaches directly to `Window`.
#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
pub type WebViewContainer = ();

/// Map of active native `WebKit` permission prompts awaiting user response.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub type PendingPermissions = Rc<RefCell<HashMap<u64, webkit2gtk::PermissionRequest>>>;
/// Placeholder permission-request map on non-Unix targets.
#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
pub type PendingPermissions = Rc<RefCell<HashMap<u64, ()>>>;

/// Map of in-flight `WebKitGTK` downloads keyed by source URL for cancellation.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub type ActiveDownloads = Rc<RefCell<HashMap<String, webkit2gtk::Download>>>;
/// Placeholder active-downloads map on non-Unix targets.
#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
pub type ActiveDownloads = Rc<RefCell<HashMap<String, ()>>>;

/// Retained `WebKitWebContext` handles that already have `download-started` wired.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub type HookedContexts = Rc<RefCell<Vec<webkit2gtk::WebContext>>>;
/// Placeholder context list on non-Unix targets.
#[cfg(not(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
pub type HookedContexts = Rc<RefCell<Vec<()>>>;

/// Runtime handles passed into platform `WebView` hooks.
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub struct LinuxHookContext<'a> {
    pub proxy: &'a EventLoopProxy<UserEvent>,
    pub policies: &'a LiveNetPolicies,
    pub pending_permissions: &'a PendingPermissions,
    pub next_perm_id: &'a Rc<RefCell<u64>>,
    pub active_downloads: &'a ActiveDownloads,
    pub hooked_contexts: &'a HookedContexts,
}

/// Initialize the native child container inside `window` for mounting multi-tab `WebViews`.
pub fn setup_container(window: &Window) -> WebViewContainer {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        use gtk::prelude::*;
        use tao::platform::unix::WindowExtUnix;

        let fixed = gtk::Fixed::new();
        let vbox = window
            .default_vbox()
            .expect("tao window should provide a default GTK vbox");
        vbox.pack_start(&fixed, true, true, 0);
        fixed.show_all();
        fixed
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let _ = window;
    }
}

/// Attach Linux/BSD `WebKitGTK` hooks (downloads, non-blocking dialogs/popups, WebRTC guard, permissions).
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
pub fn attach_linux_webview_hooks(
    wv: &wry::WebView,
    window_id: WindowId,
    tab_id: u64,
    disable_webrtc: bool,
    ctx_handles: &LinuxHookContext<'_>,
) {
    use wry::WebViewExtUnix;

    let gtk_wv = wv.webview();
    attach_linux_downloads(&gtk_wv, ctx_handles);
    configure_linux_settings(&gtk_wv, disable_webrtc);
    attach_linux_dialogs_popups_fullscreen(&gtk_wv, window_id, tab_id, ctx_handles);
    attach_linux_permissions(&gtk_wv, window_id, tab_id, ctx_handles);
}

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn attach_linux_downloads(gtk_wv: &webkit2gtk::WebView, ctx_handles: &LinuxHookContext<'_>) {
    use webkit2gtk::{
        CacheModel, DownloadExt, URIRequestExt, URIResponseExt, WebContextExt, WebViewExt,
    };

    let Some(ctx) = gtk_wv.context() else {
        return;
    };
    ctx.set_cache_model(CacheModel::DocumentBrowser);

    let mut hooked = ctx_handles.hooked_contexts.borrow_mut();
    if hooked.contains(&ctx) {
        return;
    }
    hooked.push(ctx.clone());

    let dl_handles = Rc::clone(ctx_handles.active_downloads);
    let dl_dir = Rc::clone(&ctx_handles.policies.download_dir);
    let proxy_dl = ctx_handles.proxy.clone();

    ctx.connect_download_started(move |_, download| {
        let url = download
            .request()
            .and_then(|r| r.uri())
            .map(|u| u.to_string())
            .unwrap_or_default();
        if url.is_empty() {
            return;
        }
        download.set_allow_overwrite(true);
        dl_handles
            .borrow_mut()
            .insert(url.clone(), download.clone());

        // Use a fresh per-download failure Cell instead of wry's shared flag so a single
        // cancelled download never marks future downloads as failed.
        let dl_failed = Rc::new(Cell::new(false));

        let dl_dir_c = Rc::clone(&dl_dir);
        let p_start = proxy_dl.clone();
        let u_dest = url.clone();
        download.connect_decide_destination(move |dl, suggested| {
            let target_dir = dl_dir_c.borrow().clone();
            let _ = std::fs::create_dir_all(&target_dir);
            let suggested_path = PathBuf::from(suggested);
            let (filename, dest) =
                downloads::resolve_download_target(&target_dir, &u_dest, &suggested_path);
            dl.set_destination(&dest.to_string_lossy());
            let _ = p_start.send_event(UserEvent::DownloadStarted {
                url: u_dest.clone(),
                filename,
                path: dest,
            });
            true
        });

        let u_prog = url.clone();
        let p_prog = proxy_dl.clone();
        download.connect_received_data(move |dl, _| {
            let total = dl
                .response()
                .map(|r| r.content_length())
                .filter(|&n| n > 0);
            let _ = p_prog.send_event(UserEvent::DownloadProgress {
                url: u_prog.clone(),
                received: dl.received_data_length(),
                total,
            });
        });

        let dl_fin = Rc::clone(&dl_handles);
        let dl_fin_failed = Rc::clone(&dl_failed);
        let p_fin = proxy_dl.clone();
        let u_fin = url.clone();
        download.connect_finished(move |dl| {
            dl_fin.borrow_mut().remove(&u_fin);
            let ok = !dl_fin_failed.get();
            let path = ok
                .then(|| dl.destination().map(PathBuf::from))
                .flatten();
            let _ = p_fin.send_event(UserEvent::DownloadCompleted {
                url: u_fin.clone(),
                path,
                succeeded: ok,
            });
        });

        let dl_fail = Rc::clone(&dl_handles);
        let dl_fail_flag = Rc::clone(&dl_failed);
        download.connect_failed(move |_, _| {
            dl_fail_flag.set(true);
            dl_fail.borrow_mut().remove(&url);
        });
    });
}

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn configure_linux_settings(gtk_wv: &webkit2gtk::WebView, disable_webrtc: bool) {
    use webkit2gtk::{SettingsExt, WebViewExt};

    if let Some(wk_settings) = gtk_wv.settings() {
        wk_settings.set_enable_page_cache(false);
        wk_settings.set_enable_offline_web_application_cache(false);
        wk_settings.set_enable_dns_prefetching(false);
        if disable_webrtc {
            wk_settings.set_enable_webrtc(false);
        }
    }
}

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn attach_linux_dialogs_popups_fullscreen(
    gtk_wv: &webkit2gtk::WebView,
    window_id: WindowId,
    tab_id: u64,
    ctx_handles: &LinuxHookContext<'_>,
) {
    use webkit2gtk::{ScriptDialogType, URIRequestExt, WebViewExt};

    // Never call `dialog.close()` synchronously inside `script-dialog`: WebKitGTK automatically
    // closes synchronous dialogs on `true` return; closing early causes a use-after-free SIGSEGV.
    gtk_wv.connect_script_dialog(move |_, dialog| {
        match dialog.dialog_type() {
            ScriptDialogType::Confirm | ScriptDialogType::BeforeUnloadConfirm => {
                dialog.confirm_set_confirmed(true);
            }
            ScriptDialogType::Prompt => {
                let def = dialog.prompt_get_default_text().unwrap_or_default();
                dialog.prompt_set_text(&def);
            }
            _ => {}
        }
        if let Some(msg) = dialog.message() {
            tracing::info!(tab_id, message = %msg, "Resolved JS script dialog without blocking");
        }
        true
    });

    let proxy_create = ctx_handles.proxy.clone();
    let adblock_create = Rc::clone(&ctx_handles.policies.adblock_enabled);
    gtk_wv.connect_create(move |_, nav_action| {
        if let Some(uri) = nav_action.request().and_then(|r| r.uri()) {
            let s = uri.to_string();
            if !s.is_empty() && s != "about:blank" {
                if *adblock_create.borrow() && adblock::is_ad_or_tracker(&s) {
                    tracing::info!(url = %s, "Blocked ad popup creation");
                } else {
                    let _ = proxy_create.send_event(UserEvent::OpenUrlInNewTab {
                        window_id,
                        url: s,
                    });
                }
            }
        }
        None
    });

    let proxy_fs_enter = ctx_handles.proxy.clone();
    gtk_wv.connect_enter_fullscreen(move |_| {
        let _ = proxy_fs_enter.send_event(UserEvent::SetFullscreen {
            window_id,
            fullscreen: true,
        });
        true
    });

    let proxy_fs_leave = ctx_handles.proxy.clone();
    gtk_wv.connect_leave_fullscreen(move |_| {
        let _ = proxy_fs_leave.send_event(UserEvent::SetFullscreen {
            window_id,
            fullscreen: false,
        });
        true
    });

    let proxy_crash = ctx_handles.proxy.clone();
    gtk_wv.connect_web_process_terminated(move |view, reason| {
        let uri = view.uri().map(|u| u.to_string()).unwrap_or_default();
        let reason_label = match reason {
            webkit2gtk::WebProcessTerminationReason::Crashed => "process crashed",
            webkit2gtk::WebProcessTerminationReason::ExceededMemoryLimit => "exceeded memory limit",
            webkit2gtk::WebProcessTerminationReason::TerminatedByApi => "terminated",
            _ => "unexpected termination",
        };
        tracing::error!(tab_id, %uri, reason = reason_label, "WebKitWebProcess terminated");
        let _ = proxy_crash.send_event(UserEvent::WebViewRenderFailure {
            window_id,
            tab_id,
            url: uri,
            reason: reason_label.to_string(),
        });
    });

    gtk_wv.connect_load_failed(move |_view, _event, failing_uri, err| {
        let msg = err.message();
        if !msg.contains("cancelled") && !msg.contains("policy") {
            tracing::warn!(tab_id, %failing_uri, error = %msg, "WebKit main-frame load failed");
        }
        false
    });

    let proxy_uri = ctx_handles.proxy.clone();
    gtk_wv.connect_uri_notify(move |view| {
        if let Some(uri) = view.uri() {
            let _ = proxy_uri.send_event(UserEvent::UriChanged {
                window_id,
                tab_id,
                uri: uri.to_string(),
            });
        }
    });
}

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn attach_linux_permissions(
    gtk_wv: &webkit2gtk::WebView,
    window_id: WindowId,
    tab_id: u64,
    ctx_handles: &LinuxHookContext<'_>,
) {
    use gtk::glib::{Cast, ObjectExt};
    use webkit2gtk::{
        GeolocationPermissionRequest, NotificationPermissionRequest, PermissionRequestExt,
        UserMediaPermissionRequest, UserMediaPermissionRequestExt, WebViewExt,
    };

    let perms_ref = Rc::clone(&ctx_handles.policies.permissions);
    let site_perms_ref = Rc::clone(&ctx_handles.policies.site_permissions);
    let pending_ref = Rc::clone(ctx_handles.pending_permissions);
    let next_id_ref = Rc::clone(ctx_handles.next_perm_id);
    let proxy_perm = ctx_handles.proxy.clone();

    gtk_wv.connect_permission_request(move |view, request| {
        let kind = if let Some(media) = request.downcast_ref::<UserMediaPermissionRequest>() {
            match (media.is_for_video_device(), media.is_for_audio_device()) {
                (true, true) => PermissionKind::CameraAndMicrophone,
                (true, false) => PermissionKind::Camera,
                (false, true) => PermissionKind::Microphone,
                (false, false) => PermissionKind::Other,
            }
        } else if request.is::<GeolocationPermissionRequest>() {
            PermissionKind::Geolocation
        } else if request.is::<NotificationPermissionRequest>() {
            PermissionKind::Notifications
        } else {
            PermissionKind::Other
        };

        let uri_owned = view.uri().map(|u| u.to_string());
        let origin = extract_origin(uri_owned.as_deref());
        let policy = kind.evaluate_for_origin(
            &origin,
            *perms_ref.borrow(),
            &site_perms_ref.borrow(),
        );

        match policy {
            PermissionPolicy::Allow => {
                request.allow();
                true
            }
            PermissionPolicy::Deny => {
                request.deny();
                true
            }
            PermissionPolicy::Ask => {
                let mut id_guard = next_id_ref.borrow_mut();
                let request_id = *id_guard;
                *id_guard += 1;
                pending_ref
                    .borrow_mut()
                    .insert(request_id, request.clone());

                let _ = proxy_perm.send_event(UserEvent::PermissionPrompt(
                    PermissionPromptWindowPayload {
                        window_id,
                        prompt: PermissionPromptPayload {
                            request_id,
                            tab_id,
                            kind,
                            kind_label: kind.label().to_string(),
                            origin,
                        },
                    },
                ));
                true
            }
        }
    });
}

#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
fn extract_origin(uri: Option<&str>) -> String {
    let Some(raw) = uri else {
        return "This site".to_string();
    };
    if let Ok(parsed) = url::normalize(raw) {
        let host = parsed.host_str().unwrap_or("This site");
        return match parsed.port() {
            Some(p) => format!("{}://{}:{}", parsed.scheme(), host, p),
            None => format!("{}://{}", parsed.scheme(), host),
        };
    }
    "This site".to_string()
}

/// Grant or deny a pending native permission request identified by `request_id`.
pub fn resolve_os_permission(
    pending: &PendingPermissions,
    request_id: u64,
    allow: bool,
) {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        use webkit2gtk::PermissionRequestExt;
        if let Some(req) = pending.borrow_mut().remove(&request_id) {
            if allow {
                req.allow();
            } else {
                req.deny();
            }
        }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let _ = (pending, request_id, allow);
    }
}

/// Cancel an active native OS download matching `url`.
pub fn cancel_os_download(active_downloads: &ActiveDownloads, url: &str) {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    if let Some(dl) = active_downloads.borrow_mut().remove(url) {
        use webkit2gtk::DownloadExt;
        dl.cancel();
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let _ = (active_downloads, url);
    }
}

/// Read plain text from the OS clipboard (`CLIPBOARD` selection on X11/Wayland).
pub fn read_os_clipboard() -> Option<String> {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        let display = gtk::gdk::Display::default()?;
        let atom = gtk::gdk::Atom::intern("CLIPBOARD");
        let cb = gtk::Clipboard::for_display(&display, &atom);
        cb.wait_for_text().map(|s| s.to_string())
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        None
    }
}

/// Write plain text to the OS clipboard.
pub fn write_os_clipboard(text: &str) {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    if let Some(display) = gtk::gdk::Display::default() {
        let atom = gtk::gdk::Atom::intern("CLIPBOARD");
        let cb = gtk::Clipboard::for_display(&display, &atom);
        cb.set_text(text);
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let _ = text;
    }
}

/// Open a local folder in the host OS file manager.
pub fn open_folder_in_os(dir: &Path) {
    #[cfg(target_os = "linux")]
    let cmd = ("xdg-open", dir);
    #[cfg(target_os = "macos")]
    let cmd = ("open", dir);
    #[cfg(target_os = "windows")]
    let cmd = ("explorer", dir);
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let cmd = ("xdg-open", dir);

    if let Err(err) = std::process::Command::new(cmd.0).arg(cmd.1).spawn() {
        tracing::warn!(%err, path = %dir.display(), "Failed to open downloads folder");
    }
}

/// Decode the embedded `assets/icon.png` into a `tao` window icon.
#[cfg(any(target_os = "windows", target_os = "linux"))]
pub fn load_app_icon() -> Option<tao::window::Icon> {
    let icon_bytes: &[u8] = include_bytes!("../assets/icon.png");
    let decoder = png::Decoder::new(icon_bytes);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let rgba = buf[..info.buffer_size()].to_vec();
    tao::window::Icon::from_rgba(rgba, info.width, info.height).ok()
}

/// Apply pixel-accurate bounds to a child `WebView` inside `container`.
///
/// On Linux `gtk::Fixed`, `wry::WebView::set_bounds` only allocates size without calling
/// `Fixed::move_` or `set_size_request`, causing stacked views (like dedicated browser chrome
/// above content tabs) to snap back or overlap on GTK relayout.
pub fn set_webview_bounds(
    container: &WebViewContainer,
    wv: &wry::WebView,
    bounds: wry::Rect,
    scale_factor: f64,
) {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        use gtk::prelude::{FixedExt, WidgetExt};
        use wry::WebViewExtUnix;

        let pos = bounds.position.to_logical::<i32>(scale_factor);
        let size = bounds.size.to_logical::<i32>(scale_factor);
        let gtk_wv = wv.webview();
        container.move_(&gtk_wv, pos.x, pos.y);
        gtk_wv.set_size_request(size.width.max(1), size.height.max(1));
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let _ = (container, scale_factor);
    }
    let _ = wv.set_bounds(bounds);
}

/// Halt any in-progress page navigation on `wv`.
pub fn stop_os_loading(wv: &wry::WebView) {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        use webkit2gtk::WebViewExt;
        use wry::WebViewExtUnix;
        wv.webview().stop_loading();
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        let _ = wv.evaluate_script("try{window.stop();}catch(_){}");
    }
}

/// Find or highlight text matches inside `wv` using the native `WebKitGTK` find controller on Linux
/// or `window.find` fallback elsewhere.
pub fn find_in_webview(wv: &wry::WebView, query: &str, forward: bool, clear: bool) {
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        use webkit2gtk::{FindControllerExt, FindOptions, WebViewExt};
        use wry::WebViewExtUnix;
        if let Some(fc) = wv.webview().find_controller() {
            if clear || query.is_empty() {
                fc.search_finish();
                return;
            }
            let same_query = fc.search_text().as_deref() == Some(query);
            if same_query {
                if forward {
                    fc.search_next();
                } else {
                    fc.search_previous();
                }
            } else {
                let mut opts = FindOptions::CASE_INSENSITIVE | FindOptions::WRAP_AROUND;
                if !forward {
                    opts |= FindOptions::BACKWARDS;
                }
                fc.search(query, opts.bits(), 1000);
            }
        }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        if clear || query.is_empty() {
            let _ = wv.evaluate_script(
                "try{const s=window.getSelection&&window.getSelection();if(s)s.removeAllRanges();}catch(_){}",
            );
            return;
        }
        let q_json = serde_json::to_string(query).unwrap_or_else(|_| "\"\"".to_string());
        let backwards = if forward { "false" } else { "true" };
        let _ = wv.evaluate_script(&format!(
            "try{{window.find({q_json},false,{backwards},true,false,false,false);}}catch(_){{}}"
        ));
    }
}
