// ============================================================
// WEBPATTERN HUNTER – Background Service Worker
// Intercepts all requests, logs metadata, and runs pattern analysis
// ============================================================

let requestLog = [];
let alertLog = [];
const MAX_LOG = 5000;
const STORAGE_KEY = 'webpattern_logs';

// Shared patterns (all sites, generic)
const PATTERNS = {
  fileExtensions: /\.(pdf|docx?|xlsx?|zip|rar|7z|tar|gz|png|jpg|jpeg|gif|bmp|svg|webp|mp4|mp3|wav|json|xml|csv|exe|msi|dmg|apk|iso|img)$/i,
  storageHosts: /storage|cdn|s3|cloudfront|raw|uploads|files|media|assets|static|images|img|videos|audio|downloads/i,
  paymentKeywords: /pay|checkout|plan|subscribe|premium|upgrade|purchase|billing|cart|order|invoice|payment|wallet|subscription|pricing|premium/i,
  apiPatterns: /\/api\/|\/v\d+\/|\/graphql|\/gql|\/rest\/|\/service\//i,
  jwt: /eyJ[a-zA-Z0-9_-]+\.eyJ[a-zA-Z0-9_-]+\.[a-zA-Z0-9_-]+/
};

// ===== Persistence =====
async function saveLogs() {
  try {
    const data = { logs: requestLog.slice(0, 1000), alerts: alertLog.slice(0, 500), timestamp: Date.now() };
    await chrome.storage.local.set({ [STORAGE_KEY]: data });
  } catch (e) {}
}

async function loadLogs() {
  try {
    const result = await chrome.storage.local.get(STORAGE_KEY);
    if (result[STORAGE_KEY]) {
      requestLog = result[STORAGE_KEY].logs || [];
      alertLog = result[STORAGE_KEY].alerts || [];
    }
  } catch (e) {}
}
loadLogs();

// ===== DevTools Panel Connection =====
let panelPort = null;
chrome.runtime.onConnect.addListener((port) => {
  if (port.name === "wph-panel") {
    panelPort = port;
    port.postMessage({ type: "init", data: requestLog.slice(0, 500), alerts: alertLog.slice(0, 100) });
    port.onDisconnect.addListener(() => { panelPort = null; });
  }
});

