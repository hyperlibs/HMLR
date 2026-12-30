//! HMLR Native Runtime Tests (Rust Cargo Test Harness)
//! Zero-Node, pure native test verification.

use hmlr_core::{
    eval_fx_expr, parse_fx_policy, CodegenEngine, DiagnosticEngine, DirectiveRegistry, HIREnv,
    HIREvaluator, HIRNode, HIRVal, HMLRProvisioner, MXParser, SpatialEntityTelemetry,
    SpatialInspector, SpatialSnapshot,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn get_workspace_file(rel_path: &str) -> String {
    let mut p = PathBuf::from(rel_path);
    if !p.exists() {
        // Fallback for when running from crate directory
        p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(rel_path);
    }
    fs::read_to_string(&p).unwrap_or_else(|_| panic!("Failed to read {:?}", p))
}

#[test]
fn test_parse_manifest_mx() {
    let content = get_workspace_file("MANIFEST.mx");
    let doc = MXParser::parse(&content);

    assert_eq!(doc.meta.get("project"), Some(&"HMLR"));
    assert_eq!(doc.meta.get("runtime"), Some(&"hmlr@1.7"));
    assert!(doc.tables.len() >= 2, "Should parse SubsystemScope and BusProtocol tables");

    let scope_table = doc.tables.iter().find(|t| t.model == "SubsystemScope").unwrap();
    assert!(scope_table.rows.len() >= 6, "Must contain all 6 core subsystems");
}

#[test]
fn test_parse_hmlr_mx() {
    let content = get_workspace_file("hmlr.mx");
    let doc = MXParser::parse(&content);

    assert_eq!(doc.meta.get("project"), Some(&"HMLR"));
    assert_eq!(doc.meta.get("toolchain"), Some(&"Rust_Cargo_Wasm"));
    assert!(doc.tables.iter().any(|t| t.model == "ArchitectureLayer"));
    assert!(doc.tables.iter().any(|t| t.model == "ProhibitedPattern"));
}

#[test]
fn test_parse_grammar_and_codes_mx() {
    let grammar_content = get_workspace_file("src/syntax/grammar.mx");
    let doc_grammar = MXParser::parse(&grammar_content);
    assert!(doc_grammar.tables.iter().any(|t| t.model == "GrammarProduction"));

    let codes_content = get_workspace_file("src/diagnostics/codes.mx");
    let doc_codes = MXParser::parse(&codes_content);
    assert!(doc_codes.tables.iter().any(|t| t.model == "DiagnosticSpec"));
    assert!(codes_content.contains("FX-0402"), "Must include HTMX 4 diagnostic FX-0402");
}

#[test]
fn test_hir_evaluator() {
    let mut env = HIREnv::new();
    // let x = 20 in x + 22
    let prog = HIRNode::Let {
        name: "x".to_string(),
        val: Box::new(HIRNode::Const(HIRVal::Number(20.0))),
        body: Box::new(HIRNode::BinOp {
            op: "+".to_string(),
            left: Box::new(HIRNode::Var("x".to_string())),
            right: Box::new(HIRNode::Const(HIRVal::Number(22.0))),
        }),
    };

    let result = HIREvaluator::eval(&prog, &mut env).expect("Evaluation must succeed");
    assert_eq!(result, HIRVal::Number(42.0));
}

#[test]
fn test_hir_result_monad() {
    let mut env = HIREnv::new();
    let ok_node = HIRNode::ResultOk(Box::new(HIRNode::Const(HIRVal::Number(100.0))));
    let check_op = HIRNode::Apply {
        fn_name: "is_ok".to_string(),
        arg: Box::new(ok_node),
    };

    let result = HIREvaluator::eval(&check_op, &mut env).expect("Eval check");
    assert_eq!(result, HIRVal::Bool(true));
}

#[test]
fn test_installer_environment_detection() {
    let report = HMLRProvisioner::inspect_environment();
    assert!(!report.browsers.is_empty(), "Should detect at least one browser target");
    assert!(report.runtime_path.to_string_lossy().contains(".hmlr"), "Default install directory must be .hmlr");
}

#[test]
fn test_spatial_htmfx_inspector() {
    let snapshot = SpatialSnapshot {
        frame_id: 1,
        delta_time_ms: 8.33,
        active_cameras: 1,
        total_entities: 1,
        total_photons: 1000,
        physics_step_ms: 0.15,
        edge_db: None,
        entities: vec![SpatialEntityTelemetry {
            id: "hero_box".to_string(),
            entity_type: "VolumetricBox".to_string(),
            position: [0.0, 1.0, 0.0],
            rotation_euler_deg: [0.0, 45.0, 0.0],
            scale: [1.0, 1.0, 1.0],
            physics_active: true,
            linear_velocity: Some([0.0, -9.8, 0.0]),
            active_particles: Some(1000),
            metadata: HashMap::new(),
        }],
    };

    let output = SpatialInspector::inspect_snapshot(&snapshot);
    assert!(output.contains("@model SpatialEntityStatus"));
    assert!(output.contains("hero_box"));
    assert!(output.contains("VolumetricBox"));
}

#[test]
fn test_spatial_edge_db_parsing() {
    let raw_mx = r#"
@meta
  dataset: "Multi-Scale Tumor Atlas"

@layer L1 name="Tumor Stroma" opacity=0.85
@layer L2 name="Immune Infiltrate" opacity=0.95

@cell C_001 (10.5, 20.0, -5.2) layer=1 intensity=0.95 morton=48201
@cell C_002 (11.0, 20.5, -5.0) layer=2 intensity=0.78 morton=48202
"#;
    let doc = MXParser::parse(raw_mx);
    assert_eq!(doc.layers.len(), 2, "Must parse 2 SpatialEdgeDB layers");
    assert_eq!(doc.layers[0].name, "Tumor Stroma");
    assert_eq!(doc.cells.len(), 2, "Must parse 2 flat SpatialEdgeDB cells");
    assert_eq!(doc.cells[0].id, "C_001");
    assert_eq!(doc.cells[0].morton_code, 48201);
}

#[test]
fn test_matrix_delta_parsing() {
    let raw_deltas = r#"
Δ14:3:$9,450.00:bg-emerald-500
Δ15:4:Approved
@delta 16:5:Pending:bg-amber-500
"#;
    let doc = MXParser::parse(raw_deltas);
    assert_eq!(doc.deltas.len(), 3, "Must parse 3 matrix deltas");
    assert_eq!(doc.deltas[0].row, 14);
    assert_eq!(doc.deltas[0].col, 3);
    assert_eq!(doc.deltas[0].value, "$9,450.00");
    assert_eq!(doc.deltas[0].flash_class, Some("bg-emerald-500"));
}

#[test]
fn test_htmx4_linter_and_fx_engine() {
    let bad_markup = r#"<button hx-bolt-text="count" data-x="htmx:afterOnLoad">Submit</button>"#;
    let diags = DiagnosticEngine::validate_htmx_template(bad_markup);
    assert!(diags.iter().any(|d| d.code == "FX-0402"), "Flags legacy HTMX 2 markers");
    assert!(diags.iter().any(|d| d.code == "FX-0403"), "Flags hallucinated hx-bolt-* attributes");

    let good_markup = r#"<div hx-text="count" hx-action="count++"><script type="text/mx" hx-state>count: 0</script></div>"#;
    let diags_good = DiagnosticEngine::validate_htmx_template(good_markup);
    assert_eq!(diags_good.len(), 0);

    let fx_val = eval_fx_expr("let x = 21 in x * 2").expect("eval .fx expr");
    assert_eq!(fx_val, HIRVal::Number(42.0));

    let pol = parse_fx_policy("@fx hx-users 1.0\nendpoint: /_hs/events\nrespectDNT: true\n");
    assert!(pol.errors.is_empty());
    assert_eq!(pol.name, "hx-users");
    assert_eq!(pol.rules.get("endpoint").map(|s| s.as_str()), Some("/_hs/events"));
}

#[test]
fn test_escaped_pipe_and_layerz_table_parsing() {
    let raw_mx = r#"
@model PageSlot
  id: string
  parent: string
  slot: string
  layerz: int
  text: string

## Page Tree | @model PageSlot
| id     | parent | slot | layerz | text                 |
| hero_1 | sec_1  | left |      1 | Walk \| in \| Wisdom |
| badge  | hero_1 | over |      2 | Plain cell           |
"#;
    let doc = MXParser::parse(raw_mx);
    let table = doc.tables.iter().find(|t| t.model == "PageSlot").expect("PageSlot table must exist");
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].get("slot").map(|s| s.as_ref()), Some("left"));
    assert_eq!(table.rows[0].get("layerz").map(|s| s.as_ref()), Some("1"));
    assert_eq!(table.rows[0].get("text").map(|s| s.as_ref()), Some("Walk | in | Wisdom"));
    assert_eq!(table.rows[1].get("text").map(|s| s.as_ref()), Some("Plain cell"));
}

