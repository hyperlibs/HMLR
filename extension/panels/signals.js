// HMLR Signals & Scoped State Panel Controller (XSS-Safe DOM APIs)
const filterInput = document.getElementById('filter-input');
const tbody = document.getElementById('signals-body');
const offlineVal = document.getElementById('count-offline');

filterInput?.addEventListener('input', (e) => {
  const query = String(e.target?.value || '').toLowerCase();
  const rows = tbody?.getElementsByTagName('tr') || [];
  for (const row of rows) {
    const text = (row.textContent || '').toLowerCase();
    row.style.display = text.includes(query) ? '' : 'none';
  }
});

function renderCell(tag, className, text) {
  const td = document.createElement('td');
  const el = document.createElement(tag);
  if (className) el.className = className;
  el.textContent = String(text ?? '');
  td.appendChild(el);
  return td;
}

function renderSignalRow(row, { id, valText, subText, hzText, badgeClass, badgeText }) {
  row.replaceChildren(
    renderCell('code', '', id),
    renderCell('strong', '', valText),
    renderCell('span', 'badge-sub', subText),
    renderCell('span', 'badge-hz', hzText),
    renderCell('span', badgeClass, badgeText)
  );
}

if (typeof chrome !== 'undefined' && chrome.runtime?.onMessage) {
  chrome.runtime.onMessage.addListener((msg) => {
    if (!tbody) return;
    if (msg.type === 'HMLR_SIGNAL_EVENT' && msg.detail) {
      const { id, value, subscribers, hz, isScoped, scopeVar } = msg.detail;
      const safeId = String(id || 'unknown');
      let row = document.getElementById(`sig-${safeId}`);
      if (!row) {
        row = document.createElement('tr');
        row.id = `sig-${safeId}`;
        tbody.prepend(row);
      }
      renderSignalRow(row, {
        id: safeId,
        valText: typeof value === 'object' ? JSON.stringify(value) : String(value),
        subText: `${subscribers || 1} elements`,
        hzText: `${hz || 60} Hz`,
        badgeClass: isScoped ? 'badge-scope' : 'badge-sub',
        badgeText: isScoped ? `hx-for (${scopeVar || 'item'})` : 'GLOBAL'
      });
    } else if (msg.type === 'HMLR_OFFLINE_EVENT' && msg.detail) {
      if (offlineVal && msg.detail.queueLength !== undefined) {
        offlineVal.textContent = `${msg.detail.queueLength} Pending`;
      }
    } else if (msg.type === 'HMLR_CSP_STATE_EVENT' && msg.detail) {
      for (const [k, v] of Object.entries(msg.detail)) {
        let row = document.getElementById(`sig-${k}`);
        if (!row) {
          row = document.createElement('tr');
          row.id = `sig-${k}`;
          tbody.appendChild(row);
        }
        renderSignalRow(row, {
          id: k,
          valText: typeof v === 'object' ? JSON.stringify(v) : String(v),
          subText: 'CSP Initial',
          hzText: '0 Hz',
          badgeClass: 'badge-sub',
          badgeText: 'hx-state'
        });
      }
    }
  });
}