// ===== Request Interceptor =====
chrome.webRequest.onCompleted.addListener(
  async (details) => {
    if (details.url.startsWith('chrome-extension://') || details.url.startsWith('chrome://')) return;

    try {
      const url = new URL(details.url);
      const query = Object.fromEntries(url.searchParams.entries());

      let contentType = '', contentLength = 0, server = '', setCookies = [], securityHeaders = {};
      if (details.responseHeaders) {
        for (const h of details.responseHeaders) {
          const name = h.name.toLowerCase(), value = h.value;
          if (name === 'content-type') contentType = value;
          if (name === 'content-length') contentLength = parseInt(value, 10) || 0;
          if (name === 'server') server = value;
          if (name === 'set-cookie') setCookies.push(value);
          if (['content-security-policy','strict-transport-security','x-frame-options','x-content-type-options','referrer-policy','permissions-policy'].includes(name))
            securityHeaders[name] = value;
        }
      }

      const isFile = PATTERNS.fileExtensions.test(url.pathname);
      const isStorage = PATTERNS.storageHosts.test(url.hostname + url.pathname);
      const isPayment = PATTERNS.paymentKeywords.test(url.hostname + url.pathname);
      const isAPI = PATTERNS.apiPatterns.test(url.pathname);

      // Detect secrets in query
      let secrets = [], emails = [], ips = [], jwtTokens = [];
      for (const [k, v] of Object.entries(query)) {
        if (/api[_-]?key|secret|token|password|credential|bearer|auth|jwt|aws[_-]?secret|private[_-]?key/i.test(k) ||
            /api[_-]?key|secret|token|password|credential|bearer|auth|jwt|aws[_-]?secret|private[_-]?key/i.test(v))
          secrets.push({ key: k, value: v.substring(0, 20)+'…' });
        if (/[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/.test(v)) emails.push(v);
        if (/\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b/.test(v)) ips.push(v);
        if (PATTERNS.jwt.test(v)) jwtTokens.push(v.substring(0, 30)+'…');
      }

      const entry = {
        id: `${Date.now()}_${Math.random().toString(36).substr(2, 6)}`,
        url: details.url,
        method: details.method,
        status: details.statusCode,
        hostname: url.hostname,
        pathname: url.pathname,
        query,
        isFile,
        isStorage,
        isPayment,
        isAPI,
        contentType,
        contentLength,
        server,
        securityHeaders,
        setCookies,
        secrets,
        emails,
        ips,
        jwtTokens,
        time: new Date().toISOString(),
        timeFormatted: new Date().toLocaleTimeString(),
        timestamp: Date.now()
      };

      requestLog.unshift(entry);
      if (requestLog.length > MAX_LOG) requestLog.length = MAX_LOG;

      // ---- Pattern Analysis (generic) ----
      let alerts = [];

      // 1. File before payment (potential bypass)
      if (entry.isFile && entry.status === 200 && entry.contentLength > 0) {
        const recentPayment = requestLog.slice(0, 10).some(e => e.isPayment && e.id !== entry.id);
        if (recentPayment) {
          alerts.push({ type: 'paywall_bypass', entry, message: 'File loaded after payment request – possible bypass!' });
        }
      }

      // 2. Missing security headers
      const missing = Object.keys(securityHeaders).filter(h => !securityHeaders[h]);
      if (missing.length > 0 && (missing.includes('content-security-policy') || missing.includes('strict-transport-security'))) {
        alerts.push({ type: 'missing_headers', entry, message: `Missing critical security headers: ${missing.join(', ')}` });
      }

      // 3. Exposed secrets in URL
      if (entry.secrets.length > 0) {
        alerts.push({ type: 'exposed_secret', entry, message: `Exposed secret in URL: ${entry.secrets[0].key}` });
      }

      // 4. Predictable file ID? (e.g., numeric or short hash)
      if (entry.isFile && /\/[0-9]+\//.test(entry.pathname)) {
        alerts.push({ type: 'predictable_id', entry, message: 'Predictable numeric ID in file path – possible IDOR' });
      }

      // Store alerts
      for (const alert of alerts) {
        alertLog.unshift({ ...entry, alertType: alert.type, alertMessage: alert.message });
        if (alertLog.length > 500) alertLog.length = 500;
        // Notify panel
        if (panelPort) {
          panelPort.postMessage({ type: "alert", data: { entry, alertType: alert.type, message: alert.message } });
        }
        // Show notification
        chrome.notifications.create({
          type: 'basic', iconUrl: 'icon48.png',
          title: `⚠️ ${alert.type.replace('_', ' ')}`,
          message: alert.message
        });
      }

      // Send new request to panel
      if (panelPort) {
        panelPort.postMessage({ type: "new-request", data: entry });
      }

      if (requestLog.length % 50 === 0) saveLogs();

    } catch (e) { /* ignore */ }
  },
  { urls: ["<all_urls>"] },
  ["responseHeaders"]
);

// ===== Message Handling =====
chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (msg.action === "clearLogs") {
    requestLog = []; alertLog = []; saveLogs(); sendResponse({ success: true });
  }
  if (msg.action === "getLogs") {
    sendResponse({ data: requestLog.slice(0, 500), alerts: alertLog.slice(0, 100) });
  }
  if (msg.action === "analyze") {
    const entries = requestLog.filter(e => e.url.includes(msg.url));
    sendResponse({ entries: entries.slice(0, 50), total: entries.length });
  }
  return true;
});

console.log('✅ WebPattern Hunter active');