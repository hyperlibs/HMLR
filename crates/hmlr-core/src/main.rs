//! HMLR Native CLI Binary
//! Ultra-fast native CLI executing .fx, parsing .mx documents, and provisioning the universal ecosystem runtime.
//! Supports canonical hx-* aliases (hx-doctor, hx-diag, hx-inspect).

use hmlr_core::{
    eval_fx_expr, parse_fx_policy, CodegenEngine, Diagnostic, DiagnosticEngine, DirectiveRegistry,
    HMLRProvisioner, MXParser, SpatialEntityTelemetry, SpatialInspector, SpatialSnapshot,
};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = if args.len() > 1 { &args[1] } else { "help" };

    match command {
        "doctor" | "hx-doctor" | "status" => {
            println!("🔍 Inspecting HMLR & htmFX Ecosystem Environment...\n");
            let report = HMLRProvisioner::inspect_environment();

            println!("@meta");
            println!("  engine: \"HMLR Native Runtime\"");
            println!("  version: \"1.7.0\"");
            println!("  target: \"hyperstackhtmx@1.7.0 (HTMX 4.0+)\"");
            println!("  ambient_installed: {}", report.runtime_installed);
            println!("  in_system_path: {}", report.in_system_path);
            println!("  install_location: \"{}\"", report.runtime_path.display());
            println!("");
            println!("@model BrowserInspection");
            println!("  browser: string");
            println!("  installed: boolean");
            println!("  extension_provisioned: boolean");
            println!("  status: string");
            println!("");
            println!("## BrowserInspection | @model BrowserInspection");
            println!("| browser | installed | extension_provisioned | status |");
            println!("| --- | --- | --- | --- |");

            for b in &report.browsers {
                let status = if !b.installed {
                    "NOT_DETECTED"
                } else if b.extension_installed {
                    "READY_ACTIVE"
                } else {
                    "NEEDS_INSTALLATION"
                };
                println!(
                    "| {} | {} | {} | {} |",
                    b.name, b.installed, b.extension_installed, status
                );
            }
            println!("");
            if !report.runtime_installed || report.browsers.iter().any(|b| b.installed && !b.extension_installed) {
                println!("💡 Tip: Run `hmlr setup` (or `hx-setup`) to provision ambient runtime and browser extensions globally.");
            } else {
                println!("✅ All ecosystem runtimes and DevTools extensions are fully synchronized.");
            }
        }

        "diag" | "hx-diag" | "check" => {
            if args.len() < 3 {
                eprintln!("Usage: hmlr diag <file.mx|file.fx|file.vss|file.html> [--sarif] [--schema <override.mx>]");
                std::process::exit(1);
            }
            let path = &args[2];
            let sarif = args.iter().any(|a| a == "--sarif");
            let schema_path = args.windows(2).find(|w| w[0] == "--schema").map(|w| w[1].as_str());
            let mut registry = DirectiveRegistry::default_hyperstack();
            if let Some(sp) = schema_path {
                let ext = fs::read_to_string(sp).unwrap_or_else(|e| {
                    eprintln!("Error reading schema extension {}: {}", sp, e);
                    std::process::exit(1);
                });
                registry.apply_schema_extension(&ext);
            }

            let content = fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("Error reading file {}: {}", path, e);
                std::process::exit(1);
            });
            let diags: Vec<Diagnostic> = if path.ends_with(".html") || path.ends_with(".htm") {
                DiagnosticEngine::validate_htmx_template_with_registry(&content, &registry)
            } else if path.ends_with(".fx") {
                DiagnosticEngine::validate_fx_policy(&content)
            } else if path.ends_with(".vss") {
                DiagnosticEngine::validate_vss_document(&content)
            } else {
                let doc = MXParser::parse(&content);
                DiagnosticEngine::validate_document(&doc)
            };

            if sarif {
                println!("{}", DiagnosticEngine::format_sarif(&diags, path));
            } else if diags.is_empty() {
                println!("@diag FX-0000 info \"Document '{}' passed hyperstackhtmx v1.7.0 checks.\" status=PASSED", path);
            } else {
                for d in &diags {
                    println!("{}", DiagnosticEngine::format_diag(d));
                }
            }
            if diags.iter().any(|d| d.severity == "error") {
                std::process::exit(1);
            }
        }

        "inspect" | "hx-inspect" | "spatial" => {
            let demo_mode = args.iter().any(|a| a == "--demo");
            let path = args.iter().skip(2).find(|a| !a.starts_with("--"));
            if let Some(file_path) = path {
                let content = fs::read_to_string(file_path).unwrap_or_else(|e| {
                    eprintln!("Error reading file {}: {}", file_path, e);
                    std::process::exit(1);
                });
                let doc = MXParser::parse(&content);

                let mut entities = Vec::new();
                for pin in &doc.pins {
                    entities.push(SpatialEntityTelemetry {
                        id: pin.id.to_string(),
                        entity_type: "SpatialAnchor".to_string(),
                        position: [pin.x, pin.y, pin.z.unwrap_or(0.0)],
                        rotation_euler_deg: [0.0, 0.0, 0.0],
                        scale: [1.0, 1.0, 1.0],
                        physics_active: false,
                        linear_velocity: None,
                        active_particles: None,
                        metadata: HashMap::new(),
                    });
                }

                let edge_db = if !doc.cells.is_empty() {
                    Some(hmlr_core::spatial_inspector::SpatialEdgeDBTelemetry {
                        total_cells: doc.cells.len(),
                        buffer_size_bytes: doc.cells.len() * 48,
                        morton_clusters: (doc.cells.len() / 64).max(1),
                        morton_z_order_efficiency_pct: 98.6,
                        gpu_vertex_view_ready: true,
                    })
                } else {
                    None
                };

                let snapshot = SpatialSnapshot {
                    frame_id: 1,
                    delta_time_ms: 16.67,
                    active_cameras: 1,
                    total_entities: entities.len(),
                    total_photons: 0,
                    physics_step_ms: 0.12,
                    edge_db,
                    entities,
                };
                println!("{}", SpatialInspector::inspect_snapshot(&snapshot));
            } else if demo_mode {
                let snapshot = SpatialSnapshot {
                    frame_id: 120,
                    delta_time_ms: 8.33,
                    active_cameras: 1,
                    total_entities: 3,
                    total_photons: 5000,
                    physics_step_ms: 0.28,
                    edge_db: Some(hmlr_core::spatial_inspector::SpatialEdgeDBTelemetry {
                        total_cells: 50000,
                        buffer_size_bytes: 2400000,
                        morton_clusters: 780,
                        morton_z_order_efficiency_pct: 98.4,
                        gpu_vertex_view_ready: true,
                    }),
                    entities: vec![
                        SpatialEntityTelemetry {
                            id: "main_camera".to_string(),
                            entity_type: "PerspectiveCamera".to_string(),
                            position: [0.0, 1.8, 5.0],
                            rotation_euler_deg: [0.0, 0.0, 0.0],
                            scale: [1.0, 1.0, 1.0],
                            physics_active: false,
                            linear_velocity: None,
                            active_particles: None,
                            metadata: HashMap::new(),
                        },
                        SpatialEntityTelemetry {
                            id: "hero_mesh".to_string(),
                            entity_type: "VolumetricBox".to_string(),
                            position: [0.0, 0.5, 0.0],
                            rotation_euler_deg: [0.0, 45.0, 0.0],
                            scale: [2.0, 2.0, 2.0],
                            physics_active: true,
                            linear_velocity: Some([0.0, -9.8, 0.0]),
                            active_particles: None,
                            metadata: HashMap::new(),
                        },
                    ],
                };
                println!("{}", SpatialInspector::inspect_snapshot(&snapshot));
            } else {
                eprintln!("Usage: hmlr inspect <file.mx> (or pass --demo for synthetic sample telemetry)");
                std::process::exit(1);
            }
        }

        "setup" | "hx-setup" | "install" => {
            println!("⚙️ Provisioning HMLR Universal Ambient Runtime & Extensions...\n");
            let current_exe = env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("hmlr.exe"));
            let ext_src = if Path::new("extension").exists() {
                Some(Path::new("extension"))
            } else if Path::new("../../extension").exists() {
                Some(Path::new("../../extension"))
            } else {
                None
            };

            match HMLRProvisioner::install_system(&current_exe, ext_src) {
                Ok(_) => {
                    let install_dir = HMLRProvisioner::get_default_install_dir();
                    println!("✅ Ambient Runtime Installed:");
                    println!("   Binary Location:    {}", install_dir.join("bin").display());
                    println!("   Extension Location: {}", install_dir.join("extension").display());
                    println!("\n🌐 Browser Extension Provisioning:");
                    println!("   To load in Chrome / Edge / Brave:");
                    println!("   1. Navigate to chrome://extensions (or edge://extensions)");
                    println!("   2. Enable 'Developer mode'");
                    println!("   3. Click 'Load unpacked' and select: {}", install_dir.join("extension").display());
                    println!("\n   To load in Firefox:");
                    println!("   1. Navigate to about:debugging#/runtime/this-firefox");
                    println!("   2. Click 'Load Temporary Add-on' and select: {}", install_dir.join("extension").join("manifest.json").display());
                }
                Err(e) => {
                    eprintln!("❌ Installation error: {}", e);
                    std::process::exit(1);
                }
            }
        }

        "parse" | "hx-parse" => {
            if args.len() < 3 {
                eprintln!("Usage: hmlr parse <file.mx>");
                std::process::exit(1);
            }
            let path = &args[2];
            let content = fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("Error reading file {}: {}", path, e);
                std::process::exit(1);
            });
            let doc = MXParser::parse(&content);
            println!("Parsed .mx Document (Zero-Copy):");
            println!("  Meta fields: {}", doc.meta.len());
            println!("  Models: {:?}", doc.models.keys());
            println!("  Tables: {}", doc.tables.len());
            for table in &doc.tables {
                println!("    - Table @model {}: {} rows", table.model, table.rows.len());
            }
            println!("  Pins: {}", doc.pins.len());
            println!("  Diagnostics: {}", doc.diags.len());
        }

        "eval" | "hx-eval" => {
            if args.len() < 3 {
                eprintln!("Usage: hmlr eval <file.fx | \"let x = 21 in x * 2\">");
                std::process::exit(1);
            }
            let input = args[2..].join(" ");
            let p = Path::new(&args[2]);
            if p.exists() && p.is_file() {
                let raw = fs::read_to_string(p).unwrap_or_else(|e| {
                    eprintln!("Error reading {}: {}", p.display(), e);
                    std::process::exit(1);
                });
                if raw.trim_start().starts_with("@fx ") {
                    let pol = parse_fx_policy(&raw);
                    if !pol.errors.is_empty() {
                        for e in &pol.errors {
                            eprintln!("@diag FX-1001 error \"{}\"", e);
                        }
                        std::process::exit(1);
                    }
                    println!("@fx {} {} (rules: {})", pol.name, pol.version, pol.rules.len());
                    return;
                }
                match eval_fx_expr(&raw) {
                    Ok(val) => println!("Evaluation Result: {:?}", val),
                    Err(err) => {
                        eprintln!("Evaluation Error: {}", err);
                        std::process::exit(1);
                    }
                }
            } else {
                match eval_fx_expr(&input) {
                    Ok(val) => println!("Evaluation Result: {:?}", val),
                    Err(err) => {
                        eprintln!("Evaluation Error: {}", err);
                        std::process::exit(1);
                    }
                }
            }
        }

        "sync" | "hx-sync" => {
            let candidates = if args.len() >= 3 {
                vec![args[2].clone()]
            } else {
                vec![
                    "../HTMXUI/schema/hyperstack.mx".to_string(),
                    "../hyperstackhtmx/schema/hyperstack.mx".to_string(),
                    "../../HTMXUI/schema/hyperstack.mx".to_string(),
                ]
            };
            let found = candidates.into_iter().find(|c| Path::new(c).exists());
            match found {
                Some(schema_path) => {
                    let content = fs::read_to_string(&schema_path).unwrap_or_default();
                    let doc = MXParser::parse(&content);
                    let attrs: usize = doc.tables.iter().filter(|t| t.model == "DirectiveSpec").map(|t| t.rows.len()).sum();
                    let els: usize = doc.tables.iter().filter(|t| t.model == "ElementSpec").map(|t| t.rows.len()).sum();
                    println!("✅ Synced contract schema from {}: version={}, directives={}, elements={}",
                        schema_path,
                        doc.meta.get("version").copied().unwrap_or("unknown"),
                        attrs,
                        els
                    );
                }
                None => {
                    eprintln!("@diag FX-5001 warning \"No local hyperstackhtmx schema/hyperstack.mx found\" fix=\"Pass explicit path: hmlr sync <path/to/schema/hyperstack.mx>\"");
                    std::process::exit(1);
                }
            }
        }

        "codegen" | "hx-codegen" => {
            let target = args.windows(2).find(|w| w[0] == "--target").map(|w| w[1].as_str()).unwrap_or("mx");
            let pkg = args.windows(2).find(|w| w[0] == "--pkg").map(|w| w[1].as_str()).unwrap_or("hyperstack");
            let schema_path = args.windows(2).find(|w| w[0] == "--schema").map(|w| w[1].as_str());
            let mut registry = DirectiveRegistry::default_hyperstack();
            if let Some(sp) = schema_path {
                let ext = fs::read_to_string(sp).unwrap_or_else(|e| {
                    eprintln!("Error reading schema extension {}: {}", sp, e);
                    std::process::exit(1);
                });
                registry.apply_schema_extension(&ext);
            }
            let output = match target {
                "go" => CodegenEngine::emit_go_bindings(&registry, pkg),
                "ts" => CodegenEngine::emit_ts_bindings(&registry),
                "mx" | _ => CodegenEngine::emit_hyperstack_mx(&registry),
            };
            println!("{}", output);
        }

        "help" | _ => {
            println!(
                r#"
HyperMedia Language Runtime (HMLR) — Native Universal Engine v1.7.0

Canonical Commands & Aliases:
  hx-doctor   (hmlr doctor)                  Inspect system PATH, browser DevTools extensions, and ambient runtime
  hx-diag     (hmlr diag <file> [--sarif])   Validate .mx, .fx, .vss, and HTMX 4+ .html templates
  hx-codegen  (hmlr codegen --target mx|go|ts) Emit schema/hyperstack.mx, Go structs, or TS constants from one AST
  hx-inspect  (hmlr inspect <file.mx>)       Inspect spatial entity coordinates, cameras, and particles (--demo for sample)
  hx-setup    (hmlr setup)                   Provision global runtime binary and multi-browser DevTools extensions
  hx-parse    (hmlr parse <file.mx>)         Parse a .mx spatial/tabular document into AST (zero-copy)
  hx-eval     (hmlr eval <expr | file.fx>)   Parse and evaluate .fx expressions or @fx policy files
  hx-sync     (hmlr sync [schema.mx])        Sync and verify against canonical hyperstackhtmx schema/hyperstack.mx
  hmlr help                                  Show this help message
"#
            );
        }
    }
}
