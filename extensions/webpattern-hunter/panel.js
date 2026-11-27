// ============================================================
// WEBPATTERN HUNTER – Panel Logic
// ============================================================

let logs = [], alerts = [], selectedId = null, paused = false;
const container = document.getElementById('logContainer');
const detailsPanel = document.getElementById('detailsPanel');
const detailsContent = document.getElementById('detailsContent');

const statTotal = document.getElementById('statTotal');
const statFiles = document.getElementById('statFiles');
const statStorage = document.getElementById('statStorage');
const statAlerts = document.getElementById('statAlerts');
const statSecrets = document.getElementById('statSecrets');
const statSize = document.getElementById('statSize');

const filterInput = document.getElementById('filterInput');
const fileOnly = document.getElementById('fileOnly');
const storageOnly = document.getElementById('storageOnly');
const alertOnly = document.getElementById('alertOnly');
const apiOnly = document.getElementById('apiOnly');
const clearBtn = document.getElementById('clearBtn');
const exportBtn = document.getElementById('exportBtn');
const copyBtn = document.getElementById('copyBtn');
const analyzeBtn = document.getElementById('analyzeBtn');
const pauseBtn = document.getElementById('pauseBtn');
const closeDetails = document.getElementById('closeDetails');

// ===== Connect to background =====
const port = chrome.runtime.connect({ name: "wph-panel" });

port.onMessage.addListener((msg) => {
  if (msg.type === "init") {
    logs = msg.data || [];
    alerts = msg.alerts || [];
    render();
  } else if (msg.type === "new-request") {
    if (!paused) { logs.unshift(msg.data); render(); }
  } else if (msg.type === "alert") {
    alerts.unshift({ ...msg.data.entry, alertType: msg.data.alertType, alertMessage: msg.data.message });
    render();
  }
});

// ===== Render engine =====
function render() {
  const filter = filterInput.value.toLowerCase().trim();
  const showFiles = fileOnly.checked;
  const showStorage = storageOnly.checked;
  const showAlerts = alertOnly.checked;
  const showApi = apiOnly.checked;

  let filtered = logs.filter(e => {
    const matchFilter = !filter || e.url.toLowerCase().includes(filter) || e.hostname.toLowerCase().includes(filter) || e.pathname.toLowerCase().includes(filter) || e.contentType?.toLowerCase().includes(filter);
    const matchFile = !showFiles || e.isFile;
    const matchStorage = !showStorage || e.isStorage;
    const matchAlert = !showAlerts || (e.alertType || false);
    const matchApi = !showApi || e.isAPI;
    return matchFilter && matchFile && matchStorage && matchAlert && matchApi;
  });

  // Stats
  const totalFiles = logs.filter(e => e.isFile).length;
  const totalStorage = logs.filter(e => e.isStorage).length;
  const totalAlerts = alerts.length;
  const totalSecrets = logs.filter(e => e.secrets && e.secrets.length > 0).length;
  const totalBytes = logs.reduce((s, e) => s + (e.contentLength || 0), 0);
  const sizeMB = (totalBytes / (1024 * 1024)).toFixed(1);
  statTotal.textContent = logs.length;
  statFiles.textContent = totalFiles;
  statStorage.textContent = totalStorage;
  statAlerts.textContent = totalAlerts;
  statSecrets.textContent = totalSecrets;
  statSize.textContent = sizeMB + ' MB';

  if (filtered.length === 0) {
    container.innerHTML = `<div class="empty-state">${logs.length === 0 ? '🕵️‍♂️ Start browsing any site...' : '🔍 No matches'}</div>`;
    return;
  }

  container.innerHTML = filtered.map(e => {
    const statusClass = e.status < 400 ? 'status-ok' : (e.status < 500 ? 'status-warn' : 'status-err');
    const isSelected = e.id === selectedId;
    let highlight = '';
    if (e.alertType) highlight = 'highlight-alert';
    else if (e.isStorage) highlight = 'highlight-storage';
    else if (e.isFile) highlight = 'highlight-file';
    else if (e.isAPI) highlight = 'highlight-api';

    let tags = '';
    if (e.isFile) tags += `<span class="tag tag-file">📄</span>`;
    if (e.isStorage) tags += `<span class="tag tag-storage">💾</span>`;
    if (e.alertType) tags += `<span class="tag tag-alert">🚨</span>`;
    if (e.isAPI) tags += `<span class="tag tag-api">🔗</span>`;

    const queryKeys = Object.keys(e.query);
    let queryHtml = '';
    if (queryKeys.length > 0) {
      queryHtml = `<div class="query-table">
        ${queryKeys.slice(0, 5).map(k => `<span class="query-key">${esc(k)}</span><span class="query-value">${esc(e.query[k])}</span>`).join('')}
        ${queryKeys.length > 5 ? `<span class="query-key">... ${queryKeys.length - 5} more</span><span></span>` : ''}
      </div>`;
    }

    return `
      <div class="log-entry ${highlight} ${isSelected ? 'selected' : ''}" data-id="${e.id}" data-url="${e.url}">
        <div class="entry-meta">
          <span class="${statusClass}">[${e.status}]</span>
          <span class="method">${e.method}</span>
          <span class="host">${esc(e.hostname)}</span>
          <span class="path">${esc(e.pathname)}</span>
          ${tags}
          ${e.contentType ? `<span style="color:#484f58;font-size:10px;">${e.contentType.split(';')[0]}</span>` : ''}
          <span class="time">${e.timeFormatted}</span>
        </div>
        ${queryHtml}
      </div>
    `;
  }).join('');

  // Click handlers
  document.querySelectorAll('.log-entry').forEach(el => {
    el.addEventListener('click', () => {
      const id = el.dataset.id;
      if (id) {
        selectedId = id;
        const entry = logs.find(e => e.id === id);
        if (entry) showDetails(entry);
        render();
      }
    });
    el.addEventListener('dblclick', () => {
      const url = el.dataset.url;
      if (url) chrome.tabs.create({ url });
    });
  });
}

