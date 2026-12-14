// HMLR 3D Spatial HUD & SpatialEdgeDB Panel Controller (XSS-Safe DOM APIs)
const port = chrome.runtime?.connect?.({ name: 'hmlr-spatial-panel' });
const tbody = document.getElementById('spatial-body');
const cellsVal = document.getElementById('db-cells');
const mortonVal = document.getElementById('morton-eff');
const photonsVal = document.getElementById('active-photons');
const physicsVal = document.getElementById('physics-time');

function cellWithChild(tag, className, text) {
  const td = document.createElement('td');
  if (tag) {
    const el = document.createElement(tag);
    if (className) el.className = className;
    el.textContent = String(text);
    td.appendChild(el);
  } else {
    td.textContent = String(text);
  }
  return td;
}

port?.onMessage?.addListener((msg) => {
  if (msg.type === 'HMLR_SPATIAL_EVENT' && msg.detail) {
    const { id, type, pos, rot, scale, edge_db, total_photons, physics_step_ms } = msg.detail;

    if (edge_db) {
      if (cellsVal && edge_db.total_cells !== undefined) cellsVal.textContent = Number(edge_db.total_cells).toLocaleString();
      if (mortonVal) mortonVal.textContent = `${Number(edge_db.morton_efficiency ?? 98.4).toFixed(1)}%`;
    }
    if (total_photons !== undefined && photonsVal) photonsVal.textContent = Number(total_photons).toLocaleString();
    if (physics_step_ms !== undefined && physicsVal) physicsVal.textContent = `${Number(physics_step_ms).toFixed(2)} ms`;

    if (id && tbody) {
      const safeId = String(id);
      let row = document.getElementById(`node-${safeId}`);
      if (!row) {
        row = document.createElement('tr');
        row.id = `node-${safeId}`;
        tbody.prepend(row);
      }
      const kindClass = type === 'SpatialEdgeDB' ? 'type-cell' : type === 'PerspectiveCamera' ? 'type-pin' : 'type-3d';
      row.replaceChildren(
        cellWithChild('code', '', safeId),
        cellWithChild('span', kindClass, type || 'Node3D'),
        cellWithChild('span', 'coord-val', `(${Array.isArray(pos) ? pos.join(', ') : '0,0,0'})`),
        cellWithChild('', '', `(${Array.isArray(rot) ? rot.join(', ') : '0,0,0'})`),
        cellWithChild('', '', `[${Array.isArray(scale) ? scale.join(', ') : '1,1,1'}]`),
        cellWithChild('', '', 'physics: true, active: true')
      );
    }
  }
});
