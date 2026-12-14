# HMLR (HyperMedia Language Runtime) — v1.7.0

[![Ecosystem: hyperlibs](https://img.shields.io/badge/ecosystem-hyperlibs-blue.svg)](https://github.com/hyperlibs)
[![Format: Pure .mx / .fx / .vss](https://img.shields.io/badge/schema-pure_.mx%2F.fx%2F.vss-purple.svg)](MANIFEST.mx)
[![Runtime Target: HTMX 4+](https://img.shields.io/badge/htmx-4.0%2B_native-emerald.svg)](README.mx)

**HMLR** is the native Rust runtime, `.mx`/`.fx`/`.vss` validation engine, WebAssembly ABI (`hmlr-wasm`), and browser DevTools extension for [`hyperlibs/hyperstackhtmx`](https://github.com/hyperlibs/hyperstackhtmx) `v1.7.0`. (Canonical `.mx` doc: [README.mx](README.mx).)

---

## 🏛️ Subsystems Matrix

| Subsystem | Name | Description |
| :--- | :--- | :--- |
| `parser_mx` | **Streaming .mx Parser** | Zero-copy parser for `@meta`, `@type`, `@model`, `@pin`, `@cell`, `@layer`, and escaped-pipe `\|` tables. |
| `compiler_fx` | **.fx Policy & HIR Kernel** | Parses `@fx` key-value policies and lowers `.fx` pipelines (`let`, `if`, `\|>`, `Ok`/`Err`) to `HIRNode` (`fx_engine.rs` + `hir.rs`). |
| `diagnostics` | **AI Self-Healing Engine** | Deterministic `@diag FX-XXXX` + SARIF 2.1.0 checks across `.mx`, `.fx`, `.vss`, and HTMX 4+ templates (retiring legacy HTMX 2 shims). |
| `wasm_vm` | **Wasm ABI (`hmlr-wasm`)** | Exports `hmlr_version` (`170`), `hmlr_parse_mx_len`, `hmlr_diag_htmx_count`, `hmlr_eval_fx_number`, and `hmlr_eval_add`. |
| `extension` | **DevTools Ext (MV3)** | Multi-browser extension listening to HTMX 4 colon events (`htmx:before:request` / `htmx:after:request`), `<script type="text/mx" hx-state>`, and XSS-safe panel rendering. |

---

## ⛔ Ecosystem Boundaries

1. **NO UI REIMPLEMENTATION**: UI components & `.vss` UIKit live in [`hyperlibs/hyperstackhtmx`](https://github.com/hyperlibs/hyperstackhtmx).
2. **NO 3D SHADER REIMPLEMENTATION**: 3D rendering belongs to `htmFX`.
3. **ZERO NODE/NPM**: Uses pure Rust (`cargo`) and optional `bun` integration verification cleanly (`Zero Node.js`).

---

## 🚀 Quick Start

```bash
# Run native Rust unit & integration tests (hmlr-core + hmlr-wasm)
cargo test

# Run zero-Node extension & manifest checks
bun test

# Build release binary & cdylib
cargo build --release

# Validate an HTMX 4 template, .fx policy, or .vss stylesheet
cargo run -- diag ../HTMXUI/views/init.html

# Verify contract alignment against hyperstackhtmx/schema/hyperstack.mx
cargo run -- sync ../HTMXUI/schema/hyperstack.mx
```

## 📜 License
MIT © hyperlibs