#[test]
fn test_golden_mx_escaping_and_pin_fixtures() {
    let content = get_workspace_file("fixtures/golden/mx_tables_edge_cases.mx");
    let doc = MXParser::parse(&content);
    let table = doc.tables.iter().find(|t| t.model == "GoldenRow").expect("GoldenRow table must exist");
    assert_eq!(table.rows.len(), 4);
    assert_eq!(table.rows[0].get("label").map(|s| s.as_ref()), Some("Escaped | Pipe"));
    assert_eq!(table.rows[1].get("notes").map(|s| s.as_ref()), Some("C:\\hyperlibs\\HMLR"));
    assert_eq!(table.rows[2].get("notes").map(|s| s.as_ref()), Some("Line1\nLine2\nLine3"));
    assert_eq!(table.rows[3].get("label").map(|s| s.as_ref()), Some("Mixed \\| BackslashPipe"));
    assert_eq!(table.rows[3].get("notes").map(|s| s.as_ref()), Some("Trail\\|BeforePipe"));

    assert_eq!(doc.pins.len(), 2);
    assert_eq!(doc.pins[0].id, "pin");
    assert_eq!(doc.pins[0].z, Some(2.0));
    assert_eq!(doc.pins[1].id, "hero_overlay");
    assert_eq!(doc.pins[1].z, Some(3.0));
}

