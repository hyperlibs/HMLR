//! HMLR AI Self-Healing Diagnostics
//! Validates .mx, .fx, .vss, and HTMX 4+ / hyperstackhtmx templates cleanly.
//! Standardizes @diag and SARIF 2.1.0 outputs with code, severity, culprit, safe_replacement, and confidence.

use crate::codegen::DirectiveRegistry;
use crate::fx_engine::parse_fx_policy;
use crate::parser_mx::MXDocument;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: &'static str,
    pub message: String,
    pub culprit: String,
    pub safe_replacement: String,
    pub confidence: f32,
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
                    culprit: table.model.to_string(),
                    safe_replacement: format!("@model {}", table.model),
                    confidence: 0.95,
                });
            }
        }

        diags
    }

    /// Validates HTML templates against HTMX 4.0+ & hyperstackhtmx v1.7.0 conventions using the default registry.
    pub fn validate_htmx_template(template_html: &str) -> Vec<Diagnostic> {
        let registry = DirectiveRegistry::default_hyperstack();
        Self::validate_htmx_template_with_registry(template_html, &registry)
    }

    /// Validates HTML templates using a customizable schema registry (supporting `hy-*` / `hx-*` overrides).
    pub fn validate_htmx_template_with_registry(
        template_html: &str,
        registry: &DirectiveRegistry,
    ) -> Vec<Diagnostic> {
        let mut diags = Vec::new();

        for legacy in ["htmx.defineExtension", "htmx:afterOnLoad", "htmx:afterProcessNode"] {
            if template_html.contains(legacy) {
                diags.push(Diagnostic {
                    code: "FX-0402",
                    severity: "error",
                    message: format!("Legacy HTMX 2 API '{}' detected; hyperstackhtmx requires HTMX 4.0+", legacy),
                    culprit: legacy.to_string(),
                    safe_replacement: "htmx.registerExtension()".to_string(),
                    confidence: 1.0,
                });
            }
        }

        for (bogus, replacement) in [
            ("hx-bolt-text", "hx-text"),
            ("hx-bolt-show", "hx-show"),
            ("hx-bolt-style", "hx-style"),
            ("hx-bolt-class", "hx-class"),
        ] {
            if template_html.contains(bogus) && !registry.is_registered(bogus) {
                diags.push(Diagnostic {
                    code: "FX-0403",
                    severity: "error",
                    message: format!("Hallucinated attribute '{}' is invalid in hyperstackhtmx", bogus),
                    culprit: bogus.to_string(),
                    safe_replacement: replacement.to_string(),
                    confidence: 1.0,
                });
            }
        }

        if template_html.contains("eval(") || template_html.contains("new Function(") {
            let culprit = if template_html.contains("eval(") {
                "eval("
            } else {
                "new Function("
            };
            diags.push(Diagnostic {
                code: "FX-4002",
                severity: "error",
                message: "Unsafe dynamic evaluation detected in template payload".to_string(),
                culprit: culprit.to_string(),
                safe_replacement: "hx-text / @fx policy".to_string(),
                confidence: 1.0,
            });
        }

        if template_html.contains(r#"type="application/json" hx-state"#)
            || template_html.contains(r#"type='application/json' hx-state"#)
        {
            diags.push(Diagnostic {
                code: "FX-0106",
                severity: "warning",
                message: "Legacy JSON hx-state script detected".to_string(),
                culprit: r#"type="application/json" hx-state"#.to_string(),
                safe_replacement: r#"<script type="text/mx" hx-state>"#.to_string(),
                confidence: 0.95,
            });
        }

        // Flag unregistered `hy-*` directives unless registered via schema extension override
        for token in template_html.split(|c: char| c.is_whitespace() || c == '>' || c == '<' || c == '=') {
            let attr = token.trim_matches(|c| c == '"' || c == '\'');
            if attr.starts_with("hy-") && !registry.is_registered(attr) {
                diags.push(Diagnostic {
                    code: "FX-0404",
                    severity: "warning",
                    message: format!("Unregistered custom directive '{}' (register via @model DirectiveOverride)", attr),
                    culprit: attr.to_string(),
                    safe_replacement: format!("@model DirectiveOverride | {} | hy- | extension", attr),
                    confidence: 0.9,
                });
            }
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
                culprit: "@fx".to_string(),
                safe_replacement: "@fx <name> 1.0".to_string(),
                confidence: 1.0,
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
                culprit: "missing @meta".to_string(),
                safe_replacement: "@meta\n  name: theme\n  version: 1.0.0".to_string(),
                confidence: 0.95,
            });
        }
        if source.contains("eval(") || source.contains("new Function(") || source.contains("expression(") {
            diags.push(Diagnostic {
                code: "FX-4002",
                severity: "error",
                message: "Unsafe script/expression call detected inside .vss file".to_string(),
                culprit: "dynamic expression".to_string(),
                safe_replacement: "--vss-mx / --vss-my".to_string(),
                confidence: 1.0,
            });
        }
        diags
    }

    pub fn format_diag(diag: &Diagnostic) -> String {
        format!(
            "@diag {} {} \"{}\" culprit=\"{}\" safe_replacement=\"{}\" confidence={:.2}",
            diag.code,
            diag.severity,
            diag.message.replace('"', "\\\""),
            diag.culprit.replace('"', "\\\""),
            diag.safe_replacement.replace('"', "\\\""),
            diag.confidence
        )
    }

    pub fn format_sarif(diags: &[Diagnostic], uri: &str) -> String {
        let mut items = Vec::with_capacity(diags.len());
        for d in diags {
            let level = if d.severity == "error" { "error" } else { "warning" };
            items.push(format!(
                r#"{{"ruleId":"{}","level":"{}","message":{{"text":"{}"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"{}"}}}}}}],"fixes":[{{"description":{{"text":"{}"}}}}],"properties":{{"code":"{}","severity":"{}","culprit":"{}","safe_replacement":"{}","confidence":{:.2}}}}}"#,
                d.code,
                level,
                Self::json_escape(&d.message),
                Self::json_escape(uri),
                Self::json_escape(&d.safe_replacement),
                d.code,
                d.severity,
                Self::json_escape(&d.culprit),
                Self::json_escape(&d.safe_replacement),
                d.confidence
            ));
        }
        format!(
            r#"{{"version":"2.1.0","$schema":"https://json.schemastore.org/sarif-2.1.0.json","runs":[{{"tool":{{"driver":{{"name":"HMLR","version":"1.7.0"}}}},"results":[{}]}}]}}"#,
            items.join(",")
        )
    }

    fn json_escape(s: &str) -> String {
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    }
}
