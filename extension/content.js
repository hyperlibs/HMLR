/**
 * HMLR DevTools Content Script Bridge (Selective Tab Activation & HTMX 4 / Hyperstack v1.7.0 Telemetry)
 * ZERO OVERHEAD: Dormant until DevTools opens for this tab or explicit dev meta/query flag is set.
 */

(() => {
  let isActive = false;
  const reqTimings = new WeakMap();

  const relay = (type, detail) => {
    if (!isActive) return;
    try {
      chrome.runtime?.sendMessage?.({ type, detail });
    } catch (_) {}
  };

  const handleBeforeRequest = (e) => {
    if (!isActive) return;
    const key = e.detail?.requestConfig || e.target;
    if (key && typeof key === 'object') {
      reqTimings.set(key, performance.now());
    }
  };

  const handleAfterRequest = (e) => {
    if (!isActive) return;
    const cfg = e.detail?.requestConfig;
    const started = (cfg && reqTimings.get(cfg)) || (e.target && reqTimings.get(e.target));
    const durationMs = started ? Math.max(0.1, performance.now() - started) : 0;
    const targetEl = e.detail?.target || e.target;
    const rawText = e.detail?.xhr?.responseText || '';
    relay('HMLR_HYPERMEDIA_SWAP', {
      target: targetEl?.id || targetEl?.tagName?.toLowerCase() || 'document',
      durationMs,
      payloadSize: rawText.length
    });
  };

  const handleSignal = (e) => relay('HMLR_SIGNAL_EVENT', e.detail);
  const handleSpatial = (e) => relay('HMLR_SPATIAL_EVENT', e.detail);
  const handleDiag = (e) => relay('HMLR_DIAG_EVENT', e.detail);
  const handleToast = (e) => relay('HMLR_TOAST_EVENT', e.detail);
  const handleGridMutation = (e) => relay('HMLR_GRID_EVENT', e.detail);
  const handleOfflineSync = (e) => relay('HMLR_OFFLINE_EVENT', e.detail);
  const handleHistoryAction = (e) => relay('HMLR_HISTORY_EVENT', { action: e.type, detail: e.detail });

  function parseMxKeyValues(raw) {
    const out = {};
    for (const line of String(raw || '').split(/\r?\n/)) {
      const t = line.trim();
      if (!t || t.startsWith('#') || t.startsWith('@') || t.startsWith('|')) continue;
      const idx = t.indexOf(':');
      if (idx > 0) out[t.slice(0, idx).trim()] = t.slice(idx + 1).trim();
    }
    return out;
  }

  function inspectCspState() {
    try {
      const mxEls = document.querySelectorAll('script[type="text/mx"][hx-state], script[type="application/json"][hx-state]');
      mxEls.forEach((el) => {
        const raw = (el.textContent || '').trim();
        if (!raw) return;
        const type = (el.getAttribute('type') || '').toLowerCase();
        const parsed = type === 'text/mx' ? parseMxKeyValues(raw) : JSON.parse(raw);
        relay('HMLR_CSP_STATE_EVENT', parsed);
      });
    } catch (_) {}
  }

  function activateTelemetry() {
    if (isActive) return;
    isActive = true;
    window.addEventListener('hmlr:signal', handleSignal, { passive: true });
    window.addEventListener('htmx:before:request', handleBeforeRequest, { passive: true });
    window.addEventListener('htmx:after:request', handleAfterRequest, { passive: true });
    window.addEventListener('htmx:after:process', inspectCspState, { passive: true });
    window.addEventListener('htmfx:spatialUpdate', handleSpatial, { passive: true });
    window.addEventListener('hmlr:diag', handleDiag, { passive: true });
    window.addEventListener('htmx:diag', handleDiag, { passive: true });
    window.addEventListener('htmx:toast', handleToast, { passive: true });
    window.addEventListener('hx-grid:cell-mutated', handleGridMutation, { passive: true });
    window.addEventListener('hx-offline:sync', handleOfflineSync, { passive: true });
    window.addEventListener('hx-offline:queue-change', handleOfflineSync, { passive: true });
    window.addEventListener('$undo', handleHistoryAction, { passive: true });
    window.addEventListener('$redo', handleHistoryAction, { passive: true });

    inspectCspState();
  }

  function deactivateTelemetry() {
    if (!isActive) return;
    isActive = false;
    window.removeEventListener('hmlr:signal', handleSignal);
    window.removeEventListener('htmx:before:request', handleBeforeRequest);
    window.removeEventListener('htmx:after:request', handleAfterRequest);
    window.removeEventListener('htmx:after:process', inspectCspState);
    window.removeEventListener('htmfx:spatialUpdate', handleSpatial);
    window.removeEventListener('hmlr:diag', handleDiag);
    window.removeEventListener('htmx:diag', handleDiag);
    window.removeEventListener('htmx:toast', handleToast);
    window.removeEventListener('hx-grid:cell-mutated', handleGridMutation);
    window.removeEventListener('hx-offline:sync', handleOfflineSync);
    window.removeEventListener('hx-offline:queue-change', handleOfflineSync);
    window.removeEventListener('$undo', handleHistoryAction);
    window.removeEventListener('$redo', handleHistoryAction);
  }

  const hasMetaDev = document.querySelector('meta[name="hmlr-dev"][content="on"]') !== null;
  const hasQueryDev = window.location.search.includes('hmlr_dev=1');
  const hasGlobalDev = Boolean(window.__HMLR_DEV_MODE__);

  if (hasMetaDev || hasQueryDev || hasGlobalDev) {
    activateTelemetry();
  }

  chrome.runtime?.onMessage?.addListener((msg, _sender, sendResponse) => {
    if (msg.type === 'HMLR_ACTIVATE_TAB') {
      activateTelemetry();
      sendResponse({ status: 'activated', tabId: msg.tabId });
    } else if (msg.type === 'HMLR_DEACTIVATE_TAB') {
      deactivateTelemetry();
      sendResponse({ status: 'deactivated', tabId: msg.tabId });
    }
    return true;
  });
})();
