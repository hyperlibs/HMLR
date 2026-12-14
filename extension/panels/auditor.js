// HMLR Hypermedia Auditor Panel Controller (XSS-Safe DOM APIs)
const port = chrome.runtime?.connect?.({ name: 'hmlr-auditor-panel' });
const tbody = document.getElementById('audits-body');

function textCell(val, className) {
  const td = document.createElement('td');
  if (className) {
    const span = document.createElement('span');
    span.className = className;
    span.textContent = String(val);
    td.appendChild(span);
  } else {
    td.textContent = String(val);
  }
  return td;
}

port?.onMessage?.addListener((msg) => {
  if (msg.type === 'HMLR_HYPERMEDIA_SWAP' && msg.detail && tbody) {
    const { target, durationMs, payloadSize } = msg.detail;
    const ms = Number(durationMs || 0);
    const isFast = ms < 50;
    const row = document.createElement('tr');
    row.append(
      textCell(`#${target || 'document'}`),
      textCell(`${ms.toFixed(1)} ms`),
      textCell(`${Number(payloadSize || 0)} B`),
      textCell('100% (Pure HTML)'),
      textCell(isFast ? 'PASS' : 'WARN (>50ms)', isFast ? 'passed' : 'warning')
    );
    tbody.prepend(row);
  }
});
