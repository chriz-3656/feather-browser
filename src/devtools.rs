use wry::WebView;

/// Open the platform web inspector / developer tools for `webview`.
///
/// Delegates to `WebKitGTK` Inspector (Linux), `WKWebView` Web Inspector (macOS),
/// or `WebView2` `DevTools` (Windows) via `wry::WebView::open_devtools`.
pub fn open_devtools(webview: &WebView) {
    webview.open_devtools();
}