#[test]
fn test_golden_sarif_2_1_0_standard_fields() {
    let diags = DiagnosticEngine::validate_htmx_template(r#"<span hx-bolt-text="title"></span>"#);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "FX-0403");
    assert_eq!(diags[0].culprit, "hx-bolt-text");
    assert_eq!(diags[0].safe_replacement, "hx-text");
    assert_eq!(diags[0].confidence, 1.0);

    let sarif = DiagnosticEngine::format_sarif(&diags, "template.html");
    let golden = get_workspace_file("fixtures/golden/diag_sarif_2_1_0.json");
    assert_eq!(sarif.trim(), golden.trim());
}

#[test]
fn test_codegen_and_custom_hy_override_hook() {
    let ext = get_workspace_file("fixtures/golden/custom_directives.mx");
    let mut reg = DirectiveRegistry::default_hyperstack();
    reg.apply_schema_extension(&ext);

    assert!(reg.is_registered("hy-route"));
    assert!(reg.is_registered("hy-island"));
    assert!(reg.is_registered("hx-custom"));

    let html_with_custom = r#"<div hy-route="/dashboard" hy-island="stats" hx-text="count"></div>"#;
    let diags_with_override = DiagnosticEngine::validate_htmx_template_with_registry(html_with_custom, &reg);
    assert!(diags_with_override.is_empty(), "Registered hy-* directives must pass");

    let html_unregistered = r#"<div hy-unknown="1"></div>"#;
    let diags_unregistered = DiagnosticEngine::validate_htmx_template_with_registry(html_unregistered, &reg);
    assert_eq!(diags_unregistered.len(), 1);
    assert_eq!(diags_unregistered[0].code, "FX-0404");

    let emitted_mx = CodegenEngine::emit_hyperstack_mx(&reg);
    assert!(emitted_mx.contains("| hy-route | hy- | transport |"));
    let emitted_go = CodegenEngine::emit_go_bindings(&reg, "goscript");
    assert!(emitted_go.contains("package goscript"));
    assert!(emitted_go.contains("AttrHyRoute = \"hy-route\""));
    let emitted_ts = CodegenEngine::emit_ts_bindings(&reg);
    assert!(emitted_ts.contains("HY_ROUTE: \"hy-route\""));
}
