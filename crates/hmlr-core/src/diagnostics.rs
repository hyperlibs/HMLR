//! HMLR AI Self-Healing Diagnostics
//! Validates .mx, .fx, .vss, and HTMX 4+ / hyperstackhtmx templates cleanly.

use crate::fx_engine::parse_fx_policy;
use crate::parser_mx::MXDocument;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: &'static str,
    pub message: String,
    pub fix: &'static str,
}

pub struct DiagnosticEngine;

impl DiagnosticEngine {
    pub fn validate_document(doc: &MXDocument) -> Vec<Diagnostic> {
        let mut diags = Vec::new();

        for table in &doc.tables {
            if !table.model.is_empty() && !doc.models.contains_key(table.model) {
                diags.push(Diagnostic {
                    code: "FX-1002",
                    severity: "warning",
                    message: format!("Table references model '{}' without declaration", table.model),
                    fix: "Add @model declaration for the table",
                });
            }
        }

        diags
    }

    /// Validates HTML templates against HTMX 4.0+ & hyperstackhtmx v1.7.0 conventions (Zero HTMX 2 shims).
    pub fn validate_htmx_template(template_html: &str) -> Vec<Diagnostic> {
        let mut diags = Vec::new();

        for legacy in ["htmx.defineExtension", "htmx:afterOnLoad", "htmx:afterProcessNode"] {
            if template_html.contains(legacy) {
                diags.push(Diagnostic {
                    code: "FX-0402",
                    severity: "error",
                    message: format!("Legacy HTMX 2 API '{}' detected; hyperstackhtmx requires HTMX 4.0+", legacy),
                    fix: "Migrate to htmx.registerExtension() and colon lifecycle events (htmx:before:request, htmx:after:request, htmx:after:process)",
                });
            }
        }

        for bogus in ["hx-bolt-text", "hx-bolt-show", "hx-bolt-style", "hx-bolt-class"] {
            if template_html.contains(bogus) {
                diags.push(Diagnostic {
                    code: "FX-0403",
                    severity: "error",
                    message: format!("Hallucinated attribute '{}' is invalid in hyperstackhtmx", bogus),
                    fix: "Use canonical hx-text, hx-show, hx-style, or hx-class attributes declared in schema/hyperstack.mx",
                });
            }
        }

        if template_html.contains("eval(") || template_html.contains("new Function(") {
            diags.push(Diagnostic {
                code: "FX-4002",
                severity: "error",
                message: "Unsafe dynamic evaluation detected in template payload".to_string(),
                fix: "Move expressions into zero-eval HxBolt directives or declarative .fx policies",
            });
        }

        if template_html.contains(r#"type="application/json" hx-state"#)
            || template_html.contains(r#"type='application/json' hx-state"#)
        {
            diags.push(Diagnostic {
                code: "FX-0106",
                severity: "warning",
                message: "Legacy JSON hx-state script detected".to_string(),
                fix: r#"Prefer `<script type="text/mx" hx-state>` per AGENTS.mx MX_FIRST_FORMAT"#,
            });
        }

        diags
    }

    /// Validates `.fx` declarative policies (`@fx name 1.0` + flat `key: value`).
    pub fn validate_fx_policy(source: &str) -> Vec<Diagnostic> {
        let parsed = parse_fx_policy(source);
        parsed
            .errors
            .into_iter()
            .map(|msg| Diagnostic {
                code: "FX-1001",
                severity: "error",
                message: msg,
                fix: "Use `@fx <name> 1.0` followed by flat `key: value` rules without eval()",
            })
            .collect()
    }

    /// Validates `.vss` Visual Style Script files for zero-eval safety and structure.
    pub fn validate_vss_document(source: &str) -> Vec<Diagnostic> {
        let mut diags = Vec::new();
        if !source.contains("@meta") {
            diags.push(Diagnostic {
                code: "FX-1001",
                severity: "warning",
                message: "Missing @meta header block in .vss stylesheet".to_string(),
                fix: "Add @meta with name and version at top of .vss file",
            });
        }
        if source.contains("eval(") || source.contains("new Function(") || source.contains("expression(") {
            diags.push(Diagnostic {
                code: "FX-4002",
                severity: "error",
                message: "Unsafe script/expression call detected inside .vss file".to_string(),
                fix: "Use pure CSS custom property bindings (--vss-mx/--vss-my) and @fx policy keys",
            });
        }
        diags
    }

    pub fn format_diag(diag: &Diagnostic) -> String {
        format!(
            "@diag {} {} \"{}\" fix=\"{}\"",
            diag.code, diag.severity, diag.message, diag.fix
        )
    }

    pub fn format_sarif(diags: &[Diagnostic], uri: &str) -> String {
        let mut items = Vec::with_capacity(diags.len());
        for d in diags {
            let level = if d.severity == "error" { "error" } else { "warning" };
            items.push(format!(
                r#"{{"ruleId":"{}","level":"{}","message":{{"text":"{}"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"{}"}}}}}}],"fixes":[{{"description":{{"text":"{}"}}}}]}}"#,
                d.code,
                level,
                d.message.replace('"', "\\\""),
                uri.replace('"', "\\\""),
                d.fix.replace('"', "\\\"")
            ));
        }
        format!(
            r#"{{"version":"2.1.0","$schema":"https://json.schemastore.org/sarif-2.1.0.json","runs":[{{"tool":{{"driver":{{"name":"HMLR","version":"1.7.0"}}}},"results":[{}]}}]}}"#,
            items.join(",")
        )
    }
}