// ===== Show details =====
function showDetails(e) {
  detailsPanel.classList.remove('hidden');
  detailsContent.innerHTML = `
    <div class="detail-row"><span class="detail-label">URL</span><span class="detail-value">${esc(e.url)}</span></div>
    <div class="detail-row"><span class="detail-label">Method</span><span class="detail-value">${e.method}</span></div>
    <div class="detail-row"><span class="detail-label">Status</span><span class="detail-value">${e.status}</span></div>
    <div class="detail-row"><span class="detail-label">Host</span><span class="detail-value">${esc(e.hostname)}</span></div>
    <div class="detail-row"><span class="detail-label">Path</span><span class="detail-value">${esc(e.pathname)}</span></div>
    <div class="detail-row"><span class="detail-label">Content-Type</span><span class="detail-value">${e.contentType || 'Unknown'}</span></div>
    <div class="detail-row"><span class="detail-label">Size</span><span class="detail-value">${e.contentLength > 0 ? (e.contentLength/1024).toFixed(1)+' KB' : 'Unknown'}</span></div>
    <div class="detail-row"><span class="detail-label">Server</span><span class="detail-value">${e.server || 'Unknown'}</span></div>
    ${e.alertMessage ? `<div class="detail-row"><span class="detail-label">🚨 Alert</span><span class="detail-value" style="color:#f85149;">${e.alertMessage}</span></div>` : ''}
    ${e.secrets && e.secrets.length ? `<div class="detail-row"><span class="detail-label">🔑 Secrets</span><span class="detail-value" style="color:#f0883e;">${e.secrets.map(s => `${s.key}: ${s.value}`).join('; ')}</span></div>` : ''}
    ${e.emails && e.emails.length ? `<div class="detail-row"><span class="detail-label">📧 Emails</span><span class="detail-value" style="color:#58a6ff;">${e.emails.join(', ')}</span></div>` : ''}
  `;
}

function esc(str) { if (!str) return ''; const d=document.createElement('div'); d.textContent=str; return d.innerHTML; }

// ===== Events =====
filterInput.addEventListener('input', render);
fileOnly.addEventListener('change', render);
storageOnly.addEventListener('change', render);
alertOnly.addEventListener('change', render);
apiOnly.addEventListener('change', render);

clearBtn.addEventListener('click', () => {
  if (logs.length === 0) return;
  if (confirm('Clear all logs?')) { logs = []; alerts = []; chrome.runtime.sendMessage({action:'clearLogs'}); render(); }
});

exportBtn.addEventListener('click', () => {
  const data = { exportedAt: new Date().toISOString(), total: logs.length, alerts: alerts.length, logs: logs.slice(0, 1000), alerts: alerts.slice(0, 100) };
  const blob = new Blob([JSON.stringify(data, null, 2)], {type:'application/json'});
  const url = URL.createObjectURL(blob);
  chrome.downloads.download({ url, filename: `webpattern_${Date.now()}.json`, saveAs: true });
});

copyBtn.addEventListener('click', () => {
  const sel = document.querySelector('.log-entry.selected') || document.querySelector('.log-entry');
  if (sel) { navigator.clipboard.writeText(sel.dataset.url); }
});

analyzeBtn.addEventListener('click', () => {
  const sel = document.querySelector('.log-entry.selected');
  if (sel) {
    const url = sel.dataset.url;
    chrome.runtime.sendMessage({ action: 'analyze', url }, (res) => {
      alert(`Found ${res.total} related requests with ${res.entries.length} shown.`);
    });
  } else alert('Select a request first.');
});

pauseBtn.addEventListener('click', () => {
  paused = !paused;
  pauseBtn.textContent = paused ? '▶️ Resume' : '⏸️ Pause';
});

closeDetails.addEventListener('click', () => detailsPanel.classList.add('hidden'));

document.addEventListener('keydown', (e) => {
  if ((e.ctrlKey||e.metaKey) && e.key === 'f') { e.preventDefault(); filterInput.focus(); }
  if (e.key === 'Escape' && document.activeElement === filterInput) { filterInput.value=''; render(); filterInput.blur(); }
});

render();
console.log('✅ WebPattern Hunter panel ready.');